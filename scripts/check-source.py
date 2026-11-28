#!/usr/bin/env python3
"""Reject obvious committed credentials/private build artifacts without printing matches."""
from pathlib import Path
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
PATTERNS = [
    re.compile(rb"AKIA[0-9A-Z]{16}"),
    re.compile(rb"AIza[0-9A-Za-z_-]{35}"),
    re.compile(rb"sk-(?:proj-)?[A-Za-z0-9_-]{40,}"),
    re.compile(rb"-----BEGIN (?:RSA |EC |OPENSSH )?PRIVATE KEY-----"),
    re.compile(rb"gh[pousr]_[A-Za-z0-9]{30,}"),
]

def main():
    paths = subprocess.check_output(
        ["git", "ls-files", "--cached", "--others", "--exclude-standard", "-z"], cwd=ROOT
    ).decode().split("\0")
    failures = []
    for name in sorted(set(paths)):
        if not name:
            continue
        path = ROOT / name
        if not path.is_file():
            continue
        if path.suffix in {".jks", ".keystore", ".p12", ".pfx"} or path.name == ".env":
            failures.append(name + ": private artifact must not be committed")
        if path.stat().st_size > 10 * 1024 * 1024:
            failures.append(name + ": unexpected large source artifact")
            continue
        data = path.read_bytes()
        if any(pattern.search(data) for pattern in PATTERNS):
            failures.append(name + ": possible secret; inspect privately")
    if failures:
        print("\n".join(failures), file=sys.stderr)
        return 1
    print("Source credential/artifact checks passed. This pattern check is not a security audit.")
    return 0

if __name__ == "__main__":
    raise SystemExit(main())
