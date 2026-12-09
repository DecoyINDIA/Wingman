#!/usr/bin/env python3
import argparse
import json
from pathlib import Path
from release_contract import deferrals, validate_gate, verify_evidence_files, verify_review_delta

parser = argparse.ArgumentParser()
parser.add_argument("--commit", required=True)
parser.add_argument("--tag", required=True)
parser.add_argument("--gate", type=Path, required=True, help="External protected approval record; never an in-commit self-approval")
parser.add_argument("--root", type=Path, default=Path.cwd())
args = parser.parse_args()
if args.gate.stat().st_size > 262144:
    raise ValueError("Approval record exceeds the bounded input size")
gate = json.loads(args.gate.read_text())
validate_gate(gate, args.commit, args.tag)
verify_evidence_files(gate, args.root)
verify_review_delta(gate, args.commit, args.root)
print(f"Release scope {gate['release_scope']}: approval covers the requested source and tag.")
for item, part, decision, target in deferrals(gate):
    print(f"Deferred: {item}{'.' + part if part else ''} -> {target} ({decision})")
