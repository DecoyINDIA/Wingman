"""Resolved Cargo inventory and license evidence. Standard library only.

Manifest declarations are evidence, not legal approval. The inventory includes
development/build/all-platform dependencies and does not describe exact APK or
container contents.
"""
from __future__ import annotations

import hashlib
import json
from pathlib import Path
import re
from urllib.parse import quote, urlsplit

LICENSE_NAMES = ("LICENSE", "LICENCE", "COPYING", "NOTICE", "COPYRIGHT", "UNLICENSE")
CRATES_IO = {"registry+https://github.com/rust-lang/crates.io-index", "sparse+https://index.crates.io/"}


def digest(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def public_reference(value: str | None) -> str | None:
    if not value:
        return None
    try:
        parsed = urlsplit(value)
        if parsed.scheme not in {"https", "http"} or not parsed.hostname or parsed.username or parsed.password or parsed.query or parsed.fragment:
            return None
    except ValueError:
        return None
    return value


def license_evidence(package: dict) -> dict:
    root = Path(package["manifest_path"]).parent.resolve(strict=True)
    candidates = {path for path in root.rglob("*") if path.is_file() and path.name.upper().startswith(LICENSE_NAMES)}
    if package.get("license_file"):
        candidates.add(root / package["license_file"])
    files = []
    problems = []
    for candidate in sorted(candidates):
        try:
            resolved = candidate.resolve(strict=True)
            if not resolved.is_relative_to(root):
                problems.append("A license path leaves its package directory; excluded")
                continue
            if not resolved.is_file() or resolved.stat().st_size > 512 * 1024:
                problems.append("A license candidate is missing or larger than 512 KiB; excluded")
                continue
            raw = resolved.read_bytes()
            content = raw.decode("utf-8")
            if "\x00" in content:
                raise UnicodeError("binary content")
            files.append({"path": resolved.relative_to(root).as_posix(), "sha256": digest(raw), "text": content})
        except (OSError, UnicodeError):
            problems.append("A license candidate could not be read as UTF-8 text; excluded")
    if not package.get("license") and not package.get("license_file"):
        problems.append("No license declaration; no permission is inferred")
    if package.get("source") and not files:
        problems.append("No license/notice file found in the downloaded package; publisher review required")
    return {"name": package["name"], "version": package["version"], "source_fingerprint": digest((package.get("source") or "workspace").encode()), "declared_license": package.get("license"), "declared_license_file": bool(package.get("license_file")), "files": files, "review_items": problems}


def build_inventory(metadata: dict, lock: dict, evidence: list[dict], timestamp: str, properties: dict[str, str]) -> dict:
    packages = metadata["packages"]
    package_ids = {p["id"] for p in packages}
    if len(package_ids) != len(packages) or not metadata.get("resolve"):
        raise ValueError("Cargo metadata must contain a complete, unique resolved graph")
    refs = {p["id"]: "cargo:" + p["name"] + "@" + p["version"] + ":" + digest((p.get("source") or "workspace").encode())[:16] for p in packages}
    if len(set(refs.values())) != len(refs):
        raise ValueError("Cargo package identities collide; use a reviewed source-qualified mapping")
    checksums = {(p["name"],p["version"],p.get("source")): p.get("checksum") for p in lock["package"]}
    evidence_by_key = {(entry["name"],entry["version"],entry["source_fingerprint"]): entry for entry in evidence}
    components = []
    for package in sorted(packages,key=lambda p: (p["name"],p["version"],p.get("source") or "")):
        source = package.get("source")
        checksum = checksums.get((package["name"],package["version"],source))
        if source and (package["name"],package["version"],source) not in checksums:
            raise ValueError("Resolved package does not match Cargo.lock")
        component = {"type": "application" if any("bin" in t["kind"] for t in package["targets"]) else "library", "bom-ref":refs[package["id"]], "name":package["name"], "version":package["version"], "properties":[{"name":"wingman:cargo:source-kind", "value":source.partition("+")[0] if source else "workspace"}]}
        if source in CRATES_IO:
            component["purl"] = "pkg:cargo/" + quote(package["name"],safe="") + "@" + quote(package["version"],safe="")
        if checksum:
            if not re.fullmatch(r"[0-9a-f]{64}",checksum):
                raise ValueError("Invalid Cargo registry checksum")
            component["hashes"] = [{"alg":"SHA-256","content":checksum}]
            component["properties"].append({"name":"wingman:cargo:hash-subject", "value":"registry package archive, not a compiled binary"})
        declaration = package.get("license")
        if declaration:
            # Preserve legacy Cargo slash declarations verbatim as a named
            # declaration; never silently choose or rewrite a license.
            component["licenses"] = [{"license":{"name":"Cargo declaration: " + declaration}}] if "/" in declaration else [{"expression":declaration}]
            component["properties"].append({"name":"wingman:cargo:declared-license", "value":declaration})
        else:
            component["properties"].append({"name":"wingman:cargo:license-review", "value":"No manifest license declaration; no permission inferred"})
        review = evidence_by_key[(package["name"],package["version"],digest((source or "workspace").encode()))]
        component["properties"].append({"name":"wingman:cargo:license-file-count", "value":str(len(review["files"]))})
        external = []
        for kind, field in (("vcs","repository"),("website","homepage"),("documentation","documentation")):
            url = public_reference(package.get(field))
            if url:
                external.append({"type":kind,"url":url})
        if external:
            component["externalReferences"] = external
        components.append(component)
    dependencies = [{"ref":"wingman-rust-workspace", "dependsOn":sorted(refs[member] for member in metadata["workspace_members"])}]
    nodes = metadata["resolve"]["nodes"]
    if {node["id"] for node in nodes} != package_ids:
        raise ValueError("Resolved graph does not cover every package")
    for node in sorted(nodes,key=lambda n:refs[n["id"]]):
        if any(dep not in refs for dep in node["dependencies"]):
            raise ValueError("Unresolved dependency reference")
        dependencies.append({"ref":refs[node["id"]],"dependsOn":sorted({refs[dep] for dep in node["dependencies"]})})
    return {
        "$schema":"https://cyclonedx.org/schema/bom-1.6.schema.json", "bomFormat":"CycloneDX", "specVersion":"1.6", "version":1,
        "metadata":{"timestamp":timestamp,"lifecycles":[{"phase":"pre-build"}],"tools":{"components":[{"type":"application","name":"Wingman Cargo inventory generator","version":"1"}]},"component":{"type":"application","bom-ref":"wingman-rust-workspace","name":"Wingman Rust workspace","version":properties["wingman:workspace-version"]},"properties":[{"name":key,"value":value} for key,value in sorted(properties.items())]},
        "components":components,"dependencies":dependencies,
        "compositions":[{"aggregate":"incomplete","assemblies":["wingman-rust-workspace"]}],
    }


def notices(evidence: list[dict], lock_hash: str) -> str:
    lines = ["WINGMAN — CARGO THIRD-PARTY LICENSE EVIDENCE", "", "This inventory preserves downloaded package declarations and license/notice files.", "It includes build/development/all-platform dependencies and is not an exact binary inventory.", "It is not legal approval, a license choice, or a license grant for Wingman.", "Native vendored code, missing package license files and redistribution obligations need review.", "Cargo.lock SHA-256: " + lock_hash, ""]
    for item in evidence:
        lines.extend(["="*72, item["name"] + " " + item["version"], "Cargo declaration: " + (item["declared_license"] or "MISSING — no license inferred")])
        lines.extend("REVIEW: " + problem for problem in item["review_items"])
        for record in item["files"]:
            lines.extend(["", "File: " + record["path"], "SHA-256: " + record["sha256"], "", record["text"]])
        lines.append("")
    return "\n".join(lines)
