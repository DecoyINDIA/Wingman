#!/usr/bin/env python3
import argparse
import json
from pathlib import Path
from release_contract import artifact_name, build_manifest, validate_manifest

parser = argparse.ArgumentParser()
parser.add_argument("--version", required=True)
parser.add_argument("--commit", required=True)
parser.add_argument("--certificate", required=True)
parser.add_argument("--directory", type=Path, required=True)
args = parser.parse_args()
manifest = build_manifest(args.version, args.commit,
    {kind: args.directory / artifact_name(args.version, kind) for kind in ("apk", "aab")}, args.certificate)
validate_manifest(manifest)
(args.directory / "release-manifest.json").write_text(json.dumps(manifest, indent=2) + "\n")
print("Canonical Android release metadata generated.")
