#!/usr/bin/env python3
"""Check a B01 live provider receipt: allowlisted fields only, zero-price :free model, no secrets.

Usage: python3 scripts/check-live-receipt.py <receipt.json>
The receipt comes from `cargo run -p wingman-providers --example live_receipt`.
"""
import json
import re
import sys
from pathlib import Path

FIELDS = {"schema", "provider", "endpoint", "model_id", "pricing", "free_tier_account", "latency_ms_first_token",
          "latency_ms_total", "usage", "finish_reason", "output_chars", "timestamp_utc", "wingman_version"}
USAGE = {"input_tokens", "output_tokens", "total_tokens"}
SECRET = re.compile(r"sk-or-|sk-[A-Za-z0-9]{8}|bearer\s|authorization|api[_-]?key", re.IGNORECASE)


def check(text: str) -> dict:
    if len(text.encode()) > 4096:
        raise ValueError("Receipt is larger than an allowlisted receipt can be")
    if SECRET.search(text):
        raise ValueError("Receipt contains a key-shaped or credential-shaped string")
    receipt = json.loads(text)
    if not isinstance(receipt, dict) or set(receipt) != FIELDS:
        raise ValueError("Receipt must have exactly the allowlisted fields")
    if receipt["schema"] != "wingman-live-provider-receipt/1" or receipt["provider"] != "openrouter" \
            or receipt["endpoint"] != "https://openrouter.ai/api/v1":
        raise ValueError("Unexpected receipt schema, provider or endpoint")
    model = receipt["model_id"]
    if not isinstance(model, str) or not model.endswith(":free") or len(model) > 256 or receipt["pricing"] != "verified_zero":
        raise ValueError("Receipt must name a verified zero-price :free model")
    if receipt["finish_reason"] not in {"stop", "length", "content_filter", "other"}:
        raise ValueError("A live receipt needs a finish reason")
    for key in ("latency_ms_total", "output_chars", "timestamp_utc"):
        if not isinstance(receipt[key], int) or isinstance(receipt[key], bool) or receipt[key] < 0:
            raise ValueError(f"{key} must be a non-negative integer")
    if receipt["output_chars"] == 0 or receipt["timestamp_utc"] < 1_767_225_600:
        raise ValueError("Receipt shows no generated output or an implausible timestamp")
    first = receipt["latency_ms_first_token"]
    if not isinstance(first, int) or isinstance(first, bool) or not 0 <= first <= receipt["latency_ms_total"]:
        raise ValueError("First-token latency must be within total latency")
    usage = receipt["usage"]
    if not isinstance(usage, dict) or set(usage) != USAGE or not all(
            v is None or (isinstance(v, int) and not isinstance(v, bool) and v >= 0) for v in usage.values()):
        raise ValueError("Usage must have exactly the allowlisted token counts")
    if receipt["free_tier_account"] not in (True, False, None):
        raise ValueError("free_tier_account must be a boolean or null")
    return receipt


if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit("usage: check-live-receipt.py <receipt.json>")
    result = check(Path(sys.argv[1]).read_text(encoding="utf-8-sig"))
    print(f"Receipt OK: {result['model_id']}, {result['latency_ms_total']} ms, finish {result['finish_reason']}")
