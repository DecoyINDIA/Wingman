import copy
import importlib.util
import json
import re
from pathlib import Path, PurePosixPath
import unittest

ROOT = Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location("contract", ROOT / "scripts/release_contract.py")
contract = importlib.util.module_from_spec(spec)
spec.loader.exec_module(contract)

BASELINE = "e70fc79e1f9601578f6c17a4fa45c9700c3455a7"
ORDER = ("faaf32e", "da7fe6b", "be40ede", "6194f3c")
FAILED_RUN = 46660281884
SHA = re.compile(r"[0-9a-f]{40}")


def validate_delta(gate, root=ROOT):
    delta = gate["post_g1_delta"]
    if delta["baseline_commit"] != BASELINE or not SHA.fullmatch(delta["baseline_commit"]):
        raise ValueError("baseline_commit")
    commits = delta["commits"]
    if len(commits) != len(ORDER):
        raise ValueError("commit count")
    runs = []
    for entry, prefix in zip(commits, ORDER):
        if not SHA.fullmatch(entry["commit"]) or not entry["commit"].startswith(prefix):
            raise ValueError("commit sha/order")
        run = entry["ci_run"]
        if type(run) is not int or entry["conclusion"] not in {"success", "failure"}:
            raise ValueError("run record")
        runs.append(run)
        if (entry["conclusion"] == "failure") != (run == FAILED_RUN):
            raise ValueError("failure run")
    if len(set(runs)) != len(runs) or FAILED_RUN not in runs:
        raise ValueError("run ids")
    review = delta["review"]
    report = review["report"]
    parts = PurePosixPath(report).parts
    if "\\" in report or PurePosixPath(report).is_absolute() or ".." in parts or parts[:2] != ("docs", "reviews"):
        raise ValueError("report path")
    if review["status"] == "passed":
        if not (root / report).is_file():
            raise ValueError("report missing")
    elif gate["source_commit"] != delta["baseline_commit"]:
        raise ValueError("source_commit moved before review passed")


class PostG1DeltaTests(unittest.TestCase):
    def setUp(self):
        self.gate = json.loads((ROOT / "releases/gates.json").read_text())

    def test_real_file_is_valid_and_pending(self):
        validate_delta(self.gate)
        delta = self.gate["post_g1_delta"]
        self.assertEqual(self.gate["source_commit"], delta["baseline_commit"])
        self.assertEqual(self.gate["source_commit"], BASELINE)
        self.assertEqual(delta["review"]["status"], "pending")
        self.assertEqual(delta["review"]["blocked_by"], "B06")

    def test_failure_run_is_recorded(self):
        failed = [c for c in self.gate["post_g1_delta"]["commits"] if c["conclusion"] == "failure"]
        self.assertEqual([c["ci_run"] for c in failed], [FAILED_RUN])

    def test_production_still_rejected(self):
        self.assertIs(self.gate["production_ready"], False)
        with self.assertRaises(ValueError):
            contract.validate_gate(self.gate, "a" * 40, "v1.0.0")

    def test_synthetic_mutations_fail(self):
        def mutate(fn):
            gate = copy.deepcopy(self.gate)
            fn(gate)
            with self.assertRaises((ValueError, KeyError)):
                validate_delta(gate)
        d = lambda g: g["post_g1_delta"]
        mutate(lambda g: g.__setitem__("source_commit", "a" * 40))
        mutate(lambda g: d(g)["commits"][0].__setitem__("commit", "faaf32e"))
        mutate(lambda g: d(g)["commits"][1].__setitem__("ci_run", d(g)["commits"][0]["ci_run"]))
        mutate(lambda g: d(g)["commits"][2].update(ci_run=1, conclusion="success"))
        mutate(lambda g: d(g)["commits"].pop(2))
        mutate(lambda g: d(g)["review"].__setitem__("report", "../docs/reviews/x.md"))
        mutate(lambda g: d(g)["review"].__setitem__("report", "docs/reviews/../x.md"))
        mutate(lambda g: d(g)["review"].__setitem__("status", "passed"))  # report absent


if __name__ == "__main__":
    unittest.main()
