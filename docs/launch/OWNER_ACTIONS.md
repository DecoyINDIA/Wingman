# Owner actions: what only the project owner can do

Date: 2026-12-09. Repository: `DecoyINDIA/Wingman`. Governing documents: `docs/launch/PRODUCTION_RELEASE_PLAN.md`, `docs/launch/L1_CHECKLIST.md`, `docs/RELEASE.md`, `docs/KNOWN_LIMITATIONS.md`, `docs/launch/PLAY_STORE_LISTING.md`, `releases/release_scopes.json`.

This file lists every item that needs the owner's own accounts, money, legal judgment, secrets or go/no-go decisions. Everything else is engineering work for the agents. Agents never receive keys, passwords, one-time codes or account access. The owner does each step in the owner's own browser and shell.

Status labels: `Open` means not done. Nothing here is marked done unless the acceptance proof exists in the repository, in CI, or in the owner's stated record. Unexecuted tests are not complete.

## 0. Facts this file relies on

| Fact | Source | Note |
| --- | --- | --- |
| PR #6 is merged to `main` | merge commit `322e2d9` | Merged after CI run 48158415768 passed on the PR head `d7a2955`. |
| D35 (scope-aware approval) is accepted | `releases/release_scopes.json`, `authority.status: "accepted"`, commit `a321f5f` | Reverting to `proposed` blocks every non-full approval again (`docs/RELEASE.md`). |
| S19 (restore from export) ships at L1 | owner decision 2026-12-09; `crates/wingman-core/src/restore.rs`, Settings → Restore from export | The S19 restore deferral is removed from `releases/release_scopes.json` and the disclosures (L1 deferrals 18 → 17). |
| Reminder clarification refined; fuzz soak dispatched | `evals/schedule-hi` (725 seed cases, all passing); `.github/workflows/fuzz-soak.yml` | The first soak dispatch failed installing cargo-fuzz (fixed: built with stable). The soak result is recorded in `docs/EXECUTION_LEDGER.md`. |
| Latest recorded CI green for the PR branch | `docs/EXECUTION_LEDGER.md`, run `48156260000` at `8f4bef7` | This is a PR-branch run. `release.yml` requires a successful `ci.yml` push run on `main` for the exact release commit. That run must exist; see section 10. |

### Repository inconsistencies found while writing this file

These are facts the owner should know. Agents fix the documents. The owner decides only where marked.

1. Schedule seed size is stated four different ways: 180 (`docs/launch/L1_CHECKLIST.md`, section 1, and `docs/KNOWN_LIMITATIONS.md`), 429/514 (`evals/schedule-hi/README.md`, stale), 432 (`docs/launch/PRODUCTION_RELEASE_PLAN.md`, status section), and 556 with 82 held-out (`docs/EXECUTION_LEDGER.md`, 2026-12-09 entry). Agents reconcile these to the file counts. The owner does not need to decide this.
2. The owner-facing deferral list in `docs/KNOWN_LIMITATIONS.md` says 9 of 12 gates are deferred at L1, with only G0, G1 and G10 passing. The owner must accept that knowingly (section 1.1).

---

## 1. Decisions the owner must confirm

### 1.1 D35 scope-aware approval: accepted, with two confirmations

- **Owner action:** none to accept again. Confirm in writing (the ledger or a reviewed commit message is enough) that you accept these two consequences:
  1. An L1 release defers nine of twelve gates (G2, G3, G4, G5, G6, G7, G8, G9, G11) and parts of scenarios S16, S17 and S19. The full list is in `docs/KNOWN_LIMITATIONS.md`, section "L1 deferrals (D35)".
  2. The `disclosed_scope` check is exempt at scopes `1.0` and `R3`, so a full-scope approval does not bind the in-app known-limitations text. `docs/RELEASE.md` says the owner should confirm this exemption. **Owner to decide:** accept the exemption, or require the check at full scope as well.
- **Dependencies:** none.
- **Acceptance:** the owner's confirmation is recorded in `docs/EXECUTION_LEDGER.md` under a dated entry. Tests `tests/release/test_release_scopes.py` and `tests/release/test_l1_launch_packaging.py` remain green on `main`.
- **Agents afterwards:** if the owner rejects the exemption, agents change `scripts/release_contract.py` and add tests. If accepted, no code change.
- **Owner effort:** 10 minutes.

### 1.2 S19 restore from export: decided (ships at L1)

The owner decided on 2026-12-09 that restore ships before public release. Agents implemented it and removed the S19 restore deferral. No owner action remains except to try it once on a real phone during closed testing (section 5): export, uninstall, reinstall, restore, and check that memories, conversations and reminders came back.

- **Acceptance (engineering, tracked by agents):** host tests (`crates/wingman-core/tests/restore.rs`, including the 500-case no-resurrection test), the JVM controller tests and the `NativeRestoreTest` emulator test pass in CI; the release scope tests pass with 17 L1 deferrals; B06 reviews restore (README section 3.2, questions 12–14b).

