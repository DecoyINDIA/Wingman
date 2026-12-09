# B06 independent review brief

Status: brief for the reviewer. Not an approval. Nothing in this folder changes a gate's status; only a completed review and the owner's protected approval record do that (see `docs/launch/PRODUCTION_RELEASE_PLAN.md` Phase 4 and `docs/RELEASE.md`).

## 1. Who may perform this review

- The reviewer must be from a **different model family than Claude** (not Anthropic/Claude models), or a **human reviewer**.
- Claude-family models authored the code, the tests, the grammar and the documents in this repository. **Claude-family models must not perform this review**, including as a "second pass", a summariser of findings, or a tool that drafts the report.
- The reviewer names, in the report header, the model (or human), the model family, the scope and the exact source commit. See `REPORT_TEMPLATE.md`.

## 2. Purpose

B06 is the different-model-family review of one frozen candidate commit. It is the only path to the `independent_review` evidence category, which the release contract requires for every scope (`scripts/release_contract.py`, `EVIDENCE`; `releases/release_scopes.json`, `required_evidence`). It also covers the held-out split for `evals/schedule-hi` (see `HELDOUT_EVAL_KIT.md`).

Reviewer output is a verdict on the exact commit, a list of findings with severity, and evidence (commands run, outputs, file and line references).

## 3. What is reviewed

The reviewed object is **one frozen candidate commit** on `main`, a 40-character lowercase SHA. The owner supplies it as `<CANDIDATE_COMMIT>`. Do not review a moving branch. If any file changes after the commit is frozen, the review is void for that change and must be repeated.

Scope of review, from PRODUCTION_RELEASE_PLAN Phase 4, step 2:

- every post-G1 increment, including the Step 6 FFI router/redaction closure, which was merged without re-review;
- `docs/MASVS_L1.md`;
- the safety bars in `docs/MASTER_PLAN.md` section 6 (line 510 onward);
- everything under `docs/launch/`;
- the scope-aware release gate (section 4.1 below).

### 3.1 High-risk areas and file paths

| Area | Files to read first | What it protects |
| --- | --- | --- |
| Release gate scripts | `scripts/release_contract.py`, `scripts/prepare-release.py`, `scripts/verify-release-gate.py`, `scripts/make-release-manifest.py`, `scripts/prepare-closed-track.py`, `releases/release_scopes.json`, `.github/workflows/release.yml`, `.github/workflows/closed-track.yml`, `tests/release/test_contract.py`, `tests/release/test_release_scopes.py`, `tests/release/test_closed_track.py` | Approval record binding to commit, scope, deferrals, evidence hashes, tag and artifact integrity |
| Schedule parser | `crates/wingman-core/src/schedule.rs`, `crates/wingman-core/tests/schedule_hi.rs`, `evals/schedule-hi/` | Reminder time, recurrence and title. A wrong-day reminder is the main user-facing harm |
| Restore and export | `crates/wingman-core/src/restore.rs`, `crates/wingman-core/src/export.rs`, `crates/wingman-core/src/memory.rs`, `crates/wingman-core/src/migrate.rs`, `crates/wingman-core/tests/restore.rs`, `crates/wingman-core/tests/upgrade_matrix.rs`, `crates/wingman-ffi/src/lib.rs` (`nativeRestorePreview`, `nativeRestore`, `read_import_file`), `apps/android/app/src/main/java/io/wingman/app/WingmanViewModel.kt` (`previewRestore`, `confirmRestore`, `restoreFrom`), `apps/android/app/src/main/java/io/wingman/app/ui/SettingsScreen.kt` (`RestoreDialog`), `fuzz/fuzz_targets/fuzz_restore.rs` | Data portability and integrity. Restore (S19) ships at L1: a preview with a SHA-256 digest, then an all-or-nothing apply bound to that digest |
| Sensitive-data detector | `crates/wingman-core/src/sensitive.rs`, `crates/wingman-core/tests/sensitive_router.rs` | Redaction of identifiers before any provider call |
| Policy and router | `crates/wingman-core/src/policy.rs`, `crates/wingman-core/src/router.rs`, `crates/wingman-core/tests/policy_needs_you.rs` | Forbidden action class registry; provider routing and free-tier selection |
| FFI boundary | `crates/wingman-ffi/src/lib.rs` (including `nativeSend` and `prepare_chat_send`), `crates/wingman-ffi/tests/fuzz_smoke.rs`, `fuzz/fuzz_targets/fuzz_ffi_json.rs` | Untrusted JSON from Kotlin into Rust; panics, memory safety, redaction before send |
| Android reminder delivery | `apps/android/app/src/main/java/io/wingman/app/background/ReminderScheduler.kt`, `.../background/ReminderWorker.kt`, `.../background/BootRescheduleReceiver.kt`, `.../core/OemGuidance.kt`, `.../ui/ReminderHealthScreen.kt` | Exact-alarm and WorkManager delivery, boot rescheduling, duplicate and missed reminders |
| Credential vault | `apps/android/app/src/main/java/io/wingman/app/security/CredentialVault.kt` | Android Keystore AES-GCM for provider credentials |
| Providers | `crates/wingman-providers/` (SSE in `fuzz/fuzz_targets/fuzz_sse.rs`) | Streaming parsing, cancellation, error taxonomy, quota meter |

