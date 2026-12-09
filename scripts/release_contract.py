"""Fail-closed canonical release contract; no publication or signing side effects."""
from __future__ import annotations
import hashlib
import json
from pathlib import Path
import re
import subprocess

REPOSITORY = "DecoyINDIA/Wingman"
STABLE = re.compile(r"v(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)\Z")
COMMIT = re.compile(r"[0-9a-f]{40}\Z")
SHA256 = re.compile(r"[0-9a-f]{64}\Z")
CLOSED = re.compile(r"(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)-closed\.([1-9]\d*)\Z")
DECISION = re.compile(r"D\d{2}\Z")
GATE_IDS = tuple(f"G{i}" for i in range(12))
SCENARIO_IDS = tuple(f"S{i:02}" for i in range(1, 24))
ITEM_IDS = GATE_IDS + SCENARIO_IDS
SCOPE_ORDER = ("L1", "U1", "U2", "U3", "U4", "U5", "R3")
FULL_SCOPES = ("1.0", "R3")
RANK = {scope: index for index, scope in enumerate(SCOPE_ORDER)}
VALID_SCOPES = frozenset(SCOPE_ORDER) | {"1.0"}
TARGETS = frozenset({"U1", "U2", "U3", "U4", "U5", "R3"})
SCOPE_TABLE = Path(__file__).resolve().parents[1] / "releases/release_scopes.json"
EVIDENCE = {"independent_review", "security_review", "end_to_end", "device_performance",
            "battery", "live_providers", "cloud_offline_sync"}

def canonical_digest(obj) -> str:
    text = json.dumps(obj, sort_keys=True, separators=(",", ":"), ensure_ascii=True)
    return hashlib.sha256(text.encode("ascii")).hexdigest()

def _is_str_list(value) -> bool:
    return isinstance(value, list) and all(type(v) is str for v in value)

def validate_scope_table(table) -> dict:
    """Validate the scope table; returns {(item, part, scope): (decision, target)}."""
    def bad(reason):
        raise ValueError("Invalid release scope table: " + reason)
    if not isinstance(table, dict) or table.get("schema_version") != 1:
        bad("schema")
    authority = table.get("authority")
    if not isinstance(authority, dict) or authority.get("decision_id") != "D35" or authority.get("status") not in {"proposed", "accepted"}:
        bad("authority")
    if table.get("scope_order") != list(SCOPE_ORDER) or sorted(table.get("full_scopes", [])) != sorted(FULL_SCOPES):
        bad("scope set")
    if table.get("disclosed_scope") not in SCOPE_ORDER:
        bad("disclosed scope")
    required = table.get("required_evidence")
    if not isinstance(required, dict) or set(required) != set(SCOPE_ORDER) | {"1.0"}:
        bad("required evidence scopes")
    for scope, categories in required.items():
        if not _is_str_list(categories) or not categories or len(set(categories)) != len(categories) or not set(categories) <= EVIDENCE:
            bad("required evidence for " + scope)
    for scope in FULL_SCOPES:
        if sorted(required[scope]) != sorted(EVIDENCE):
            bad("a full scope must require all evidence categories: " + scope)
    items = table.get("items")
    if not isinstance(items, dict) or set(items) != set(ITEM_IDS):
        bad("item set")
    for item, spec in items.items():
        if not isinstance(spec, dict) or not set(spec) <= {"evidence", "parts"}:
            bad("item shape " + item)
        if not _is_str_list(spec.get("evidence")) or not spec["evidence"] or not set(spec["evidence"]) <= EVIDENCE:
            bad("item evidence " + item)
        parts = spec.get("parts", {})
        if not isinstance(parts, dict):
            bad("item parts " + item)
        for part, pspec in parts.items():
            if not isinstance(part, str) or not isinstance(pspec, dict) or set(pspec) != {"evidence"} \
                    or not _is_str_list(pspec["evidence"]) or not pspec["evidence"] or not set(pspec["evidence"]) <= EVIDENCE:
                bad("part shape " + item)
    never = table.get("never_deferrable")
    if not isinstance(never, dict) or not set(never) <= set(ITEM_IDS):
        bad("never_deferrable")
    decisions = table.get("decisions")
    if not isinstance(decisions, dict) or not decisions or not all(DECISION.fullmatch(k) for k in decisions):
        bad("decision registry")
    disclosures = table.get("disclosures")
    if not isinstance(disclosures, dict):
        bad("disclosures")
    for key, spec in disclosures.items():
        if not isinstance(spec, dict) or not _is_str_list(spec.get("releases")) or not spec["releases"] \
                or not set(spec["releases"]) <= TARGETS or not isinstance(spec.get("store_terms"), dict):
            bad("disclosure " + str(key))
    allowances, used = {}, set()
    for entry in table.get("deferrals", []):
        if not isinstance(entry, dict) or not set(entry) <= {"item", "part", "scopes", "decision_id", "target_release", "disclosures"} \
                or not {"item", "scopes", "decision_id", "target_release", "disclosures"} <= set(entry):
            bad("deferral shape")
        item, part, target, decision = entry["item"], entry.get("part"), entry["target_release"], entry["decision_id"]
        if item not in items or target not in TARGETS or decision not in decisions:
            bad("deferral item, target or decision " + str(item))
        if part is None and item in never:
            bad("never-deferrable item deferred whole: " + item)
        if part is not None and part not in items[item].get("parts", {}):
            bad("undeclared part on " + item)
        if not _is_str_list(entry["disclosures"]) or not entry["disclosures"] or not set(entry["disclosures"]) <= set(disclosures):
            bad("deferral disclosure for " + item)
        if not _is_str_list(entry["scopes"]) or not entry["scopes"]:
            bad("deferral scopes for " + item)
        for scope in entry["scopes"]:
            if scope not in RANK or scope in FULL_SCOPES:
                bad("allowance in a full or unknown scope for " + item)
            if RANK[scope] >= RANK[target]:
                bad("target must be later than scope for " + item)
            if (item, part, scope) in allowances:
                bad("duplicate allowance for " + item)
            allowances[(item, part, scope)] = (decision, target)
        used.add(decision)
    if used != set(decisions):
        bad("decision registry and deferrals disagree")
    return allowances

