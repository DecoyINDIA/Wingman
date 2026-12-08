# Step 4 Stream B (I6: India onboarding, OpenRouter free guided setup, EN/HI strings & FAILURE_UX) review

Date: 2026-12-08. Verdict: **APPROVED** (same-model-family independent review; B06 different-model-family review pending).

## Reviewer & scope

- **Reviewer model:** `Gemini 4 Hydrogen (XHigh)` (separate reviewer agent in the Step 4 swarm; no separate external model family was available in this runtime, so this does not satisfy the B06 different-family requirement).
- **Reviewed worktree / commit:** branch `step4-i6-india-onboarding`, commit `3a92d7afe8a5ba7bd7ff6223515c9b4db47bd23c` (parent `a5ec84cb96e341730610f812b2ab4a2fd80190ad`).
- **Scope / boundaries:** `crates/wingman-providers/src/{types.rs,protocol.rs,lib.rs,transport_tests.rs}`, `docs/FAILURE_UX.md`, and `apps/android` (`MainActivity.kt`, `WingmanApplication.kt`, `WingmanViewModel.kt`, `core/{ChatErrorTaxonomy.kt,Models.kt,OpenRouterQuota.kt}`, `security/CredentialVault.kt`, `ui/{WelcomeScreen.kt,SettingsScreen.kt,CompanionScreen.kt,MemoryScreen.kt,ActivityScreen.kt,Components.kt}`, `res/{values/strings.xml,values-hi/strings.xml}`, `test/.../{IndiaOnboardingAndProviderTest.kt,StringParityTest.kt}`, `androidTest/.../ui/{OnboardingJourneyTest.kt,CompanionJourneyTest.kt}`). Zero diff on `crates/wingman-core/`, `crates/wingman-ffi/`, `AndroidManifest.xml`, `apps/android/.../background/`, `RemindersScreen.kt`, `docs/EXECUTION_LEDGER.md`, and `releases/evidence_map.json`. `git diff --check main..HEAD` passed.

## Verified requirements & checks reproduced by reviewer (`3a92d7a`)

- **`crates/wingman-providers`:**
  - `select_openrouter_free_model` deterministically selects verified-zero `:free` text+streaming models (`types.rs`); `protocol.rs` enforces `allow_fallbacks: false`, `data_collection: "deny"`, and `max_price: 0`.
  - `OpenRouterDailyQuota` tracks 50 requests/day resetting at `00:00 UTC` / `05:30 IST`; `Gateway::send` / `error_from_json` classify 429 daily limits to `ErrorCode::FreeLimitReached`; `ChatErrorKind` normalizes 5 error classes without leaking raw provider errors.
- **`apps/android` & `docs/FAILURE_UX.md`:**
  - `WelcomeScreen.kt`: EN/HI/Hinglish language selector, mandatory 18+ DPDP confirmation checkbox, toggleable EN/HI privacy notice, `"Start without AI"` as the default primary CTA, optional `"Add free AI next"`, and 1-minute delivery self-test reminder option.
  - `SettingsScreen.kt` & `WingmanViewModel.kt`: 3-step OpenRouter guided setup with keys deep link (`https://openrouter.ai/settings/keys`), metadata-only key validation (no generation probe), 50/day quota meter with `05:30 IST` reset display, `FreeLimitReachedPanel` offering Rung 0 or Rung 1 (U1) with no silent fallback, `CharArray`/`ByteArray` clearing (`Arrays.fill`), `pendingConnection` held only until `CredentialVault.save` succeeds, Keystore-loss recovery preserving companion/memory, and L1 Known Limitations dialog.
  - `res/values/strings.xml` and `res/values-hi/strings.xml`: full EN/HI key and placeholder parity verified by `StringParityTest`, runtime `ProvideWingmanLanguage`, and `docs/FAILURE_UX.md`.

Environment: Windows 11 host, `rustc 1.100.1`, Microsoft JDK 21, Android SDK 36 (`-PskipNativeBuild=true` + local AAPT2 override), inside `swarm-i6-india-onboarding-f3cb52de`:

- `cargo fmt --all -- --check`: passed (exit 0).
- `cargo clippy --locked -p wingman-core -p wingman-providers -p wingman-ffi --all-targets -- -D warnings`: passed (exit 0).
- `cargo test --locked --workspace --lib --bins --tests`: passed (exit 0) — 107 passed, 0 failed, 12 ignored (`wingman-core` lib: 12; `brief`: 15; `independent_core`: 7; `migrate`: 8; `schedule_hi`: 5; `sensitive_router`: 11; `state`: 6; `wingman-ffi`: 4; `wingman-providers`: 32; `wingman-service` lib: 7; `postgres.rs`: 12 ignored).
- `gradlew.bat :app:testDebugUnitTest :app:lintDebug :app:compileDebugAndroidTestKotlin -PskipNativeBuild=true -Pandroid.aapt2FromMavenOverride=C:/Android/build-tools/36.0.0/aapt2.exe`: `BUILD SUCCESSFUL` (20 JVM tests passed: `BoundaryContractTest`: 8; `IndiaOnboardingAndProviderTest`: 6; `StringParityTest`: 1; `WingmanBriefControllerTest`: 5; `lintDebug`: 0 errors; `compileDebugAndroidTestKotlin`: compiled).
- `python scripts/check-source.py`: passed (exit 0).

## Limitations

- Windows host verification only; native `.so` build/verification (`-PskipNativeBuild=true`), emulator `androidTest` execution (`OnboardingJourneyTest` / `CompanionJourneyTest`), live OpenRouter network probe (requires owner key B01), Linux CI, 12 ignored PostgreSQL tests, and external-model-family review (B06) were not run.
