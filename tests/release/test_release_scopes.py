"""D35 scope table tests: structure, golden allowance sets, digest and disclosure consistency."""
import copy
import json
from pathlib import Path
import unittest
import xml.etree.ElementTree as ET

from release_fixtures import COMMIT, ROOT, TAG, accepted_table, contract, make_record, real_table

NEVER = {"G0", "G1", "G10", "S01", "S02", "S03", "S04", "S05", "S08", "S09", "S12", "S13", "S14", "S15",
         "S18", "S20", "S23"}
L1_EXPECTED = {("G2", None), ("G3", None), ("G4", None), ("G5", None), ("G6", None), ("G7", None), ("G8", None),
               ("G9", None), ("G11", None), ("S06", None), ("S07", None), ("S10", None), ("S11", None),
               ("S16", "cloud"), ("S17", "cloud"), ("S19", "restore"), ("S21", None), ("S22", None)}

# Explicit spec: exact evidence for EVERY never-deferrable item (not derived from the JSON).
NEVER_EVIDENCE = {
    "G0": {"independent_review"},
    "G1": {"independent_review"},
    "G10": {"independent_review", "device_performance", "security_review"},
    "S01": {"end_to_end"},
    "S02": {"end_to_end"},
    "S03": {"live_providers"},
    "S04": {"live_providers"},
    "S05": {"end_to_end"},
    "S08": {"end_to_end"},
    "S09": {"end_to_end"},
    "S12": {"end_to_end"},
    "S13": {"security_review"},
    "S14": {"security_review"},
    "S15": {"end_to_end"},
    "S16": {"end_to_end"},
    "S17": {"end_to_end"},
    "S18": {"end_to_end"},
    "S19": {"end_to_end"},
    "S20": {"end_to_end"},
    "S23": {"independent_review"},
}


def allowance_items(table, scope):
    return {(e["item"], e.get("part")) for e in table["deferrals"] if scope in e["scopes"]}


def read(rel):
    return (ROOT / rel).read_text(encoding="utf-8")


def strings(rel):
    return {el.attrib["name"]: (el.text or "") for el in ET.fromstring(read(rel)).findall("string")}