def load_scope_table(path: Path = SCOPE_TABLE) -> dict:
    table = json.loads(Path(path).read_text(encoding="utf-8"))
    validate_scope_table(table)
    return table

def _check_item_status(kind, item, value, scope, table, allowances, provided, full):
    def bad(reason):
        raise ValueError(f"{kind} {item}: {reason}")
    if not isinstance(value, dict) or type(value.get("status")) is not str:
        bad("status must be passed or deferred")
    status = value["status"]
    spec = table["items"][item]
    if status == "passed":
        if not set(value) <= {"status", "evidence", "deferred_parts"} or "evidence" not in value:
            bad("passed item has wrong keys")
        refs = value["evidence"]
        if not _is_str_list(refs) or not refs or len(set(refs)) != len(refs):
            bad("evidence references must be a non-empty unique list")
        if not set(refs) <= provided or not set(spec["evidence"]) <= set(refs):
            bad("evidence references do not satisfy the scope table")
        deferred_parts = value.get("deferred_parts", {})
        if "deferred_parts" in value and (not isinstance(deferred_parts, dict) or not deferred_parts):
            bad("deferred_parts must be a non-empty object")
        for part, shape in deferred_parts.items():
            allowance = allowances.get((item, part, scope))
            if allowance is None:
                bad("part deferral not allowed in scope")
            if not isinstance(shape, dict) or set(shape) != {"decision_id", "target_release"}:
                bad("part deferral has wrong keys")
            if shape["decision_id"] != allowance[0] or shape["target_release"] != allowance[1]:
                bad("part deferral differs from the scope table")
        for part, pspec in spec.get("parts", {}).items():
            if part not in deferred_parts and not set(pspec["evidence"]) <= set(refs):
                bad("missing evidence for part " + part)
        if full and deferred_parts:
            bad("full scope allows no deferral")
    elif status == "deferred":
        if set(value) != {"status", "decision_id", "target_release"}:
            bad("deferred item has wrong keys")
        decision = value["decision_id"]
        if type(decision) is not str or not DECISION.fullmatch(decision) or decision not in table["decisions"]:
            bad("unknown decision id")
        allowance = allowances.get((item, None, scope))
        if allowance is None:
            bad("deferral not allowed in scope")
        if decision != allowance[0]:
            bad("wrong decision for this deferral")
        target = value["target_release"]
        if type(target) is not str or target != allowance[1] or target not in RANK or RANK[target] <= RANK[scope]:
            bad("target release differs from the scope table")
        if full:
            bad("full scope allows no deferral")
    else:
        bad("status must be passed or deferred")