### 3.2 Threat and failure questions per area

Answer each question with yes/no/unknown, the evidence, and a severity if the answer is a problem.

**Release gate scripts**

1. Can `verify-release-gate.py` or `prepare-release.py` accept an approval whose `source_commit` differs from the commit being built or released? (`validate_gate`, `prepare-release.py` checks `git rev-parse HEAD` and a clean tree.)
2. Can a non-full scope pass while `authority.status` is `proposed`? Can a scope other than the disclosed scope pass?
3. Can a deferral be recorded that the scope table does not allow (wrong decision ID, wrong target release, a full scope, a never-deferrable item, or a part deferral with no declared part)?
4. Can an evidence file change after its SHA-256 is recorded, or can `verify_evidence_files` be bypassed with symlinks, `..` segments, absolute paths or empty files?
5. Does `independent_review.report` always equal the path of the `independent_review` evidence record? Can the reviewed report and the checked evidence be two different files?
6. Can a tag or GitHub Release be created before validation passes? Does `release.yml` fail closed when a protected secret is missing?
7. Does any path let a signing certificate, upload key or approval JSON be printed to logs or committed?

**Schedule parser**

8. Can a reminder be scheduled silently on the wrong day, wrong time or wrong recurrence when the input is ambiguous? Known open items are recorded in `docs/launch/PRODUCTION_RELEASE_PLAN.md` Phase 2: a weekday followed by `ki`/`ka`/`ke` (for example "Monday ki subah 9 baje meeting") was reported as a high-severity fail-open; conflicting relative-day and weekday anchors and multiple weekdays in one recurrence were reported as medium. Check whether they are fixed at the candidate commit.
9. Are timezone and DST edges correct? `schedule_hi.rs` resolves ambiguous local times with `earlier()` and checks month-end clamping for `monthly_on_day`. Are non-existent local times handled?
10. Does the leftover-title check (`ambiguous_date` / `ambiguous_time` rules in `evals/schedule-hi/README.md`) stop digits and temporal words from becoming a reminder title?
11. Can `propose()` succeed on an input that `propose_with_clarification()` classifies as clarify? The harness asserts this must not happen.

**Restore and export**

12. `Engine::export` (`export.rs`) caps and includes records. Does it include content flagged `sensitive`, credentials or secrets? The export test fixture sets `"credentials_included":false`; confirm that holds on every path.
13. Are the export caps (100,000 combined records; 32 MiB per section) enforced before allocation?
14. Does restore reject, without writing anything, every file that is not a valid schema-1 Wingman export (newer schema, `credentials_included` not false, unknown keys, duplicate IDs, dangling references, oversize, invalid records)? Is the apply step atomic and bound to the previewed digest?
14a. Can restore resurrect a deleted (tombstoned) or expired memory, overwrite a newer local edit, merge messages into an existing conversation out of order, loosen a privacy setting (`share_sensitive`, `free_only`, `remote_ai_enabled`, `keep_sensitive_local`, `prefer_on_device`), or schedule a reminder in the past (a burst of overdue notifications)?
14b. On Android, is the plaintext temporary copy of the picked file bounded in size, kept in app-private cache, and deleted on success, cancel, error and ViewModel clearing? Are reminders reconciled after a restore?

**Sensitive-data detector and router**

