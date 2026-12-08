"""Machine checks for the planning tables in docs/SCENARIOS.md (stdlib only).

The tables are a Planned mapping. They are compared against docs/ROADMAP.md,
docs/DOT_PARITY.md and docs/MASTER_PLAN.md, which are only ever read here.
"""
import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DOCS = ROOT / "docs"

SCEN_HEADING = "Release scenarios"
DP_HEADING = "DOT_PARITY DP -> milestone"
SCEN_COLUMNS = ["ID", "Scenario", "Gate", "Milestone", "Required artifact", "Deferral reason"]
DP_COLUMNS = ["ID", "Capability", "Priority", "Milestone", "Deferral reason"]
MILESTONE_RE = re.compile(r"^M(0|1a|1b|[2-9]|1[0-4])$")
DP_COUNT = 41  # DP01-DP33 (I1) plus DP34-DP41 (ADR-006, 2026-12-08)
FORBIDDEN_STATUS_RE = re.compile(r"\b(Implemented|Tested|Independently verified)\b", re.I)


def read(name):
    # splitlines() in parse_table makes CRLF checkouts equivalent to LF.
    return (DOCS / name).read_text(encoding="utf-8")


def split_row(line):
    line = line.strip()
    if line.startswith("|"):
        line = line[1:]
    if line.endswith("|"):
        line = line[:-1]
    return [cell.strip() for cell in line.split("|")]


def parse_table(text, heading):
    """Return (header, rows) for the first table under a heading.

    Rows are dicts keyed by header. The section ends at the next heading of
    the same or a shallower level, so sub-headings do not cut a table off.
    """
    lines = text.splitlines()
    start = None
    depth = 0
    for i, line in enumerate(lines):
        m = re.match(r"^(#+)\s+(.*?)\s*$", line)
        if m and m.group(2) == heading:
            start, depth = i + 1, len(m.group(1))
            break
    if start is None:
        raise ValueError("heading not found: " + heading)
    table = []
    for line in lines[start:]:
        m = re.match(r"^(#+)\s", line)
        if m and len(m.group(1)) <= depth:
            break
        if line.lstrip().startswith("|"):
            table.append(split_row(line))
        elif table:
            break
    if len(table) < 2:
        raise ValueError("no table under heading: " + heading)
    header, body = table[0], table[2:]  # table[1] is the --- separator
    rows = []
    for cells in body:
        if len(cells) != len(header):
            raise ValueError("row has %d cells, expected %d: %r" % (len(cells), len(header), cells))
        rows.append(dict(zip(header, cells)))
    return header, rows


def parse_planning_doc(md):
    scen_header, scen = parse_table(md, SCEN_HEADING)
    dp_header, dp = parse_table(md, DP_HEADING)
    return scen_header, scen, dp_header, dp


def milestone_list(cell):
    cell = cell.strip()
    if cell in ("", "-"):
        return []
    return [part.strip() for part in cell.split(",")]


def expected_ids(prefix, count):
    return ["%s%02d" % (prefix, n) for n in range(1, count + 1)]


def check_ids(rows, expected, label):
    ids = [r["ID"] for r in rows]
    errors = []
    dupes = sorted({i for i in ids if ids.count(i) > 1})
    if dupes:
        errors.append("%s: duplicate IDs %s" % (label, dupes))
    missing = [i for i in expected if i not in ids]
    extra = [i for i in ids if i not in expected]
    if missing:
        errors.append("%s: missing IDs %s" % (label, missing))
    if extra:
        errors.append("%s: unexpected IDs %s" % (label, extra))
    if not dupes and not missing and not extra and ids != expected:
        errors.append("%s: IDs out of order" % label)
    return errors


def check_milestones(rows, known, label):
    errors = []
    for r in rows:
        cell, reason = r["Milestone"].strip(), r["Deferral reason"].strip()
        if cell in ("", "-"):
            if not reason:
                errors.append("%s %s: no milestone and no deferral reason" % (label, r["ID"]))
            continue
        if reason:
            errors.append("%s %s: has both a milestone and a deferral reason" % (label, r["ID"]))
        for ms in milestone_list(cell):
            if not MILESTONE_RE.match(ms):
                errors.append("%s %s: invalid milestone %r" % (label, r["ID"], ms))
            elif ms not in known:
                errors.append("%s %s: milestone %s not in MASTER_PLAN 5.1" % (label, r["ID"], ms))
    return errors


