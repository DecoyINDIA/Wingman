import copy
from pathlib import Path
import sys
import tempfile
import unittest

sys.path.insert(0,str(Path(__file__).resolve().parents[2] / "scripts"))
from cargo_inventory import build_inventory, digest, license_evidence, public_reference


class CargoInventoryContracts(unittest.TestCase):
    def setup_fixture(self, directory):
        root = Path(directory)
        workspace = root / "workspace"
        dependency = root / "dep"
        workspace.mkdir()
        dependency.mkdir()
        for path in (workspace,dependency):
            (path / "Cargo.toml").write_text("[package]\n")
        (dependency / "LICENSE-MIT").write_bytes(b"Synthetic publisher license text\n")
        source = "registry+https://github.com/rust-lang/crates.io-index"
        packages = [
            {"id":"workspace#wingman@1","name":"wingman","version":"1.0.0","source":None,"license":None,"license_file":None,"manifest_path":str(workspace / "Cargo.toml"),"targets":[{"kind":["lib"]}]},
            {"id":"registry#dep@1","name":"dep","version":"1.0.0","source":source,"license":"MIT/Apache-2.0","license_file":None,"manifest_path":str(dependency / "Cargo.toml"),"targets":[{"kind":["lib"]}]},
        ]
        metadata = {"packages":packages,"workspace_members":[packages[0]["id"]],"resolve":{"nodes":[{"id":packages[0]["id"],"dependencies":[packages[1]["id"]]},{"id":packages[1]["id"],"dependencies":[]}]}}
        lock = {"package":[{"name":"wingman","version":"1.0.0"},{"name":"dep","version":"1.0.0","source":source,"checksum":"a"*64}]}
        return metadata,lock

    def build(self, metadata,lock):
        return build_inventory(metadata,lock,[license_evidence(p) for p in metadata["packages"]],"2026-11-28T00:00:00Z",{"wingman:workspace-version":"1.0.0"})

    def test_declared_licenses_and_missing_owner_license_are_not_invented(self):
        with tempfile.TemporaryDirectory() as directory:
            metadata,lock = self.setup_fixture(directory)
            bom = self.build(metadata,lock)
            component = {c["name"]:c for c in bom["components"]}
            self.assertNotIn("licenses",component["wingman"])
            self.assertEqual(component["dep"]["licenses"],[{"license":{"name":"Cargo declaration: MIT/Apache-2.0"}}])
            self.assertEqual(component["dep"]["hashes"][0]["content"],"a"*64)
            self.assertEqual(component["dep"]["purl"],"pkg:cargo/dep@1.0.0")
            self.assertEqual(bom["compositions"][0]["aggregate"],"incomplete")

    def test_missing_graph_edge_and_stale_lock_fail(self):
        with tempfile.TemporaryDirectory() as directory:
            metadata,lock = self.setup_fixture(directory)
            changed = copy.deepcopy(metadata)
            changed["resolve"]["nodes"][0]["dependencies"].append("missing")
            with self.assertRaises(ValueError): self.build(changed,lock)
            with self.assertRaises(ValueError): self.build(metadata,{"package":lock["package"][:1]})

    def test_graph_has_no_dangling_references(self):
        with tempfile.TemporaryDirectory() as directory:
            metadata,lock = self.setup_fixture(directory)
            bom = self.build(metadata,lock)
            references = {c["bom-ref"] for c in bom["components"]} | {bom["metadata"]["component"]["bom-ref"]}
            self.assertEqual({d["ref"] for d in bom["dependencies"]},references)
            self.assertTrue(all(set(d["dependsOn"]) <= references for d in bom["dependencies"]))

    def test_license_evidence_hashes_real_text_and_rejects_path_escape(self):
        with tempfile.TemporaryDirectory() as directory:
            metadata,_ = self.setup_fixture(directory)
            package = metadata["packages"][1]
            outside = Path(directory) / "outside.txt"
            outside.write_text("Private data that is not a package license")
            package["license_file"] = "../outside.txt"
            evidence = license_evidence(package)
            self.assertEqual(len(evidence["files"]),1)
            self.assertEqual(evidence["files"][0]["sha256"],digest(b"Synthetic publisher license text\n"))
            self.assertTrue(any("leaves" in issue for issue in evidence["review_items"]))
            self.assertNotIn("Private data",str(evidence))

    def test_same_name_version_different_sources_keep_distinct_evidence(self):
        with tempfile.TemporaryDirectory() as directory:
            metadata,lock = self.setup_fixture(directory)
            package = copy.deepcopy(metadata["packages"][1])
            package.update({"id":"git#dep@1","source":"git+https://example.invalid/dependency#abc","license":"Apache-2.0"})
            metadata["packages"].append(package)
            metadata["resolve"]["nodes"].append({"id":package["id"],"dependencies":[]})
            metadata["resolve"]["nodes"][0]["dependencies"].append(package["id"])
            lock["package"].append({"name":"dep","version":"1.0.0","source":package["source"]})
            bom = self.build(metadata,lock)
            deps = [c for c in bom["components"] if c["name"] == "dep"]
            self.assertEqual(len({c["bom-ref"] for c in deps}),2)
            declarations = {next(p["value"] for p in c["properties"] if p["name"] == "wingman:cargo:declared-license") for c in deps}
            self.assertEqual(declarations,{"MIT/Apache-2.0","Apache-2.0"})

    def test_metadata_urls_do_not_expose_embedded_credentials_or_tokens(self):
        for url in ["https://user:secret@example.com/repo","https://example.com/repo?token=private","https://example.com/#private","file:///private/source"]:
            self.assertIsNone(public_reference(url))
        self.assertEqual(public_reference("https://github.com/example/repo"),"https://github.com/example/repo")


if __name__ == "__main__": unittest.main()