---

## 2. B01: one live OpenRouter `:free` receipt

- **What it proves:** one live request through the OpenRouter `:free` path, from the owner's own machine. It records a model id, latency, usage and a finish reason. No paid call is made.
- **Owner action:**
  1. Create a personal OpenRouter account in the owner's browser (openrouter.ai). Do not use a shared or team account.
  2. Create an API key in the OpenRouter dashboard. Mark it as a personal key with no spending limit set to anything above zero if the dashboard allows this. Owner to decide the key's scope and limit.
  3. In the owner's own shell, from a checkout of `main`, run the receipt tool. It uses Wingman's own provider gateway, refuses any model whose price is not verified zero, sends one fixed prompt, and prints only allowlisted fields (no prompt, no response text, no key):

     PowerShell:
     ```powershell
     $key = Read-Host -AsSecureString "OpenRouter key"
     $env:WINGMAN_RECEIPT_API_KEY = [System.Net.NetworkCredential]::new('', $key).Password
     New-Item -ItemType Directory -Force releases/evidence | Out-Null
     cargo run --locked -p wingman-providers --example live_receipt | Out-File -Encoding utf8 releases/evidence/b01-live-openrouter-receipt.json
     Remove-Item Env:WINGMAN_RECEIPT_API_KEY
     ```
     bash:
     ```sh
     read -rs WINGMAN_RECEIPT_API_KEY && export WINGMAN_RECEIPT_API_KEY
     mkdir -p releases/evidence
     cargo run --locked -p wingman-providers --example live_receipt > releases/evidence/b01-live-openrouter-receipt.json
     unset WINGMAN_RECEIPT_API_KEY
     ```
     To pin a specific model, add its id after the command (it must end in `:free`).
  4. Check the file: `python3 scripts/check-live-receipt.py releases/evidence/b01-live-openrouter-receipt.json`. It fails on any extra field, a non-`:free` or non-zero-price model, missing output, or anything key-shaped.
  5. Commit the receipt file. Never paste the key into chat, git, CI, or an issue. Optionally revoke the key afterwards.
- **Dependencies:** none. It must be done before candidate freeze (section 10); it is the `live_providers` evidence file in the approval record.
- **Acceptance:** `scripts/check-live-receipt.py` passes on the committed file, `scripts/check-source.py` passes, and the row for B01 in `docs/launch/L1_CHECKLIST.md` references the file.
- **What agents can do afterwards:** update `docs/launch/L1_CHECKLIST.md` and `docs/KNOWN_LIMITATIONS.md` (the "Live OpenRouter `:free` receipt" row). Add a test that the receipt contains only allowlisted fields.
- **Owner effort:** 30 to 60 minutes, including account setup.

---

## 3. B02: Play Console account, Play App Signing, upload key, GitHub environments and secrets

This is the longest owner chain. It has several parts. Do them in order.

### 3.1 Play Console account

- **Owner action:** create a Google Play Console developer account. Choose one of two types (owner to decide):
  - **Personal account:** the closed-test rule applies (12 or more testers, 14 continuous days; see section 5). Quick to create.
  - **Organization account:** avoids the 12-tester rule. Requires a D-U-N-S number, which can take weeks. Re-check the current Play rule when the account is created, because `docs/KNOWN_LIMITATIONS.md` and `docs/launch/PRODUCTION_RELEASE_PLAN.md` both say to re-check it.
- **Dependencies:** none for creating the account. The publisher name shown on Play comes from B05 (section 4).
- **Acceptance:** the owner confirms the account type and that the account is verified and able to create an app. No account credentials go into the repository or chat.
- **Owner effort:** personal account, 1 to 2 hours. Organization account, elapsed time owner to decide (the D-U-N-S step can take weeks).

### 3.2 Play App Signing and the upload key

- **Owner action:**
  1. In Play Console, enable Play App Signing for the app. Google holds the app-signing key.
  2. Create the long-lived upload keystore on the owner's own machine. It is the signing/upload store described in `docs/RELEASE.md` as "the long-lived owner-controlled signing/upload store". Keep the `.jks` or `.keystore` file offline. Do not commit it.
  3. Record the alias and the two passwords in the owner's password manager. The agents never see them.
  4. Compute the SHA-256 fingerprint of the upload certificate. The closed-track workflow needs it as a variable (section 3.4).
  5. Base64-encode the keystore file for the secret `WINGMAN_ANDROID_KEYSTORE_BASE64` (section 3.3 and 3.4). The workflow decodes it and rejects files larger than 1 MiB.
- **Dependencies:** section 3.1 (account exists).
- **Acceptance:** Play Console shows Play App Signing enabled and the upload certificate fingerprint. The owner confirms the keystore is stored offline and the password manager entry exists. The fingerprint matches `WINGMAN_UPLOAD_CERTIFICATE_SHA256` (section 3.4).
- **What agents can do afterwards:** none with the key itself. Agents verify the closed-track artifact's certificate against the fingerprint (`scripts/prepare-closed-track.py --expected-certificate`).
- **Owner effort:** 1 hour. The keystore is the same upload key for both environments.

