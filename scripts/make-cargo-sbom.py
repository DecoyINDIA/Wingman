#!/usr/bin/env python3
"""Generate Cargo CycloneDX inventory, actual license notices and bound audit evidence."""
from __future__ import annotations
import argparse
from datetime import datetime, timezone
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tomllib
import uuid

from cargo_inventory import build_inventory, digest, license_evidence, notices

ROOT = Path(__file__).resolve().parents[1]


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output",type=Path,default=ROOT / "artifacts/sbom")
    parser.add_argument("--cargo",default=shutil.which("cargo") or str(Path.home() / ".cargo/bin/cargo"))
    parser.add_argument("--audit-bin",type=Path,help="Installed cargo-audit executable; otherwise use cargo audit")
    parser.add_argument("--offline",action="store_true",help="Use cached Cargo sources/advisory database; record its age")
    args = parser.parse_args()
    lock_bytes = (ROOT / "Cargo.lock").read_bytes()
    lock_hash = digest(lock_bytes)
    lock = tomllib.loads(lock_bytes.decode())
    command = [args.cargo,"metadata","--locked","--format-version","1"]
    if args.offline:
        command.append("--offline")
    metadata = json.loads(subprocess.check_output(command,cwd=ROOT))
    audit_command = [str(args.audit_bin),"audit"] if args.audit_bin else [args.cargo,"audit"]
    audit_version = subprocess.check_output(audit_command + ["--version"],cwd=ROOT,text=True).strip()
    audit_command += ["--json","--deny","warnings"]
    if args.offline:
        audit_command.append("--no-fetch")
    audited = subprocess.run(audit_command,cwd=ROOT,capture_output=True)
    try:
        audit = json.loads(audited.stdout)
    except (ValueError,UnicodeError) as error:
        raise ValueError("cargo-audit did not produce valid JSON; inventory cannot claim audit evidence") from error
    if digest((ROOT / "Cargo.lock").read_bytes()) != lock_hash:
        raise ValueError("Cargo.lock changed during collection; rerun against one locked snapshot")
    if audit.get("lockfile",{}).get("dependency-count") != len(lock["package"]):
        raise ValueError("Audit package count does not match the captured lockfile")
    timestamp = datetime.fromtimestamp(int(os.environ["SOURCE_DATE_EPOCH"]),timezone.utc) if "SOURCE_DATE_EPOCH" in os.environ else datetime.now(timezone.utc)
    timestamp_text = timestamp.isoformat(timespec="seconds").replace("+00:00","Z")
    commit = subprocess.check_output(["git","rev-parse","HEAD"],cwd=ROOT,text=True).strip()
    dirty = bool(subprocess.check_output(["git","status","--porcelain","--untracked-files=normal"],cwd=ROOT))
    manifest = tomllib.loads((ROOT / "Cargo.toml").read_text())
    evidence = [license_evidence(package) for package in sorted(metadata["packages"],key=lambda p:(p["name"],p["version"],p.get("source") or ""))]
    props = {
        "wingman:workspace-version":manifest["workspace"]["package"]["version"],
        "wingman:source-commit":commit,
        "wingman:source-working-tree":"dirty snapshot; not a release commit" if dirty else "clean",
        "wingman:cargo-lock-sha256":lock_hash,
        "wingman:inventory-scope":"Resolved Cargo workspace default features; all platforms; includes build and development dependencies. Not exact APK/container contents.",
        "wingman:license-status":"Publisher declarations/file evidence only; no license choice or Wingman distribution license inferred.",
        "wingman:audit-tool":audit_version,
        "wingman:audit-report-sha256":digest(audited.stdout),
        "wingman:audit-advisory-commit":str(audit.get("database",{}).get("last-commit") or "unknown"),
        "wingman:audit-advisory-updated":str(audit.get("database",{}).get("last-updated") or "unknown"),
        "wingman:audit-return-code":str(audited.returncode),
    }
    bom = build_inventory(metadata,lock,evidence,timestamp_text,props)
    bom["serialNumber"] = "urn:uuid:" + str(uuid.uuid5(uuid.NAMESPACE_URL,digest(json.dumps(bom,sort_keys=True).encode())))
    provenance = {
        "schema_version":1,"captured_at":timestamp_text,"source_commit":commit,"working_tree_dirty":dirty,"cargo_lock_sha256":lock_hash,
        "audit_tool":audit_version,"audit_report_sha256":digest(audited.stdout),"exit_code":audited.returncode,"advisory_fetch_disabled":args.offline,
        "database":audit.get("database"),"settings":audit.get("settings"),"dependency_count":audit.get("lockfile",{}).get("dependency-count"),
        "vulnerability_count":audit.get("vulnerabilities",{}).get("count"),"warnings":audit.get("warnings"),
        "interpretation":"Advisory scan evidence for this captured Cargo.lock; not a security or license approval.",
    }
    args.output.mkdir(parents=True,exist_ok=True)
    (args.output / "cargo-sbom.cdx.json").write_text(json.dumps(bom,indent=2)+"\n")
    (args.output / "cargo-license-evidence.json").write_text(json.dumps({"schema_version":1,"cargo_lock_sha256":lock_hash,"packages":evidence},indent=2)+"\n")
    (args.output / "CARGO_THIRD_PARTY_NOTICES.txt").write_text(notices(evidence,lock_hash))
    (args.output / "cargo-audit.json").write_bytes(audited.stdout)
    (args.output / "cargo-audit-provenance.json").write_text(json.dumps(provenance,indent=2)+"\n")
    print(f"Wrote {len(bom['components'])} Cargo components and dependency graph; {sum(len(item['files']) for item in evidence)} actual license/notice files.")
    print(f"Packages with review items: {sum(bool(item['review_items']) for item in evidence)}. Audit return code: {audited.returncode}.")
    print("This is dependency evidence, not release or license approval.")
    return 0 if audited.returncode == 0 else 1


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (ValueError,OSError,subprocess.CalledProcessError) as error:
        print(f"Cargo inventory failed: {error}",file=sys.stderr)
        raise SystemExit(1)
