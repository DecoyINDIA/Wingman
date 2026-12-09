#!/usr/bin/env python3
"""Verify an upload-key-signed closed-track bundle and assemble the manual-upload files.

This is NOT a release: it never creates a tag, a GitHub release, an approval record or a
release manifest. The owner uploads the bundle to the Play closed track by hand.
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

from release_contract import (SHA256, build_closed_track_metadata, closed_track_artifact_name, load_scope_table,
                              validate_closed_track_metadata)

METADATA_NAME = "closed-track-metadata.json"
CHECKSUM_NAME = "CLOSED_TRACK_SHA256SUMS"


def run(arguments, *, binary=False):
    return subprocess.check_output([str(x) for x in arguments], text=not binary, stderr=subprocess.PIPE)


def assemble(output: Path, aab: Path, metadata: dict) -> None:
    """Write exactly three files: the bundle, its metadata and its checksums."""
    validate_closed_track_metadata(metadata)
    name = metadata["aab"]["name"]
    if name != closed_track_artifact_name(metadata["version_name"]):
        raise ValueError("Noncanonical closed-track bundle name")
    data = aab.read_bytes()
    if hashlib.sha256(data).hexdigest() != metadata["aab"]["sha256"] or len(data) != metadata["aab"]["size_bytes"]:
        raise ValueError("Bundle differs from its closed-track metadata")
    output.mkdir(parents=True, exist_ok=False)
    shutil.copyfile(aab, output / name)
    (output / METADATA_NAME).write_text(json.dumps(metadata, indent=2) + "\n")
    names = sorted([name, METADATA_NAME])
    (output / CHECKSUM_NAME).write_text("".join(
        f"{hashlib.sha256((output / n).read_bytes()).hexdigest()}  {n}\n" for n in names))
    if sorted(os.listdir(output)) != sorted([name, METADATA_NAME, CHECKSUM_NAME]):
        raise ValueError("Closed-track output must contain exactly the bundle, metadata and checksums")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--expected-certificate", required=True)
    parser.add_argument("--root", type=Path, default=Path.cwd(), help="Checked-out source tree")
    args = parser.parse_args()
    expected = args.expected_certificate.lower()
    if not SHA256.fullmatch(expected):
        raise ValueError("The expected upload certificate must be a SHA-256 hex digest")
    root = args.root.resolve(strict=True)
    version_name = os.environ["WINGMAN_VERSION_NAME"]
    version_code = int(os.environ["WINGMAN_VERSION_CODE"])
    closed_track_artifact_name(version_name)
    commit = run(["git", "rev-parse", "HEAD"], ).strip()
    if run(["git", "diff", "--name-only", "HEAD"]).strip():
        raise ValueError("Closed-track source has uncommitted changes")
    sdk = Path(os.environ["ANDROID_HOME"])
    build_tools = sdk / "build-tools/36.0.0"
    java_bin = Path(os.environ["JAVA_HOME"]) / "bin"
    apk = root / "apps/android/app/build/outputs/apk/release/app-release.apk"
    aab = root / "apps/android/app/build/outputs/bundle/release/app-release.aab"
    if not apk.is_file() or not aab.is_file():
        raise ValueError("The signed verification APK and bundle must exist")
    certificate = run([java_bin / "keytool", "-exportcert", "-keystore", os.environ["WINGMAN_ANDROID_KEYSTORE"],
                       "-alias", os.environ["WINGMAN_ANDROID_KEY_ALIAS"],
                       "-storepass:env", "WINGMAN_ANDROID_STORE_PASSWORD"], binary=True)
    if hashlib.sha256(certificate).hexdigest() != expected:
        raise ValueError("Configured signing identity differs from the expected upload certificate")
    verified = run([build_tools / "apksigner", "verify", "--verbose", "--print-certs", apk])
    fingerprints = [v.lower() for v in re.findall(r"Signer #\d+ certificate SHA-256 digest: ([0-9a-fA-F]+)", verified)]
    if fingerprints != [expected]:
        raise ValueError("Verification APK must have exactly the expected upload identity")
    run([build_tools / "zipalign", "-c", "-P", "16", "4", apk])
    badging = run([build_tools / "aapt2", "dump", "badging", apk])
    package = re.search(r"package: name='([^']+)' versionCode='([^']+)' versionName='([^']+)'", badging)
    if not package or package.groups() != ("io.wingman.app", str(version_code), version_name):
        raise ValueError("APK identity/version does not match the closed-track build")
    if "application-debuggable" in badging:
        raise ValueError("Debuggable builds cannot be uploaded")
    with tempfile.TemporaryDirectory() as temporary:
        directory = Path(temporary)
        public = directory / "upload.der"
        public.write_bytes(certificate)
        trust = directory / "upload-trust.p12"
        run([java_bin / "keytool", "-importcert", "-noprompt", "-alias", "upload", "-file", public,
             "-keystore", trust, "-storetype", "PKCS12", "-storepass", "public-certificate-only"])
        run([java_bin / "jarsigner", "-verify", "-strict", "-keystore", trust,
             "-storepass", "public-certificate-only", aab, "upload"])
    metadata = build_closed_track_metadata(version_name, version_code, commit, expected,
                                           load_scope_table()["disclosed_scope"], aab)
    assemble(args.output, aab, metadata)
    print("Closed-track bundle assembled for manual Play upload. This is not a release; nothing was published.")


if __name__ == "__main__":
    main()
