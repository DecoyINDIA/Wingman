#!/usr/bin/env python3
"""Verify owner-signed Android packages and assemble canonical release assets.

Requires an external, protected approval record. Does not create signing keys,
publish anything, or turn a development package into an approved release.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile

from release_contract import artifact_name, build_manifest, validate_gate, validate_manifest, verify_evidence_files


def run(arguments, *, binary=False):
    return subprocess.check_output([str(x) for x in arguments], text=not binary, stderr=subprocess.PIPE)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--gate", type=Path, required=True)
    parser.add_argument("--commit", required=True)
    parser.add_argument("--tag", required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--root", type=Path, default=Path.cwd(), help="Separately checked-out reviewed source tree")
    args = parser.parse_args()
    root = args.root.resolve(strict=True)
    gate = json.loads(args.gate.read_text())
    validate_gate(gate, args.commit, args.tag)
    verify_evidence_files(gate, root)
    if run(["git", "rev-parse", "HEAD"]).strip() != args.commit:
        raise ValueError("Checked-out source differs from reviewed source")
    if run(["git", "diff", "--name-only", "HEAD"]).strip():
        raise ValueError("Release source has uncommitted changes")
    sdk = Path(os.environ["ANDROID_HOME"])
    build_tools = sdk / "build-tools/36.0.0"
    java_bin = Path(os.environ["JAVA_HOME"]) / "bin"
    source = {"apk": root / "apps/android/app/build/outputs/apk/release/app-release.apk",
              "aab": root / "apps/android/app/build/outputs/bundle/release/app-release.aab"}
    for path in source.values():
        if not path.is_file():
            raise ValueError("Both owner-signed release packages must exist")
    certificate = run([java_bin / "keytool", "-exportcert", "-keystore", os.environ["WINGMAN_ANDROID_KEYSTORE"],
                       "-alias", os.environ["WINGMAN_ANDROID_KEY_ALIAS"],
                       "-storepass:env", "WINGMAN_ANDROID_STORE_PASSWORD"], binary=True)
    if hashlib.sha256(certificate).hexdigest() != gate["signing_certificate_sha256"]:
        raise ValueError("Configured signing identity differs from independent approval")
    verified = run([build_tools / "apksigner", "verify", "--verbose", "--print-certs", source["apk"]])
    fingerprints = [value.lower() for value in re.findall(r"Signer #\d+ certificate SHA-256 digest: ([0-9a-fA-F]+)", verified)]
    if fingerprints != [gate["signing_certificate_sha256"]]:
        raise ValueError("APK must have exactly the approved signing identity")
    run([build_tools / "zipalign", "-c", "-P", "16", "4", source["apk"]])
    badging = run([build_tools / "aapt2", "dump", "badging", source["apk"]])
    package = re.search(r"package: name='([^']+)' versionCode='([^']+)' versionName='([^']+)'", badging)
    if not package or package.groups() != ("io.wingman.app", str(gate["version_code"]), args.tag[1:]):
        raise ValueError("APK identity/version does not match the approved stable release")
    if "application-debuggable" in badging:
        raise ValueError("Debuggable APKs cannot be official releases")
    # A trust store containing only the approved public certificate also allows
    # jarsigner's strict alias check to reject unsigned or differently signed entries.
    with tempfile.TemporaryDirectory() as temporary:
        directory = Path(temporary)
        public = directory / "owner.der"
        public.write_bytes(certificate)
        trust = directory / "owner-trust.p12"
        run([java_bin / "keytool", "-importcert", "-noprompt", "-alias", "owner", "-file", public,
             "-keystore", trust, "-storetype", "PKCS12", "-storepass", "public-certificate-only"])
        run([java_bin / "jarsigner", "-verify", "-strict", "-keystore", trust,
             "-storepass", "public-certificate-only", source["aab"], "owner"])
    args.output.mkdir(parents=True, exist_ok=False)
    paths = {}
    for kind, path in source.items():
        destination = args.output / artifact_name(args.tag[1:], kind)
        shutil.copyfile(path, destination)
        paths[kind] = destination
    manifest = build_manifest(args.tag[1:], args.commit, paths, gate["signing_certificate_sha256"])
    validate_manifest(manifest)
    (args.output / "release-manifest.json").write_text(json.dumps(manifest, indent=2) + "\n")
    public_gate = {key: gate[key] for key in ("schema_version", "repository", "production_ready", "source_commit", "tag",
                   "version_code", "signing_certificate_sha256", "gates", "acceptance_scenarios", "blockers")}
    public_gate["independent_review"] = {key: gate["independent_review"][key] for key in ("status", "source_commit", "report")}
    public_gate["evidence"] = [{key: record[key] for key in ("category", "path", "sha256")} for record in gate["evidence"]]
    (args.output / "approval.json").write_text(json.dumps(public_gate, indent=2) + "\n")
    for name, source_path in {
        "rust-sbom.cdx.json": root / "artifacts/sbom/cargo-sbom.cdx.json",
        "rust-notices.txt": root / "artifacts/sbom/CARGO_THIRD_PARTY_NOTICES.txt",
        "rust-license-evidence.json": root / "artifacts/sbom/cargo-license-evidence.json",
        "cargo-audit.json": root / "artifacts/sbom/cargo-audit.json",
        "cargo-audit-provenance.json": root / "artifacts/sbom/cargo-audit-provenance.json",
        "android-sbom.cdx.json": root / "apps/android/app/build/reports/dependencies/android-runtime-sbom.cdx.json",
        "android-notices.txt": root / "apps/android/app/build/reports/dependencies/ANDROID_THIRD_PARTY_NOTICES.txt",
        "android-dependency-evidence.json": root / "apps/android/app/build/reports/dependencies/android-runtime-dependencies.json",
        "android-maven-osv.json": root / "apps/android/app/build/reports/dependencies/android-maven-osv.json",
    }.items():
        if not source_path.is_file() or source_path.stat().st_size == 0:
            raise ValueError("Missing dependency provenance: " + name)
        shutil.copyfile(source_path, args.output / name)
    for record in gate["evidence"]:
        shutil.copyfile(root / record["path"], args.output / (record["category"] + "-evidence" + Path(record["path"]).suffix))
    (args.output / "RELEASE_NOTES.md").write_text(
        f"# Wingman {args.tag[1:]}\n\nSource: `{args.commit}`.\n\n"
        "G0–G11 and all 23 release scenarios are approved in the attached external approval record. "
        "Review the attached evidence, dependency notices, checksums, and signing fingerprint before installing.\n\n"
        f"[Deployment and limitations](https://github.com/DecoyINDIA/Wingman/tree/{args.commit}/docs).\n")
    (args.output / "SHA256SUMS").write_text("".join(
        f"{hashlib.sha256(path.read_bytes()).hexdigest()}  {path.name}\n"
        for path in sorted(args.output.iterdir()) if path.is_file()))
    print("Approved signed release assets assembled. No release has been published by this script.")


if __name__ == "__main__":
    main()
