#!/usr/bin/env python3
"""Build real Rust Android libraries. No downloaded prebuilt engines or mock fallback."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys

from android_native import ABIS, NDK_VERSION, OUTPUT, ROOT, elf_check, file_hash, ndk_root, source_hash

if sys.platform != "linux":
    raise SystemExit("This release builder currently supports Linux. Use the Linux GitHub workflow or WSL.")
if not (ROOT / "Cargo.lock").is_file():
    raise SystemExit("Cargo.lock must exist before a reproducible Android build.")
cargo = shutil.which("cargo")
if not cargo:
    raise SystemExit("Install the pinned Rust toolchain and add cargo to PATH.")
ndk = ndk_root()
tools = ndk / "toolchains/llvm/prebuilt/linux-x86_64/bin"
before = source_hash()
artifacts = {}
for abi, (target, clang, machine) in ABIS.items():
    env = os.environ.copy()
    env["CARGO_INCREMENTAL"] = "0"
    env.setdefault("CARGO_BUILD_JOBS", "2")
    env["CARGO_TARGET_" + target.replace("-", "_").upper() + "_LINKER"] = str(tools / (clang + "-clang"))
    env["CC_" + target.replace("-", "_")] = str(tools / (clang + "-clang"))
    env["AR_" + target.replace("-", "_")] = str(tools / "llvm-ar")
    flags = env.get("RUSTFLAGS", "")
    env["RUSTFLAGS"] = flags + " -C link-arg=-Wl,-z,max-page-size=16384"
    subprocess.run([cargo, "build", "--locked", "--release", "-p", "wingman-ffi", "--target", target],
                   cwd=ROOT, env=env, check=True)
    target_dir = Path(env.get("CARGO_TARGET_DIR", str(ROOT / "target")))
    if not target_dir.is_absolute():
        target_dir = ROOT / target_dir
    source = target_dir / target / "release/libwingman_ffi.so"
    destination = OUTPUT / "jniLibs" / abi / "libwingman_ffi.so"
    destination.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy2(source, destination)
    subprocess.run([str(tools / "llvm-strip"), "--strip-unneeded", str(destination)], check=True)
    elf_check(destination, machine)
    artifacts[abi] = {"sha256": file_hash(destination), "bytes": destination.stat().st_size}
if source_hash() != before:
    raise SystemExit("Native source changed during compilation. Rebuild before packaging.")
record = {
    "schema_version": 1,
    "source_hash": before,
    "ndk_version": NDK_VERSION,
    "rustc": subprocess.check_output(["rustc", "--version"], text=True).strip(),
    "artifacts": artifacts,
}
OUTPUT.mkdir(parents=True, exist_ok=True)
(OUTPUT / "provenance.json").write_text(json.dumps(record, indent=2) + "\n")
subprocess.run([sys.executable, str(ROOT / "scripts/verify-android-native.py")], check=True)
