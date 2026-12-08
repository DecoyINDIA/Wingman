# Step 1 Stream B (E1: daily brief v0 core) review

Date: 2026-12-08. Verdict: **APPROVED** (same-model-family independent review; B06 different-model-family review pending).

## Reviewer & scope

- **Reviewer model:** `Gemini 4 Hydrogen (XHigh)` (separate reviewer agent in the Step 1 swarm; no separate external model family was available in this runtime, so this does not satisfy the B06 different-model requirement).
- **Reviewed worktree / commits:** branch `step1-e1-brief-core`. Initial submission `20d94c9883880563eac4edda74ef2c90cb3c46cc` received 3 blocking findings; all 3 were fixed and verified on `da05958b9d04dec2a489cb90fa6d33ffbb0584b4`.
- **Scope / boundaries:** Only `crates/wingman-core/src/{lib.rs,models.rs,schedule.rs,tasks.rs,brief.rs}` and `crates/wingman-core/tests/brief.rs` changed. `crates/wingman-core/src/store.rs`, `crates/wingman-ffi/`, `apps/android/`, `docs/EXECUTION_LEDGER.md`, and `releases/evidence_map.json` had zero diff. `git diff --check main..HEAD` passed.

## Findings and resolution

Initial review of `20d94c9883880563eac4edda74ef2c90cb3c46cc` identified 3 edge-case issues, all fixed in `da05958b9d04dec2a489cb90fa6d33ffbb0584b4`:

| Severity | Finding | Resolution verified |
|---|---|---|
| Blocking | Unacknowledged prior brief notifications were not excluded in `collect_notifications` (`brief.rs`), letting Day 1's unacknowledged brief trigger non-empty Day 2 briefs on otherwise empty days. | Excluded `json_extract(t.body, '$.action') != 'brief'` in `collect_notifications`; added regression test `unacknowledged_prior_brief_does_not_trigger_empty_next_day_brief`. |
| Blocking | `finish_brief` (`tasks.rs`) did not guard `!settings.brief_enabled` if settings changed without `sync_brief_task`, and `sync_brief_task` (`brief.rs`) cancelled active `"running"` / `"retrying"` leases on restart instead of allowing `claim_due` recovery. | `finish_brief` now checks `!settings.brief_enabled`, cancels the brief task, and records `result = NULL, eligible = 0, reason = 'disabled'`; `sync_brief_task` preserves matching `"scheduled" \| "running" \| "retrying"` tasks; regression tests added/updated. |
| Blocking | `claim_due` (`tasks.rs`) did not update `task.updated_at = at` on retry exhaustion (`attempts >= 3` -> `"failed"`), allowing briefs to miss failed tasks whose original `updated_at <= last_brief_at`. | Set `task.updated_at = at` on retry exhaustion; added regression test `claim_due_retry_exhaustion_updates_timestamp_and_surfaces_in_brief`. |

## Verified requirements & checks reproduced by reviewer

- Deterministic offline composition (`brief.rs`, no network or model dependencies) from today's reminders, unacknowledged/blocked notifications, paused/failed tasks, and completed work since the last brief, in English, Hindi, and Hinglish (with clean English fallback).
- `Settings` serde backward compatibility (`brief_enabled = false`, `brief_time_minutes = 480`, `language = "en"`).
- `save_task` restricts action to `"reminder" | "brief"` and `execution_authority == "device"`; `finish_brief` stores `NotificationCandidate` JSON in `task_runs.result`.
- All 6 rules plus regression fixes verified across 14 tests in `crates/wingman-core/tests/brief.rs` on `da05958b9d04dec2a489cb90fa6d33ffbb0584b4`.

Environment: Windows 11 host, `rustc 1.100.1`, inside the isolated E1 worktree:

- `cargo fmt --all -- --check`: passed (exit 0).
- `cargo clippy --locked -p wingman-core -p wingman-providers -p wingman-ffi --all-targets -- -D warnings`: passed (exit 0).
- `cargo clippy --locked --workspace --all-targets -- -D warnings`: exited 101 solely on the pre-existing Windows-only `unreachable_patterns` warning at `services/api/src/store.rs:102:17` (`docs/KNOWN_LIMITATIONS.md`).
- `cargo check --locked --workspace --benches`: passed (exit 0).
- `cargo test --locked --workspace --lib --bins --tests`: passed (exit 0) — 71 passed, 0 failed, 12 ignored (`wingman-core` lib: 6; `brief`: 14; `independent_core`: 7; `state`: 6; `wingman-ffi`: 2; `wingman-providers`: 29; `wingman-service` lib: 7; `postgres.rs`: 12 ignored).
- `python scripts/check-source.py`: passed (exit 0).

## Integration follow-up & limitations

- **Integration notes resolved on `main`:**
  1. `store.rs::save_settings` now validates `brief_time_minutes < 1440` directly (rejecting `>= 1440` with `CoreError::Invalid`), with regression coverage added in `crates/wingman-core/tests/brief.rs` (`save_settings_rejects_invalid_brief_time_minutes`).
  2. `export.rs` test `export_is_byte_and_sha256_identical_to_presplit_format` was updated to verify both the deterministic Step 1 export SHA-256 and pre-split parity once E1's `Settings` fields are removed.
  3. `releases/evidence_map.json` (`rust-workspace-tests`) was updated to `Implemented` with the new covered digest pending CI.
- **Limitations:** Windows host verification only; Linux CI, 12 ignored PostgreSQL contract tests, Android checks, and external-model-family review (B06) were not run. `evidence_map.py` and `tests/release` were run by the reviewer on `20d94c9` (showing expected `STALE rust-workspace-tests` and 2 pre-existing Windows CRLF test failures) and re-run on `main` after integration.
