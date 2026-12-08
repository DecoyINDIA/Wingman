"""Closed-track channel: a separate read-only workflow that can never produce a stable release."""
import ast
import importlib.util
import json
from pathlib import Path
import tempfile
import unittest

from release_fixtures import ROOT, contract

WORKFLOW = (ROOT / ".github/workflows/closed-track.yml").read_text(encoding="utf-8")
RELEASE = (ROOT / ".github/workflows/release.yml").read_text(encoding="utf-8")
SCRIPT = ROOT / "scripts/prepare-closed-track.py"
FORBIDDEN = ("contents: write", "gh release", "git/refs", "--latest", "WINGMAN_RELEASE_APPROVAL_JSON",
             "prepare-release.py", "release-manifest", "official-release", "make-release-manifest")
SPEC = importlib.util.spec_from_file_location("prepare_closed_track", SCRIPT)
tool = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(tool)


def metadata_for(aab, name="1.0.0-closed.3", code=3):
    return contract.build_closed_track_metadata(name, code, "a" * 40, "b" * 64, "L1", aab)


class ClosedTrackWorkflowTests(unittest.TestCase):
    def test_workflow_is_read_only_dispatch_with_one_job(self):
        lines = WORKFLOW.splitlines()
        self.assertIn("  workflow_dispatch:", lines)
        top_level = [l for l in lines if l and not l.startswith(" ") and not l.startswith("#")]
        self.assertEqual(top_level, ["name: Build closed-track bundle (not a release)", "on:", "permissions:", "concurrency:", "jobs:"])
        on_keys = [l.strip() for l in lines[lines.index("on:") + 1:lines.index("permissions:")] if l.startswith("  ") and not l.startswith("   ")]
        self.assertEqual(on_keys, ["workflow_dispatch:"])
        start = lines.index("    inputs:")
        names = [l.strip() for l in lines[start + 1:lines.index("permissions:")] if l.startswith("      ") and not l.startswith("       ")]
        self.assertEqual(sorted(names), ["base_version:", "source_commit:", "version_code:"])
        self.assertEqual(lines[lines.index("permissions:") + 1], "  contents: read")
        jobs = [l for l in lines[lines.index("jobs:") + 1:] if l.startswith("  ") and not l.startswith("   ")]
        self.assertEqual(jobs, ["  build-closed-track:"])
        self.assertEqual(sorted(l.strip() for l in lines if l.strip().startswith("contents:")), ["contents: read", "contents: read"])
        self.assertEqual(WORKFLOW.count("runs-on:"), 1)
        self.assertIn("    environment: closed-track", lines)
        self.assertIn("github.repository == 'DecoyINDIA/Wingman' && github.ref == 'refs/heads/main'", WORKFLOW)
        self.assertIn("group: wingman-closed-track", WORKFLOW)
        self.assertIn("WINGMAN_RELEASE_CHANNEL: closed-track", WORKFLOW)

    def test_forbidden_tokens_absent(self):
        for token in FORBIDDEN:
            self.assertNotIn(token, WORKFLOW)

    def test_upload_path_and_retention(self):
        self.assertIn("path: source/artifacts/closed-track/", WORKFLOW)
        self.assertIn("name: wingman-closed-track-${{ github.run_id }}", WORKFLOW)
        self.assertIn("retention-days: 7", WORKFLOW)
        self.assertIn("if: always()", WORKFLOW)
        self.assertIn("closed_track_version_name", WORKFLOW)

    def test_stable_release_workflow_stays_stable_only(self):
        self.assertNotIn("closed", RELEASE)
        for text in ("needs: build-release", "verify_tag()", "repos/{repository}/git/refs", "WINGMAN_RELEASE_CHANNEL=stable",
                     "canonical_digest(candidate)==canonical_digest(trusted)", "candidate scope table differs from trusted release tooling",
                     "release-tools/releases/release_scopes.json", "ref: ${{ github.workflow_sha }}"):
            self.assertIn(text, RELEASE)

    def test_gradle_accepts_closed_names_only_for_closed_channel(self):
        gradle = (ROOT / "apps/android/app/build.gradle.kts").read_text(encoding="utf-8")
        self.assertIn('providers.environmentVariable("WINGMAN_RELEASE_CHANNEL").orNull ?: "stable"', gradle)
        self.assertIn('"stable" -> Regex(', gradle)
        self.assertIn('"closed-track" -> Regex(', gradle)
        stable_line = next(l for l in gradle.splitlines() if l.strip().startswith('"stable" -> Regex('))
        closed_line = next(l for l in gradle.splitlines() if l.strip().startswith('"closed-track" -> Regex('))
        self.assertNotIn("closed", stable_line)
        self.assertIn("-closed", closed_line)
        self.assertIn('else -> error("WINGMAN_RELEASE_CHANNEL must be stable or closed-track.")', gradle)


