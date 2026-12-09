import copy
import importlib.util
import json
import hashlib
from pathlib import Path
import subprocess
import tempfile
import unittest

from release_fixtures import ROOT, accepted_table, clone, contract, make_record, proposed_table, real_table

class ReleaseContractTests(unittest.TestCase):
    def test_current_repository_cannot_claim_production(self):
        gate = json.loads((ROOT / "releases/gates.json").read_text())
        with self.assertRaises(ValueError):
            contract.validate_gate(gate, "a"*40, "v1.0.0")

    def test_approval_must_cover_exact_commit_and_every_gate(self):
        # Legacy 1.0-scope acceptance, ported to schema 2: full pass accepted, wrong commit and a pending gate rejected.
        table = real_table()
        gate = make_record(table, "1.0")
        contract.validate_gate(gate, "a" * 40, "v1.0.0")
        with self.assertRaises(ValueError): contract.validate_gate(gate, "c" * 40, "v1.0.0")
        gate["gates"]["G6"] = {"status": "pending"}
        with self.assertRaises(ValueError): contract.validate_gate(gate, "a" * 40, "v1.0.0")

    def test_external_approval_binds_evidence_without_commit_self_reference(self):
        with tempfile.TemporaryDirectory() as temporary:
            root=Path(temporary)
            evidence=root/"review.txt"
            evidence.write_text("Synthetic contract fixture, not a production review.")
            gate={"evidence":[{"path":"review.txt","sha256":hashlib.sha256(evidence.read_bytes()).hexdigest()}]}
            contract.verify_evidence_files(gate,root)
            evidence.write_text("Changed after approval")
            with self.assertRaises(ValueError): contract.verify_evidence_files(gate,root)
            gate["evidence"][0]["path"]="../escape"
            with self.assertRaises(ValueError): contract.verify_evidence_files(gate,root)

    def test_integrity_metadata_is_canonical_and_complete(self):
        with tempfile.TemporaryDirectory() as temporary:
            paths={kind:Path(temporary)/contract.artifact_name("1.0.0",kind) for kind in ("apk","aab")}
            for path in paths.values(): path.write_bytes(b"contract fixture; not an Android package")
            manifest=contract.build_manifest("1.0.0","a"*40,paths,"b"*64)
            contract.validate_manifest(manifest)
            for mutation in ("url","sha256","size_bytes"):
                changed=copy.deepcopy(manifest)
                changed["artifacts"][0][mutation]="https://other.invalid" if mutation=="url" else ("bad" if mutation=="sha256" else 0)
                with self.assertRaises(ValueError): contract.validate_manifest(changed)
            manifest["artifacts"].pop()
            with self.assertRaises(ValueError): contract.validate_manifest(manifest)

    def test_unsafe_versions_never_become_paths(self):
        for version in ("../../private","1.0.0-debug","01.0.0","1.0.0;touch-x",""):
            with self.assertRaises(ValueError): contract.artifact_name(version,"apk")

def check(case, gate, table=None, commit="a" * 40, tag="v1.0.0"):
    with case.assertRaises(ValueError):
        contract.validate_gate(gate, commit, tag, table)


