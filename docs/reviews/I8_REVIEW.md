# Step 4 Stream A (I8: exact-alarm flow, OEM guidance, boot rescheduling, Reminder health & Report a problem) review

Date: 2026-12-08. Verdict: **APPROVED** (same-model-family independent review; B06 different-model-family review pending).

## Reviewer & scope

- **Reviewer model:** `Gemini 4 Hydrogen (XHigh)` (separate reviewer agent in the Step 4 swarm; no separate external model family was available in this runtime, so this does not satisfy the B06 different-family requirement).
- **Reviewed worktree / commits:** branch `step4-i8-reminders-health`. Initial submission `5ab3e70490f08f38a6f78bd5098ac4131b7e6da1` failed `concurrent_first_open_creates_one_usable_database` due to a pre-lock TOCTOU race in `migrate.rs` (#53); fixed and verified on `ffa4b41df9b2c5ebee66d9f009b8c3f8889c2225`.
- **Scope / boundaries:** `crates/wingman-core/{migrations/002.sql,src/migrate.rs,src/tasks.rs,src/brief.rs,tests/migrate.rs,tests/reminders_health.rs}`, `crates/wingman-ffi/src/lib.rs`, `docs/FFI_CONTRACT.md`, and `apps/android` (`AndroidManifest.xml`, `background/{ReminderScheduler.kt,ReminderWorker.kt,BootRescheduleReceiver.kt}`, `core/{NativeCore.kt,Models.kt,CompanionRepository.kt,OemGuidance.kt,DiagnosticsReport.kt}`, `ui/{ReminderHealthScreen.kt,RemindersScreen.kt}`, `test/.../{BoundaryContractTest.kt,ReminderHealthAndDiagnosticsTest.kt}`, `androidTest/.../ReminderDeliverySuiteTest.kt`). Zero diff on `WelcomeScreen.kt`, `SettingsScreen.kt`, `MainActivity.kt`, `WingmanViewModel.kt`, `res/values/`, `wingman-providers/`, `v1.sqlite`, `EXECUTION_LEDGER.md`, and `evidence_map.json`. `git diff --check main..HEAD` passed.

## Finding and resolution (#53 -> `ffa4b41`)

| Severity | Finding | Resolution verified |
|---|---|---|
| Blocking | `migrate.rs` read `user_version`, `_wingman_migrations`, and tables outside any write transaction, causing `concurrent_first_open_creates_one_usable_database` to fail on `SCHEMA_VERSION = 2` with `Invalid("Missing migration checksum record for version 2")`. | Added `inspect_schema_locked` (`TransactionBehavior::Immediate`) and `apply_or_verify_step` (re-reading `locked_version`, `_wingman_migrations`, and checksums inside each step's `Immediate` tx); added `concurrent_v1_to_v2_upgrade_succeeds_without_races` (`tests/migrate.rs`) and stress-verified 20/20 runs of both concurrency tests. |

## Verified requirements & checks reproduced by reviewer (`ffa4b41`)

- **Core migration `002.sql` & diagnostics (`migrate.rs`, `tasks.rs`, `brief.rs`, `wingman-ffi`):**
  - `SCHEMA_VERSION = 2` (`MIGRATIONS = [001.sql, 002.sql]`), clean `v1.sqlite -> v2` migration, `blocked` notification outcome with allowlisted `normalize_blocked_reason`, local-only `lateness_seconds` histogram, and `redacted_diagnostics` canary (zero conversations, memories, or reminder text).
  - FFI `schema_version: 2`, `nativeRecordNotificationOutcome`, `nativeReminderHealth`, and `nativeRedactedDiagnostics` verified with panic containment and redacted errors; `docs/FFI_CONTRACT.md` updated.
- **Android delivery, OEM guidance, Reminder health & Report a problem:**
  - `AndroidManifest.xml` declares `SCHEDULE_EXACT_ALARM`, `RECEIVE_BOOT_COMPLETED`, and `BootRescheduleReceiver` (`BOOT_COMPLETED`, `LOCKED_BOOT_COMPLETED`, `TIME_SET`, `TIMEZONE_CHANGED`, `ACTION_SCHEDULE_EXACT_ALARM_PERMISSION_STATE_CHANGED`).
  - `ExactAlarmScheduler` uses `AlarmManager` when `canScheduleExactAlarms()` is true and falls back honestly to WorkManager (`"may be late"` banner) when denied; no polling loop and duplicate-safe occurrence IDs.
  - `OemGuidance` covers `vivo`/`iQOO`, `OPPO`/`Realme`/`OnePlus`, `Xiaomi`/`Redmi`/`POCO`, and `Samsung` plus generic fallback with safe `resolveActivity`/`runCatching` deep links.
  - `DiagnosticsReport` builds a redacted text report (canary-tested against conversations/memories/reminder text) exported only via Android share sheet (`ACTION_SEND`) on explicit user tap.
  - `ReminderHealthScreen` & `RemindersScreen` banners implemented; wired into `MainActivity.kt` and `SettingsScreen.kt` on integration.

Environment: Windows 11 host, `rustc 1.100.1`, Microsoft JDK 21, Android SDK 36 (`-PskipNativeBuild=true` + local AAPT2 override), inside `swarm-i8-reminders-health-74a4a2aa`:

- `cargo fmt --all -- --check`: passed (exit 0).
- `cargo clippy --locked -p wingman-core -p wingman-providers -p wingman-ffi --all-targets -- -D warnings`: passed (exit 0).
- `cargo test --locked --workspace --lib --bins --tests`: passed (exit 0) — 108 passed, 0 failed, 12 ignored (`wingman-core` lib: 12; `brief`: 15; `independent_core`: 7; `migrate`: 9; `reminders_health`: 2; `schedule_hi`: 5; `sensitive_router`: 11; `state`: 6; `wingman-ffi`: 5; `wingman-providers`: 29; `wingman-service` lib: 7; `postgres.rs`: 12 ignored).
- 20x stress loop (`concurrent_first_open_creates_one_usable_database` and `concurrent_v1_to_v2_upgrade_succeeds_without_races`): 20/20 passed (exit 0).
- `gradlew.bat :app:testDebugUnitTest --rerun-tasks -PskipNativeBuild=true -Pandroid.aapt2FromMavenOverride=C:/Android/build-tools/36.0.0/aapt2.exe`: 20 passed, 0 failed (`BoundaryContractTest`: 9; `ReminderHealthAndDiagnosticsTest`: 6; `WingmanBriefControllerTest`: 5); `:app:lintDebug` (0 errors) and `:app:compileDebugAndroidTestKotlin` passed.
- `python scripts/check-source.py`: passed (exit 0).

## Limitations

- Windows host verification only; native `.so` build/verification (`-PskipNativeBuild=true`), live API 26/30/34/36 emulator execution of `ReminderDeliverySuiteTest` / `ReminderWorkManagerTest`, Linux CI, 12 ignored PostgreSQL tests, and external-model-family review (B06) were not run.