### 3.3 GitHub environment `production`

Used by `release.yml` (`environment: production` on both the `build-release` and `publish` jobs).

- **Owner action** (repository Settings, then Environments, then New environment, then `production`):
  1. Add required reviewers. Owner to decide who approves.
  2. Enable "Prevent self-review" where GitHub supports it.
  3. Deployment branches and tags: allow only `main`. Protect release tags matching `v*` (repository tag protection rules).
  4. Add these secrets, exactly as named:

| Secret name (exact) | Used by | What to put in it |
| --- | --- | --- |
| `WINGMAN_RELEASE_APPROVAL_JSON` | `release.yml` build and publish jobs | The schema-2 release approval record (section 9). Created after the B06 review. |
| `WINGMAN_ANDROID_KEYSTORE_BASE64` | `release.yml` build job | Base64 of the upload keystore file. |
| `WINGMAN_ANDROID_STORE_PASSWORD` | `release.yml` build job | Keystore store password. |
| `WINGMAN_ANDROID_KEY_ALIAS` | `release.yml` build job | Key alias. |
| `WINGMAN_ANDROID_KEY_PASSWORD` | `release.yml` build job | Private key password. |

- **Dependencies:** section 3.2 (keystore), section 9 (approval record, which comes after B06).
- **Acceptance:** the environment shows the five secret names and the reviewer rules. The owner confirms nothing else is stored there. A dispatch of `release.yml` run with a missing secret fails at the "Verify exact source and external production approval" or "Build and verify owner-signed packages" step with the message "Protected signing input missing" or "Protected production approval is missing" (this proves the fail-closed path). Agents read the run log to confirm, if the owner shares the log.
- **What agents can do afterwards:** agents cannot set secrets. They can check the workflow file names against this table with a test (`tests/release/test_closed_track.py` covers the closed-track names; agents add the same check for `release.yml`).
- **Owner effort:** 30 minutes.

### 3.4 GitHub environment `closed-track`

Used only by `.github/workflows/closed-track.yml` (`environment: closed-track`).

- **Owner action** (same Environments page, New environment, `closed-track`):
  1. Add required reviewers. Owner to decide.
  2. Deployment branches: allow only `main`.
  3. Add these secrets, exactly as named (the same upload key as section 3.2):

| Secret name (exact) | Notes |
| --- | --- |
| `WINGMAN_ANDROID_KEYSTORE_BASE64` | Same keystore as `production`. |
| `WINGMAN_ANDROID_STORE_PASSWORD` | Same as `production`. |
| `WINGMAN_ANDROID_KEY_ALIAS` | Same as `production`. |
| `WINGMAN_ANDROID_KEY_PASSWORD` | Same as `production`. |

  4. Add this **variable** (not a secret), in the `closed-track` environment's variables: `WINGMAN_UPLOAD_CERTIFICATE_SHA256`, set to the SHA-256 fingerprint from section 3.2 step 4.
  5. Confirm the `closed-track` environment does **not** hold `WINGMAN_RELEASE_APPROVAL_JSON`. `docs/RELEASE.md` requires this. The closed track never needs the approval record.
- **Dependencies:** section 3.2.
- **Acceptance:** the environment has the four secrets and the one variable, and no approval secret. The closed-track workflow's first dispatch (section 5.2 or the dry run in `docs/launch/PRODUCTION_RELEASE_PLAN.md` Phase 1, step 5) reaches the "Build and verify the upload-key-signed bundle" step. The uploaded artifact `wingman-closed-track-<run_id>` contains exactly three files: the `.aab`, `closed-track-metadata.json` and `CLOSED_TRACK_SHA256SUMS`. The metadata shows `distribution: play-closed-track-manual-upload-only` and `not_a_release: true`. No tag or GitHub Release is created by that run.
- **What agents can do afterwards:** check the artifact contents against the acceptance list when the owner gives the run ID. Agents do not download artifacts without the owner's permission for each download.
- **Owner effort:** 30 minutes, plus the first dispatch (section 3.5).

### 3.5 Dry run of the closed-track channel and first upload

- **Owner action:**
  1. On `main`, after the exact commit has a successful `ci.yml` push run on `main`, dispatch the workflow `closed-track` from the Actions tab. Inputs: `source_commit` (40 lowercase hex characters), `base_version` (MAJOR.MINOR.PATCH with no leading `v`, for example `1.0.0`; owner to decide the base version), `version_code` (a positive integer above every code already uploaded; the first upload may use `1`).
  2. Approve the environment run when GitHub asks.
  3. Download the artifact `wingman-closed-track-<run_id>`. Check the three files exist.
  4. Upload the `.aab` by hand to the Play closed track. Play rejects the upload if the version code is not higher than any code already uploaded.