class ScopeAwareApprovalTests(unittest.TestCase):
    def setUp(self):
        self.table = accepted_table()

    def l1(self, **kwargs):
        return make_record(self.table, "L1", **kwargs)

    def ok(self, gate):
        contract.validate_gate(gate, "a" * 40, "v1.0.0", self.table)

    def test_schema_1_and_bool_schema_fail_closed(self):
        for value in (1, True, "2", None):
            gate = self.l1(); gate["schema_version"] = value
            check(self, gate, self.table)

    def test_full_scopes_validate_with_proposed_authority(self):
        for scope in ("1.0", "R3"):
            proposed = proposed_table()
            gate = make_record(proposed, scope)
            contract.validate_gate(gate, "a" * 40, "v1.0.0", proposed)
            self.assertEqual(contract.deferrals(gate), [])

    def test_valid_l1_record_with_exact_allowances_passes(self):
        gate = self.l1()
        self.ok(gate)
        self.assertEqual(len(contract.deferrals(gate)), 17)

    def test_authority_proposed_rejects_l1_but_accepts_1_0(self):
        proposed = proposed_table()
        check(self, make_record(proposed, "L1"), proposed)
        contract.validate_gate(make_record(proposed, "1.0"), "a" * 40, "v1.0.0", proposed)

    def test_fewer_deferrals_always_pass(self):
        gate = make_record(self.table, "L1", passed_items={"S21"})
        self.assertEqual(gate["acceptance_scenarios"]["S21"]["status"], "passed")
        self.ok(gate)
        gate = self.l1()
        gate["evidence"] = [{"category": c, "path": "synthetic-fixture-only", "sha256": "c" * 64} for c in sorted(contract.EVIDENCE)]
        self.ok(gate)

    def test_missing_or_unknown_scope_fails(self):
        for value in ("L2", "l1", "1.0.0", None, 1, "", ["L1"]):
            gate = self.l1(); gate["release_scope"] = value
            check(self, gate, self.table)
        gate = self.l1(); del gate["release_scope"]
        check(self, gate, self.table)

    def test_bad_status_values_fail(self):
        for status in ("pending", "blocked", "waived", "Passed", "", None, "deferred "):
            gate = self.l1(); gate["gates"]["G0"] = {"status": status, "evidence": ["independent_review"]}
            check(self, gate, self.table)
        for bare in ("passed", "deferred", None):
            gate = self.l1(); gate["gates"]["G0"] = bare
            check(self, gate, self.table)

    def test_decision_id_rules(self):
        for bad in ("D09", "D15", "D35", "D99", "d32", "D2", None, 32):
            gate = self.l1(); gate["gates"]["G2"]["decision_id"] = bad
            check(self, gate, self.table)
        gate = self.l1(); gate["gates"]["G2"]["decision_id"] = "D08"
        check(self, gate, self.table)
        gate = self.l1(); gate["acceptance_scenarios"]["S10"]["decision_id"] = "D32"
        check(self, gate, self.table)

    def test_target_release_rules(self):
        for bad in ("L1", "U2", "R3", None, "", "U0"):
            gate = self.l1(); gate["gates"]["G2"]["target_release"] = bad
            check(self, gate, self.table)
        gate = self.l1(); del gate["gates"]["G2"]["target_release"]
        check(self, gate, self.table)

    def test_never_deferrable_items_cannot_be_deferred(self):
        for item, group in [(i, "gates") for i in sorted(contract.GATE_IDS)] + [(i, "acceptance_scenarios") for i in contract.SCENARIO_IDS]:
            if (item, None, "L1") in {(k[0], k[1], k[2]) for k in contract.validate_scope_table(self.table)}:
                continue
            gate = self.l1()
            gate[group][item] = {"status": "deferred", "decision_id": "D32", "target_release": "U1"}
            check(self, gate, self.table)
        for item in sorted(self.table["never_deferrable"]):
            gate = self.l1()
            group = "gates" if item.startswith("G") else "acceptance_scenarios"
            gate[group][item] = {"status": "deferred", "decision_id": "D32", "target_release": "U5"}
            check(self, gate, self.table)

    def test_s13_safety_scenario_can_never_be_deferred(self):
        for decision, target in (("D32", "U1"), ("D08", "R3"), ("D28", "U5"), ("D27", "U5")):
            gate = self.l1()
            gate["acceptance_scenarios"]["S13"] = {"status": "deferred", "decision_id": decision, "target_release": target}
            check(self, gate, self.table)

    def test_g2_deferral_is_l1_only(self):
        gate = make_record(self.table, "U1")
        self.assertEqual(gate["gates"]["G2"]["status"], "passed")
        self.table["disclosed_scope"] = "U1"
        gate = make_record(self.table, "U1")
        gate["gates"]["G2"] = {"status": "deferred", "decision_id": "D32", "target_release": "U1"}
        check(self, gate, self.table)

    def test_any_deferral_at_full_scope_fails(self):
        table = real_table()
        for scope in ("1.0", "R3"):
            gate = make_record(table, scope)
            gate["gates"]["G2"] = {"status": "deferred", "decision_id": "D32", "target_release": "U1"}
            check(self, gate, table)
            gate = make_record(table, scope)
            gate["acceptance_scenarios"]["S16"]["deferred_parts"] = {"cloud": {"decision_id": "D08", "target_release": "R3"}}
            check(self, gate, table)

    def test_parts(self):
        gate = self.l1()
        self.assertIn("cloud", gate["acceptance_scenarios"]["S16"]["deferred_parts"])
        gate["acceptance_scenarios"]["S16"] = {"status": "deferred", "decision_id": "D08", "target_release": "R3"}
        check(self, gate, self.table)
        gate = self.l1(); gate["acceptance_scenarios"]["S16"]["deferred_parts"]["device"] = {"decision_id": "D08", "target_release": "R3"}
        check(self, gate, self.table)
        gate = self.l1(); gate["acceptance_scenarios"]["S05"]["deferred_parts"] = {"cloud": {"decision_id": "D08", "target_release": "R3"}}
        check(self, gate, self.table)
        gate = self.l1(); gate["acceptance_scenarios"]["S16"]["deferred_parts"] = {}
        check(self, gate, self.table)
        gate = self.l1(); gate["acceptance_scenarios"]["S16"]["deferred_parts"]["cloud"]["decision_id"] = "D32"
        check(self, gate, self.table)
        gate = self.l1(); del gate["acceptance_scenarios"]["S16"]["deferred_parts"]
        gate["acceptance_scenarios"]["S16"]["evidence"] = ["end_to_end"]
        check(self, gate, self.table)
        full = real_table()
        gate = make_record(full, "R3")
        gate["acceptance_scenarios"]["S16"]["evidence"] = ["end_to_end"]
        check(self, gate, full)

    def test_item_shape_and_evidence_references(self):
        gate = self.l1(); gate["gates"]["G0"]["surprise"] = 1
        check(self, gate, self.table)
        gate = self.l1(); gate["gates"]["G0"]["evidence"] = []
        check(self, gate, self.table)
        gate = self.l1(); del gate["gates"]["G0"]["evidence"]
        check(self, gate, self.table)
        gate = self.l1(); gate["gates"]["G0"]["evidence"] = ["independent_review", "independent_review"]
        check(self, gate, self.table)
        gate = self.l1(); gate["gates"]["G0"]["evidence"] = ["independent_review", "battery"]
        check(self, gate, self.table)
        gate = self.l1(); gate["gates"]["G0"]["evidence"] = ["independent_review", "made_up"]
        check(self, gate, self.table)
        gate = self.l1(); gate["acceptance_scenarios"]["S03"]["evidence"] = ["end_to_end"]
        check(self, gate, self.table)
        for mutate in (lambda g: g["gates"].update(G12={"status": "passed", "evidence": ["independent_review"]}),
                       lambda g: g["acceptance_scenarios"].update(S24={"status": "passed", "evidence": ["end_to_end"]}),
                       lambda g: g["gates"].pop("G5")):
            gate = self.l1(); mutate(gate)
            check(self, gate, self.table)

    def test_evidence_set_rules(self):
        gate = self.l1(); gate["evidence"].pop()
        check(self, gate, self.table)
        gate = self.l1(); gate["evidence"].append(dict(gate["evidence"][0]))
        check(self, gate, self.table)
        gate = self.l1(); gate["evidence"].append({"category": "made_up", "path": "x", "sha256": "c" * 64})
        check(self, gate, self.table)
        gate = self.l1(); gate["evidence"][0]["sha256"] = "zz"
        check(self, gate, self.table)

    def test_scope_binding_fields(self):
        gate = self.l1(); gate["independent_review"]["release_scope"] = "U1"
        check(self, gate, self.table)
        gate = self.l1(); del gate["independent_review"]["release_scope"]
        check(self, gate, self.table)
        gate = self.l1(); del gate["scope_table_sha256"]
        check(self, gate, self.table)
        gate = self.l1(); gate["scope_table_sha256"] = "0" * 64
        check(self, gate, self.table)
        gate = self.l1(); gate["blockers"] = ["not ready"]
        check(self, gate, self.table)
        gate = self.l1(); gate["blockers"] = None
        check(self, gate, self.table)

    def test_scope_must_equal_scope_disclosed_in_source(self):
        gate = make_record(self.table, "U1")
        check(self, gate, self.table)
        self.table["disclosed_scope"] = "U1"
        contract.validate_gate(make_record(self.table, "U1"), "a" * 40, "v1.0.0", self.table)

    def test_message_does_not_echo_record_text(self):
        gate = self.l1(); gate["gates"]["G2"]["decision_id"] = "SECRET-TOKEN-VALUE"
        with self.assertRaises(ValueError) as caught:
            contract.validate_gate(gate, "a" * 40, "v1.0.0", self.table)
        self.assertNotIn("SECRET-TOKEN-VALUE", str(caught.exception))

    def test_trusted_table_is_loaded_from_module_path_not_cwd(self):
        import os
        with tempfile.TemporaryDirectory() as temporary:
            fake = Path(temporary) / "releases"
            fake.mkdir()
            # A cwd table that differs from the trusted one: a record bound to it must fail.
            forged = clone(self.table)
            forged["decisions"]["D32"] += " (forged)"
            (fake / "release_scopes.json").write_text(json.dumps(forged))
            previous = os.getcwd()
            os.chdir(temporary)
            try:
                with self.assertRaises(ValueError):
                    contract.validate_gate(make_record(forged, "L1"), "a" * 40, "v1.0.0")
            finally:
                os.chdir(previous)
        self.assertEqual(contract.SCOPE_TABLE, (Path(contract.__file__).resolve().parents[1] / "releases/release_scopes.json"))

    def test_public_projection_and_release_notes(self):
        gate = self.l1()
        gate["injected"] = "x"; gate["gates"]["G0"]["extra"] = "y"; gate["independent_review"]["private"] = "z"
        gate["evidence"][0]["note"] = "n"
        public = contract.public_projection(gate)
        self.assertNotIn("injected", public)
        self.assertNotIn("extra", public["gates"]["G0"])
        self.assertNotIn("private", public["independent_review"])
        self.assertNotIn("note", public["evidence"][0])
        self.assertEqual(public["independent_review"]["release_scope"], "L1")
        notes = contract.release_notes(gate, "a" * 40, "v1.0.0")
        for item, part, decision, target in contract.deferrals(gate):
            self.assertIn(f"{item}{'.' + part if part else ''} -> {target} ({decision})", notes)
        self.assertIn("Release scope L1 (D35)", notes)
        legacy = contract.release_notes(make_record(real_table(), "1.0"), "a" * 40, "v1.0.0")
        self.assertIn("G0–G11 and all 23 release scenarios are approved", legacy)
        self.assertNotIn("->", legacy)