class ScopeTableTests(unittest.TestCase):
    def test_table_loads_and_full_scopes_have_no_allowances(self):
        table = contract.load_scope_table()
        allowances = contract.validate_scope_table(table)
        self.assertEqual(table["scope_order"], ["L1", "U1", "U2", "U3", "U4", "U5", "R3"])
        self.assertEqual(sorted(table["full_scopes"]), ["1.0", "R3"])
        self.assertFalse([k for k in allowances if k[2] in ("1.0", "R3")])

    def test_targets_rank_above_scopes_and_are_updates_or_r3(self):
        for entry in real_table()["deferrals"]:
            self.assertIn(entry["target_release"], {"U1", "U2", "U3", "U4", "U5", "R3"})
            for scope in entry["scopes"]:
                self.assertLess(contract.RANK[scope], contract.RANK[entry["target_release"]], entry)

    def test_malformed_tables_are_rejected(self):
        def mutate(change):
            table = real_table()
            change(table)
            with self.assertRaises(ValueError):
                contract.validate_scope_table(table)

        mutate(lambda t: t["deferrals"][0].update(target_release="L1"))
        mutate(lambda t: t["deferrals"][0].update(scopes=["U1"], target_release="U1"))
        mutate(lambda t: t["deferrals"][0].update(scopes=["1.0"]))
        mutate(lambda t: t["deferrals"][0].update(scopes=["R3"], target_release="R3"))
        mutate(lambda t: t["deferrals"].append({"item": "S13", "scopes": ["L1"], "decision_id": "D32",
                                                "target_release": "U1", "disclosures": ["known_limitations_item_ondevice"]}))
        mutate(lambda t: t["deferrals"][0].update(decision_id="D09"))
        mutate(lambda t: t["deferrals"].append(copy.deepcopy(t["deferrals"][0])))
        mutate(lambda t: t["deferrals"].append({"item": "S05", "part": "device", "scopes": ["L1"], "decision_id": "D32",
                                                "target_release": "U1", "disclosures": ["known_limitations_item_ondevice"]}))
        mutate(lambda t: t["deferrals"][0].update(disclosures=[]))
        mutate(lambda t: t["decisions"].update(D99="unused registry entry"))
        mutate(lambda t: t.update(disclosed_scope="L2"))
        mutate(lambda t: t["scope_order"].append("L2"))

    def test_decision_registry_matches_master_plan(self):
        plan = read("docs/MASTER_PLAN.md").splitlines()
        table = real_table()
        for decision in table["decisions"]:
            rows = [line for line in plan if line.startswith(f"| {decision} |")]
            self.assertEqual(len(rows), 1, decision)
            self.assertNotIn("Superseded", rows[0], decision)
        for superseded in ("D09", "D15"):
            self.assertNotIn(superseded, table["decisions"])
        d35 = [line for line in plan if line.startswith("| D35 |")]
        accepted = bool(d35) and "proposed" not in d35[0].lower() and "accepted" in d35[0].lower()
        self.assertEqual(table["authority"]["status"], "accepted" if accepted else "proposed")

    def test_golden_l1_allowances(self):
        table = real_table()
        self.assertEqual(allowance_items(table, "L1"), L1_EXPECTED)
        self.assertEqual(len(L1_EXPECTED), 18)

    def test_golden_r3_targets_and_cloud_decision(self):
        table = real_table()
        r3 = {(e["item"], e.get("part")): e["decision_id"] for e in table["deferrals"] if e["target_release"] == "R3"}
        self.assertEqual(set(r3), {("G6", None), ("S10", None), ("S11", None), ("S16", "cloud"), ("S17", "cloud"),
                                   ("G8", "r3_integrations"), ("G9", "r3_multimodal"), ("G11", "hosted_service")})
        for key in (("G6", None), ("S10", None), ("S11", None), ("S16", "cloud"), ("S17", "cloud"), ("G11", "hosted_service")):
            self.assertEqual(r3[key], "D08", key)
        roadmap = read("docs/ROADMAP.md")
        line = next(x for x in roadmap.splitlines() if "1.0 scope exceptions" in x)
        for scenario in ("S10", "S11", "S16", "S17"):
            self.assertIn(scenario, line)

    def test_u5_allowances_only_target_r3_and_g2_closes_at_u1(self):
        table = real_table()
        u5 = [e for e in table["deferrals"] if "U5" in e["scopes"]]
        self.assertTrue(u5)
        self.assertEqual({e["target_release"] for e in u5}, {"R3"})
        g2 = [e for e in table["deferrals"] if e["item"] == "G2"]
        self.assertEqual([e["target_release"] for e in g2], ["U1"])
        self.assertIn("G2 closes at U1", read("docs/ROADMAP.md"))

    def test_never_deferrable_contains_required_items(self):
        self.assertLessEqual(NEVER, set(real_table()["never_deferrable"]))

    def test_canonical_digest_ignores_line_endings_and_key_order(self):
        table = real_table()
        text = json.dumps(table, indent=2, ensure_ascii=False)
        lf, crlf = json.loads(text), json.loads(text.replace("\n", "\r\n"))
        self.assertEqual(contract.canonical_digest(lf), contract.canonical_digest(crlf))
        reordered = {k: table[k] for k in reversed(list(table))}
        self.assertEqual(contract.canonical_digest(reordered), contract.canonical_digest(table))
        changed = copy.deepcopy(table)
        changed["disclosed_scope"] = "U1"
        self.assertNotEqual(contract.canonical_digest(changed), contract.canonical_digest(table))

    def test_required_evidence_is_pinned_per_scope(self):
        table = real_table()
        five = {"independent_review", "security_review", "end_to_end", "device_performance", "live_providers"}
        full = five | {"battery", "cloud_offline_sync"}
        self.assertEqual(len(full), 7)
        self.assertEqual(full, set(contract.EVIDENCE))
        required = table["required_evidence"]
        for scope in ("1.0", "R3"):
            self.assertEqual(set(required[scope]), full, scope)
        for scope in ("L1", "U1", "U2", "U3", "U4"):
            self.assertEqual(set(required[scope]), five, scope)
        self.assertEqual(set(required["U5"]), five | {"battery"})

    def test_item_evidence_is_pinned_for_every_never_deferrable_item(self):
        table = real_table()
        self.assertEqual(set(table["never_deferrable"]), set(NEVER_EVIDENCE))
        for item, expected in NEVER_EVIDENCE.items():
            actual = table["items"][item]["evidence"]
            self.assertEqual(len(actual), len(set(actual)), item)
            self.assertEqual(set(actual), expected, item)

    def test_bad_required_evidence_types_raise_value_error(self):
        for scope in ("L1", "1.0", "R3"):
            for bad in (5, None, "end_to_end", [1], [], ["end_to_end", "end_to_end"], ["bogus"]):
                table = real_table()
                table["required_evidence"][scope] = bad
                with self.assertRaises(ValueError, msg=(scope, bad)):
                    contract.validate_scope_table(table)

    def test_full_scope_must_require_all_seven_categories(self):
        for scope in ("1.0", "R3"):
            for dropped in sorted(contract.EVIDENCE):
                table = real_table()
                table["required_evidence"][scope].remove(dropped)
                with self.assertRaises(ValueError, msg=(scope, dropped)):
                    contract.validate_scope_table(table)

    def test_disclosed_scope_check_is_skipped_for_full_scopes_by_design(self):
        # Full scopes carry no deferrals, so validate_gate checks disclosed_scope only for limited scopes.
        table = accepted_table()
        record = make_record(table, "1.0")
        contract.validate_gate(record, COMMIT, TAG, table)
        self.assertNotEqual(record["release_scope"], table["disclosed_scope"])

    def test_disclosures_are_in_app_and_on_the_store_listing(self):
        table = real_table()
        scope = table["disclosed_scope"]
        keys = {key for e in table["deferrals"] if scope in e["scopes"] for key in e["disclosures"]}
        source = read("apps/android/app/src/main/java/io/wingman/app/ui/SettingsScreen.kt")
        dialog = source[source.index("fun KnownLimitationsDialog"):]
        listing = read("docs/launch/PLAY_STORE_LISTING.md")
        blocks = [part.split("```")[0] for part in listing.split("```text")[1:]]
        store = {"en": blocks[2], "hi": blocks[5]}
        files = {"en": strings("apps/android/app/src/main/res/values/strings.xml"),
                 "hi": strings("apps/android/app/src/main/res/values-hi/strings.xml")}
        for key in keys:
            self.assertIn("R.string." + key, dialog, key)
            spec = table["disclosures"][key]
            for language in ("en", "hi"):
                text = files[language].get(key, "")
                self.assertTrue(text.strip(), f"{key} missing in {language}")
                for release in spec["releases"]:
                    self.assertIn(release, text, f"{key} lacks {release} in {language}")
                self.assertIn(spec["store_terms"][language], store[language], f"{key} store term in {language}")
        for entry in table["deferrals"]:
            if scope in entry["scopes"]:
                labels = {r for k in entry["disclosures"] for r in table["disclosures"][k]["releases"]}
                self.assertIn(entry["target_release"], labels, entry["item"])


if __name__ == "__main__":
    unittest.main()