def check_deferrals(dp_rows):
    errors = []
    for r in dp_rows:
        deferred = r["Milestone"].strip() in ("", "-")
        if deferred and r["Priority"] != "P2":
            errors.append("DP %s: %s row must not be deferred" % (r["ID"], r["Priority"]))
        if r["Priority"] in ("P0", "P1") and (deferred or r["Deferral reason"].strip()):
            errors.append("DP %s: %s row needs a milestone and no deferral" % (r["ID"], r["Priority"]))
    return errors


def check_status_words(rows, label):
    errors = []
    for r in rows:
        for column, cell in r.items():
            if FORBIDDEN_STATUS_RE.search(cell):
                errors.append("%s %s (%s): status word above Planned" % (label, r["ID"], column))
    return errors


def validate(md, known, scen_ids, dp_ids):
    """Structural checks (a, b, c, e, f) on a planning document."""
    scen_header, scen, dp_header, dp = parse_planning_doc(md)
    errors = []
    if scen_header != SCEN_COLUMNS:
        errors.append("scenario columns: %r" % scen_header)
    if dp_header != DP_COLUMNS:
        errors.append("DP columns: %r" % dp_header)
    errors += check_ids(scen, scen_ids, "scenario")
    errors += check_ids(dp, dp_ids, "DP")
    errors += check_milestones(scen, known, "scenario")
    errors += check_milestones(dp, known, "DP")
    errors += check_deferrals(dp)
    errors += check_status_words(scen, "scenario") + check_status_words(dp, "DP")
    return errors


def roadmap_scenarios(text):
    _, rows = parse_table(text, "All 23 release scenarios")
    return {"S%02d" % int(r["#"]): r for r in rows}


def parity_rows(text):
    _, caps = parse_table(text, "Reference evidence")
    _, spec = parse_table(text, "Wingman specification")
    return {r["ID"]: r["Capability"] for r in caps}, {r["ID"]: r["Priority"] for r in spec}


def plan_milestones(text):
    _, rows = parse_table(text, "5.1 Overview")
    return {r["ID"] for r in rows}


def check_sources(md, roadmap, capabilities, priorities):
    """Drift checks (d): cells must equal the source documents."""
    _, scen, _, dp = parse_planning_doc(md)
    errors = []
    for r in scen:
        src = roadmap.get(r["ID"])
        if src is None:
            continue
        for column in ("Scenario", "Gate", "Required artifact"):
            if r[column] != src[column]:
                errors.append("scenario %s: %s differs from ROADMAP" % (r["ID"], column))
    for r in dp:
        if r["ID"] in capabilities and r["Capability"] != capabilities[r["ID"]]:
            errors.append("DP %s: Capability differs from DOT_PARITY" % r["ID"])
        if r["ID"] in priorities and r["Priority"] != priorities[r["ID"]]:
            errors.append("DP %s: Priority differs from DOT_PARITY" % r["ID"])
    return errors


def synthetic(scen_rows, dp_rows):
    def table(columns, rows):
        out = ["| " + " | ".join(columns) + " |", "|" + "---|" * len(columns)]
        out += ["| " + " | ".join(r) + " |" for r in rows]
        return "\n".join(out)
    return "\n".join([
        "# Doc", "", "## " + SCEN_HEADING, "", table(SCEN_COLUMNS, scen_rows), "",
        "## " + DP_HEADING, "", table(DP_COLUMNS, dp_rows), "",
    ])


KNOWN = {"M0", "M1a", "M1b"} | {"M%d" % n for n in range(2, 15)}
S1 = ["S01", "Name one", "G1", "M0", "artifact", ""]
S2 = ["S02", "Name two", "G2", "M2, M3", "artifact", ""]
D1 = ["DP01", "Cap one", "P0", "M4", ""]
D2 = ["DP02", "Cap two", "P2", "-", "ROADMAP Additional scope: future capability"]


