#!/usr/bin/env python3
"""Audit the exact resolved Maven runtime graph using public OSV data; fail closed.

API contract: https://google.github.io/osv.dev/post-v1-querybatch/
Only public package coordinates and versions are transmitted. No app/user data.
"""
from __future__ import annotations

import argparse
from datetime import datetime, timezone
import hashlib
import json
from pathlib import Path
import sys
from urllib.parse import quote
from urllib.request import Request, urlopen


def request_json(url: str, payload: dict | None = None) -> dict:
    request = Request(url, data=json.dumps(payload).encode() if payload is not None else None,
                      headers={"Content-Type": "application/json", "User-Agent": "Wingman-dependency-audit/1"})
    with urlopen(request, timeout=45) as response:
        body = response.read(32 * 1024 * 1024 + 1)
    if len(body) > 32 * 1024 * 1024:
        raise RuntimeError("OSV response exceeded the bounded response size")
    value = json.loads(body)
    if not isinstance(value, dict) or "error" in value:
        raise RuntimeError("OSV returned an invalid or error response")
    return value


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--inventory", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    raw = args.inventory.read_bytes()
    inventory = json.loads(raw)
    coordinates = sorted({entry["coordinate"] for entry in inventory["components"]})
    if inventory.get("schema_version") != 1 or not coordinates or len(coordinates) > 1000:
        raise RuntimeError("Invalid, empty or oversized runtime inventory")
    queries = []
    for coordinate in coordinates:
        group, module, version = coordinate.split(":")
        queries.append({"package": {"ecosystem": "Maven", "name": group + ":" + module}, "version": version})
    report = {
        "schema_version": 1,
        "queried_at_utc": datetime.now(timezone.utc).isoformat(),
        "source": "https://api.osv.dev/v1/querybatch",
        "scope": "Resolved Android release runtime Maven components; not a complete security review",
        "inventory_sha256": hashlib.sha256(raw).hexdigest(),
        "component_count": len(coordinates),
        "status": "incomplete",
        "results": [{"coordinate": coordinate, "vulnerabilities": []} for coordinate in coordinates],
        "advisories": {},
    }
    args.output.parent.mkdir(parents=True, exist_ok=True)
    try:
        pending = list(enumerate(queries))
        for _ in range(20):
            response = request_json("https://api.osv.dev/v1/querybatch", {"queries": [query for _, query in pending]})
            results = response.get("results")
            if not isinstance(results, list) or len(results) != len(pending):
                raise RuntimeError("OSV response did not cover every submitted package")
            following = []
            for (index, query), result in zip(pending, results):
                if not isinstance(result, dict) or "error" in result:
                    raise RuntimeError("OSV failed to resolve a package query")
                findings = result.get("vulns", [])
                if not isinstance(findings, list) or any(not item.get("id") for item in findings):
                    raise RuntimeError("OSV returned invalid advisory references")
                report["results"][index]["vulnerabilities"].extend(findings)
                if token := result.get("next_page_token"):
                    following.append((index, {**query, "page_token": token}))
            pending = following
            if not pending:
                break
        if pending:
            raise RuntimeError("OSV pagination exceeded the audit budget; results are incomplete")
        identifiers = sorted({item["id"] for result in report["results"] for item in result["vulnerabilities"]})
        if len(identifiers) > 500:
            raise RuntimeError("Advisory detail count exceeded the audit budget; review required")
        for identifier in identifiers:
            advisory = request_json("https://api.osv.dev/v1/vulns/" + quote(identifier, safe=""))
            if advisory.get("id") != identifier:
                raise RuntimeError("OSV advisory identity did not match the requested record")
            report["advisories"][identifier] = advisory
        report["advisory_count"] = len(identifiers)
        report["status"] = "findings" if identifiers else "no_known_advisories_returned"
    except Exception as error:
        report["error"] = type(error).__name__ + ": " + str(error)
        args.output.write_text(json.dumps(report, indent=2) + "\n")
        print("Android dependency audit incomplete; see " + str(args.output), file=sys.stderr)
        return 2
    args.output.write_text(json.dumps(report, indent=2) + "\n")
    print(f"Audited {len(coordinates)} exact Maven components; OSV returned {report['advisory_count']} advisories.")
    return 1 if report["advisory_count"] else 0


if __name__ == "__main__":
    raise SystemExit(main())