def validate_gate(gate: dict, commit: str, tag: str, table: dict | None = None) -> None:
    if not STABLE.fullmatch(tag) or not COMMIT.fullmatch(commit):
        raise ValueError("A stable semantic version tag and exact source commit are required")
    if not isinstance(gate, dict):
        raise ValueError("Approval record must be an object")
    if type(gate.get("schema_version")) is not int or gate["schema_version"] != 2 or gate.get("repository") != REPOSITORY:
        raise ValueError("Wrong canonical repository or approval schema (version 2 required)")
    scope = gate.get("release_scope")
    if type(scope) is not str or scope not in VALID_SCOPES:
        raise ValueError("A known release scope is required")
    if table is None:
        table = load_scope_table()
    allowances = validate_scope_table(table)
    if gate.get("scope_table_sha256") != canonical_digest(table):
        raise ValueError("Approval does not match the trusted release scope table")
    full = scope in FULL_SCOPES
    # By design the disclosed_scope source check applies only to scope-limited releases: a full
    # scope (1.0/R3) has no deferrals to disclose, so there is nothing to match against the listing.
    if not full:
        if scope != table["disclosed_scope"]:
            raise ValueError("Release scope differs from the scope disclosed in the source")
        if table["authority"]["status"] != "accepted":
            raise ValueError("Scope-limited releases require the owner's accepted D35 decision")
    if gate.get("production_ready") is not True or gate.get("source_commit") != commit:
        raise ValueError("Production approval does not cover this exact source commit")
    if gate.get("tag") != tag or type(gate.get("version_code")) is not int or not 1 <= gate["version_code"] <= 2100000000:
        raise ValueError("Approval must bind the exact release tag and Android version code")
    if not isinstance(gate.get("blockers"), list) or gate["blockers"]:
        raise ValueError("Blockers must be an empty list")
    certificate = gate.get("signing_certificate_sha256")
    if type(certificate) is not str or not SHA256.fullmatch(certificate):
        raise ValueError("The expected owner signing certificate is required")
    records = gate.get("evidence")
    if not isinstance(records, list):
        raise ValueError("Production evidence must be a list")
    categories = []
    for record in records:
        if not isinstance(record, dict) or type(record.get("category")) is not str or record["category"] not in EVIDENCE:
            raise ValueError("Unknown production evidence category")
        if type(record.get("path")) is not str or type(record.get("sha256")) is not str or not SHA256.fullmatch(record["sha256"]):
            raise ValueError("Evidence must have a repository path and content checksum")
        categories.append(record["category"])
    if len(set(categories)) != len(categories):
        raise ValueError("Duplicate production evidence category")
    provided = set(categories)
    if not set(table["required_evidence"][scope]) <= provided:
        raise ValueError("Required production evidence categories for this scope are missing")
    gates, scenarios = gate.get("gates"), gate.get("acceptance_scenarios")
    if not isinstance(gates, dict) or set(gates) != set(GATE_IDS):
        raise ValueError("Exactly gates G0-G11 are required")
    if not isinstance(scenarios, dict) or set(scenarios) != set(SCENARIO_IDS):
        raise ValueError("Exactly scenarios S01-S23 are required")
    for kind, group in (("gate", gates), ("scenario", scenarios)):
        for item, value in group.items():
            _check_item_status(kind, item, value, scope, table, allowances, provided, full)
    review = gate.get("independent_review")
    if not isinstance(review, dict) or review.get("status") != "passed" or review.get("source_commit") != commit \
            or review.get("release_scope") != scope or not review.get("report"):
        raise ValueError("An independent production review of the exact source and scope is required")
    independent = next(r for r in records if r["category"] == "independent_review")
    if review["report"] != independent["path"]:
        raise ValueError("Independent review must identify the verified evidence file")
    if "reviewed_commit" in review and (not isinstance(review["reviewed_commit"], str)
                                        or not COMMIT.fullmatch(review["reviewed_commit"])):
        raise ValueError("The independently reviewed commit must be a full lowercase commit ID")

