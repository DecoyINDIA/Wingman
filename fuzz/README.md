# Wingman Fuzz Targets

Standalone `libfuzzer-sys` crate excluded from the root Cargo workspace so `cargo test --locked --workspace` remains offline-reproducible without `libfuzzer-sys` in the workspace `Cargo.lock`.

## Targets

- `fuzz_ffi_json`: deserialization and endpoint validation across FFI JSON payload structs (`CompanionInput`, `MemoryInput`, `Settings`, `TaskProposal`, `GenerationRequest`, `GatewayConfig`).
- `fuzz_sse`: byte-chunked SSE framing (`SseDecoder`) across UTF-8 boundaries, BOM, CRLF/CR/LF, comments, and frame size bounds.
- `fuzz_schedule`: Hinglish/Hindi/English scheduling parser (`propose`, `propose_with_clarification`, `propose_daily_brief`, `day_key`, `local_day_bounds`, `Trigger::next_after`).
- `fuzz_sensitive`: sensitive-pattern detector and redactor (`detect`, `redact`, `redact_with_language`, `verhoeff_valid`, `luhn_valid`), checking UTF-8 char boundaries, non-overlapping sort invariants, and non-leakage in debug output.

## Running

```sh
# With cargo-fuzz (Linux/macOS nightly):
cargo +nightly fuzz run fuzz_ffi_json
cargo +nightly fuzz run fuzz_sse
cargo +nightly fuzz run fuzz_schedule
cargo +nightly fuzz run fuzz_sensitive
```

Deterministic adversarial and PRNG smoke corpora for all four surfaces also execute on every `cargo test --locked --workspace --lib --bins --tests` run via:
- `crates/wingman-core/tests/fuzz_smoke.rs`
- `crates/wingman-providers/tests/fuzz_smoke.rs`
- `crates/wingman-ffi/tests/fuzz_smoke.rs`
