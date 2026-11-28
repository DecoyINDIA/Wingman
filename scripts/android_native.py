"""Shared native-build provenance and ELF checks; standard library only."""
from __future__ import annotations

import hashlib
import json
import os
from pathlib import Path
import struct

ROOT = Path(__file__).resolve().parents[1]
OUTPUT = ROOT / "apps/android/app/build/generated/native"
ABIS = {
    "arm64-v8a": ("aarch64-linux-android", "aarch64-linux-android26", 183),
    "x86_64": ("x86_64-linux-android", "x86_64-linux-android26", 62),
}
NDK_VERSION = "28.2.13676358"


def source_hash() -> str:
    files = [ROOT / p for p in ("Cargo.toml", "Cargo.lock", "rust-toolchain.toml") if (ROOT / p).exists()]
    for pattern in ("*.rs", "*.toml", "*.sql", "*.udl"):
        files.extend((ROOT / "crates").rglob(pattern))
    files.extend(p for p in (ROOT / ".cargo").glob("*") if p.is_file())
    files.extend(ROOT / "scripts" / p for p in ("android_native.py", "build-android-native.py", "verify-android-native.py"))
    files.append(ROOT / "apps/android/app/src/main/java/io/wingman/app/core/NativeCore.kt")
    digest = hashlib.sha256()
    for path in sorted(set(files)):
        digest.update(path.relative_to(ROOT).as_posix().encode())
        digest.update(b"\0")
        digest.update(path.read_bytes())
        digest.update(b"\0")
    return digest.hexdigest()


def ndk_root() -> Path:
    configured = os.getenv("ANDROID_NDK_HOME") or os.getenv("ANDROID_NDK_ROOT")
    if configured:
        result = Path(configured)
    else:
        sdk = os.getenv("ANDROID_HOME") or os.getenv("ANDROID_SDK_ROOT")
        if not sdk:
            props = ROOT / "apps/android/local.properties"
            if props.exists():
                sdk = next((line.partition("=")[2] for line in props.read_text().splitlines() if line.startswith("sdk.dir=")), None)
        if not sdk:
            raise SystemExit("Set ANDROID_HOME to an installed Android SDK.")
        result = Path(sdk) / "ndk" / NDK_VERSION
    if not (result / "source.properties").is_file():
        raise SystemExit("Install Android NDK " + NDK_VERSION + " using sdkmanager.")
    revision = next((line.partition("=")[2].strip() for line in
        (result / "source.properties").read_text().splitlines() if line.startswith("Pkg.Revision")), "")
    if revision != NDK_VERSION:
        raise SystemExit("Expected Android NDK " + NDK_VERSION + ", found " + revision)
    return result


def elf_check(path: Path, expected_machine: int) -> None:
    data = path.read_bytes()
    if len(data) < 64 or data[:6] != b"\x7fELF\x02\x01":
        raise SystemExit("Native library is not a little-endian 64-bit ELF: " + str(path))
    machine = struct.unpack_from("<H", data, 18)[0]
    if machine != expected_machine:
        raise SystemExit("Wrong native ABI: " + str(path))
    offset = struct.unpack_from("<Q", data, 32)[0]
    size, count = struct.unpack_from("<HH", data, 54)
    loads = 0
    for i in range(count):
        position = offset + i * size
        if position + 56 > len(data):
            raise SystemExit("Truncated native ELF program table")
        if struct.unpack_from("<I", data, position)[0] != 1:
            continue
        loads += 1
        file_offset, virtual = struct.unpack_from("<QQ", data, position + 8)
        alignment = struct.unpack_from("<Q", data, position + 48)[0]
        if alignment < 16384 or file_offset % 16384 != virtual % 16384:
            raise SystemExit("Native LOAD segment is not 16 KiB aligned: " + str(path))
    if not loads:
        raise SystemExit("Native library has no LOAD segments")


def file_hash(path: Path) -> str:
    with path.open("rb") as handle:
        return hashlib.file_digest(handle, "sha256").hexdigest()


def manifest() -> dict:
    path = OUTPUT / "provenance.json"
    if not path.is_file():
        raise SystemExit("No verified native build. Run scripts/build-android-native.py.")
    return json.loads(path.read_text())
