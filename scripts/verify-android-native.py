#!/usr/bin/env python3
"""Fail closed on stale source, wrong ABI, missing JNI symbols, or 4 KiB native alignment."""
import re
import subprocess

from android_native import (
    ABIS, OUTPUT, PROVENANCE_VERSION, ROOT, elf_check, file_hash, manifest, ndk_root,
    source_hash, source_path_check, verify_recipe,
)

record = manifest()
if record.get("schema_version") != PROVENANCE_VERSION or record.get("source_hash") != source_hash():
    raise SystemExit("Native build is stale. Rebuild the current source before packaging.")
verify_recipe(record.get("recipe", {}), record.get("recipe_sha256", ""))
declarations = (ROOT / "apps/android/app/src/main/java/io/wingman/app/core/NativeCore.kt").read_text()
methods = re.findall(r"external fun (\w+)\(", declarations)
if not methods:
    raise SystemExit("No JNI declarations were found.")
nm = ndk_root() / "toolchains/llvm/prebuilt/linux-x86_64/bin/llvm-nm"
for abi, (_, _, machine) in ABIS.items():
    path = OUTPUT / "jniLibs" / abi / "libwingman_ffi.so"
    if not path.is_file() or file_hash(path) != record.get("artifacts", {}).get(abi, {}).get("sha256"):
        raise SystemExit("Missing or modified native artifact for " + abi)
    elf_check(path, machine)
    source_path_check(path, record["recipe"])
    output = subprocess.check_output([str(nm), "-D", "--defined-only", str(path)], text=True)
    symbols = {line.split()[-1] for line in output.splitlines() if line.split()}
    for method in methods:
        if "Java_io_wingman_app_core_NativeCore_" + method not in symbols:
            raise SystemExit("Missing JNI symbol " + method + " in " + abi)
print("Verified Android native source, recipe, hashes, path remapping, ABIs, JNI exports and 16 KiB ELF alignment.")
