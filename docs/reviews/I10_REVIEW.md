# Step 5 Stream B (I10: share target, scam check v0, needs-you queue & forbidden risk class registry) review

Date: 2026-12-08. Verdict: **APPROVED** (same-model-family independent review; B06 different-model-family review pending).

## Reviewer & scope

- **Reviewer model:** `Gemini 4 Hydrogen (XHigh)` (separate reviewer agent in the Step 5 swarm; no separate external model family was available in this runtime, so this does not satisfy the B06 different-family requirement).
- **Reviewed worktree / commits:** branch `step5-i10-share-scam-needsyou`. Initial submission `564b19ced835dd22c0f2ca9d6bbce9e82365b311` received 4 blocking findings during adversarial audit (#73); all 4 were resolved and verified on `c3aec231dd6e6fe7dba193dd1f6f4647cb510937`.
- **Scope / boundaries:** `crates/wingman-core/src/{lib.rs,scam.rs,tasks.rs,brief.rs,policy.rs}`, `crates/wingman-core/tests/{scam_check.rs,policy_needs_you.rs}`, `evals/scam-check/{README.md,seed.json}`, `crates/wingman-ffi/src/lib.rs`, `docs/FFI_CONTRACT.md`, and `apps/android` (`AndroidManifest.xml`, `MainActivity.kt`, `WingmanViewModel.kt`, `core/{NativeCore.kt,Models.kt,CompanionRepository.kt}`, `ui/{ShareTargetSheet.kt,NeedsYouPanel.kt,CompanionScreen.kt,RemindersScreen.kt}`, `res/{values,values-hi}/strings.xml`, `ShareScamNeedsYouTest.kt`, `ShareAndNeedsYouUiTest.kt`). Zero diff on `.github/`, `apps/android/app/build.gradle.kts`, `fuzz/`, `migrate.rs`, `migrations/`, `docs/EXECUTION_LEDGER.md`, and `releases/evidence_map.json`. `git diff --check main..HEAD` passed.

## Adversarial audit findings and resolution (#73 -> `c3aec23`)

| Severity | Finding | Resolution verified |
|---|---|---|
| Blocking | `propose_task_acceptance` set `task_runs.state = 'completed'`, causing `brief.rs::collect_completed_work` to emit unaccepted and reopened tasks in `"Completed since last brief"` alongside `"Needs you"`. | `propose_task_acceptance` now records `task_runs.state = 'awaiting_acceptance'` (`completed_at = NULL`); `accept_task` transitions to `'completed'`; `reopen_task` sets `'reopened'`; `brief.rs::collect_completed_work` excludes `t.state IN ('awaiting_acceptance', 'cancelled', 'failed')`. Verified in `policy_needs_you.rs`. |
| Blocking | `normalize_policy_tokens` did not split camelCase (`upiCollect`, `tradeCrypto`, `bankTransfer`, `actAsOther`, `typeOtp`) or non-alphanumeric separators (`+`/`=`), allowing smuggled forbidden operations inside registered tools like `memory.save`. | `normalize_policy_tokens` now splits camelCase/acronym boundaries and all non-alphanumeric ASCII separators on original-case strings; added `tool_name`, `toolName`, `method`, `function`, `target` to `CONTROL_KEYS` and `"send"` to moving-money verbs. Verified with 10 adversarial vectors in `policy_needs_you.rs`. |
| Blocking | `is_awareness_advisory` in `scam.rs` suppressed warnings when spoofed `"Tip:"` / `"Awareness alert:"` prefixes were paired with QR scan, PIN/OTP, `.xyz` URL, or customs/FedEx fee traps. | Tightened `attacker_cta` in `scam.rs` to catch URLs, suspicious TLDs, QR scan CTAs, PIN/OTP entry/sharing, payment/deposit amounts (`"pay rs"`, `" rs "`, `"₹"`, `"deposit "`), arrest warrants, and personal account threats; verified in `scam_check.rs`. |
| Blocking | `saveSharedAsMemory` and `confirmSharedReminder` in `WingmanViewModel.kt` wrote errors to `state.error` behind the open `ModalBottomSheet` rather than `state.shareError` inside `ShareTargetSheet`. | Extracted `shareAction` helper so `saveSharedAsMemory`, `proposeSharedReminder`, and `confirmSharedReminder` surface failures in `state.shareError`; verified in `ShareScamNeedsYouTest.kt`. |

## Verified requirements & checks reproduced by reviewer (`c3aec23`)

- **Forbidden risk class (`policy.rs`):** All 5 forbidden classes unconditionally denied regardless of `Grant`, `PreApproval`, `Autonomy`, `claimed_risk`, `ToolSpec::risk`, camelCase, or smuggled `CONTROL_KEYS` arguments (`policy_needs_you.rs` 4/4).
- **Scam check v0 (`scam.rs`, `evals/scam-check/seed.json`):** 220 synthetic cases (110 `warn` / 110 `clear`, EN/HI/Hinglish across all 8 scam categories) achieve precision/recall ≥ 0.90 (1.00 on seed) with zero benign false positives, always including `"Never share OTP or UPI PIN"` / `"ओटीपी या यूपीआई पिन कभी साझा न करें"` and `"1930 / cybercrime.gov.in"` when flagged (`scam_check.rs` 4/4).
- **Needs-you queue & `ACTION_SEND` share target:** `awaiting_acceptance`, `accept_task`, `reopen_task`, `needs_you_queue`, `ACTION_SEND` `text/plain` (`singleTop`, untrusted data only, 3 explicit actions), `NeedsYouPanel`, EN/HI parity (`StringParityTest`), and single SQLite owner preserved.

Checks reproduced in `swarm-i10-share-scam-needsyou-a17a9c61` (Windows 11 host, `rustc 1.100.1`, JDK 21, SDK 36):

- `cargo fmt --all -- --check`: passed (exit 0).
- `cargo clippy --locked -p wingman-core -p wingman-providers -p wingman-ffi --all-targets -- -D warnings`: passed (exit 0).
- `cargo test --locked --workspace --lib --bins --tests`: passed (exit 0) — 122 passed, 0 failed, 12 ignored (`wingman-core`: 75 [incl. `policy_needs_you` 4, `scam_check` 4]; `wingman-ffi`: 8; `wingman-providers`: 32; `wingman-service`: 7 lib + 12 `postgres.rs` ignored).
- `gradlew.bat :app:testDebugUnitTest :app:lintDebug :app:compileDebugAndroidTestKotlin --rerun-tasks -PskipNativeBuild=true -Pandroid.aapt2FromMavenOverride=C:/Android/build-tools/36.0.0/aapt2.exe`: `BUILD SUCCESSFUL` (47 tasks; 30/30 JVM unit tests passed across 6 classes, `lintDebug` 0 errors, `compileDebugAndroidTestKotlin` compiled).
- `python -m unittest tests.release.test_evidence_map.WorkspaceCoverageTests`: passed (exit 0).
- `python scripts/check-source.py`: passed (exit 0).

## Limitations

- Windows host verification only; native `.so` build/verification (`-PskipNativeBuild=true`), live emulator execution of `ShareAndNeedsYouUiTest`, Linux CI, 12 ignored PostgreSQL tests, full `--workspace` clippy (`services/api/src/store.rs:102` Windows `unreachable_patterns`), and external-model-family review (B06) were not run locally.
