"""Synthetic fixtures for release-contract tests. Nothing here is a real approval or evidence."""
import copy
import importlib.util
import json
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts"))
spec = importlib.util.spec_from_file_location("release_contract", ROOT / "scripts/release_contract.py")
contract = importlib.util.module_from_spec(spec)
sys.modules.setdefault("release_contract", contract)
spec.loader.exec_module(contract)

COMMIT = "a" * 40
TAG = "v1.0.0"


def real_table():
    return json.loads((ROOT / "releases/release_scopes.json").read_text(encoding="utf-8"))


def accepted_table():
    table = real_table()
    table["authority"]["status"] = "accepted"
    return table


def proposed_table():
    table = real_table()
    table["authority"]["status"] = "proposed"
    return table


def make_record(table, scope, passed_items=(), commit=COMMIT, tag=TAG):
    """Valid synthetic approval at `scope`: every allowed deferral taken unless the item is in passed_items."""
    allowances = contract.validate_scope_table(table)
    provided = list(table["required_evidence"][scope])
    gates, scenarios = {}, {}
    for item in contract.ITEM_IDS:
        spec = table["items"][item]
        group = gates if item.startswith("G") else scenarios
        allowance = allowances.get((item, None, scope))
        if allowance and item not in passed_items:
            group[item] = {"status": "deferred", "decision_id": allowance[0], "target_release": allowance[1]}
            continue
        refs = set(spec["evidence"])
        value = {"status": "passed"}
        parts = {}
        for part, pspec in spec.get("parts", {}).items():
            part_allowance = allowances.get((item, part, scope))
            if part_allowance and item not in passed_items:
                parts[part] = {"decision_id": part_allowance[0], "target_release": part_allowance[1]}
            else:
                refs |= set(pspec["evidence"])
        assert refs <= set(provided), (item, refs)
        value["evidence"] = sorted(refs)
        if parts:
            value["deferred_parts"] = parts
        group[item] = value
    evidence = [{"category": c, "path": "synthetic-fixture-only", "sha256": "c" * 64} for c in provided]
    return {"schema_version": 2, "repository": contract.REPOSITORY, "release_scope": scope,
            "scope_table_sha256": contract.canonical_digest(table), "production_ready": True,
            "source_commit": commit, "tag": tag, "version_code": 12, "signing_certificate_sha256": "b" * 64,
            "blockers": [], "gates": gates, "acceptance_scenarios": scenarios, "evidence": evidence,
            "independent_review": {"status": "passed", "source_commit": commit, "report": "synthetic-fixture-only",
                                   "release_scope": scope}}


def clone(value):
    return copy.deepcopy(value)
