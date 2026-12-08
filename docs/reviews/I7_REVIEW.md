# Step 3 Stream A (I7: sensitive-pattern detector and Free AI Ladder router) review

Date: 2026-12-08. Verdict: **APPROVED** (same-model-family independent review; B06 different-model-family review pending).

## Reviewer & scope

- **Reviewer model:** `Gemini 4 Hydrogen (XHigh)` (separate reviewer agent in the Step 3 swarm; no separate external model family was available in this runtime, so this does not satisfy the B06 different-family requirement).
- **Reviewed worktree / commits:** branch `step3-i7-sensitive-router`. Initial submission `deb3fbbba1a7754b38ce0b223d5928d3cc52f961` received 5 adversarial audit findings (#38); all 5 were fixed and verified on `5436551acee0c6392d318debd9b8a4744c104091`.
- **Scope / boundaries:** `crates/wingman-core/src/{sensitive.rs,router.rs,models.rs,lib.rs,export.rs}` and `crates/wingman-core/tests/sensitive_router.rs`. `schedule.rs`, `tasks.rs`, `brief.rs`, `migrate.rs`, `store.rs`, `crates/wingman-ffi/`, `apps/android/`, `docs/EXECUTION_LEDGER.md`, `releases/evidence_map.json`, `Cargo.toml`, and `Cargo.lock` had zero diff. `#![forbid(unsafe_code)]` preserved; `git diff --check main..HEAD` passed.

## Adversarial audit findings and resolution

Initial adversarial audit of `deb3fbbba1a7754b38ce0b223d5928d3cc52f961` identified 5 bypass/leak issues, all resolved in `5436551acee0c6392d318debd9b8a4744c104091`:

| Severity | Finding | Resolution verified |
|---|---|---|
| Blocking | `is_devanagari_char` included Devanagari punctuation (`।`, `॥`, `॰`), breaking PAN, IFSC, and OTP/UPI PIN word boundaries in sentences ending or split with `।` (e.g., `"मेरा पैन ABCDE1234F।"`). | Excluded `।`, `॥`, `॰` from `is_devanagari_char` / `is_word_char` and added `।`/`॥` as clause breaks in `sensitive.rs`. |
| Blocking | `is_currency_amount` checked `ends_with("rs")` / `ends_with("inr")` without word boundaries, treating `"OTP numbers 482910"` / `"OTP chars 482910"` / `"UPI PIN letters 4321"` as currency amounts and skipping redaction. | Enforced word boundaries on currency tokens (`rs.`, `rs`, `inr`, `rupee`, `rupees`, `रुपये`, `रुपए`) while preserving `Rs. N` across `.` so `"Pay Rs. 1500 using UPI PIN 4321"` only redacts the PIN. |
| Blocking | `has_phone_cue` suppressed explicit bank account cues (`"Call me about bank account 91827364550 IFSC SBIN0001234"`) before checking explicit bank cues or IFSC proximity. | Updated `is_bank_account_candidate` to evaluate explicit bank cues ahead of earlier generic phone words unless a phone cue sits immediately before the digits. |
| Blocking | `extract_digit_runs` and `find_phrase_positions` only merged single space/hyphen and rejected letter-glued spans (`"2345  6789  0123"`, NBSP, `"4532 - 0151 - 1283 - 0366"`, dot-grouped cards, `"aadhaar..."`, `"card..."`, `"a/c..."`, `"482910OTP"`). | Extended separator handling (multi-space, NBSP, spaced hyphens, dot-grouped 4-digit quads while excluding IPv4/decimals) and cue-glued digits on either side while rejecting non-cue hex/alnum prefixes (`deadbeef...`). |
| Blocking | `SelectedRoute` derived `Debug`, exposing unredacted `local_prompt` (`input.user_message`) via `{outcome:?}` on `Rung1` / `SensitiveKeptLocal` routes. | Implemented custom `fmt::Debug` on `SelectedRoute` in `router.rs` redacting `local_prompt` as `Some("[REDACTED]")`. |

All 5 cases plus regression assertions are covered by `adversarial_bypasses_danda_currency_phone_whitespace_dots_glued_and_debug_redaction` in `crates/wingman-core/tests/sensitive_router.rs`.

## Verified requirements & checks reproduced by reviewer (`5436551`)

- **Detector (`sensitive.rs`):** Aadhaar (Verhoeff), PAN, card numbers (Luhn), bank account + IFSC, OTP phrasing (EN/HI/Hinglish), UPI PIN phrasing (EN/HI/Hinglish); typed placeholders `[AADHAAR]`, `[PAN]`, `[CARD]`, `[BANK_ACCOUNT]`, `[IFSC]`, `[OTP]`, `[UPI_PIN]`; zero raw matched spans in notices, errors, or `Debug` output.
- **Router (`router.rs`, `models.rs`, `export.rs`):** Rung 0 local fast path, `keep_sensitive_local` -> Rung 1 or `KeepLocalUnavailable` refusal (never remote), user route order, explicit OpenRouter daily limit state with zero silent fallback, priced/unknown-price denial, `Settings` serde defaults + `export.rs` determinism update, and mock HTTP transport canary check.

Environment: Windows 11 host, `rustc 1.100.1`, inside `swarm-i7-sensitive-router-8f252e78`:

- `cargo fmt --all -- --check`: passed (exit 0).
- `cargo clippy --locked -p wingman-core -p wingman-providers -p wingman-ffi --all-targets -- -D warnings`: passed (exit 0).
- `cargo test --locked --workspace --lib --bins --tests`: passed (exit 0) — 98 passed, 0 failed, 12 ignored (`wingman-core` lib: 11; `brief`: 15; `independent_core`: 7; `migrate`: 8; `sensitive_router`: 11; `state`: 6; `wingman-ffi`: 4; `wingman-providers`: 29; `wingman-service` lib: 7; `postgres.rs`: 12 ignored).
- `python scripts/check-source.py`: passed (exit 0).

## Limitations

- Windows host verification only; Linux CI, 12 ignored PostgreSQL contract tests, Android builds/emulator tests, and external-model-family review (B06) were not run. Full workspace clippy fails on Windows only on pre-existing `services/api/src/store.rs:102` (`unreachable_patterns`, documented in `docs/KNOWN_LIMITATIONS.md`).
