from pathlib import Path
import copy
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "scripts"))
import android_native as native


class NativeRecipeContracts(unittest.TestCase):
    def setUp(self):
        self.directory = tempfile.TemporaryDirectory()
        self.addCleanup(self.directory.cleanup)
        base = Path(self.directory.name)
        self.root = base / "repository with spaces"
        self.root.mkdir()
        self.cargo = base / "cargo cache"
        self.cargo.mkdir()
        self.env = {"CARGO_HOME": str(self.cargo), "CARGO_TARGET_DIR": str(base / "fresh target")}
        self.patch = patch.object(native, "ROOT", self.root)
        self.patch.start()
        self.addCleanup(self.patch.stop)

    def recipe(self, extra=None):
        return native.native_recipe(self.env | (extra or {}), Path("/opt/ndk-28"))

    def test_encoded_precedence_retains_space_arguments_and_required_suffix(self):
        inherited = ["--cfg", 'fixture="two words"']
        recipe = self.recipe({"CARGO_ENCODED_RUSTFLAGS": "\x1f".join(inherited), "RUSTFLAGS": "-Copt-level=0"})
        self.assertEqual(recipe["inherited_rustflags"], inherited)
        self.assertIn("RUSTFLAGS", recipe["ignored_by_cargo_precedence"])
        self.assertEqual("\x1f".join(recipe["rustflags"]).split("\x1f"), recipe["rustflags"])
        self.assertIn("--remap-path-prefix=" + str(self.root) + "/=/wingman/", recipe["rustflags"])
        native.verify_recipe(recipe, native.recipe_hash(recipe))

    def test_config_only_flags_fail_instead_of_being_replaced(self):
        path = self.cargo / "config.toml"
        path.write_text('[build]\nrustflags=["-Copt-level=1"]\n')
        with self.assertRaises(SystemExit):
            self.recipe()
        recipe = self.recipe({"RUSTFLAGS": "-C opt-level=2"})
        self.assertEqual(recipe["inherited_rustflags"], ["-C", "opt-level=2"])
        self.assertIn(str(path), recipe["ignored_by_cargo_precedence"])

    def test_standalone_ndk_does_not_create_a_slash_leak_guard(self):
        recipe = self.recipe()
        self.assertNotIn("sdk", recipe["roots"])
        binary = self.root / "fixture.so"
        binary.write_bytes(b"fixture /wingman/crates/example.rs /wingman-cargo/registry")
        native.source_path_check(binary, recipe)
        recipe["roots"]["sdk"] = "/"
        native.source_path_check(binary, recipe)
        binary.write_bytes(str(self.cargo / "registry/source.rs").encode())
        with self.assertRaises(SystemExit):
            native.source_path_check(binary, recipe)

    def test_backslash_and_drive_roots_are_detected_or_skipped(self):
        recipe = self.recipe()
        recipe["roots"]["cargo"] = "C:\\ws\\cargo"
        binary = self.root / "win.so"
        for payload in (b"C:\\ws\\cargo\\registry", b"C:/ws/cargo/registry"):
            binary.write_bytes(payload)
            with self.assertRaises(SystemExit):
                native.source_path_check(binary, recipe)
        recipe["roots"]["cargo"] = "C:\\"
        binary.write_bytes(b"C:/anything C:\\anything")
        native.source_path_check(binary, recipe)

    def test_recipe_tampering_and_missing_required_flags_fail(self):
        recipe = self.recipe()
        changed = copy.deepcopy(recipe)
        changed["rustflags"].pop()
        with self.assertRaises(SystemExit):
            native.verify_recipe(changed, native.recipe_hash(recipe))
        with self.assertRaises(SystemExit):
            native.verify_recipe(changed, native.recipe_hash(changed))

    def test_hidden_flag_injection_and_compiler_wrappers_fail(self):
        with self.assertRaises(SystemExit):
            self.recipe({"RUSTC_WRAPPER": "/example/wrapper"})
        (self.cargo / "config.toml").write_text('[env]\nRUSTFLAGS="-Copt-level=0"\n')
        with self.assertRaises(SystemExit):
            self.recipe()


if __name__ == "__main__":
    unittest.main()
