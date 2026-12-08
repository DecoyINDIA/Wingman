"""Shared native-build provenance and ELF checks; standard library only."""
from __future__ import annotations

import hashlib
import json
import os
from pathlib import Path
import struct
import tomllib

ROOT = Path(__file__).resolve().parents[1]
OUTPUT = ROOT / "apps/android/app/build/generated/native"
ABIS = {
    "arm64-v8a": ("aarch64-linux-android", "aarch64-linux-android26", 183),
    "x86_64": ("x86_64-linux-android", "x86_64-linux-android26", 62),
}
NDK_VERSION = "28.2.13676358"
PROVENANCE_VERSION = 2
VIRTUAL_ROOTS = {"repository": "/wingman", "cargo": "/wingman-cargo", "target": "/wingman-target"}


def absolute_build_path(value: str | Path) -> Path:
    path = Path(value)
    return path if path.is_absolute() else ROOT / path


def native_recipe(env: dict[str, str], ndk: Path) -> dict:
    """Preserve Cargo's environment-flag precedence without ambiguous shell parsing."""
    compiler_overrides = ("RUSTC", "RUSTC_WRAPPER", "RUSTC_WORKSPACE_WRAPPER", "CARGO_BUILD_RUSTC",
                          "CARGO_BUILD_RUSTC_WRAPPER", "CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER")
    if any(env.get(key) for key in compiler_overrides):
        raise SystemExit("The controlled native builder requires the pinned rustc without compiler overrides/wrappers.")
    cargo_home = absolute_build_path(env.get("CARGO_HOME", str(Path.home() / ".cargo")))
    target_dir = absolute_build_path(env.get("CARGO_TARGET_DIR", str(ROOT / "target")))
    roots = {"repository": str(ROOT), "cargo": str(cargo_home), "target": str(target_dir), "ndk": str(ndk)}
    configured_sdk = env.get("ANDROID_HOME") or env.get("ANDROID_SDK_ROOT")
    if configured_sdk:
        roots["sdk"] = str(Path(configured_sdk).resolve())
    elif ndk.parent.name == "ndk" and ndk.name == NDK_VERSION:
        roots["sdk"] = str(ndk.parent.parent)
    configs, config_flags = [], []
    candidates = [parent / ".cargo" for parent in (ROOT, *ROOT.parents)] + [cargo_home]
    for directory in dict.fromkeys(candidates):
        # Cargo prefers its legacy config filename when both are present.
        path = directory / "config"
        if not path.is_file():
            path = directory / "config.toml"
        if not path.is_file():
            continue
        data = tomllib.loads(path.read_text())
        configs.append({"path": str(path), "sha256": file_hash(path)})
        if any(data.get("build", {}).get(key) for key in ("rustc", "rustc-wrapper", "rustc-workspace-wrapper")):
            raise SystemExit("The controlled native builder cannot attest a Cargo compiler override: " + str(path))
        if data.get("include"):
            raise SystemExit("Native builds require explicit flag inputs; Cargo config includes are not supported: " + str(path))
        configured_env = data.get("env", {})
        if any(key == "RUSTFLAGS" or key == "CARGO_ENCODED_RUSTFLAGS" or key.endswith("_RUSTFLAGS")
               for key in configured_env):
            raise SystemExit("Export native Rust flags explicitly instead of Cargo [env] entries: " + str(path))
        if data.get("build", {}).get("rustflags") or any(
            isinstance(value, dict) and value.get("rustflags") for value in data.get("target", {}).values()
        ):
            config_flags.append(str(path))
    lower_env = sorted(key for key in env if env[key] and
                       (key == "CARGO_BUILD_RUSTFLAGS" or
                        key.startswith("CARGO_TARGET_") and key.endswith("_RUSTFLAGS")))
    ignored = list(config_flags) + lower_env
    if "CARGO_ENCODED_RUSTFLAGS" in env:
        source = "CARGO_ENCODED_RUSTFLAGS"
        inherited = env[source].split("\x1f") if env[source] else []
        if "RUSTFLAGS" in env:
            ignored.append("RUSTFLAGS")
    elif "RUSTFLAGS" in env:
        source = "RUSTFLAGS"
        # Cargo treats this as whitespace-separated, not shell-quoted arguments.
        inherited = env[source].split()
    else:
        if ignored:
            raise SystemExit("Move native config/target Rust flags to RUSTFLAGS or CARGO_ENCODED_RUSTFLAGS; refusing to discard: " + ", ".join(ignored))
        source, inherited = "none", []
    if any(not argument for argument in inherited):
        raise SystemExit("An inherited encoded Rust flag is empty.")
    remaps = {}
    for name, destination in VIRTUAL_ROOTS.items():
        path = Path(roots[name])
        for alias in (str(path), str(path.resolve())):
            prefix = alias.rstrip("/") + "/"
            if "\x1f" in prefix or "\n" in prefix:
                raise SystemExit("Native source roots cannot contain control separators.")
            if prefix in remaps and remaps[prefix] != destination + "/":
                raise SystemExit("Native repository, Cargo and target roots must be distinct.")
            remaps[prefix] = destination + "/"
    # Rust applies the last matching prefix. Put narrower nested roots last.
    ordered = [{"from": prefix, "to": remaps[prefix]} for prefix in sorted(remaps, key=lambda p: (len(p), p))]
    required = ["--remap-path-scope=all"] + [
        "--remap-path-prefix=" + item["from"] + "=" + item["to"] for item in ordered
    ] + ["-C", "link-arg=-Wl,-z,max-page-size=16384"]
    relevant_env = {key: value for key, value in sorted(env.items()) if value and
                    (key in {"RUSTC", "RUSTC_WRAPPER", "RUSTC_WORKSPACE_WRAPPER", "CFLAGS", "CPPFLAGS", "CXXFLAGS"}
                     or key.startswith(("CARGO_PROFILE_", "CFLAGS_", "CPPFLAGS_", "CXXFLAGS_")))}
    return {"version": 1, "roots": roots, "path_remaps": ordered, "cargo_configs": configs,
            "inherited_flags_source": source, "inherited_rustflags": inherited,
            "ignored_by_cargo_precedence": ignored, "rustflags": inherited + required,
            "other_compile_environment": relevant_env, "incremental": False,
            "cargo_arguments": ["build", "--locked", "--release", "-p", "wingman-ffi"],
            "strip_arguments": ["--strip-unneeded"]}