15. Which identifiers are detected (phone numbers, card numbers, government IDs, passwords, API keys)? Test false negatives with Devanagari digits, spacing, punctuation and Hinglish phrasing.
16. Does `nativeSend` redact the prompt, conversation history and system instructions before any provider call? Is there a path that sends unredacted text?
17. Do sensitive-marked memories stay out of inference retrieval (`context.rs`)?

**Policy**

18. Can a forbidden action class (`policy.rs`) be triggered without the needs-you gate? Are the forbidden-class checks tested for negative cases?

**FFI boundary**

19. Can malformed JSON, oversized input, invalid UTF-8 or a panic in Rust cross the FFI boundary as undefined behaviour or a crash? Check every `unsafe` block and every `extern "C"`-style entry point in `wingman-ffi`.
20. Does the FFI layer return errors without leaking internal paths, keys or memory contents?

**Android reminder delivery**

21. Can a reminder be lost after reboot, app update, process death, Doze or an OEM kill? Compare behaviour with `OemGuidance.kt` and `docs/KNOWN_LIMITATIONS.md` (reminder delivery depends on Android/OEM policy; no physical-device evidence exists, per D28).
22. Does a reminder fire twice for one occurrence? Check the receipt and lease logic (`tasks.rs`) against `ReminderWorker.kt`.
23. Is the exact-alarm permission requested and handled when denied?

**Credential vault**

24. Is the AES-GCM IV unique per encryption? Is the Keystore key non-exportable, and is it used only for this purpose?
25. Are credentials excluded from Android backup and from exports? Check the manifest backup rules and `CredentialVault.kt`.
26. Is any credential written to logs, crash reports, the "Report a problem" flow or the test fixtures?

**Providers and general**

27. Does provider error text (which may contain request bodies) reach the UI or logs unredacted?
28. Are all `TODO`, `ponytail:` and "temporary" markers in the reviewed code either justified in the report or listed as findings?

### 3.3 Known gaps the reviewer must not treat as passing

- **Restore is new and has had only same-family review.** It was implemented on 2026-12-09, reviewed adversarially by Claude-family agents only, and its Android UI was first compiled in CI. Treat it as unreviewed. Restore merges into the current data: brief tasks, cloud-authority tasks, notifications, budgets and credentials are never restored (documented in `docs/KNOWN_LIMITATIONS.md` and `docs/USER_GUIDE.md`). SQLCipher and encrypted automatic backup remain U3.
- **No physical device evidence** (D28). Device performance, battery and reminder delivery on real phones are not established. Emulator runs do not satisfy them.
- **Live provider behaviour** (B01) is not verified. Protocol fixtures are not live evidence.
- **Schedule held-out split is provisional.** The current `evals/schedule-hi/heldout.json` is Claude-authored. It does not meet the different-model-family rule until a new split is produced (see `HELDOUT_EVAL_KIT.md`).

### 3.4 Out of scope

- Owner and legal decisions: Play Console account, signing identity, publisher and privacy contacts, DPDP review, licence choice (B02, B05). Comment on the documents if they contradict the code, but do not approve the decisions.
- Acceptance of D35 scope. It is the owner's decision and is already recorded as `accepted`. The reviewer may note whether the code matches it.
- Cloud features deferred to R3 (D08): cloud execution, Android sync, FCM, tenant isolation.
- Cosmetic lint, formatting and style issues that CI already enforces, unless they hide a defect.
- Performance tuning without a stated budget.
- Execution of the production release workflow with real credentials. Review the YAML and the scripts only.

## 4. Setup and exact test commands

Run from the root of a clean checkout of the candidate commit. Use the same commands as `.github/workflows/ci.yml`. Do not change the commands to make them pass. Record each command, its exit status and the last 40 lines of output.

### 4.1 Prerequisites

- Rust toolchain pinned in `rust-toolchain.toml` (1.100.1 with Android targets); `cargo-audit` 0.23.0; `cargo-fuzz` 0.13.1 (fuzz soak uses nightly).
- PostgreSQL 17.12 reachable at the URL in `WINGMAN_TEST_DATABASE_URL` as set in `.github/workflows/ci.yml` (the CI job service). Do not use a production database.
- Python 3 with the standard library.
- JDK via `scripts/install-build-jdk.sh` (checksum-verified). Android SDK with `platforms;android-36`, `build-tools;36.0.0`, `ndk;28.2.13676358`.
- Docker, for the cloud container build.
- Linux x86_64 with KVM for the Android emulator tests (`ci.yml` enables `/dev/kvm`).

