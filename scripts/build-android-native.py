#!/usr/bin/env python3
"""Build real Rust Android libraries. No downloaded prebuilt engines or mock fallback."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tomllib

from android_native import (
    ABIS, NDK_VERSION, OUTPUT, PROVENANCE_VERSION, ROOT, elf_check, file_hash,
    native_recipe, ndk_root, recipe_hash, source_hash, source_path_check,
)

if sys.platform != "linux":
    raise SystemExit("This release builder currently supports Linux. Use the Linux GitHub workflow or WSL.")
if not (ROOT / "Cargo.lock").is_file():
    raise SystemExit("Cargo.lock must exist before a reproducible Android build.")
cargo = shutil.which("cargo")
if not cargo:
    raise SystemExit("Install the pinned Rust toolchain and add cargo to PATH.")
ndk = ndk_root()
tools = ndk / "toolchains/llvm/prebuilt/linux-x86_64/bin"
base_env = os.environ.copy()
recipe = native_recipe(base_env, ndk)
recipe["tools"] = {
    "rustc": subprocess.check_output(["rustc", "--version", "--verbose"], cwd=ROOT, text=True).strip(),
    "cargo": subprocess.check_output([cargo, "--version"], cwd=ROOT, text=True).strip(),
    "clang": subprocess.check_output([str(tools / "clang"), "--version"], text=True).strip(),
    "strip": subprocess.check_output([str(tools / "llvm-strip"), "--version"], text=True).strip(),
}
pinned_rust = tomllib.loads((ROOT / "rust-toolchain.toml").read_text())["toolchain"]["channel"]
if "release: " + pinned_rust not in recipe["tools"]["rustc"].splitlines():
    raise SystemExit("Install and use the pinned Rust compiler " + pinned_rust)
recipe["roots"]["rust_sysroot"] = subprocess.check_output(["rustc", "--print", "sysroot"], cwd=ROOT, text=True).strip()
recipe["build_jobs"] = base_env.get("CARGO_BUILD_JOBS", "2")
recipe["targets"] = {
    abi: {"triple": target, "c_compiler_and_linker": str(tools / (clang + "-clang")),
          "archiver": str(tools / "llvm-ar")}
    for abi, (target, clang, _) in ABIS.items()
}
if recipe["ignored_by_cargo_precedence"]:
    print("Cargo's selected global flags take precedence over: " + ", ".join(recipe["ignored_by_cargo_precedence"]), file=sys.stderr)
before = source_hash()
artifacts = {}
for abi, (target, clang, machine) in ABIS.items():
    env = base_env.copy()
    env["CARGO_INCREMENTAL"] = "0"
    env.setdefault("CARGO_BUILD_JOBS", "2")
    env["CARGO_TARGET_DIR"] = recipe["roots"]["target"]
    env["CARGO_TARGET_" + target.replace("-", "_").upper() + "_LINKER"] = str(tools / (clang + "-clang"))
    env["CC_" + target.replace("-", "_")] = str(tools / (clang + "-clang"))
    env["AR_" + target.replace("-", "_")] = str(tools / "llvm-ar")
    # Encoded transport preserves arguments containing spaces and cannot be
    # shadowed by an inherited CARGO_ENCODED_RUSTFLAGS value.
    env["CARGO_ENCODED_RUSTFLAGS"] = "\x1f".join(recipe["rustflags"])
    env.pop("RUSTFLAGS", None)
    subprocess.run([cargo, *recipe["cargo_arguments"], "--target", target],
                   cwd=ROOT, env=env, check=True)
    target_dir = Path(env["CARGO_TARGET_DIR"])
    source = target_dir / target / "release/libwingman_ffi.so"
    destination = OUTPUT / "jniLibs" / abi / "libwingman_ffi.so"
    destination.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy2(source, destination)
    subprocess.run([str(tools / "llvm-strip"), *recipe["strip_arguments"], str(destination)], check=True)
    elf_check(destination, machine)
    source_path_check(destination, recipe)
    artifacts[abi] = {"sha256": file_hash(destination), "bytes": destination.stat().st_size}
if source_hash() != before:
    raise SystemExit("Native source changed during compilation. Rebuild before packaging.")
if any(not Path(item["path"]).is_file() or file_hash(Path(item["path"])) != item["sha256"]
       for item in recipe["cargo_configs"]):
    raise SystemExit("Cargo configuration changed during compilation. Rebuild before packaging.")
record = {
    "schema_version": PROVENANCE_VERSION,
    "source_hash": before,
    "ndk_version": NDK_VERSION,
    "rustc": subprocess.check_output(["rustc", "--version"], cwd=ROOT, text=True).strip(),
    "recipe": recipe,
    "recipe_sha256": recipe_hash(recipe),
    "artifacts": artifacts,
}
OUTPUT.mkdir(parents=True, exist_ok=True)
(OUTPUT / "provenance.json").write_text(json.dumps(record, indent=2) + "\n")
subprocess.run([sys.executable, str(ROOT / "scripts/verify-android-native.py")], check=True)