- **Dependencies:** sections 3.1 to 3.4; a successful `ci.yml` push run on `main` for the exact commit (section 10).
- **Acceptance:** the closed-track artifact is in the run; the Play closed track shows the bundle with version name `<base_version>-closed.<version_code>` (for example `1.0.0-closed.1`). The start date of the 14-day clock is recorded in `docs/EXECUTION_LEDGER.md` (section 5).
- **What agents can do afterwards:** nothing with Play. Agents review the metadata file and checksum file from the artifact if the owner shares them.
- **Owner effort:** 1 to 2 hours. Target start W+4 (2027-01-05). Latest start W+8 (2027-02-02), per `docs/launch/PRODUCTION_RELEASE_PLAN.md`.

**Signing caveat (owner must know):** under Play App Signing, a Play-installed copy carries Google's app-signing key. A GitHub-release APK is signed with the upload key. The two cannot update each other. Testers who sideload a GitHub APK cannot upgrade to the Play build. Owner to decide whether testers use only the Play track.

---

## 4. B05: publisher identity, contacts, privacy policy, DPDP review, licence

This is the legal and store input set. Engineering cannot finish the store listing or privacy policy without it.

### 4.1 Items the owner must supply

| Item | Where it is needed | Owner must provide |
| --- | --- | --- |
| Publisher or legal entity name | `docs/launch/PLAY_STORE_LISTING.md` lines near 119; `docs/launch/PRIVACY_POLICY_L1.md` lines 12 and 66 (EN and HI) | The exact name shown on Play and in the policy. |
| Support email | `docs/launch/PLAY_STORE_LISTING.md` line 120 | A mailbox the owner reads. |
| Grievance and privacy contact (name and email) | `docs/launch/PRIVACY_POLICY_L1.md` lines 13, 46, 66, 126 | Name and email of the grievance contact. Owner to decide whether this is a named person or a role. |
| Hosted privacy policy URL | `docs/launch/PLAY_STORE_LISTING.md` line 121; `docs/launch/PRIVACY_POLICY_L1.md` line 14; `docs/launch/DATA_SAFETY_FORM.md` line 4 | A public HTTPS URL that serves the policy. Owner to decide the host. |
| Effective date | `docs/launch/PRIVACY_POLICY_L1.md` lines 11 and 72 | Date the policy takes effect. |
| Data Safety confirmation | `docs/launch/DATA_SAFETY_FORM.md` line 27 flags "Confirm BYOK and share-sheet classification" | Owner confirms each answer in Play Console during account setup. |
| Lawyer's read under DPDP Rules 2025 | `docs/launch/PRIVACY_POLICY_L1.md` line 4 requires it before production | A written review or sign-off from a lawyer the owner chooses. Owner to decide who and how to record it. Record the outcome, not the lawyer's privileged notes, in the repository. |
| Distribution licence | `docs/RELEASE.md` and `docs/KNOWN_LIMITATIONS.md` | The owner decides. Owner to decide. **Do not add a `LICENSE` file until this is decided.** Public visibility of the repository is not an open-source licence. |

### 4.2 Steps

1. Owner fills in the values above in a private note, then sends them to the agents in a way the owner chooses. Do not put personal contact details in chat unless the owner wants them in the repository; the Play listing and the policy do publish them.
2. Owner puts the policy on a hosted URL and confirms it loads without login.
3. Owner gets the lawyer's read on the English and Hindi policy text.
4. Owner decides the licence.

- **Dependencies:** none technical. The Play Console account (section 3.1) is needed to enter the publisher name and support email on Play.
- **Acceptance:**
  - No `OWNER_TODO` placeholder remains in `PLAY_STORE_LISTING.md`, `PRIVACY_POLICY_L1.md` or `DATA_SAFETY_FORM.md`. Agents check this with a search; the owner does not need to.
  - `tests/release/test_l1_launch_packaging.py` passes.
  - The hosted policy URL returns the policy text, and the text matches `docs/launch/PRIVACY_POLICY_L1.md`.
  - A dated record of the lawyer's read and of the licence decision exists in `docs/EXECUTION_LEDGER.md`.
- **What agents can do afterwards:** replace every `[OWNER_TODO]` placeholder, update `PLAY_STORE_LISTING.md` and `DATA_SAFETY_FORM.md`, re-run the packaging test, and keep the D29 rule ("no always-on-time claim").
- **Owner effort:** 1 to 2 hours of input. The lawyer's review elapsed time and cost are owner to decide and are not in the repository.

---

## 5. B12: closed testing (12 testers for 14 continuous days)

- **What it proves:** the closed-test requirement of Play for a personal account. The 14-day clock must run with at least 12 testers who keep the app installed.
- **Owner action:**
  1. Recruit at least 12 Android users who will keep the app installed for 14 continuous days. The owner names them, and the repository does not store their contact details.
  2. Give them the closed-test opt-in link from the Play Console closed track (after section 3.5).
  3. Tell them that the app is a development candidate, and that the in-app "Report a problem" share sheet is the way to send feedback (the app has no analytics SDK).
  4. Record the start date (the day the first tester is opted in and the bundle is live on the closed track) and the end date in `docs/EXECUTION_LEDGER.md`.