def recipe_hash(recipe: dict) -> str:
    return hashlib.sha256(json.dumps(recipe, sort_keys=True, separators=(",", ":")).encode()).hexdigest()


def verify_recipe(recipe: dict, digest: str) -> None:
    if recipe.get("version") != 1 or recipe_hash(recipe) != digest:
        raise SystemExit("Native build recipe is missing or modified.")
    flags = recipe.get("rustflags", [])
    if "--remap-path-scope=all" not in flags or flags[-2:] != ["-C", "link-arg=-Wl,-z,max-page-size=16384"]:
        raise SystemExit("Native build recipe lacks required path remapping or 16 KiB alignment.")
    remaps = recipe.get("path_remaps", [])
    if {item["to"].rstrip("/") for item in remaps} != set(VIRTUAL_ROOTS.values()):
        raise SystemExit("Native build recipe lacks canonical source roots.")
    required = ["--remap-path-scope=all"] + [
        "--remap-path-prefix=" + item["from"] + "=" + item["to"] for item in remaps
    ] + ["-C", "link-arg=-Wl,-z,max-page-size=16384"]
    if flags != recipe.get("inherited_rustflags", []) + required:
        raise SystemExit("Native source remapping differs from its recorded compiler flags.")


def source_path_check(path: Path, recipe: dict) -> None:
    data = path.read_bytes()
    roots = set(recipe["roots"].values()) | {str(Path(value).resolve()) for value in recipe["roots"].values()}
    for root in roots:
        # '/' is not a distinguishable source prefix (standalone SDK/NDK installs
        # must never turn this guard into a scan for every slash in a library).
        stripped = root.rstrip("/\\")
        if not stripped or (len(stripped) == 2 and stripped[0].isalpha() and stripped[1] == ":"):  # bare / or drive root
            continue
        # Match native (e.g. Windows backslash) and POSIX spellings of the root.
        spellings = {stripped, stripped.replace("\\", "/")}
        if any((s + sep).encode() in data for s in spellings for sep in ("/", "\\")):
            raise SystemExit("Native artifact contains a host-specific source/toolchain root: " + str(path))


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
    result = result.resolve()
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
