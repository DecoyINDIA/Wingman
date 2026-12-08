# Step 5 Stream A (I11: emulator matrix in CI, upgrade tests, fuzz targets & MASVS L1) review

Date: 2026-12-08. Verdict: **APPROVED** (same-model-family independent review; B06 different-model-family review pending).

## Reviewer & scope

- **Reviewer model:** `Gemini 4 Hydrogen (XHigh)` (separate reviewer agent in the Step 5 swarm; no separate external model family was available in this runtime, so this does not satisfy the B06 different-family requirement).
- **Reviewed worktree / commits:** branch `step5-i11-ci-matrix-fuzz`. Initial submission `2408fbb91487fa633cd44f9eb8dd01342e9ed19a` received 1 blocking CI runtime issue (`low-ram-320dp-hi` viewport-clipped test filter) and 2 minor nits in `docs/MASVS_L1.md` (#65); all 3 were resolved and verified on `be0f7fc52874b2c72ad62334c8b956c4560ef646`.
- **Scope / boundaries:** `.github/workflows/ci.yml`, `apps/android/app/build.gradle.kts`, `crates/wingman-core/tests/{fixtures/v2.sqlite,upgrade_matrix.rs,fuzz_smoke.rs}`, `crates/wingman-providers/tests/fuzz_smoke.rs`, `crates/wingman-ffi/tests/fuzz_smoke.rs`, `fuzz/{Cargo.toml,.gitignore,README.md,fuzz_targets/{fuzz_ffi_json,fuzz_sse,fuzz_schedule,fuzz_sensitive}.rs}`, and `docs/MASVS_L1.md`. Zero diff on `crates/*/src/`, `apps/android/app/src/`, `AndroidManifest.xml`, `docs/EXECUTION_LEDGER.md`, and `releases/evidence_map.json`. `git diff --check main..HEAD` passed.

## Finding and resolution (#65 -> `be0f7fc`)

| Severity | Finding | Resolution verified |
|---|---|---|
| Blocking | `.github/workflows/ci.yml` `low-ram-320dp-hi` pass ran `OnboardingJourneyTest` and `ReminderDeliverySuiteTest#reminderHealthScreenDisplaysStatusChecksAndTriggersReport` without scrolling under `480x800@240dpi` (`320dp`) + `font_scale 2.0`, and used a loose `OK (` grep. | Narrowed `low-ram-320dp-hi` `am instrument` to non-clipped `class#method` targets (`ReminderDeliverySuiteTest` delivery/boot/reconcile + `NativePersistenceTest`), tightened pass check to `^OK \([1-9][0-9]* tests?\)` with `INSTRUMENTATION_STATUS_CODE: -[34]` guard, and added `am start -W` (`^Status: ok$`) + `uiautomator dump` + `screencap` check. On integration, scroll support was also added to `OnboardingJourneyTest.kt` and `ReminderDeliverySuiteTest.kt`. |
| Minor | `docs/MASVS_L1.md` cited `WingmanViewModel.safeKeystoreError()` instead of `WingmanController.safeKeystoreError()`, and had trailing whitespace on line 3. | Updated to `WingmanController.safeKeystoreError()` (`WingmanViewModel.kt`) and removed trailing whitespace. |

## Verified requirements & checks reproduced by reviewer (`be0f7fc`)

- **CI & Gradle Managed Devices:** `apps/android/app/build.gradle.kts` defines `localDevices` (`api26`, `api30`, `api34`, `api36`, `lowRam320dpHiApi30`, `ciMatrix` group) and `testInstrumentationRunnerArguments` forwarding; `.github/workflows/ci.yml` configures `android-runtime` matrix `[26, 30, 34, 36]`, pinned action SHAs, and explicit `upgrade_matrix` / `fuzz_smoke` steps.
- **Upgrade matrix (`v2.sqlite`, `upgrade_matrix.rs`):** Temp-copied `v2.sqlite` (`PRAGMA user_version = 2`, `journal_mode = delete`, `integrity_check = ok`, `foreign_key_check = []`, matching `_wingman_migrations` SHA-256s, synthetic Hinglish/English data, zero secrets/sidecars); 4/4 tests verify `v1 -> current`, `v2 -> current`, `v2 -> v3`, checksums, integrity, export determinism, and `NewerSchema` refusal on `v3+`.
- **Fuzz & smoke (`fuzz/`, `fuzz_smoke.rs`):** Standalone `fuzz/` crate isolated via `[workspace]` (passing `--locked --workspace` and `WorkspaceCoverageTests`); targets and deterministic smoke tests cover FFI JSON, `Gateway::new`, `SseDecoder`, schedule grammar, and sensitive detector/redactor (`core` 3/3, `ffi` 1/1, `providers` 6/6).
- **OWASP MASVS L1 (`docs/MASVS_L1.md`):** Honest self-assessment flagging plain SQLite (`U3` SQLCipher open), external review/pentest scope, and updated on `main` to reflect merged I10 `ACTION_SEND`.

Checks reproduced in `swarm-i11-ci-matrix-fuzz-bec098ba` (Windows 11 host, `rustc 1.100.1`, JDK 21, SDK 36):

- `cargo fmt --all -- --check`: passed (exit 0).
- `cargo fmt --manifest-path fuzz/Cargo.toml -- --check`: passed (exit 0).
- `cargo clippy --locked -p wingman-core -p wingman-providers -p wingman-ffi --all-targets -- -D warnings`: passed (exit 0).
- `cargo test --locked --workspace --lib --bins --tests`: passed (exit 0) — 125 passed, 0 failed, 12 ignored (`wingman-core`: 74 [incl. `upgrade_matrix` 4, `fuzz_smoke` 3]; `wingman-ffi`: 6 [incl. `fuzz_smoke` 1]; `wingman-providers`: 38 [incl. `fuzz_smoke` 6]; `wingman-service`: 7 lib + 12 `postgres.rs` ignored).
- `gradlew.bat :app:testDebugUnitTest :app:lintDebug :app:compileDebugAndroidTestKotlin -PskipNativeBuild=true -Pandroid.aapt2FromMavenOverride=C:/Android/build-tools/36.0.0/aapt2.exe`: `BUILD SUCCESSFUL` (27 JVM unit tests passed across 5 classes, `lintDebug` 0 errors, `compileDebugAndroidTestKotlin` compiled on `2408fbb`).
- `python -m unittest tests.release.test_evidence_map.WorkspaceCoverageTests`: passed (exit 0).
- `python scripts/check-source.py`: passed (exit 0).

## Limitations

- Windows host verification only; CI emulator matrix (`api 26/30/34/36`, `low-ram-320dp-hi`, GMD `ciMatrix`), `cargo +nightly fuzz`, `cargo-audit`, Docker `cloud-container`, 12 ignored PostgreSQL tests, full `--workspace` clippy (`services/api/src/store.rs:102` Windows `unreachable_patterns`), and external-model-family review (B06) were not run locally.