- **Timing:** target start W+4 (2027-01-05). Latest start W+8 (2027-02-02). A late start moves the production date.
- **Dependencies:** section 3.1 (account), section 3.5 (AAB live on closed track). Recruiting can start now.
- **Acceptance:** the Play Console tester count is at least 12, and every counted tester has the app installed continuously for 14 days. The owner records the dates in the ledger. Owner to decide how a tester who uninstalls is replaced.
- **What agents can do afterwards:** prepare English and Hindi tester instructions, and summarise Play vitals or "Report a problem" text when the owner shares them. Agents do not contact testers.
- **Owner effort:** recruiting 1 to 2 weeks of elapsed time. The 14-day wait is fixed.

---

## 6. B13 (optional): Firebase Test Lab Spark run

- **What it proves:** a crawl and start-up time on one budget Android device in Google's cloud lab. It is evidence of a run only. It does not establish performance budgets, because the project has no physical-device lab (D28).
- **Owner action:**
  1. Create a Firebase project on the Spark (free) plan. Do not enable billing.
  2. Upload one test APK. Use a debug or test build. Never upload the release keystore or a signed release artifact to Firebase. Owner to decide which build; agents propose one.
  3. Run a Robo crawl and record start-up time on one budget device. Owner to decide the device model and Android version.
  4. Record the run ID, device model, Android version, pass or fail, and the start-up time in `docs/EXECUTION_LEDGER.md`.
- **Dependencies:** a built test APK from CI or a local build. Agents supply the file path and the build command.
- **Acceptance:** the ledger entry exists with the run ID and the four fields above. No performance claim beyond that single run is made in any document (D28).
- **What agents can do afterwards:** update `docs/KNOWN_LIMITATIONS.md` ("No physical device lab") with the run result.
- **Owner effort:** 1 hour. Optional; not a gate for L1 in the repository's current plan (`docs/launch/PRODUCTION_RELEASE_PLAN.md`, Phase 2).

---

## 7. Held-out evaluation split from a different model family (`schedule-hi`)

- **What it proves:** that the natural-language schedule parser (`evals/schedule-hi`) is tested on utterances written by a model family other than the one that wrote the parser and seed. The L1 target is at least 95 percent exact match and 100 percent clarification on ambiguous input (`docs/launch/PRODUCTION_RELEASE_PLAN.md`, Phase 2).
- **Current state:**
  - `evals/schedule-hi/heldout.json` exists with 82 cases. They were written by Claude. They are provisional and do not satisfy this requirement (`docs/EXECUTION_LEDGER.md`, 2026-12-09 entry).
  - The earlier parser findings (weekday + `ki`/`ka`/`ke`, conflicting anchors, multiple weekdays) are covered by passing seed cases. The 2026-12-09 refinement lets plain content ("room 302", "₹500", "first aid kit") schedule while anything that could change the moment still clarifies; seed is 725 cases (395 parsed, 330 clarify), all passing.
- **Owner action:**
  1. Choose an evaluator from a different model family than Claude (owner to decide the family and the provider). The evaluator writes held-out utterances and expected outcomes, or labels agents' utterances. Owner to decide which role.
  2. Give the evaluator `docs/launch/independent-review/HELDOUT_EVAL_KIT.md`. It states the file format, the labelling rules, and that the evaluator must not read the seed set or the parser.
  3. Commit the returned `evals/schedule-hi/heldout_independent.json` unchanged, in its own commit. The test `eval_schedule_hi_independent_heldout_when_present` then enforces its provenance fields (family not Claude/Anthropic, `seed_not_consulted: true`) and the bars.
- **Dependencies:** none; the kit and the test exist. The held-out file must not be edited after it is frozen.
- **Acceptance:**
  - The held-out file records the evaluator's model name and family, and the date.
  - The schedule test (`crates/wingman-core/tests/schedule_hi.rs`) runs against it in CI and reports at least 95 percent exact and 100 percent clarification on ambiguous cases.
  - The held-out set is not used to tune the parser. The git history shows it unchanged after the freeze.
  - Owner to decide whether the 500-utterance target in `docs/KNOWN_LIMITATIONS.md` is a release gate or a later goal.
- **What agents can do afterwards:** run the evaluation, report misses, fix the parser without touching the held-out set, and update the counts in every document (section 0, item 3).
- **Owner effort:** 1 day to commission and hand over the kit. Evaluator time and cost are owner to decide.

---

## 8. B06: independent review by a different model family