class ReviewedCommitDeltaTests(unittest.TestCase):
    """The review report lives in the released tree, so the released commit may add only evidence on top of
    the reviewed commit."""

    def setUp(self):
        self.table = accepted_table()

    def repo(self, temporary):
        root = Path(temporary)
        def git(*arguments):
            return subprocess.run(["git", "-C", str(root), *arguments], check=True, capture_output=True,
                                  text=True).stdout.strip()
        git("init", "-q")
        git("config", "user.email", "fixture@example.invalid"); git("config", "user.name", "fixture")
        git("config", "commit.gpgsign", "false")
        (root / "src.txt").write_text("code\n")
        git("add", "-A"); git("commit", "-q", "-m", "candidate")
        reviewed = git("rev-parse", "HEAD")
        return root, git, reviewed

    def gate_for(self, reviewed, released, report="releases/evidence/b06-review.md"):
        gate = make_record(self.table, "L1", commit=released)
        gate["evidence"] = [dict(r, path=report) if r["category"] == "independent_review" else r for r in gate["evidence"]]
        gate["independent_review"]["report"] = report
        gate["independent_review"]["reviewed_commit"] = reviewed
        return gate

    def test_evidence_only_commit_on_top_of_reviewed_commit_passes(self):
        with tempfile.TemporaryDirectory() as temporary:
            root, git, reviewed = self.repo(temporary)
            (root / "releases/evidence").mkdir(parents=True)
            (root / "releases/evidence/b06-review.md").write_text("report\n")
            git("add", "-A"); git("commit", "-q", "-m", "evidence")
            released = git("rev-parse", "HEAD")
            gate = self.gate_for(reviewed, released)
            contract.validate_gate(gate, released, "v1.0.0", self.table)
            contract.verify_review_delta(gate, released, root)
            self.assertEqual(contract.public_projection(gate)["independent_review"]["reviewed_commit"], reviewed)

    def test_source_change_after_review_fails(self):
        with tempfile.TemporaryDirectory() as temporary:
            root, git, reviewed = self.repo(temporary)
            (root / "releases/evidence").mkdir(parents=True)
            (root / "releases/evidence/b06-review.md").write_text("report\n")
            (root / "src.txt").write_text("changed after review\n")
            git("add", "-A"); git("commit", "-q", "-m", "evidence and a sneaky change")
            released = git("rev-parse", "HEAD")
            with self.assertRaises(ValueError):
                contract.verify_review_delta(self.gate_for(reviewed, released), released, root)

    def test_reviewed_commit_must_be_an_ancestor(self):
        with tempfile.TemporaryDirectory() as temporary:
            root, git, reviewed = self.repo(temporary)
            git("checkout", "-q", "--orphan", "other"); (root / "src.txt").write_text("unrelated\n")
            git("add", "-A"); git("commit", "-q", "-m", "unrelated")
            released = git("rev-parse", "HEAD")
            with self.assertRaises(ValueError):
                contract.verify_review_delta(self.gate_for(reviewed, released), released, root)

    def test_reviewed_commit_shape_and_default(self):
        gate = make_record(self.table, "L1")
        contract.verify_review_delta(gate, gate["source_commit"], Path("."))  # absent: reviewed == released
        self.assertNotIn("reviewed_commit", contract.public_projection(gate)["independent_review"])
        for bad in ("A" * 40, "a" * 39, 7, None):
            gate = make_record(self.table, "L1"); gate["independent_review"]["reviewed_commit"] = bad
            with self.assertRaises(ValueError):
                contract.validate_gate(gate, "a" * 40, "v1.0.0", self.table)


if __name__ == "__main__":
    unittest.main()