def evidence_only_delta(gate: dict, changed_paths: list) -> None:
    """Between the reviewed commit and the released commit, only the recorded evidence files may change.

    The review report must be inside the released tree, so it cannot exist in the commit it reviews.
    The reviewer reviews `reviewed_commit`; the owner then commits only evidence files on top of it.
    """
    allowed = {record["path"] for record in gate["evidence"]}
    if any(path not in allowed for path in changed_paths):
        raise ValueError("Source changed after the independent review beyond the recorded evidence files")

def verify_review_delta(gate: dict, commit: str, root: Path) -> None:
    reviewed = gate["independent_review"].get("reviewed_commit", commit)
    if reviewed == commit:
        return
    def git(*arguments):
        return subprocess.run(["git", "-C", str(root), *arguments], check=True, capture_output=True, text=True).stdout
    try:
        git("merge-base", "--is-ancestor", reviewed, commit)
        changed = git("diff", "--name-only", "--no-renames", reviewed, commit).split("\n")
    except subprocess.CalledProcessError as error:
        raise ValueError("The reviewed commit must be an ancestor of the released commit") from error
    evidence_only_delta(gate, [path for path in changed if path])

def deferrals(gate: dict) -> list:
    """(item, part|None, decision_id, target_release) for every deferral, in item order."""
    found = []
    for group in (gate["gates"], gate["acceptance_scenarios"]):
        for item in (GATE_IDS if group is gate["gates"] else SCENARIO_IDS):
            value = group[item]
            if value["status"] == "deferred":
                found.append((item, None, value["decision_id"], value["target_release"]))
            for part, shape in sorted(value.get("deferred_parts", {}).items()):
                found.append((item, part, shape["decision_id"], shape["target_release"]))
    return found

def _public_item(value: dict) -> dict:
    if value["status"] == "deferred":
        return {key: value[key] for key in ("status", "decision_id", "target_release")}
    result = {"status": "passed", "evidence": list(value["evidence"])}
    if "deferred_parts" in value:
        result["deferred_parts"] = {part: {key: shape[key] for key in ("decision_id", "target_release")}
                                    for part, shape in value["deferred_parts"].items()}
    return result

def public_projection(gate: dict) -> dict:
    result = {key: gate[key] for key in ("schema_version", "repository", "release_scope", "scope_table_sha256",
                                         "production_ready", "source_commit", "tag", "version_code",
                                         "signing_certificate_sha256", "blockers")}
    result["gates"] = {key: _public_item(gate["gates"][key]) for key in GATE_IDS}
    result["acceptance_scenarios"] = {key: _public_item(gate["acceptance_scenarios"][key]) for key in SCENARIO_IDS}
    result["independent_review"] = {key: gate["independent_review"][key]
                                    for key in ("status", "source_commit", "report", "release_scope", "reviewed_commit")
                                    if key in gate["independent_review"]}
    result["evidence"] = [{key: record[key] for key in ("category", "path", "sha256")} for record in gate["evidence"]]
    return result

def release_notes(gate: dict, commit: str, tag: str) -> str:
    scope = gate["release_scope"]
    link = f"[Deployment and limitations](https://github.com/{REPOSITORY}/tree/{commit}/docs).\n"
    heading = f"# Wingman {tag[1:]}\n\nSource: `{commit}`.\n\n"
    if scope in FULL_SCOPES:
        return (heading + "G0–G11 and all 23 release scenarios are approved in the attached external approval record. "
                "Review the attached evidence, dependency notices, checksums, and signing fingerprint before installing.\n\n" + link)
    passed = [i for ids, group in ((GATE_IDS, gate["gates"]), (SCENARIO_IDS, gate["acceptance_scenarios"]))
              for i in ids if group[i]["status"] == "passed"]
    lines = [f"- {item}{'.' + part if part else ''} -> {target} ({decision})" for item, part, decision, target in deferrals(gate)]
    return (heading + f"Release scope {scope} (D35). Approved in the attached external approval record: "
            + ", ".join(passed) + ".\n\nNot in this release (deferred by the recorded decisions):\n\n"
            + "\n".join(lines) + "\n\nThe in-app Known limitations page lists what is not there yet. "
            "Review the attached evidence, dependency notices, checksums, and signing fingerprint before installing.\n\n" + link)

