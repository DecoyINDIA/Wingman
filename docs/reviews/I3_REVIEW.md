# Step 2 Stream A (I3: migration runner & backup lifecycle) review

Date: 2026-12-08. Verdict: **APPROVED** (same-model-family independent review; B06 different-model-family review pending).

## Reviewer & scope

- **Reviewer model:** `Gemini 4 Hydrogen (XHigh)` (separate reviewer agent in the Step 2 swarm; no separate external model family was available in this runtime, so this does not satisfy the B06 different-family requirement).
- **Reviewed worktree / commits:** branch `step2-i3-migration-runner`. Initial submission `366fa9676a0533e444b830b45fb4240d4b25c77a` was approved with two hardening follow-ups (#20); both were implemented and verified on `c529e1aafe68488d05d3a9108e00c7fc4ba3db9a`.
- **Scope / boundaries:** Only `crates/wingman-core/src/{migrate.rs,store.rs}`, `crates/wingman-core/tests/fixtures/v1.sqlite`, and `crates/wingman-core/tests/migrate.rs` changed. `#![forbid(unsafe_code)]` was preserved; `Cargo.toml`, `Cargo.lock`, `brief.rs`, `tasks.rs`, `schedule.rs`, `models.rs`, `crates/wingman-ffi/`, `apps/android/`, `docs/EXECUTION_LEDGER.md`, and `releases/evidence_map.json` were untouched. `git diff --check main..HEAD` passed.

## Verified requirements & hardening disposition

1. **Ordered step runner & refusals (`migrate.rs`):**
   - `MigrationStep { version, sql }` (`MIGRATIONS` = `[001.sql]`, `SCHEMA_VERSION = 1`), one `TransactionBehavior::Immediate` (`BEGIN IMMEDIATE`) transaction per step, `_wingman_migrations (version, sha256, applied_at)` checksum table with CRLF/LF normalization.
   - Refuses `user_version > target_version` and recorded `_wingman_migrations` version `> target_version` with `CoreError::NewerSchema`; refuses checksum mismatches; safely adopts pre-runner `v1.sqlite` (`user_version = 0` or `1`).
2. **Pre-migration backup & hardening (`c529e1a`):**
   - `VACUUM INTO ?1` creates a backup before applying pending migrations (`Engine::open_with_backup_dir` / `Engine::open_with_config`, defaulting to `<db_parent>/.wingman-backups`).
   - Added `MigrationConfig.available_free_bytes: Option<u64>` (so Android can supply `StatFs.availableBytes` later without spawning `df`) and made `check_free_space` fail closed (`CoreError::Invalid`) when `available_free_bytes` is `None` and `probe(target)` returns `Ok(None)`.
   - Added `PRAGMA wal_checkpoint(TRUNCATE);` on file-backed databases after migrations complete and before `verify_integrity` (`integrity_check == ["ok"]`, `foreign_key_check` empty), `verify_reopen`, and backup file deletion.
   - Interrupted step transactions roll back cleanly and preserve a verified, restorable backup.
3. **Closed `v1.sqlite` fixture & tests (`tests/migrate.rs`):**
   - `crates/wingman-core/tests/fixtures/v1.sqlite` (159,744 bytes, SHA-256 `8b083fbf444fbfd120d995d4006715dcd5244b60a2d315d9b2bea70f8cf31cb6`, `user_version = 1`, `integrity_check = ok`) matches `001.sql` schema, contains synthetic non-secret rows only, and is copied to `tempdir` before any native open (fixture SHA-256 unchanged after tests).
   - Verified tests: `v1_to_v2_export_hash_equality`, `prerunner_v1_with_zero_user_version_upgrades_without_data_loss`, `interrupted_migration_rolls_back_and_preserves_verified_backup`, `multistep_migration_commits_per_step_and_preserves_backup_on_later_failure`, `newer_schema_and_checksum_mismatch_refusals`, `low_disk_refusal_aborts_before_backup_or_modification` (covering `available_free_bytes: Some(1024)`, `Some(10 * 1024 * 1024)`, and `unknown_free_space`), `delete_migrate_canary_scan` (verifying automatic runner WAL truncation and zero resurrected deleted strings in raw bytes and `export()`), and `android_must_not_open_core_file`.

## Checks reproduced by reviewer (`c529e1a`)

Environment: Windows 11 host, `rustc 1.100.1`, inside `swarm-i3-migration-runner-5b945088`:

- `cargo fmt --all -- --check`: passed (exit 0).
- `cargo clippy --locked -p wingman-core -p wingman-providers -p wingman-ffi --all-targets -- -D warnings`: passed (exit 0).
- `cargo check --locked --workspace --benches`: passed (exit 0; pre-existing `services/api/src/store.rs:102` Windows `unreachable_patterns` warning only).
- `cargo test --locked --workspace --lib --bins --tests`: passed (exit 0) — 83 passed, 0 failed, 12 ignored (`wingman-core` lib: 9; `brief`: 15; `independent_core`: 7; `migrate`: 8; `state`: 6; `wingman-ffi`: 2; `wingman-providers`: 29; `wingman-service` lib: 7; `postgres.rs`: 12 ignored).
- `python scripts/check-source.py`: passed (exit 0).

## Limitations

- Windows host verification only; Unix/Android `df -k` runtime, Linux CI, 12 ignored PostgreSQL contract tests, Android Gradle/emulator checks, and external-model-family review (B06) were not run.