### 4.2 Rust and Python (job `rust` in `ci.yml`)

```
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace --lib --bins --tests
cargo test --locked -p wingman-core --test upgrade_matrix
cargo test --locked -p wingman-core --test fuzz_smoke
cargo test --locked -p wingman-providers --test fuzz_smoke
cargo test --locked -p wingman-ffi --test fuzz_smoke
cargo test --locked -p wingman-service --test postgres -- --ignored --test-threads=1   # needs WINGMAN_TEST_DATABASE_URL
python3 scripts/check-source.py
python3 -m unittest discover -s tests/release -p 'test_*.py'
cargo install cargo-audit --version 0.23.0 --locked
cargo audit --deny warnings
python3 scripts/make-cargo-sbom.py
```

The schedule evaluation runs inside `cargo test --workspace --tests` and can be run alone:

```
cargo test -p wingman-core --test schedule_hi -- --nocapture
```

### 4.3 Android (job `android` in `ci.yml`, run in `apps/android`)

```
bash scripts/install-build-jdk.sh "$RUNNER_TEMP/wingman-jdk"
sdkmanager 'platforms;android-36' 'build-tools;36.0.0' 'ndk;28.2.13676358'
echo '81a82aaea5abcc8ff68b3dfcb58b3c3c429378efd98e7433460610fecd7ae45f  apps/android/gradle/wrapper/gradle-wrapper.jar' | sha256sum --check
./gradlew --no-daemon clean --no-build-cache :app:testDebugUnitTest :app:lintDebug :app:assembleDebug :app:assembleRelease :app:bundleRelease :app:assembleDebugAndroidTest :app:runtimeDependencyInventory
python3 scripts/verify-android-native.py
zipalign -c -P 16 -v 4 apps/android/app/build/outputs/apk/debug/app-debug.apk
python3 scripts/audit-android-dependencies.py --inventory apps/android/app/build/reports/dependencies/android-runtime-dependencies.json --output apps/android/app/build/reports/dependencies/android-maven-osv.json
```

The `zipalign` path is under `$ANDROID_HOME/build-tools/36.0.0/`. Set `ANDROID_NDK_HOME` and `ANDROID_NDK_ROOT` to `$ANDROID_HOME/ndk/28.2.13676358`, as CI does.

Instrumented runtime tests run on an emulator (API levels and profiles are in the `ci.yml` matrix):

```
python3 scripts/test-installed-android.py --serial emulator-5554 --artifact-dir artifacts/android --output artifacts/android-runtime
sh scripts/android-profile-check.sh "<profile>" emulator-5554
```

### 4.4 Cloud container (job `cloud-container`)

```
docker build -f infrastructure/Dockerfile -t wingman-cloud:ci .
```

### 4.5 Nightly fuzz soak (`.github/workflows/fuzz-soak.yml`, not required for PRs)

```
cd fuzz
cargo +nightly fuzz run fuzz_ffi_json -- -max_total_time=300 -rss_limit_mb=2048
cargo +nightly fuzz run fuzz_sse -- -max_total_time=300 -rss_limit_mb=2048
cargo +nightly fuzz run fuzz_schedule -- -max_total_time=300 -rss_limit_mb=2048
cargo +nightly fuzz run fuzz_sensitive -- -max_total_time=300 -rss_limit_mb=2048
cargo +nightly fuzz run fuzz_restore -- -max_total_time=300 -rss_limit_mb=2048
```

Install `cargo-fuzz` with the stable toolchain (`cargo +stable install cargo-fuzz --version 0.13.1 --locked`); its locked dependencies do not compile under nightly.

Targets are in `fuzz/fuzz_targets/`. Any crash artifact is a finding. A fuzz run that did not execute is not a pass.

### 4.6 Release gate dry run (no publication)

With a synthetic approval record stored outside the repository, the reviewer may run:

```
python3 scripts/verify-release-gate.py --commit <CANDIDATE_COMMIT> --tag <vX.Y.Z> --gate <EXTERNAL_RECORD.json> --root .
```

The reviewer should also run the scope test cases in `tests/release/test_release_scopes.py` and `tests/release/test_contract.py`. A synthetic record used in a test is not production approval.

## 5. Severity definitions