- **What it proves:** an independent release review of the frozen candidate commit by a reviewer from a different model family than the one that did the earlier increment reviews. The earlier reviews are recorded as same-family in `docs/launch/PRODUCTION_RELEASE_PLAN.md` section 1, so they do not satisfy B06.
- **Where the review package is:** `docs/launch/independent-review/README.md` (brief, scope, high-risk files, review questions, exact commands, severity), `REPORT_TEMPLATE.md` (the report the reviewer fills in) and section 6.2 of the README (how the report is committed after the review using `independent_review.reviewed_commit`).
- **Scope of the review** (`docs/launch/PRODUCTION_RELEASE_PLAN.md` Phase 4, step 2):
  - every post-G1 increment, including the un-reviewed Step 6 FFI router and redaction closure;
  - `docs/MASVS_L1.md`;
  - the section 6 safety bars;
  - `docs/launch/*`;
  - the scope-aware gate (D35).
- **Owner action:**
  1. Commission a reviewer from a different model family. Owner to decide the reviewer and the vendor.
  2. Give the reviewer the package and the exact frozen commit SHA (section 10).
  3. Ask the reviewer to name the model, the release scope (`L1`), and the exact source commit in the report. The approval record needs all three (`docs/RELEASE.md`, `independent_review.release_scope`).
  4. Receive the report. Commit it, with the other evidence files only, on top of the reviewed commit (README section 6.2). The approval record then names the new commit as `source_commit` and the reviewed one as `independent_review.reviewed_commit`; the release scripts reject any non-evidence change in between.
  5. For every critical or high finding, the agents fix it on a new commit. That moves the candidate, so the freeze (section 10) and this review are repeated for the new commit.
- **Dependencies:** candidate freeze (section 10). The held-out evaluation (section 7) should be complete if it is in scope. The package (agents).
- **Acceptance:** the report names a model from a different family, the scope `L1`, and the exact commit SHA. It has zero open critical or high findings on that commit, or every such finding is fixed on a re-reviewed commit. The report file's SHA-256 appears in the approval record's `independent_review` evidence entry. `releases/gates.json` changes only after this result exists.
- **What agents can do afterwards:** fix findings, re-review the fix commit with the owner's consent, build the approval record draft (section 9), and update `docs/launch/L1_CHECKLIST.md`.
- **Owner effort:** commissioning, 1 to 2 hours. Elapsed review time and cost are owner to decide. Plan target: commission by W+7.

---

## 9. Release approval record (`WINGMAN_RELEASE_APPROVAL_JSON`)

- **What it is:** a schema-2 JSON record, stored only as the `production` environment secret (section 3.3). It is the external approval that `release.yml` validates. It is never committed. `docs/RELEASE.md` says it is created after review, but does not say who creates it. **Owner to decide** who writes and signs this record.
- **Required content** (from `docs/RELEASE.md`):
  - `schema_version: 2` (the integer 2), canonical repository `DecoyINDIA/Wingman`, `release_scope: "L1"`, `scope_table_sha256`, `production_ready: true`, exact 40-character `source_commit`, stable tag `vMAJOR.MINOR.PATCH`, a strictly increasing Android `version_code`, and the expected owner certificate SHA-256.
  - Every gate G0 to G11 and scenario S01 to S23 as one item object. At L1 only the table's permitted deferrals are accepted.
  - A passed independent review naming the exact commit and scope (section 8).
  - Checksum-bound evidence for the five L1 categories: `independent_review`, `security_review`, `end_to_end`, `device_performance`, `live_providers`. Each file must be non-empty and match its SHA-256.
  - An empty blocker list.
- **Owner action:** after section 8 is complete, the approver writes the record and stores it as the secret. The record is validated by `validate_gate` in `scripts/release_contract.py` during the build job.
- **Dependencies:** sections 8, 7 (if in scope), 4 (publisher fields), 2 (receipt, if it is part of `live_providers` evidence), and the evidence files.
- **Acceptance:** a dry run of `validate_gate` and `verify_evidence_files` against the candidate commit passes locally. The `release.yml` build job passes its "Verify exact source and external production approval" step.
- **Important:** the `version_code` in the record must be higher than every code already uploaded to the closed track. Play enforces this on upload, but the contract cannot check it (`docs/RELEASE.md`).
- **Agents afterwards:** agents can prepare a draft template with placeholders. They never write the production secret.
- **Owner effort:** 30 minutes once the evidence exists.

---

## 10. Candidate freeze

- **What it is:** choosing one exact commit on `main` as the release candidate, after CI is green for that commit and all L1 evidence is in place.
- **Owner decisions needed before freeze:**
  1. (Decided) S19 restore is in L1 (section 1.2).
  2. PostgreSQL tests: no decision needed; `ci.yml` now runs them against a PostgreSQL 17.12 service on every PR.
  3. Confirm the candidate base version (for example `1.0.0`) and the release tag to be used (`vMAJOR.MINOR.PATCH`).
