# Step 3 Stream B (I4: Hinglish/Hindi reminder grammar, recurrence & evals/schedule-hi) review

Date: 2026-12-08. Verdict: **APPROVED** (same-model-family independent review; B06 different-model-family review pending).

## Reviewer & scope

- **Reviewer model:** `Gemini 4 Hydrogen (XHigh)` (separate reviewer agent in the Step 3 swarm; no separate external model family was available in this runtime, so this does not satisfy the B06 different-family requirement).
- **Reviewed worktree / commits:** branch `step3-i4-schedule-grammar`. Initial submission `98628872e83a0d6695e0865ce0a4c6027669c81c` was approved (#39) with one non-blocking edge-case note (`subah paune 12 baje`); the fix was implemented and approved in delta review #42 on `5ca647171eb4cb76355cd44f6f82b3d7d10b9c5d`.
- **Scope / boundaries:** `crates/wingman-core/src/{schedule.rs,tasks.rs}`, `crates/wingman-core/tests/schedule_hi.rs`, `evals/schedule-hi/README.md`, and `evals/schedule-hi/seed.json`. `lib.rs`, `models.rs`, `store.rs`, `brief.rs`, `migrate.rs`, `crates/wingman-ffi/`, `apps/android/`, `docs/EXECUTION_LEDGER.md`, `releases/evidence_map.json`, `Cargo.toml`, and `Cargo.lock` had zero diff; existing `propose` callers in `wingman-ffi` and `brief` were preserved. `git diff --check main..HEAD` passed.

## Verified requirements & delta fix

1. **Hinglish, Devanagari Hindi & English grammar (`schedule.rs`):**
   - Relative days (`aaj`, `kal`, `parso`, `today`, `tomorrow`, `day after tomorrow`, `आज`, `कल`, `परसों`).
   - Day parts (`subah`, `dopahar`, `shaam`, `raat`, `morning`, `afternoon`, `evening`, `night`, `सुबह`, `दोपहर`, `शाम`, `रात`).
   - Clock idioms (`N baje`, `saade N`, `paune N`, `sava N`, `dedh`, `dhai`, `bajkar`, `N:MM`, `N am/pm`, Devanagari equivalents, Devanagari digits `०`–`९`, and Hindi/Hinglish number words).
   - **Delta fix (`5ca6471`):** `apply_day_part` now permits `2..=12` when `is_paune` is true for `DayPart::Morning`, and `resolve_clock_with_context` validates `day_part_matches_24h` against the post-`paune` adjusted hour (`"subah paune 12 baje"` -> `11:45`, `"dopahar paune 1 baje"` -> `12:45`, `"raat paune 12 baje"` -> `23:45`, `"raat paune 1 baje"` -> `00:45`, while rejecting `"subah paune 1 baje"` and `"subah 12 baje"` as `ConflictingDayPart`).
2. **Recurrences, termination, serde compatibility & timezones (`schedule.rs`, `tasks.rs`):**
   - Extended `Trigger` with `Weekly`, `MonthlyOnDay` (leap/non-leap month-end clamping), and `EveryNDays`, preserving serde backwards compatibility for `Once` and `Daily`.
   - Implemented `end_at` and `remaining_runs` termination in `tasks.rs` (`advance_and_persist_task`), plus 46-IANA-timezone DST gap/fold coverage.
3. **Ambiguity rule & `evals/schedule-hi` seed (`evals/schedule-hi/seed.json`, `tests/schedule_hi.rs`):**
   - `propose_with_clarification` returns `ScheduleParseOutcome::Clarify { question, .. }` on ambiguous inputs and never guesses (`propose` also refuses ambiguous inputs).
   - `evals/schedule-hi/seed.json` contains 180 unique utterances (87 Hinglish, 51 Hindi, 42 English): **140/140 (100%)** exact structured match on the unambiguous set (exceeding the ≥ 95% bar) and **40/40 (100%)** clarifying questions on the ambiguous set.

## Checks reproduced by reviewer (`5ca6471`)

Environment: Windows 11 host, `rustc 1.100.1`, inside `swarm-i4-schedule-grammar-310303d3`:

- `cargo fmt --all -- --check`: passed (exit 0).
- `cargo clippy --locked -p wingman-core -p wingman-providers -p wingman-ffi --all-targets -- -D warnings`: passed (exit 0).
- `cargo test --locked --workspace --lib --bins --tests`: passed (exit 0) — 91 passed, 0 failed, 12 ignored (`wingman-core` lib: 10; `brief`: 15; `independent_core`: 7; `migrate`: 8; `schedule_hi`: 5; `state`: 6; `wingman-ffi`: 4; `wingman-providers`: 29; `wingman-service` lib: 7; `postgres.rs`: 12 ignored).
- `python scripts/check-source.py`: passed (exit 0).

## Limitations

- Windows host verification only; Linux CI, 12 ignored PostgreSQL contract tests, Android builds/emulator tests, and external-model-family review (B06) were not run. Full workspace clippy fails on Windows only on pre-existing `services/api/src/store.rs:102` (`unreachable_patterns`, documented in `docs/KNOWN_LIMITATIONS.md`).