class RealDocuments(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.md = read("SCENARIOS.md")
        cls.roadmap = roadmap_scenarios(read("ROADMAP.md"))
        cls.capabilities, cls.priorities = parity_rows(read("DOT_PARITY.md"))
        cls.known = plan_milestones(read("MASTER_PLAN.md"))
        _, cls.scen, _, cls.dp = parse_planning_doc(cls.md)

    def test_source_shapes(self):
        self.assertEqual(sorted(self.roadmap), expected_ids("S", 23))
        self.assertEqual(sorted(self.capabilities), expected_ids("DP", DP_COUNT))
        self.assertEqual(sorted(self.priorities), expected_ids("DP", DP_COUNT))
        self.assertEqual(len(self.known), 16)

    def test_a_ids_match_sources(self):
        self.assertEqual([r["ID"] for r in self.scen], expected_ids("S", 23))
        self.assertEqual([r["ID"] for r in self.scen], sorted(self.roadmap))
        self.assertEqual([r["ID"] for r in self.dp], expected_ids("DP", DP_COUNT))
        self.assertEqual([r["ID"] for r in self.dp], sorted(self.priorities))

    def test_structure_has_no_errors(self):
        self.assertEqual(validate(self.md, self.known, expected_ids("S", 23), expected_ids("DP", DP_COUNT)), [])

    def test_d_no_drift_from_sources(self):
        self.assertEqual(check_sources(self.md, self.roadmap, self.capabilities, self.priorities), [])

    def test_c_only_p2_deferred_with_roadmap_reason(self):
        deferred = [r["ID"] for r in self.dp if r["Milestone"] == "-"]
        self.assertEqual(deferred, ["DP24", "DP25"])
        for r in self.dp:
            if r["ID"] in deferred:
                self.assertEqual(r["Priority"], "P2")
                self.assertIn("Additional scope", r["Deferral reason"])
            elif r["Priority"] in ("P0", "P1"):
                self.assertEqual(r["Deferral reason"], "")

    def test_e_milestones_exist_in_master_plan(self):
        for r in self.scen + self.dp:
            for ms in milestone_list(r["Milestone"]):
                self.assertIn(ms, self.known, r["ID"])

    def test_planned_status_preamble(self):
        self.assertIn("Planned mapping; no scenario or DP row is advanced by I1", self.md)

    def test_parser_tolerates_crlf(self):
        crlf = self.md.replace("\r\n", "\n").replace("\n", "\r\n")
        self.assertEqual(parse_planning_doc(crlf), parse_planning_doc(self.md))
        self.assertEqual(validate(crlf, self.known, expected_ids("S", 23), expected_ids("DP", DP_COUNT)), [])


class FailurePaths(unittest.TestCase):
    def run_validate(self, scen, dp):
        return validate(synthetic(scen, dp), KNOWN, ["S01", "S02"], ["DP01", "DP02"])

    def test_valid_synthetic_document_passes(self):
        self.assertEqual(self.run_validate([S1, S2], [D1, D2]), [])

    def test_missing_row(self):
        errors = self.run_validate([S1], [D1, D2])
        self.assertTrue(any("missing IDs ['S02']" in e for e in errors), errors)

    def test_duplicate_id(self):
        errors = self.run_validate([S1, S1], [D1, D2])
        self.assertTrue(any("duplicate IDs ['S01']" in e for e in errors), errors)

    def test_out_of_order(self):
        errors = self.run_validate([S2, S1], [D1, D2])
        self.assertTrue(any("out of order" in e for e in errors), errors)

    def test_blank_milestone_without_reason(self):
        blank = ["S02", "Name two", "G2", "", "artifact", ""]
        errors = self.run_validate([S1, blank], [D1, D2])
        self.assertTrue(any("S02" in e and "no deferral reason" in e for e in errors), errors)

    def test_p0_row_deferred(self):
        deferred = ["DP01", "Cap one", "P0", "-", "because"]
        errors = self.run_validate([S1, S2], [deferred, D2])
        self.assertTrue(any("DP01" in e and "must not be deferred" in e for e in errors), errors)

    def test_p0_row_with_milestone_and_reason(self):
        both = ["DP01", "Cap one", "P0", "M4", "because"]
        errors = self.run_validate([S1, S2], [both, D2])
        self.assertTrue(any("DP01" in e for e in errors), errors)

    def test_unknown_milestone_m15(self):
        bad = ["DP01", "Cap one", "P0", "M15", ""]
        errors = self.run_validate([S1, S2], [bad, D2])
        self.assertTrue(any("DP01" in e and "'M15'" in e for e in errors), errors)

    def test_milestone_missing_from_master_plan_table(self):
        errors = validate(synthetic([S1, S2], [D1, D2]), KNOWN - {"M3"}, ["S01", "S02"], ["DP01", "DP02"])
        self.assertTrue(any("M3 not in MASTER_PLAN" in e for e in errors), errors)

    def test_status_word_above_planned(self):
        tested = ["S01", "Name one", "G1", "M0", "Tested on device", ""]
        errors = self.run_validate([tested, S2], [D1, D2])
        self.assertTrue(any("status word" in e for e in errors), errors)

    def test_drift_from_source_is_reported(self):
        roadmap = {"S01": {"Scenario": "Other", "Gate": "G1", "Required artifact": "artifact"}}
        errors = check_sources(synthetic([S1, S2], [D1, D2]), roadmap, {"DP01": "Cap X"}, {"DP01": "P1"})
        self.assertEqual(len(errors), 3, errors)


if __name__ == "__main__":
    unittest.main()