- **Preconditions for freezing:**
  - `ci.yml` has a successful push run on `main` for the exact commit. This is the same check `release.yml` and `closed-track.yml` make. The run ID is recorded in the ledger.
  - The emulator matrix passed on API 26, 30 (low RAM), 34 and 36.
  - EN and HI journeys passed on the matrix.
  - Upgrade matrix passed.
  - The nightly fuzz soak (`.github/workflows/fuzz-soak.yml`) has a recorded result. The first run is `workflow_dispatch`. Agents report the result. The owner does not need to start it unless the owner wants to.
  - B01 receipt (section 2) is saved, and B05 items (section 4) are filled, if they are part of the store listing evidence.
  - Held-out evaluation (section 7), if in scope.
- **Owner action:** approve the candidate commit SHA in writing (ledger entry). From the freeze onward only review fixes merge, and any fix moves the candidate.
- **Acceptance:** the ledger names the commit SHA, the CI run ID, and the owner's approval date. The repository's `releases/gates.json` remains `production_ready: false` until section 8 is complete.
- **Agents afterwards:** verify cross-host byte-identical unsigned APK and AAB builds on the final candidate, as `docs/launch/PRODUCTION_RELEASE_PLAN.md` Phase 4 step 4 requires.
- **Owner effort:** 30 minutes.

---

## 11. Release dispatch (`release.yml`)

- **What it does:** builds, verifies and signs the release, then creates the tag and a GitHub Release. It publishes only the stable channel. It never runs the closed track.
- **Owner action:**
  1. Confirm the approval record (section 9) is in the `production` environment.
  2. In GitHub Actions, select the workflow "Publish independently approved release" and choose "Run workflow" on `main`.
  3. Inputs: `source_commit` (the frozen commit, 40 lowercase hex characters) and `tag` (`vMAJOR.MINOR.PATCH`, for example `v1.0.0`; owner to decide the number). The tag must not exist yet. The publish job creates it and refuses to overwrite one.
  4. Approve the `production` environment for the `build-release` job, then for the `publish` job.
- **Dependencies:** sections 8, 9, 10, 3.2 to 3.3.
- **Acceptance:** the GitHub Release (not a draft) shows the assets named in `docs/RELEASE.md`: `Wingman-{version}-android-universal-signed.apk`, `Wingman-{version}-android.aab`, `release-manifest.json`, `SHA256SUMS`, SBOMs, notices and the approval and evidence reports. The owner or an agent with permission verifies: each download's SHA-256 matches `SHA256SUMS`; the signing certificate fingerprint matches the approval record; the 16 KB alignment check passed (`scripts/verify-android-native.py`); `release-manifest.json` names the exact tag and source commit.
- **Failure handling:** a failed run can leave a tag or a draft release. Do not delete or replace a tag by hand without reconciling it first. The workflow never force-replaces a tag. Owner to decide who reconciles.
- **What agents can do afterwards:** check the published assets against the list above, using the owner's permission for each download. Add the release to `docs/EXECUTION_LEDGER.md`. Add the released schema to the upgrade matrix so the next update must migrate from it (`docs/launch/PRODUCTION_RELEASE_PLAN.md` Phase 5, step 5).
- **Xolver:** no Xolver allowlist entry exists. Owner to decide whether to add one. It is outside this repository.
- **Owner effort:** 1 hour plus the wait for the workflow.

---

## 12. Staged rollout on Google Play (D33)

- **Prerequisites:** the 14-day closed-test requirement is met (section 5). Play production access is granted (owner to decide the application timing). The production AAB from section 11 is uploaded. Its version code is higher than every closed-track code.
- **Owner action:**
  1. Upload the same AAB from the GitHub Release to Play production.
  2. Roll out to 10 percent, then 50 percent, then 100 percent, over about one week.
  3. Widen each step only while crash-free users stay at or above 99.5 percent and there is no confirmed data loss.
  4. If a threshold fails, halt the rollout in Play Console. Agents fix the problem, and a new release is made with a higher version code.
  5. Record each step with its date and crash-free percentage in `docs/EXECUTION_LEDGER.md`.
- **Signals:** Play vitals, Play reviews, and the in-app "Report a problem" text, which the user sends by choice. The app has no analytics SDK (D30).
- **Dependencies:** sections 5, 11.
- **Acceptance:** the ledger has one entry per rollout step with the crash-free percentage and the decision. The release is at 100 percent, or it is halted with a recorded reason.
- **What agents can do afterwards:** triage the "Report a problem" text and Play vitals the owner shares, fix forward, and prepare the next monthly update (U1 to U5, D32).
- **Owner effort:** about one week of monitoring, plus 1 hour of rollout actions.

---

## 13. Critical path

The order below is the shortest route to the staged rollout. Items on the same line can run in parallel.

