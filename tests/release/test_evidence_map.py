import contextlib
import copy
import importlib.util
import io
from pathlib import Path
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location("evidence_map", ROOT / "scripts/evidence_map.py")
em = importlib.util.module_from_spec(spec)
spec.loader.exec_module(em)

def git(root, *args):
    subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@example.invalid",
                    "-c", "commit.gpgsign=false", "-c", "core.autocrlf=false", *args],
                   cwd=root, check=True, capture_output=True)

class EvidenceMapTests(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self._tmp.cleanup)
        self.root = Path(self._tmp.name)
        git(self.root, "init", "-q")
        (self.root / "src").mkdir()
        (self.root / "src/a.txt").write_bytes(b"line one\nline two\n")
        (self.root / "src/b.txt").write_bytes(b"other\n")
        git(self.root, "add", "-A")
        git(self.root, "commit", "-q", "-m", "fixture")
        files = em.covered_files(["src/**"], self.root)
        self.entry = {"id": "x", "claim": "c", "globs": ["src/**"], "status": "Implemented",
                      "evidence": {}, "covered_digest": em.digest(files, self.root)}
        self.map = {"schema_version": 1, "entries": [self.entry]}

    def errors(self, **changes):
        emap = copy.deepcopy(self.map)
        emap["entries"][0].update(changes)
        return em.validate(emap, self.root)

    def test_real_map_validates_with_no_stale_entries(self):
        emap = em.load(ROOT / "releases/evidence_map.json")
        self.assertEqual(em.validate(emap, ROOT), [])
        self.assertEqual(em.stale(emap, ROOT), [])
        for entry in emap["entries"]:
            self.assertNotEqual(entry["status"], "Independently verified")

    def test_fixture_is_valid_and_fresh(self):
        self.assertEqual(em.validate(self.map, self.root), [])
        self.assertEqual(em.stale(self.map, self.root), [])
        self.assertEqual(em.effective_status(self.entry, self.root), "Implemented")

    def test_changed_file_is_stale_and_lowers_status(self):
        (self.root / "src/a.txt").write_bytes(b"line one\nline TWO\n")
        self.assertEqual(em.stale(self.map, self.root), ["x"])
        self.assertEqual(em.effective_status(self.entry, self.root), "Planned")

    def test_crlf_only_change_is_not_stale(self):
        (self.root / "src/a.txt").write_bytes(b"line one\r\nline two\r\n")
        self.assertEqual(em.stale(self.map, self.root), [])

    def test_planned_entry_is_never_stale_or_raised(self):
        self.entry["status"] = "Planned"
        self.entry["covered_digest"] = None
        (self.root / "src/a.txt").write_bytes(b"changed\n")
        self.assertEqual(em.stale(self.map, self.root), [])
        self.assertEqual(em.effective_status(self.entry, self.root), "Planned")

    def test_tested_requires_ci_run_and_commit(self):
        self.assertTrue(self.errors(status="Tested", evidence={"commit": "a" * 40}))
        self.assertTrue(self.errors(status="Tested", evidence={"ci_run": 1}))
        self.assertEqual(self.errors(status="Tested", evidence={"ci_run": 1, "commit": "a" * 40}), [])

    def test_independently_verified_requires_review_file(self):
        evidence = {"ci_run": 1, "commit": "a" * 40, "review": "docs/reviews/missing.md"}
        self.assertTrue(any("review" in e for e in self.errors(status="Independently verified", evidence=evidence)))
        (self.root / "docs/reviews").mkdir(parents=True)
        (self.root / "docs/reviews/missing.md").write_text("r")
        self.assertEqual(self.errors(status="Independently verified", evidence=evidence), [])
        evidence["review"] = "README.md"
        self.assertTrue(self.errors(status="Independently verified", evidence=evidence))

    def test_implemented_requires_digest(self):
        self.assertTrue(self.errors(covered_digest=None))

    def test_unmatched_glob_rejected(self):
        self.assertTrue(any("matches no" in e for e in self.errors(globs=["nothing/**"])))

    def test_duplicate_id_rejected(self):
        emap = copy.deepcopy(self.map)
        emap["entries"].append(copy.deepcopy(emap["entries"][0]))
        self.assertTrue(any("duplicate" in e for e in em.validate(emap, self.root)))

    def test_unsafe_globs_rejected(self):
        for glob in ["../src/**", "src/../src/a.txt", "/etc/passwd", "C:/x"]:
            self.assertTrue(any("unsafe" in e for e in self.errors(globs=[glob])), glob)

    def test_unknown_status_rejected(self):
        self.assertTrue(any("unknown status" in e for e in self.errors(status="Verified")))

    def run_cli(self, *args):
        map_path = self.root / "map.json"
        import json
        map_path.write_text(json.dumps(self.map))
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            code = em.main(["--check", "--map", str(map_path), "--root", str(self.root), *args])
        return code, out.getvalue()

    def test_cli_strict_fails_only_on_stale(self):
        self.assertEqual(self.run_cli("--strict")[0], 0)
        (self.root / "src/b.txt").write_bytes(b"changed\n")
        code, out = self.run_cli()
        self.assertEqual(code, 0)
        self.assertIn("STALE x", out)
        self.assertEqual(self.run_cli("--strict")[0], 1)

    def test_cli_structural_error_fails_without_strict(self):
        self.map["entries"][0]["globs"] = ["nothing/**"]
        self.assertEqual(self.run_cli()[0], 1)

if __name__ == "__main__":
    unittest.main()


class WorkspaceCoverageTests(unittest.TestCase):
    def test_rust_entry_covers_every_workspace_member_and_external_test_path(self):
        import re
        manifest = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
        members = re.findall(r'"([^"]+)"', re.search(r"members\s*=\s*\[([^\]]*)\]", manifest).group(1))
        external = []
        for member in members:
            for path in re.findall(r'^path\s*=\s*"([^"]+)"', (ROOT / member / "Cargo.toml").read_text(encoding="utf-8"), re.M):
                resolved = (ROOT / member / path).resolve().relative_to(ROOT).as_posix()
                if not resolved.startswith(member + "/"):
                    external.append(resolved)
        entry = next(e for e in em.load(ROOT / "releases/evidence_map.json")["entries"] if e["id"] == "rust-workspace-tests")
        covered = set(em.covered_files(entry["globs"], ROOT))
        self.assertTrue(members)
        for member in members:
            self.assertIn(f"{member}/Cargo.toml", covered, member)
        for path in external:
            self.assertIn(path, covered, path)
        for pinned in ("Cargo.toml", "Cargo.lock", "rust-toolchain.toml"):
            self.assertIn(pinned, covered)