def verify_evidence_files(gate: dict, root: Path) -> None:
    """The approval record lives outside the source tree; its hashes bind reviewed evidence."""
    root = root.resolve(strict=True)
    for record in gate["evidence"]:
        relative = Path(record["path"])
        if relative.is_absolute() or ".." in relative.parts:
            raise ValueError("Evidence must stay inside the reviewed repository")
        path = (root / relative).resolve(strict=True)
        if not path.is_relative_to(root) or not path.is_file() or path.stat().st_size == 0:
            raise ValueError("Missing or unsafe evidence file")
        if hashlib.sha256(path.read_bytes()).hexdigest() != record["sha256"]:
            raise ValueError("Evidence changed after production approval")

def artifact_name(version: str, kind: str) -> str:
    if not STABLE.fullmatch("v" + version):
        raise ValueError("Invalid stable version")
    if kind == "apk":
        return f"Wingman-{version}-android-universal-signed.apk"
    if kind == "aab":
        return f"Wingman-{version}-android.aab"
    raise ValueError("Unsupported artifact kind")

def build_manifest(version: str, commit: str, files: dict[str, Path], certificate: str) -> dict:
    if not COMMIT.fullmatch(commit) or not SHA256.fullmatch(certificate):
        raise ValueError("Source commit and signing certificate must be exact")
    if set(files) != {"apk", "aab"}:
        raise ValueError("Both official Android formats are required")
    artifacts = []
    for kind, path in sorted(files.items()):
        name = artifact_name(version, kind)
        if path.name != name or not path.is_file() or path.stat().st_size == 0:
            raise ValueError("Missing artifact or noncanonical filename")
        artifacts.append({"name": name, "format": kind, "platform": "android", "architecture": "universal",
                          "abis": ["arm64-v8a", "x86_64"], "min_api": 26,
                          "size_bytes": path.stat().st_size,
                          "sha256": hashlib.sha256(path.read_bytes()).hexdigest(),
                          "url": f"https://github.com/{REPOSITORY}/releases/download/v{version}/{name}"})
    return {"schema_version": 1, "repository": REPOSITORY, "version": version, "tag": "v"+version,
            "channel": "stable", "source_commit": commit, "signing_certificate_sha256": certificate,
            "release_url": f"https://github.com/{REPOSITORY}/releases/tag/v{version}", "artifacts": artifacts}

def validate_manifest(manifest: dict) -> None:
    if manifest.get("schema_version") != 1 or manifest.get("repository") != REPOSITORY or manifest.get("channel") != "stable":
        raise ValueError("Invalid canonical stable release metadata")
    version = manifest.get("version", "")
    tag = "v" + version
    if not STABLE.fullmatch(tag) or manifest.get("tag") != tag or not COMMIT.fullmatch(manifest.get("source_commit", "")):
        raise ValueError("Invalid source or version")
    if not SHA256.fullmatch(manifest.get("signing_certificate_sha256", "")):
        raise ValueError("Missing signing certificate")
    if manifest.get("release_url") != f"https://github.com/{REPOSITORY}/releases/tag/{tag}":
        raise ValueError("Noncanonical release URL")
    seen = set()
    for artifact in manifest.get("artifacts", []):
        kind = artifact.get("format")
        name = artifact_name(version, kind)
        if kind in seen or artifact.get("name") != name or artifact.get("platform") != "android":
            raise ValueError("Unexpected or duplicate artifact")
        seen.add(kind)
        if artifact.get("url") != f"https://github.com/{REPOSITORY}/releases/download/{tag}/{name}":
            raise ValueError("Noncanonical artifact URL")
        if not SHA256.fullmatch(artifact.get("sha256", "")) or type(artifact.get("size_bytes")) is not int or artifact["size_bytes"] <= 0:
            raise ValueError("Invalid artifact integrity metadata")
    if seen != {"apk", "aab"}:
        raise ValueError("Incomplete release artifacts")


