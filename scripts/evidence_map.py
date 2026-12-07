#!/usr/bin/env python3
"""Evidence map: binds delivery-status claims to the exact files they cover.

Stale detection can only lower a status (to Planned); nothing here raises one.
Stdlib only. Needs `git ls-files` but no history, so it works on a shallow checkout.
"""
from __future__ import annotations
import argparse
import fnmatch
import hashlib
import json
from pathlib import Path, PurePosixPath
import re
import subprocess
import sys

STATUSES = ("Planned", "Implemented", "Tested", "Independently verified")
HEX40 = re.compile(r"[0-9a-f]{40}\Z")
HEX64 = re.compile(r"[0-9a-f]{64}\Z")
DEFAULT_ROOT = Path(__file__).resolve().parents[1]
DEFAULT_MAP = DEFAULT_ROOT / "releases" / "evidence_map.json"

def load(path) -> dict:
    return json.loads(Path(path).read_text(encoding="utf-8"))

def _unsafe(path: object) -> bool:
    if not isinstance(path, str) or not path or "\\" in path or "\0" in path:
        return True
    posix = PurePosixPath(path)
    return posix.is_absolute() or ".." in posix.parts or re.match(r"[A-Za-z]:", path) is not None

def tracked_files(root) -> list[str]:
    out = subprocess.check_output(["git", "ls-files", "-z"], cwd=root)
    return sorted(n for n in out.decode("utf-8").split("\0") if n)

def covered_files(globs, root) -> list[str]:
    tracked = tracked_files(root)
    return sorted({n for n in tracked if any(fnmatch.fnmatchcase(n, g) for g in globs)})

def digest(files, root) -> str:
    h = hashlib.sha256()
    for name in sorted(files):
        path = Path(root) / name
        content = path.read_bytes().replace(b"\r\n", b"\n") if path.is_file() else b"<missing>"
        h.update(name.encode("utf-8") + b"\0" + content + b"\0")
    return h.hexdigest()

def validate(emap, root) -> list[str]:
    """Return a list of structural errors; empty means valid."""
    errors: list[str] = []
    if not isinstance(emap, dict) or emap.get("schema_version") != 1 or not isinstance(emap.get("entries"), list):
        return ["schema_version must be 1 and entries must be a list"]
    root = Path(root)
    tracked = tracked_files(root)
    seen = set()
    for index, entry in enumerate(emap["entries"]):
        if not isinstance(entry, dict):
            errors.append(f"entry {index}: must be an object")
            continue
        eid = entry.get("id")
        label = f"{eid!r}" if isinstance(eid, str) else f"entry {index}"
        if not isinstance(eid, str) or not eid:
            errors.append(f"{label}: id must be a non-empty string")
        elif eid in seen:
            errors.append(f"{label}: duplicate id")
        else:
            seen.add(eid)
        if not isinstance(entry.get("claim"), str) or not entry["claim"]:
            errors.append(f"{label}: claim must be a non-empty string")
        status = entry.get("status")
        if status not in STATUSES:
            errors.append(f"{label}: unknown status {status!r}")
        globs = entry.get("globs")
        if not isinstance(globs, list) or not globs:
            errors.append(f"{label}: globs must be a non-empty list")
            globs = []
        for glob in globs:
            if _unsafe(glob):
                errors.append(f"{label}: unsafe glob {glob!r} (no absolute paths or '..')")
            elif not any(fnmatch.fnmatchcase(n, glob) for n in tracked):
                errors.append(f"{label}: glob {glob!r} matches no git-tracked file")
        evidence = entry.get("evidence", {})
        if not isinstance(evidence, dict):
            errors.append(f"{label}: evidence must be an object")
            evidence = {}
        ci_run, commit, review = evidence.get("ci_run"), evidence.get("commit"), evidence.get("review")
        if ci_run is not None and (type(ci_run) is not int or ci_run <= 0):
            errors.append(f"{label}: ci_run must be a positive integer")
        if commit is not None and not (isinstance(commit, str) and HEX40.fullmatch(commit)):
            errors.append(f"{label}: commit must be 40 lowercase hex characters")
        digest_value = entry.get("covered_digest")
        if digest_value is not None and not (isinstance(digest_value, str) and HEX64.fullmatch(digest_value)):
            errors.append(f"{label}: covered_digest must be 64 hex characters or null")
        rank = STATUSES.index(status) if status in STATUSES else 0
        if rank >= 1 and digest_value is None:
            errors.append(f"{label}: {status} requires covered_digest")
        if rank >= 2 and (type(ci_run) is not int or commit is None):
            errors.append(f"{label}: {status} requires integer ci_run and commit")
        if rank >= 3:
            if type(ci_run) is not int:
                errors.append(f"{label}: Independently verified requires ci_run")
            rel = review if isinstance(review, str) else ""
            if _unsafe(rel) or not rel.startswith("docs/reviews/") or not (root / rel).is_file():
                errors.append(f"{label}: Independently verified requires an existing review file under docs/reviews/")
    return errors

def _entry_digest(entry, root) -> str:
    return digest(covered_files(entry["globs"], root), root)

def stale(emap, root) -> list[str]:
    return [e["id"] for e in emap["entries"]
            if STATUSES.index(e["status"]) > 0 and _entry_digest(e, root) != e.get("covered_digest")]

def effective_status(entry, root) -> str:
    if STATUSES.index(entry["status"]) > 0 and _entry_digest(entry, root) != entry.get("covered_digest"):
        return "Planned"
    return entry["status"]

def main(argv=None) -> int:
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--check", action="store_true")
    p.add_argument("--strict", action="store_true", help="also fail on stale entries")
    p.add_argument("--digest", metavar="ID", help="print the current digest for an entry id")
    p.add_argument("--map", default=str(DEFAULT_MAP))
    p.add_argument("--root", default=str(DEFAULT_ROOT))
    args = p.parse_args(argv)
    emap = load(args.map)
    if args.digest:
        entry = next((e for e in emap["entries"] if e.get("id") == args.digest), None)
        if entry is None:
            print(f"unknown id {args.digest}", file=sys.stderr)
            return 1
        print(_entry_digest(entry, args.root))
        return 0
    if not args.check:
        p.error("--check or --digest is required")
    errors = validate(emap, args.root)
    for error in errors:
        print("ERROR " + error)
    if errors:
        return 1
    ids = stale(emap, args.root)
    for eid in ids:
        print("STALE " + eid)
    print(f"{len(emap['entries'])} entries, {len(ids)} stale")
    return 1 if ids and args.strict else 0

if __name__ == "__main__":
    sys.exit(main())
