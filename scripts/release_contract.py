"""Fail-closed canonical release contract; no publication or signing side effects."""
from __future__ import annotations
import hashlib
from pathlib import Path
import re

REPOSITORY = "DecoyINDIA/Wingman"
STABLE = re.compile(r"v(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)\Z")
COMMIT = re.compile(r"[0-9a-f]{40}\Z")
SHA256 = re.compile(r"[0-9a-f]{64}\Z")
EVIDENCE = {"independent_review", "security_review", "end_to_end", "device_performance",
            "battery", "live_providers", "cloud_offline_sync"}

def validate_gate(gate: dict, commit: str, tag: str) -> None:
    if not STABLE.fullmatch(tag) or not COMMIT.fullmatch(commit):
        raise ValueError("A stable semantic version tag and exact source commit are required")
    if gate.get("schema_version") != 1 or gate.get("repository") != REPOSITORY:
        raise ValueError("Wrong canonical repository or gate schema")
    if gate.get("production_ready") is not True or gate.get("source_commit") != commit:
        raise ValueError("Production approval does not cover this exact source commit")
    if gate.get("tag") != tag or type(gate.get("version_code")) is not int or not 1 <= gate["version_code"] <= 2100000000:
        raise ValueError("Approval must bind the exact release tag and Android version code")
    if gate.get("blockers") or gate.get("gates") != {f"G{i}": "passed" for i in range(12)}:
        raise ValueError("Every release gate must pass and blockers must be empty")
    review = gate.get("independent_review", {})
    if review.get("status") != "passed" or review.get("source_commit") != commit or not review.get("report"):
        raise ValueError("An independent production review of the exact source is required")
    if not gate.get("signing_certificate_sha256") or not SHA256.fullmatch(gate["signing_certificate_sha256"]):
        raise ValueError("The expected owner signing certificate is required")
    if gate.get("acceptance_scenarios") != {f"S{i:02}": "passed" for i in range(1, 24)}:
        raise ValueError("All 23 release-blocking acceptance scenarios must pass")
    records = gate.get("evidence", [])
    if not isinstance(records, list) or {r.get("category") for r in records} != EVIDENCE or len(records) != len(EVIDENCE):
        raise ValueError("Complete, unique production evidence categories are required")
    for record in records:
        if not isinstance(record.get("path"), str) or not SHA256.fullmatch(record.get("sha256", "")):
            raise ValueError("Evidence must have a repository path and content checksum")
    independent = next(r for r in records if r["category"] == "independent_review")
    if review["report"] != independent["path"]:
        raise ValueError("Independent review must identify the verified evidence file")

def verify_evidence_files(gate: dict, root: Path) -> None:
    """The approval record lives outside the source tree; its hashes bind reviewed evidence."""
    root = root.resolve(strict=True)
    for record in gate["evidence"]:
        relative = Path(record["path"])
        if relative.is_absolute() or ".." in relative.parts:
            raise ValueError("Evidence must stay inside the reviewed repository")
        path = (root / relative).resolve(strict=True)
        if not path.is_relative_to(root) or not path.is_file() or path.stat().st_size == 0:
            raise ValueError("Missing or unsafe evidence file")
        if hashlib.sha256(path.read_bytes()).hexdigest() != record["sha256"]:
            raise ValueError("Evidence changed after production approval")

def artifact_name(version: str, kind: str) -> str:
    if not STABLE.fullmatch("v" + version):
        raise ValueError("Invalid stable version")
    if kind == "apk":
        return f"Wingman-{version}-android-universal-signed.apk"
    if kind == "aab":
        return f"Wingman-{version}-android.aab"
    raise ValueError("Unsupported artifact kind")

def build_manifest(version: str, commit: str, files: dict[str, Path], certificate: str) -> dict:
    if not COMMIT.fullmatch(commit) or not SHA256.fullmatch(certificate):
        raise ValueError("Source commit and signing certificate must be exact")
    if set(files) != {"apk", "aab"}:
        raise ValueError("Both official Android formats are required")
    artifacts = []
    for kind, path in sorted(files.items()):
        name = artifact_name(version, kind)
        if path.name != name or not path.is_file() or path.stat().st_size == 0:
            raise ValueError("Missing artifact or noncanonical filename")
        artifacts.append({"name": name, "format": kind, "platform": "android", "architecture": "universal",
                          "abis": ["arm64-v8a", "x86_64"], "min_api": 26,
                          "size_bytes": path.stat().st_size,
                          "sha256": hashlib.sha256(path.read_bytes()).hexdigest(),
                          "url": f"https://github.com/{REPOSITORY}/releases/download/v{version}/{name}"})
    return {"schema_version": 1, "repository": REPOSITORY, "version": version, "tag": "v"+version,
            "channel": "stable", "source_commit": commit, "signing_certificate_sha256": certificate,
            "release_url": f"https://github.com/{REPOSITORY}/releases/tag/v{version}", "artifacts": artifacts}

def validate_manifest(manifest: dict) -> None:
    if manifest.get("schema_version") != 1 or manifest.get("repository") != REPOSITORY or manifest.get("channel") != "stable":
        raise ValueError("Invalid canonical stable release metadata")
    version = manifest.get("version", "")
    tag = "v" + version
    if not STABLE.fullmatch(tag) or manifest.get("tag") != tag or not COMMIT.fullmatch(manifest.get("source_commit", "")):
        raise ValueError("Invalid source or version")
    if not SHA256.fullmatch(manifest.get("signing_certificate_sha256", "")):
        raise ValueError("Missing signing certificate")
    if manifest.get("release_url") != f"https://github.com/{REPOSITORY}/releases/tag/{tag}":
        raise ValueError("Noncanonical release URL")
    seen = set()
    for artifact in manifest.get("artifacts", []):
        kind = artifact.get("format")
        name = artifact_name(version, kind)
        if kind in seen or artifact.get("name") != name or artifact.get("platform") != "android":
            raise ValueError("Unexpected or duplicate artifact")
        seen.add(kind)
        if artifact.get("url") != f"https://github.com/{REPOSITORY}/releases/download/{tag}/{name}":
            raise ValueError("Noncanonical artifact URL")
        if not SHA256.fullmatch(artifact.get("sha256", "")) or type(artifact.get("size_bytes")) is not int or artifact["size_bytes"] <= 0:
            raise ValueError("Invalid artifact integrity metadata")
    if seen != {"apk", "aab"}:
        raise ValueError("Incomplete release artifacts")
