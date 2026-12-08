# Step 2 Stream B (E1: daily brief v0 FFI and Android app) review

Date: 2026-12-08. Verdict: **APPROVED** (same-model-family independent review; B06 different-model-family review pending).

## Reviewer & scope

- **Reviewer model:** `Gemini 4 Hydrogen (XHigh)` (separate reviewer agent in the Step 2 swarm; no separate external model family was available in this runtime, so this does not satisfy the B06 different-family requirement).
- **Reviewed worktree / commits:** branch `step2-e1-brief-app`. Initial submission `55e580ed8fcb639b50ecb249f4d533937deee1f8` received 2 blocking UI/test findings and 1 doc polish item (#25); all 3 were fixed and verified on `d856ddd320cc9b2f9f5ce32dd3d64f6af4afed49`.
- **Scope / boundaries:** `crates/wingman-ffi/src/lib.rs`, `docs/FFI_CONTRACT.md`, `apps/android/app/src/main/java/io/wingman/app/{WingmanApplication.kt,WingmanViewModel.kt,background/ReminderWorker.kt,core/CompanionRepository.kt,core/Models.kt,core/NativeCore.kt,ui/CompanionScreen.kt,ui/RemindersScreen.kt,ui/SettingsScreen.kt}`, JVM unit tests (`WingmanBriefControllerTest.kt`, `BoundaryContractTest.kt`), and instrumentation tests (`NativePersistenceTest.kt`, `BriefUiTest.kt`, `CompanionJourneyTest.kt`). Zero diff on `crates/wingman-core/`, `Cargo.toml`, `Cargo.lock`, `docs/EXECUTION_LEDGER.md`, and `releases/evidence_map.json`. `git diff --check main..HEAD` passed.

## Findings and resolution

Initial review of `55e580ed8fcb639b50ecb249f4d533937deee1f8` identified 3 items, all resolved in `d856ddd320cc9b2f9f5ce32dd3d64f6af4afed49`:

| Severity | Finding | Resolution verified |
|---|---|---|
| Blocking | `CompanionScreen.kt` displayed `snapshot.activeTaskCount` for `"Kept on this phone"` reminders, counting `action == "brief"` tasks even when `RemindersScreen` and upcoming reminders filtered them out. | Added `WingmanState.activeReminderCount` (`WingmanViewModel.kt`) excluding `action == "brief"` and terminal states; `CompanionScreen.kt` uses `state.activeReminderCount`, with unit test coverage in `WingmanBriefControllerTest.kt`. |
| Blocking | `SettingsScreen.kt` used `"Daily brief"` for both `Group("Daily brief")` and `SettingToggle("Daily brief", ...)`, causing `CompanionJourneyTest` (`onNode(hasText("Daily brief"))`) to match 2 nodes whenever both were visible. | Renamed the Settings toggle to `"Enable daily brief"`, made `Group` `internal`, and updated `BriefUiTest.kt` (rendering `Group("Daily brief")` + `DailyBriefSettingsPanel` together) and `CompanionJourneyTest.kt`. |
| Minor | `docs/FFI_CONTRACT.md` line 22 for `nativeRunDue` still mentioned only the local reminder action. | Updated to `"executes only supported local reminder and brief actions"`. |

## Verified requirements & checks reproduced by reviewer (`d856ddd`)

- **FFI & contract:** `nativeSyncBriefTask` and `nativeLatestBrief` use `call` (`catch_unwind`), `read(..., 4096)`, path/handle validation, and redacted `BridgeError`; `docs/FFI_CONTRACT.md` matches; 4 `wingman-ffi` tests pass.
- **Android wiring & SQLite boundary:** No direct SQLite opening of the core DB (`SharedPrefsBriefDismissalStore` stores up to 32 `runId` strings in `SharedPreferences` for card dismissal only). `WingmanController` syncs brief tasks on `refreshNow`, `updateSettingsNow`, and `checkDueNow`; `ReminderWorker` syncs and routes brief notifications to `"Companion"`.
- **UI & accessibility:** Settings Daily Brief toggle (`"Enable daily brief"`), `BriefTimeEditor` (default 08:00 local / `480` minutes), and `en`/`hi`/`hinglish` language selector; Companion resting-state `DailyBriefCard` with `"Dismiss brief"` action; 48 dp touch targets and Quiet Intelligence WCAG AA contrast ratios (`DESIGN.md`) preserved.

Environment: Windows 11 host, `rustc 1.100.1`, Microsoft JDK 21, Android SDK 36 (local AAPT2 override + `-PskipNativeBuild=true`), inside `swarm-e1-brief-app-6e5d845b`:

- `cargo fmt --all -- --check`: passed (exit 0).
- `cargo clippy --locked -p wingman-core -p wingman-providers -p wingman-ffi --all-targets -- -D warnings`: passed (exit 0).
- `cargo test --locked --workspace --lib --bins --tests`: passed (exit 0) — 75 passed, 0 failed, 12 ignored (`wingman-core` lib: 7; `brief`: 15; `independent_core`: 7; `state`: 6; `wingman-ffi`: 4; `wingman-providers`: 29; `wingman-service` lib: 7; `postgres.rs`: 12 ignored).
- `gradlew.bat :app:testDebugUnitTest :app:lintDebug :app:compileDebugAndroidTestKotlin --rerun-tasks -PskipNativeBuild=true -Pandroid.aapt2FromMavenOverride=C:/Android/build-tools/36.0.0/aapt2.exe`: `BUILD SUCCESSFUL` (`BoundaryContractTest`: 8/8; `WingmanBriefControllerTest`: 5/5 — 13 total JVM tests; `lintDebug`: 0 errors; `compileDebugAndroidTestKotlin`: compiled).
- `python scripts/check-source.py`: passed (exit 0).

## Limitations

- Windows host verification only; native `.so` build/verification (`build-android-native.py` / `verify-android-native.py`, skipped via `-PskipNativeBuild=true`), installed `androidTest` execution on API 26/36 emulators (`adb devices` empty), Linux CI, 12 ignored PostgreSQL contract tests, and external-model-family review (B06) were not run.