class ClosedTrackContractTests(unittest.TestCase):
    def test_version_name(self):
        self.assertEqual(contract.closed_track_version_name("1.0.0", 3), "1.0.0-closed.3")
        for base, code in (("v1.0.0", 3), ("01.0.0", 3), ("1.0.0", 0), ("1.0.0", 2100000001), ("1.0.0", True),
                           ("1.0.0", "3"), ("1.0.0-closed.1", 3), ("1.0", 3)):
            with self.assertRaises(ValueError, msg=(base, code)):
                contract.closed_track_version_name(base, code)

    def test_artifact_name(self):
        self.assertEqual(contract.closed_track_artifact_name("1.0.0-closed.3"), "Wingman-1.0.0-closed.3-android-closed-track.aab")
        for bad in ("1.0.0", "../x", "1.0.0-closed.0", "v1.0.0-closed.3", None):
            with self.assertRaises(ValueError, msg=bad):
                contract.closed_track_artifact_name(bad)

    def test_stable_paths_reject_closed_versions(self):
        with self.assertRaises(ValueError):
            contract.artifact_name("1.0.0-closed.3", "aab")
        with tempfile.TemporaryDirectory() as temporary:
            paths = {}
            for kind in ("apk", "aab"):
                path = Path(temporary) / f"Wingman-1.0.0-closed.3-{kind}"
                path.write_bytes(b"synthetic fixture")
                paths[kind] = path
            with self.assertRaises(ValueError):
                contract.build_manifest("1.0.0-closed.3", "a" * 40, paths, "b" * 64)
            aab = Path(temporary) / "x.aab"
            aab.write_bytes(b"synthetic fixture")
            with self.assertRaises(ValueError):
                contract.validate_manifest(metadata_for(aab))
            with self.assertRaises(ValueError):
                contract.validate_manifest({"schema_version": 1, "repository": contract.REPOSITORY, "channel": "closed-track",
                                            "version": "1.0.0-closed.3", "tag": "v1.0.0-closed.3"})

    def test_metadata_validation(self):
        with tempfile.TemporaryDirectory() as temporary:
            aab = Path(temporary) / "x.aab"
            aab.write_bytes(b"synthetic fixture")
            good = metadata_for(aab)
            contract.validate_closed_track_metadata(good)
            self.assertTrue(good["not_a_release"])
            for key, value in (("channel", "stable"), ("not_a_release", False), ("version_code", 4),
                               ("disclosed_scope", "L2"), ("distribution", "github")):
                bad = json.loads(json.dumps(good)); bad[key] = value
                with self.assertRaises(ValueError, msg=key):
                    contract.validate_closed_track_metadata(bad)
            for key in ("tag", "release_url", "artifacts"):
                bad = json.loads(json.dumps(good)); bad[key] = "x"
                with self.assertRaises(ValueError, msg=key):
                    contract.validate_closed_track_metadata(bad)


class AssembleTests(unittest.TestCase):
    def test_assemble_writes_exactly_three_files(self):
        with tempfile.TemporaryDirectory() as temporary:
            base = Path(temporary)
            aab = base / "app-release.aab"
            aab.write_bytes(b"synthetic fixture; not an Android bundle")
            metadata = metadata_for(aab)
            output = base / "out"
            tool.assemble(output, aab, metadata)
            names = sorted(p.name for p in output.iterdir())
            self.assertEqual(names, sorted(["Wingman-1.0.0-closed.3-android-closed-track.aab", "closed-track-metadata.json",
                                            "CLOSED_TRACK_SHA256SUMS"]))
            for forbidden in ("release-manifest.json", "approval.json", "SHA256SUMS"):
                self.assertNotIn(forbidden, names)
            self.assertFalse([n for n in names if n.endswith(".apk")])
            with self.assertRaises(FileExistsError):
                tool.assemble(output, aab, metadata)

    def test_assemble_refuses_stable_names_and_mismatched_bundle(self):
        with tempfile.TemporaryDirectory() as temporary:
            base = Path(temporary)
            aab = base / "app-release.aab"
            aab.write_bytes(b"synthetic fixture")
            metadata = metadata_for(aab)
            stable = json.loads(json.dumps(metadata))
            stable["version_name"] = "1.0.0"
            with self.assertRaises(ValueError):
                tool.assemble(base / "a", aab, stable)
            aab.write_bytes(b"changed after metadata")
            with self.assertRaises(ValueError):
                tool.assemble(base / "b", aab, metadata)

    def test_script_cannot_reach_stable_release_machinery(self):
        tree = ast.parse(SCRIPT.read_text(encoding="utf-8"))
        imported = {alias.name for node in ast.walk(tree) if isinstance(node, ast.ImportFrom) for alias in node.names}
        for name in ("build_manifest", "validate_gate", "artifact_name", "validate_manifest", "public_projection"):
            self.assertNotIn(name, imported)
        constants = {n.value for n in ast.walk(tree) if isinstance(n, ast.Constant) and isinstance(n.value, str)}
        for name in ("release-manifest.json", "SHA256SUMS", "approval.json"):
            self.assertNotIn(name, constants)


if __name__ == "__main__":
    unittest.main()
