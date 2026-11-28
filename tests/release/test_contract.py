import copy
import importlib.util
import json
import hashlib
from pathlib import Path
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location("contract", ROOT / "scripts/release_contract.py")
contract = importlib.util.module_from_spec(spec)
spec.loader.exec_module(contract)

class ReleaseContractTests(unittest.TestCase):
    def test_current_repository_cannot_claim_production(self):
        gate = json.loads((ROOT / "releases/gates.json").read_text())
        with self.assertRaises(ValueError):
            contract.validate_gate(gate, "a"*40, "v1.0.0")

    def test_approval_must_cover_exact_commit_and_every_gate(self):
        gate = {"schema_version":1,"repository":contract.REPOSITORY,"production_ready":True,
                "source_commit":"a"*40,"tag":"v1.0.0","version_code":1,"gates":{f"G{i}":"passed" for i in range(12)},"blockers":[],
                "signing_certificate_sha256":"b"*64,
                "acceptance_scenarios":{f"S{i:02}":"passed" for i in range(1,24)},
                "evidence":[{"category":category,"path":"synthetic-fixture-only","sha256":"c"*64} for category in contract.EVIDENCE],
                "independent_review":{"status":"passed","source_commit":"a"*40,"report":"synthetic-fixture-only"}}
        contract.validate_gate(gate,"a"*40,"v1.0.0")
        with self.assertRaises(ValueError): contract.validate_gate(gate,"c"*40,"v1.0.0")
        gate["gates"]["G6"]="pending"
        with self.assertRaises(ValueError): contract.validate_gate(gate,"a"*40,"v1.0.0")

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

if __name__=="__main__": unittest.main()
