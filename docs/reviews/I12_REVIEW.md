# Step 6 (I12: launch packaging & FFI router/redaction closure) review

Date: 2026-12-08. Verdict: **APPROVED** on Step 6 launch packaging (same-model-family independent review `Gemini 4 Hydrogen (XHigh)` per #81; B06 different-model-family release review pending; integration commit including FFI `nativeSend` router/redaction closure landed on `main` per #84).

## Reviewer & scope

- **Reviewer model:** `Gemini 4 Hydrogen (XHigh)` (separate reviewer agent in the Step 6 swarm; no separate external model family was available in this runtime, so B06 different-model-family review remains required before L1 binary release).
- **Reviewed Step 6 worktree / commit:** branch `step6-i12-launch-packaging`, commit `0e7326eaebea248e766c921f5c6c50a90eee8036` (merge-base `2148781869c8b2892b88176926558114b307d49d`), plus integration closure landed onto `main`.
- **Scope:**
  - Launch drafts: `docs/launch/{PRIVACY_POLICY_L1.md,PLAY_STORE_LISTING.md,DATA_SAFETY_FORM.md,L1_CHECKLIST.md}`.
  - Known limitations & in-app alignment: `docs/KNOWN_LIMITATIONS.md`, `apps/android/app/src/main/res/values{,-hi}/strings.xml`, `apps/android/app/src/main/java/io/wingman/app/ui/SettingsScreen.kt` (`KnownLimitationsDialog`).
  - Release packaging tests: `tests/release/test_l1_launch_packaging.py`.
  - Integration follow-ups from #81/#82:
    - Fixed trailing whitespace in `docs/launch/PRIVACY_POLICY_L1.md` and `001.sql` parenthetical in `docs/launch/L1_CHECKLIST.md`.
    - Wired `wingman_core::router::route` and `wingman_core::sensitive::redact_with_language` into `crates/wingman-ffi/src/lib.rs::nativeSend` (`prepare_chat_send`, `build_remote_messages`, `has_sensitive_memories` in `crates/wingman-core/src/memory.rs`) with 3 FFI tests (`native_send_rung0_fast_path_answers_locally_without_gateway`, `native_send_keep_sensitive_local_refuses_without_remote_dispatch`, `native_send_rung2_redacts_prompt_history_memories_and_attaches_notice`), and updated `docs/FFI_CONTRACT.md`, `docs/KNOWN_LIMITATIONS.md`, and `docs/launch/L1_CHECKLIST.md`.

## Verified requirements & checks reproduced by reviewer (`0e7326ea`)

- **EN/HI launch drafts & D29/B05 compliance:**
  - Complete English and Hindi drafts; Play Store titles (27/24 chars ≤ 30) and short descriptions (73/76 chars ≤ 80) satisfy Play bounds; zero `"always on time"` / `"never miss"` claims (explicit exact-alarm, OEM battery, and device-off caveats).
  - `[OWNER_TODO: ...]` placeholders used for publisher/entity, grievance/support email, privacy URL, and Play Data Safety confirmation; zero invented emails, zero `LICENSE`, zero keystore/signing artifacts.
  - `releases/gates.json` untouched (`production_ready: false`, `source_commit: e70fc79e1f9601578f6c17a4fa45c9700c3455a7`); `verify-release-gate.py` & `test_contract.py` fail closed as expected.

Checks reproduced by `@reviewer` on `0e7326ea` (Windows 11 host, `rustc 1.100.1`, JDK 21, SDK 36):

- `cargo fmt --all -- --check`: passed (exit 0).
- `cargo clippy --locked -p wingman-core -p wingman-providers -p wingman-ffi --all-targets -- -D warnings`: passed (exit 0).
- `cargo test --locked --workspace --lib --bins --tests`: passed (exit 0) — 136 passed, 0 failed, 12 ignored.
- `gradlew.bat :app:testDebugUnitTest :app:lintDebug :app:compileDebugAndroidTestKotlin --rerun-tasks -PskipNativeBuild=true -Pandroid.aapt2FromMavenOverride=C:/Android/build-tools/36.0.0/aapt2.exe`: `BUILD SUCCESSFUL` (47 tasks; 30/30 JVM tests incl. `StringParityTest`, `lintDebug` 0 errors, `compileDebugAndroidTestKotlin` compiled).
- `python scripts/check-source.py`: passed (exit 0).
- `python -m unittest tests/release/test_l1_launch_packaging.py -v`: 6/6 OK.
- `python -m unittest tests/release/test_contract.py -v`: 5/5 OK.

## Limitations & remaining external blockers

- Windows host verification only; Linux CI, emulator matrix (`api 26/30/34/36`, `low-ram-320dp-hi`), `cargo +nightly fuzz`, 12 ignored PostgreSQL tests, and external-model-family review (`B06`) remain open.
- External owner blockers remain open before L1 production release: `B01` (live OpenRouter `:free` shell receipt), `B02` (Play Console account & app-signing key), `B05` (publisher/privacy/grievance identity, hosted URL, lawyer DPDP read, distribution license choice), `B06` (different-model-family independent release review), and `B12` (12 closed testers × 14 continuous days or organization account).
