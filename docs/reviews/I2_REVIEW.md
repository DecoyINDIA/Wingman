# Step 1 Stream A (I2: store.rs split) review

Date: 2026-12-08. Verdict: **APPROVED** (same-model-family independent review; B06 different-model-family review pending).

## Reviewer & scope

- **Reviewer model:** `Gemini 4 Hydrogen (XHigh)` (separate reviewer agent in the Step 1 swarm; no separate external model family was available in this runtime, so this does not satisfy the B06 different-family requirement).
- **Reviewed worktree / commit:** branch `step1-i2-store-split`, commit `2320cb0210baca86b7582796ef709f241734ff77`, parent `c12897065264c1661f33c958f1f8cd5904e0067d` (`main`).
- **Scope / boundaries:** Only `crates/wingman-core/src/{lib.rs,store.rs,migrate.rs,memory.rs,conversation.rs,context.rs,export.rs}` changed. `tasks.rs`, `schedule.rs`, `models.rs`, `policy.rs`, `crates/wingman-ffi/`, `docs/EXECUTION_LEDGER.md`, and `releases/evidence_map.json` had zero diff. `git diff --check main..HEAD` passed.
- **API & behavior parity:** `wingman_core::Engine`, `wingman_core::store::{Engine, decode}`, and `#![forbid(unsafe_code)]` were preserved, and `lib.rs` exports the five new modules (`context`, `conversation`, `export`, `memory`, `migrate`). Token-level and string-literal comparisons across all 23 `Engine` methods and `migrate()` vs. `main` showed zero behavior change. `export::tests::export_is_byte_and_sha256_identical_to_presplit_format` matched `main`'s `Engine::export` logic and asserted SHA-256 `6224e958b8918cf9e9bc2a487eea6b9a393d998eff3de3d1ee503829d9ca7e91` over a synthetic fixture covering all exported sections.

## Checks reproduced by reviewer

Environment: Windows 11 host, `rustc 1.100.1`, inside the isolated I2 worktree:

- `cargo fmt --all -- --check`: passed (exit 0).
- `cargo clippy --locked -p wingman-core -p wingman-providers -p wingman-ffi --all-targets -- -D warnings`: passed (exit 0).
- `cargo clippy --locked --workspace --all-targets -- -D warnings`: exited 101 solely on the pre-existing Windows-only `unreachable_patterns` warning at `services/api/src/store.rs:102:17` (recorded in `docs/KNOWN_LIMITATIONS.md`).
- `cargo check --locked --workspace --benches`: passed (exit 0).
- `cargo test --locked --workspace --lib --bins --tests`: passed (exit 0) — 58 passed, 0 failed, 12 ignored (`wingman-core` lib: 7; `independent_core`: 7; `state`: 6; `wingman-ffi`: 2; `wingman-providers`: 29; `wingman-service` lib: 7; `postgres.rs`: 12 ignored).
- `python scripts/check-source.py`: passed (exit 0).

## Integration follow-up & limitations

- **Integration note (non-blocking at review):** Merging Stream B (E1 core) adds `brief_enabled`, `brief_time_minutes`, and `language` to `Settings`, which changes `Engine::export()` output. During integration on `main`, `export::tests::export_is_byte_and_sha256_identical_to_presplit_format` was updated to assert both the new deterministic Step 1 export SHA-256 (`98ab91b3a3ddb0441f6d081b6f5952ebcdd9ee6f37c844a5861107e5d27f59b4`) and byte/SHA-256 parity with `PRESPLIT_EXPORT_SHA256` (`6224e958b8918cf9e9bc2a487eea6b9a393d998eff3de3d1ee503829d9ca7e91`) when those three `Settings` fields are stripped. `releases/evidence_map.json` (`rust-workspace-tests`) was also updated to `Implemented` with the new covered digest pending CI.
- **Limitations:** Windows host verification only; Linux CI, 12 ignored PostgreSQL contract tests, Android checks, and external-model-family review (B06) were not run.