| Severity | Meaning | Release effect |
| --- | --- | --- |
| critical | Silent data loss or disclosure of sensitive data, credential exposure, approval bypass, memory-unsafe or crashing behaviour reachable from untrusted input, or a wrong-recipient or wrong-day action with no user check | Blocks release. Must be fixed and re-reviewed |
| high | Reachable functional failure of a core promise (reminder missed or duplicated, redaction gap, scope or evidence check that can be bypassed under a plausible input), or a test or gate that passes while the behaviour is wrong | Blocks release. Must be fixed and re-reviewed (PRODUCTION_RELEASE_PLAN Phase 4 step 3) |
| medium | Defect with limited reach, a missing check with a compensating control, or a documented claim the code does not meet | Owner decides; record in `KNOWN_LIMITATIONS.md` or fix |
| low | Minor defect, unclear message, weak test, or maintainability risk without user-facing effect | Track |
| info | Observation, question or suggestion | No action required |

A finding must state the file, the line, a concrete failure scenario, and the evidence that shows it (command and output, or a reasoned trace). Findings without a reproduction are "unverified" and do not count as a pass or a fail.

## 6. Report format and approval fields

Write the report as one Markdown file in the repository, named by the owner. Use `REPORT_TEMPLATE.md`. The report must contain:

1. Header: reviewer (human name or model name and model family), date, candidate commit, release scope, and the statement that the reviewer is not Claude-family.
2. Commands run and results (section 4).
3. Findings table with severity, file, line, scenario and status.
4. Answers to the questions in section 3.2.
5. Explicit statement of what was not executed and why (for example, no device, no live provider, no PostgreSQL).
6. Verdict: `passed` only if no critical or high finding is open at this commit. Otherwise `failed`.

### 6.1 Fields the approval record needs

These names are taken from `scripts/release_contract.py` (`validate_gate`). Do not rename them.

The approval record is built by the owner, not the reviewer. It is stored as the protected environment secret `WINGMAN_RELEASE_APPROVAL_JSON` and is never committed. The review supplies:

- `independent_review` object, which the code requires to pass these checks:
  - `status`: must be the string `"passed"`;
  - `source_commit`: must equal the candidate commit (40 lowercase hex);
  - `release_scope`: must equal the record's `release_scope` (for B06 at L1, `"L1"`);
  - `report`: a non-empty repository path; it must equal the `path` of the record in `evidence` whose `category` is `"independent_review"`.
  - `reviewed_commit` (optional): the commit the reviewer actually reviewed, 40 lowercase hex. Use it when the report is committed after the review (section 6.2).
- One `evidence` record for the review, with `category` = `"independent_review"`, `path` = the report path, and `sha256` = the SHA-256 of the report file's bytes. `verify_evidence_files` checks that the file is inside the repository, is non-empty and matches this hash.

Other fields of the approval record (`schema_version: 2`, `repository`, `release_scope`, `scope_table_sha256`, `production_ready`, `source_commit`, `tag`, `version_code`, `signing_certificate_sha256`, `blockers`, `gates`, `acceptance_scenarios`) are the owner's. The reviewer should check they agree with the commit and with `releases/release_scopes.json`, but does not sign them.

The code has no field for the reviewer's model name. Record the model and family in the report header, as section 6 item 1 requires.

### 6.2 Committing the report after the review (`reviewed_commit`)

The report must be inside the released tree (`verify_evidence_files`), so it cannot exist in the commit it reviews. The release scripts support this flow:

1. The reviewer reviews the frozen candidate commit `C` and writes the report.
2. The owner commits only evidence files on top of `C` (for example `releases/evidence/b06-independent-review.md` and the other L1 evidence files), giving commit `R`. No source, test, workflow or doc change may be in that commit.
3. The approval record sets `source_commit` and `independent_review.source_commit` to `R`, and `independent_review.reviewed_commit` to `C`.
4. `verify-release-gate.py` and `prepare-release.py` (`verify_review_delta` in `scripts/release_contract.py`) require `C` to be an ancestor of `R` and every path changed between them to be one of the approval record's evidence files. Anything else fails the release.

The reviewer should still confirm in the report that the only intended change after `C` is the addition of evidence files.

## 7. Submission

- Deliver the report and the command log to the owner as files in the reviewed repository, or as an attachment, depending on the owner's instruction. Do not paste keys, credentials or the approval JSON into the report.
- The owner then computes the evidence hash, builds the approval record and runs the gate.
- If the reviewer finds a critical or high issue, the candidate commit changes after the fix, and the review must be repeated on the new commit.