1. **Now:** section 2 (B01 receipt): one command, any time.
2. **Now:** section 3.1 (Play account) and section 5 recruiting (12 testers). Organization account, if chosen, takes weeks.
3. **Now:** section 4.1 (publisher, contacts, privacy URL, licence). Lawyer read in parallel.
4. Section 3.2 (upload key, Play App Signing) and section 3.4 (`closed-track` environment, secrets, fingerprint variable).
5. Section 3.5 (closed-track dry run, first AAB on the closed track). **The 14-day clock starts here.** Target 2027-01-05, latest 2027-02-02.
6. Section 2 (B01 receipt) and section 6 (B13, optional). Any time before the freeze.
7. Section 7 (held-out evaluation). Can start now; the kit exists.
8. Section 10 (candidate freeze). Needs green CI on the exact commit and all evidence.
9. Section 8 (B06 review of the frozen commit). Plan target: commission by W+7.
10. Section 9 (approval record) and section 3.3 (`production` environment and secrets).
11. Section 11 (release dispatch).
12. Section 12 (Play production access, then staged rollout). Production access needs the 14-day closed test to be complete.

Plan reference: L1 public launch targeted around W+10 (mid-February 2027). This is a target, not a promise (D27).

## 14. Checklist

| ID | Owner item | Needs | Blocks | Acceptance proof | Owner effort | Status |
| --- | --- | --- | --- | --- | --- | --- |
| 1.1 | Confirm D35 consequences (nine gates deferred; full-scope disclosure exemption) | none | every non-full approval | ledger entry | 10 min | Open |
| 1.2 | S19 restore in L1 | — | — | decided 2026-12-09; implemented | — | Done (owner decision) |
| 2 | B01 live OpenRouter `:free` receipt | none (tool exists) | candidate freeze | `scripts/check-live-receipt.py` passes on the committed receipt | 30 to 60 min | Open |
| 3.1 | Play Console account (personal or organization) | none | 3.2 to 3.5, 5 | account verified | 1 to 2 h (org: weeks) | Open |
| 3.2 | Play App Signing; upload keystore kept offline; fingerprint | 3.1 | 3.3, 3.4 | Play shows signing enabled; fingerprint recorded | 1 h | Open |
| 3.3 | GitHub `production` environment; five secrets; reviewers; main-only; `v*` tags | 3.2, 9 | release dispatch | environment settings; fail-closed run log | 30 min | Open |
| 3.4 | GitHub `closed-track` environment; four secrets; variable `WINGMAN_UPLOAD_CERTIFICATE_SHA256`; no approval secret | 3.2 | 3.5 | environment settings | 30 min | Open |
| 3.5 | Closed-track dry run; upload first AAB to closed track | 3.1 to 3.4; main CI green | 5 (clock start) | artifact has three files; metadata `not_a_release: true`; Play shows bundle | 1 to 2 h | Open |
| 4 | B05 publisher, contacts, privacy URL, effective date, DPDP read, licence, Data Safety confirmation | none (3.1 for Play entry) | store listing, privacy policy, freeze | no `[OWNER_TODO`; URL serves policy; ledger record of read and licence | 1 to 2 h input | Open |
| 5 | B12 12 testers, 14 continuous days | 3.5 | production access | Play tester count 12 or more for 14 days; ledger dates | recruiting 1 to 2 weeks | Open |
| 6 | B13 Firebase Spark run (optional) | a test APK | none (optional) | ledger entry with run ID and results | 1 h | Open |
| 7 | Held-out `schedule-hi` split from a different family | none (kit and test exist) | candidate freeze | `heldout_independent.json` committed; its test passes | 1 day to commission | Open |
| 8 | B06 independent review by different family of frozen commit | 10 (freeze) | approval record | report names model, scope L1, reviewed commit; zero open critical/high | 1 to 2 h to commission | Open |
| 9 | Approval record `WINGMAN_RELEASE_APPROVAL_JSON` | 8, 4, evidence files | release dispatch | `validate_gate` dry run passes | 30 min | Open |
| 10 | Candidate freeze (approve exact commit SHA) | green CI on that commit; evidence | 8, 9, 11 | ledger entry with SHA and CI run ID | 30 min | Open |
| 11 | Release dispatch of `release.yml` with `source_commit` and `tag` | 8, 9, 10, 3.3 | 12 | GitHub Release with assets; checksums and fingerprint verified | 1 h plus wait | Open |
| 12 | Play production access; staged rollout 10%, 50%, 100% | 5, 11 | launch | ledger entries per step; crash-free at or above 99.5% | about 1 week | Open |

## 15. Decisions the owner must make (no repository answer exists)

- Who approves GitHub environment deployments, and who may change release workflows and secrets (sections 3.3, 3.4).
- Personal or organization Play account (section 3.1).
- Base version number and release tag (sections 3.5, 10, 11).
- Who writes and signs the approval record (section 9).
- Whether the full-scope disclosure exemption is accepted (section 1.1).
- The evaluator's model family and provider for the held-out split (section 7).
- The reviewer for B06 and the budget (section 8).
- Distribution licence (section 4.1).
- Who the grievance contact is (section 4.1).
- Who reconciles a failed release run that left a tag or draft (section 11).
- Whether Xolver gets an allowlist entry (section 11).
- Whether the 500-utterance schedule target is a release gate (section 7).
