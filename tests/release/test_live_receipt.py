import copy
import importlib.util
import json
from pathlib import Path
import unittest

ROOT = Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location("check_live_receipt", ROOT / "scripts/check-live-receipt.py")
receipt_check = importlib.util.module_from_spec(spec)
spec.loader.exec_module(receipt_check)

GOOD = {"schema": "wingman-live-provider-receipt/1", "provider": "openrouter", "endpoint": "https://openrouter.ai/api/v1",
        "model_id": "vendor/model:free", "pricing": "verified_zero", "free_tier_account": True,
        "latency_ms_first_token": 420, "latency_ms_total": 900,
        "usage": {"input_tokens": 12, "output_tokens": 2, "total_tokens": 14}, "finish_reason": "stop",
        "output_chars": 2, "timestamp_utc": 1_797_000_000, "wingman_version": "0.1.0"}


class LiveReceiptTests(unittest.TestCase):
    def ok(self, value):
        return receipt_check.check(json.dumps(value))

    def bad(self, value):
        with self.assertRaises((ValueError, KeyError, TypeError)):
            receipt_check.check(value if isinstance(value, str) else json.dumps(value))

    def test_good_receipt_passes(self):
        self.assertEqual(self.ok(GOOD)["model_id"], "vendor/model:free")

    def test_extra_or_missing_fields_fail(self):
        extra = dict(GOOD, response_text="ok"); self.bad(extra)
        missing = dict(GOOD); del missing["usage"]; self.bad(missing)
        usage = copy.deepcopy(GOOD); usage["usage"]["prompt"] = 1; self.bad(usage)

    def test_paid_or_unknown_model_fails(self):
        self.bad(dict(GOOD, model_id="vendor/model"))
        self.bad(dict(GOOD, pricing="unknown"))

    def test_secret_shaped_text_fails(self):
        self.bad(dict(GOOD, wingman_version="sk-or-v1-abcdef"))
        self.bad(json.dumps(GOOD) + " Authorization")

    def test_no_output_or_bad_latency_fails(self):
        self.bad(dict(GOOD, output_chars=0))
        self.bad(dict(GOOD, finish_reason=None))
        self.bad(dict(GOOD, latency_ms_first_token=5000))
        self.bad(dict(GOOD, latency_ms_total=True))


if __name__ == "__main__":
    unittest.main()