CLOSED_TRACK_KEYS = {"schema_version", "channel", "not_a_release", "distribution", "source_commit", "version_name",
                     "version_code", "upload_certificate_sha256", "disclosed_scope", "aab"}
CLOSED_TRACK_FORBIDDEN = {"tag", "release_url", "artifacts"}
CLOSED_TRACK_DISTRIBUTION = "play-closed-track-manual-upload-only"

def closed_track_version_name(base: str, code) -> str:
    if type(base) is not str or not STABLE.fullmatch("v" + base):
        raise ValueError("Closed-track base version must be MAJOR.MINOR.PATCH")
    if type(code) is not int or not 1 <= code <= 2100000000:
        raise ValueError("Closed-track version code must be an integer in the Android release range")
    name = f"{base}-closed.{code}"
    if not CLOSED.fullmatch(name) or STABLE.fullmatch("v" + name):
        raise ValueError("Invalid closed-track version name")
    return name

def closed_track_artifact_name(version_name: str) -> str:
    if type(version_name) is not str or not CLOSED.fullmatch(version_name):
        raise ValueError("Invalid closed-track version name")
    return f"Wingman-{version_name}-android-closed-track.aab"

def build_closed_track_metadata(version_name: str, version_code: int, commit: str, certificate: str,
                                disclosed_scope: str, aab: Path) -> dict:
    name = closed_track_artifact_name(version_name)
    if not aab.is_file() or aab.stat().st_size == 0:
        raise ValueError("Missing closed-track bundle")
    metadata = {"schema_version": 1, "channel": "closed-track", "not_a_release": True,
                "distribution": CLOSED_TRACK_DISTRIBUTION, "source_commit": commit, "version_name": version_name,
                "version_code": version_code, "upload_certificate_sha256": certificate,
                "disclosed_scope": disclosed_scope,
                "aab": {"name": name, "sha256": hashlib.sha256(aab.read_bytes()).hexdigest(),
                        "size_bytes": aab.stat().st_size}}
    validate_closed_track_metadata(metadata)
    return metadata

def validate_closed_track_metadata(metadata: dict) -> None:
    if not isinstance(metadata, dict) or CLOSED_TRACK_FORBIDDEN & set(metadata) or set(metadata) != CLOSED_TRACK_KEYS:
        raise ValueError("Closed-track metadata has wrong or forbidden keys")
    if metadata["schema_version"] != 1 or type(metadata["schema_version"]) is not int \
            or metadata["channel"] != "closed-track" or metadata["not_a_release"] is not True \
            or metadata["distribution"] != CLOSED_TRACK_DISTRIBUTION:
        raise ValueError("Invalid closed-track channel metadata")
    name = closed_track_artifact_name(metadata["version_name"])
    code = metadata["version_code"]
    if type(code) is not int or not 1 <= code <= 2100000000 or not metadata["version_name"].endswith(f"-closed.{code}"):
        raise ValueError("Closed-track version code must match the version name")
    if type(metadata["source_commit"]) is not str or not COMMIT.fullmatch(metadata["source_commit"]):
        raise ValueError("Closed-track source commit must be exact")
    if type(metadata["upload_certificate_sha256"]) is not str or not SHA256.fullmatch(metadata["upload_certificate_sha256"]):
        raise ValueError("Closed-track upload certificate must be exact")
    if metadata["disclosed_scope"] not in SCOPE_ORDER:
        raise ValueError("Closed-track disclosed scope is unknown")
    aab = metadata["aab"]
    if not isinstance(aab, dict) or set(aab) != {"name", "sha256", "size_bytes"} or aab["name"] != name \
            or type(aab["sha256"]) is not str or not SHA256.fullmatch(aab["sha256"]) \
            or type(aab["size_bytes"]) is not int or aab["size_bytes"] <= 0:
        raise ValueError("Invalid closed-track bundle integrity metadata")
