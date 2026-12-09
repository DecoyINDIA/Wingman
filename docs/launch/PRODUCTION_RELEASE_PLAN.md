# Production release plan: L1 on Play India

Date: 2026-12-08 (W0). Status: `Planned`. Governing documents: `MASTER_PLAN.md` v2.1 (D27–D34), `RELEASE.md`, `launch/L1_CHECKLIST.md`, `KICKOFF.md`. Target: L1 public launch at about W+10 (mid-February 2027). This is a target, not a promise (D27).

This plan orders the work still standing between `main` and a staged production rollout. Nothing here changes a gate's status. Only CI runs, reviews and owner actions do that.

## Status 2026-12-08

Scope of this status: the feature branches merged into this work, and the local checks their workstreams reported. **No CI run has happened for any of these changes. Everything marked "pending CI" is unverified on CI and needs a review before merge.** Nothing below changes a gate's status in `releases/gates.json`, which remains blocked.

### Implemented (pending CI and review)

- **Phase 0, item 1 (instrumented-test failures):** the two failing assertions are scoped to their rows or made unique. Androidtest sources were not compiled locally (Gradle dependency verification rejects the Windows aapt2 jar), so this is pending CI compile and run. Commit `b997663`.
- **Phase 1, item 2 (scope-aware approval, D35):** implemented in `scripts/release_contract.py`, `prepare-release.py`, `verify-release-gate.py`, `releases/release_scopes.json` and the tests. Commits `6ba4f6d` and `63ed51d`. Green in CI (PR #6, merged). The owner accepted D35 on 2026-12-09 (`authority.status: accepted`); independent review is B06.
- **Phase 1, item 3 (closed-track channel):** `.github/workflows/closed-track.yml` and `scripts/prepare-closed-track.py`, with the static tests. Not dry-run. Pending CI and review.
- **Phase 0, item 3 related (Linux and Windows portability):** `.gitattributes` rules for `*.bat`, `*.cmd` and `gradlew`, a drive-root guard in `scripts/android_native.py`, and a fuzz-soak toolchain change in `fuzz-soak.yml` (not exercised; the first run is a workflow_dispatch in CI). Local runs of the release suite reported OK on that branch, but the two Windows-only tests in `KNOWN_LIMITATIONS.md` still fail on the merged tree in local runs.
- **Phase 2, schedule evidence:** `evals/schedule-hi/seed.json` has 725 cases (395 unambiguous, 330 ambiguous) as of 2026-12-09, all passing. History: it had 432 cases (300 and 132) at commit `3c44409`. Three clarify cases were added, and the `dedh`/`dhai` hour-offset guard, weekday-modifier handling and wrapper stripping were changed (commit `3c44409`). **The independent review of that commit did not approve it.** It reports one high-severity fail-open: a weekday followed by `ki`/`ka`/`ke` (for example "Monday ki subah 9 baje meeting") now parses to the next occurrence with no clarification. Two medium findings are also open: conflicting relative-day and weekday anchors, and multiple weekdays in one recurrence. Status 2026-12-09: all three are covered by seed cases that pass (`wkd-ki-*` parse as the weekday's morning or evening, `amb-wd-ki-noun-*`, `amb-kal-weekday-*` and `amb-multi-weekday-rec-*` clarify); B06 re-checks them. Its 82 held-out cases are authored by Claude and remain provisional, not a different model family (see the open items).
- **Phase 2 and Phase 3, store and in-app known limitations:** the in-app dialog gets a device-testing line (`known_limitations_item_device_testing`) in English and Hindi. `PLAY_STORE_LISTING.md` gets the restore-from-export and emulator-only lines and the L1 deferral table. Kotlin and Gradle are not compiled. Pending CI (JVM unit tests, lint and the Gradle channel configurations).
- **Phase 4, step 5 (documentation):** the L1 evidence set is five categories, not seven (see below).

### Still owner-only, or waiting on CI

- **B01:** live OpenRouter `:free` receipt from the owner's shell.
- **B02:** Play Console account, Play App Signing and upload key, protected `production` and `closed-track` environments and their secrets.
- **B05:** publisher and contact details, hosted privacy URL, lawyer's DPDP read, distribution license choice.
- **B06:** different-model-family independent review of the frozen candidate. This also covers the held-out evaluation split for `evals/schedule-hi`, which must come from a different model family.
- **B12:** 12 or more closed testers for 14 days.
- **B13 (optional):** Firebase Test Lab Spark run.
- **D35:** owner acceptance, recorded as `authority.status: accepted` in a reviewed commit.
- **Phase 0, item 2:** green CI on the merged branch, including all four `android-runtime` jobs (API 26, 30 low-RAM, 34 and 36), and the native `.so` and 16 KB alignment check.
- **Phase 1, items 4 and 5:** the owner sets up the `production` and `closed-track` environments, and dry-runs the closed track with an upload to Play.
- **Phase 2:** emulator reminder suite, EN/HI journeys, upgrade matrix and fuzz soak in CI. The 12 PostgreSQL tests: a CI run or an explicit L1 exclusion.
- **Phase 5:** `release.yml` dispatch and the staged rollout.

## 1. Where we are

| Area | State at `dae4565` |
| --- | --- |
| Features (L1 scope, MASTER_PLAN §4) | Steps 1–6 `Implemented` on `main` |
| CI on `main` | **Red.** Run 48070187599: the `rust`, `android` and `cloud-container` jobs fail; `android-runtime` skipped |
| Fix PR #6 (`SJ/brave-cartwright-a64759`) | Run 48082489994: `rust`, `android` and `cloud-container` jobs are green. All four `android-runtime` jobs (API 26, 30 low-RAM, 34, 36) fail on the same two instrumented tests (below) |
| Independent review | Same-family increment reviews only. B06 (different model family) not started. Step 6's FFI closure merged without re-review |
| Owner actions B01, B02, B05, B12 | Not started |
| Release pipeline | `release.yml` authored and reviewed, never executed. **It cannot produce L1 as written** (§2) |

The two failures, identical on every API level:

1. `ReminderDeliverySuiteTest.reminderHealthScreenDisplaysStatusChecksAndTriggersReport`: text `Restricted` is not displayed.
2. `ShareAndNeedsYouUiTest.shareTargetShowsThreeActionsAndDisplaysScamWarningInEnglishAndHindi`: `performScrollTo()` fails because two nodes match the selector.

## 2. Structural blocker: the release gate demands 1.0 scope

`scripts/release_contract.py` (`validate_gate`) requires `production_ready: true`, all gates G0–G11 passed and S01–S23 all `passed`. By design, L1 cannot satisfy that:

- G2 closes at U1, when the on-device route ships;
- G6 and scenarios S10, S11, plus the cloud halves of S16 and S17, move to R3 (D08);
- 1.0 completeness (G11 at 1.0 scope) is reached at U5, not at L1 (D27).

So either L1 waits until U5, or the approval contract learns about release scope. **Owner decision required (proposed D35):**

- **Recommended:** add a `release_scope` field (`L1`, `U1`…`U5`, `1.0`, `R3`) to the approval schema. Each gate and scenario is then either `passed` with evidence, or `deferred` with a decision ID from the MASTER_PLAN decision log and a target release. Any other value fails closed. An unknown decision ID also fails closed, and so does a deferral the scope table does not allow (for example, deferring S13 "unauthorized paid usage blocked"). Store listing and in-app known limitations must list every deferral. `1.0` scope keeps today's all-`passed` rule.
- **Alternative:** no L1 release; ship nothing until U5. This contradicts D27.

The Play closed test (D31) also needs a **signed AAB on a closed track**, and `release.yml` only publishes stable GitHub Releases. Add a `closed-track` channel that produces a signed AAB for manual Play upload. It must never create a stable tag or a `release-manifest.json` that Xolver could consume.

## 3. Critical path

The 14-day closed test is the longest owner-side wait, and it needs a signed build. The chain is:

`Play account (B02)` → `Play App Signing and upload key in the protected env` → `closed-track channel (§2)` → `first signed AAB on the closed track` → `14 continuous days with 12+ testers (B12)` → `production access`

To keep W+10, the closed test must **start by W+8 (2027-02-02) at the latest; target W+4 (2027-01-05)**. An organization account avoids the 12-tester rule but needs a D-U-N-S number, which can take weeks. Re-check the current rule when the account is created.

## 4. Phases

### Phase 0: green `main` (this week, W0–W1)

Engineering:
1. Fix the two instrumented-test failures on PR #6:
   - `Restricted`: check whether the emulator's standby bucket differs from what the test assumes, or the string or Reminder health row changed. Fix the test's precondition or the screen, whichever is wrong. Do not weaken the assertion.
   - `performScrollTo` ambiguity: make the selector unique (test tag or `onAllNodes…[index]` scoped to the sheet).
2. Re-run the full CI on PR #6 until `rust`, `android`, `cloud-container` and all four `android-runtime` jobs pass, then merge. Record the run ID in the ledger and `releases/evidence_map.json`.
3. Confirm the native `.so` build and `verify-android-native.py` (16 KB ELF alignment) pass in that run. Local runs used `-PskipNativeBuild=true`.

Owner (start now; they gate everything later):
- **B02:** create the Play Console account; choose personal or organization.
- **B12:** line up 12+ Android-using friends or family who will keep the app installed for 14 days.

Exit: `main` green on Linux CI including the emulator matrix.

### Phase 1: release pipeline fit for L1 (W1–W3)

1. Owner decides D35 (§2). Record it in the MASTER_PLAN decision log.
2. Implement scope-aware approval in `release_contract.py` and `prepare-release.py`, with tests:
   - fail closed on missing, unknown or disallowed deferrals;
   - keep 1.0 behaviour unchanged.
3. Add the `closed-track` channel: signed AAB, no stable tag, no Xolver manifest. Add tests proving it cannot produce stable artifacts.
4. Owner, in the GitHub `production` environment:
   - configure required reviewers, main-only deployment and protected `v*` tags;
   - add the keystore and password secrets (`RELEASE.md` table);
   - enable Play App Signing and keep the upload key offline.
5. Dry-run the closed-track channel. Upload the first signed AAB to the closed track and **start the 14-day clock** (target W+4).

Exit: closed test running; scope-aware gate merged with independent review.

### Phase 2: close the L1 evidence (W3–W7; runs alongside the closed test)

| Evidence | Source | Owner |
| --- | --- | --- |
| Emulator reminder suite green on API 26/30/34/36: doze, standby buckets incl. restricted, kill, reboot, zone change, exact-alarm revoked; lateness ≤ 2 min exact / ≤ 15 min inexact | `ci.yml` `android-runtime`, GMD `ciMatrix` | Engineering |
| EN/HI onboarding and companion journeys; TalkBack and 200% font ATF checks | `OnboardingJourneyTest`, `CompanionJourneyTest` on the matrix | Engineering |
| `evals/schedule-hi` grown from 180 toward 500 utterances, plus a held-out split from a different model family; ≥ 95% exact and 100% clarification on ambiguous input | `crates/wingman-core/tests/schedule_hi.rs` | Engineering |
| Upgrade matrix and fuzz smoke on Linux CI; a bounded `cargo +nightly fuzz` soak recorded | `upgrade_matrix.rs`, `fuzz/` | Engineering |
| 12 ignored PostgreSQL tests run in CI. The service is not part of L1, so record either a run or an explicit L1 exclusion | `services/api/tests/postgres.rs` | Engineering |
| Fix the Windows-only portability gaps (`services/api/src/store.rs:102` cfg arm; CRLF-sensitive release tests) so local runs match CI | `KNOWN_LIMITATIONS.md` | Engineering |
| **B01:** one live OpenRouter `:free` receipt from the owner's shell (model id, latency, usage, finish reason; redacted) | owner shell | Owner |
| **B13 (optional):** Firebase Test Lab Spark run: Robo crawl and start-up time on a budget device | Spark project, no billing | Owner |

### Phase 3: legal and store inputs (by W+8)

**B05** (owner):
- publisher name;
- support/grievance email and privacy contact;
- hosted privacy policy URL;
- a lawyer's DPDP Rules 2025 read of `PRIVACY_POLICY_L1.md`;
- the distribution license decision. Do not add a `LICENSE` until it is decided.

Engineering then:
- finalizes `PLAY_STORE_LISTING.md` and `DATA_SAFETY_FORM.md` from those inputs;
- keeps the D29 rule: no "always on time" claim;
- re-runs `test_l1_launch_packaging.py`;
- updates the in-app known-limitations dialog to list every D35 deferral.

### Phase 4: candidate freeze and independent review (W7–W9)

1. Freeze an exact candidate commit on `main` with green CI. From here, only review fixes merge.
2. **B06:** a different-model-family independent review of that exact commit. It covers:
   - every post-G1 increment, including the un-reviewed Step 6 FFI router/redaction closure;
   - `MASVS_L1.md`;
   - the §6 safety bars;
   - `docs/launch/*`;
   - the scope-aware gate.
   The reviewer names the model, the scope and the commit.
3. Fix every critical/high finding and re-review the fix commit. A fix moves the candidate commit, so step 1 repeats.
4. Re-verify cross-host byte-identical unsigned APK/AAB on the final candidate.
5. Advance `releases/gates.json` only through the B06 result. Build `WINGMAN_RELEASE_APPROVAL_JSON` (schema 2) with `release_scope: L1`. L1 needs five checksum-bound evidence categories: `independent_review`, `security_review`, `end_to_end`, `device_performance` and `live_providers`. `battery` (D28) and `cloud_offline_sync` (D08) cannot exist at L1. Each deferral must match the table in `releases/release_scopes.json` (D35). Store it as the protected environment secret, never in a commit. The production `version_code` must exceed every closed-track code already uploaded; Play enforces this on upload, and the contract cannot check it.

### Phase 5: release and staged rollout (W9–W10+)

1. Owner dispatches `release.yml` with the exact `source_commit` and `v1.0.0`-style tag. The workflow validates, builds, signs and verifies, then creates the tag and the GitHub Release.
2. Verify the downloads, `SHA256SUMS`, `release-manifest.json`, signature fingerprint and 16 KB alignment from the published assets.
3. When the closed test has met its 14-day requirement, apply for production access, then upload the same AAB.
4. **Staged rollout (D33):**
   - go 10% → 50% → 100% over about a week;
   - widen only while crash-free users stay ≥ 99.5% and there is no confirmed data loss;
   - otherwise halt with the Play rollout halt, fix, and re-release with a higher version code.
5. Record the release in the ledger. Add the released schema to the upgrade matrix so U1 must migrate from it.

## 5. Ongoing after L1

- Monthly updates U1–U5 (D32). Each re-runs the M13 matrix and the upgrade matrix from every released schema, gets a review and uses a staged rollout.
- U1 ships the on-device route and closes G2.
- **Kill criterion:** any user-visible duplicate effect, detector leak or data loss stops merges and halts the rollout until fixed (MASTER_PLAN kill criterion 1).
- Field signal comes only from Play vitals, Play reviews and user-sent "Report a problem" text (D30). There is no analytics SDK.

## 6. Owner decision and action list

| ID | What | By |
| --- | --- | --- |
| B02 | Play Console account (personal or organization) | this week |
| B12 | 12+ closed testers lined up | this week |
| D35 | Scope-aware release approval (§2): approve or reject | W+1 |
| B02 | Play App Signing, upload key, protected `production` environment and secrets | W+3 |
| B01 | Live OpenRouter `:free` receipt from own shell | W+3 |
| B06 | Commission the different-model-family review of the frozen candidate | W+7 |
| B05 | Publisher, contacts, hosted privacy URL, lawyer DPDP read, license decision | W+8 |
| n/a | Dispatch `release.yml`, then start the Play staged rollout | W+9–W+10 |
| B13 | Optional Firebase Spark project, no billing | any time |

Agents never receive keys, passwords or account access. Owner steps happen in the owner's own browser and shell.
