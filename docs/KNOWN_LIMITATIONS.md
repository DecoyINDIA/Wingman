# Known limitations and release blockers

The code is an L1 development candidate, not a production-approved WINGMAN-MASTER-001 release. G0/G1 baseline acceptance and later increment implementations are separate from G11 production approval. No missing requirement is silently waived. MASTER_PLAN v2 (2026-12-08) records one explicit scope reduction: the planned 1.0 India release is device-only. Cloud execution and sync (G6; scenarios S10 and S11, and the cloud halves of S16 and S17) move to release R3. The 1.0 known-limitations page must say so. MASTER_PLAN v2.1 (D27–D33) adds two more disclosures: the L1 launch is smaller than 1.0 and the in-app known-limitations dialog lists what arrives in updates U1–U5; and there is no physical-device test lab, so device performance, battery and OEM reminder delivery are verified on emulators (and Firebase Test Lab where available) only. Each user's real reminder delivery is shown on their own Reminder health page and is never claimed as a fleet-wide figure. D35 (scope-aware approval; implemented locally, pending CI and owner acceptance) requires every L1 deferral to appear in the in-app dialog and on the store listing; the list is in "L1 deferrals (D35)" below.

## Implemented scope and gaps (L1 baseline)

| Area | Current behavior | Remaining release-critical / post-L1 work |
| --- | --- | --- |
| Android | Native Quiet Intelligence UI (`Companion`, `Memory`, `Reminders`, `Activity`, `Settings`, `ReminderHealth`, `ShareTargetSheet`, `NeedsYouPanel`); EN/HI UI + Hinglish companion/brief; Keystore; exact-alarm + WorkManager + boot rescheduling; OEM guidance; redacted "Report a problem" via share sheet; two native ABIs | CI emulator matrix execution across API 26/30/34/36 (`low-ram-320dp-hi`), TalkBack/200% font-scale ATF runs, rich text/attachments, voice (U1), spaces/search/incognito (U2) |
| Gateway | Real protocols, discovery, streaming, cancellation, 5-class error taxonomy, OpenRouter 50/day `:free` quota meter and zero-price model auto-selection; `wingman-core` `sensitive.rs` + `router.rs` wired into `wingman-ffi::nativeSend` | Live OpenRouter `:free` owner receipt (B01); on-device LiteRT-LM route (U1) to close G2 |
| Identity | Stored independently of provider; name/style/instructions/history; 18+ onboarding gate | Avatar/voice/responsibilities; authorized device sync (R3); live provider-switch proof |
| Memory | Six record types, source/confidence, edits, exact dedupe, retention/pin/archive, FTS, sensitive filtering, deletion/JSON export | Extraction/proposals/restore/encrypted automatic backup (U3), SQLCipher whole-DB encryption (U3), space knowledge/embeddings (U3), replica deletion (R3) |
| Tasks | Hinglish/Hindi/English natural-language grammar (`once`, `daily`, `weekly`, `monthly_on_day`, `every_n_days`, 180-utterance `evals/schedule-hi` seed), confirmation, durable leases/receipts, `blocked` outcome, needs-you (`awaiting_acceptance`), share-to-Wingman + scam check v0 | Expand `evals/schedule-hi` toward 500 utterances + held-out split; general workflows, effects ledger/approvals, outputs, skills, read-only tools (U4); write tools (U5/R3) |
| Proactivity | Deterministic reminder eligibility, daily brief v0, quiet hours, pause, daily cap and dedupe | Brief v1 on rung 1 (U1); autonomous nudges after shadow mode (U5); physical notification evidence |
| Cloud | Single-user reminder API/worker with PostgreSQL recovery and ordered cursor | Android sync, FCM, managed auth, model/secret/context execution, browser/tools, tenant isolation and deployed phone-off acceptance (all R3, D08) |
| Security | Endpoint checks, safe errors, Keystore AES-GCM, forbidden action class registry (`policy.rs`), deterministic sensitive detector/router (`sensitive.rs`, `router.rs`) enforced in `wingman-ffi::nativeSend`, step-wise migrations (`001`/`002`) + upgrade matrix, fuzz targets, MASVS L1 self-assessment (`docs/MASVS_L1.md`) | SQLCipher (U3); durable single-use tool approval/executor (U4); different-model-family release review (B06); R3 paid pentest |
| Release | CI emulator matrix, inventories, exact-source external approval, protected signing/publication, and L1 launch drafts (`docs/launch/`) | Green CI matrix on candidate `main`, B01 live receipt, B02 Play account/signing key, B05 publisher/privacy/lawyer DPDP review & license choice, B06 different-family review, B12 12-tester closed test |

## Practical constraints

- **No live provider keys in repository/CI:** Protocol fixtures are not live provider/billing/quality evidence (B01). Gemini consumer personal-context generation is disabled under the terms review (D04). Free tiers/data policies require account/model checks.
- **Paid generation is disabled:** The tested reservation primitive is not an enabled paid integration or a cross-device spending guarantee (D06).
- **Sensitive-pattern redaction and Free AI Ladder routing:** Sensitive-marked saved memories are excluded from inference retrieval (`context.rs`), and `wingman-ffi::nativeSend` (`prepare_chat_send`) routes via `wingman_core::router::route` and redacts prompt, conversation history, system instructions, and non-sensitive memories with `wingman_core::sensitive::redact_with_language` before dispatching to `Gateway::stream`, handling local fast paths on Rung 0 and refusing remote dispatch when `keep_sensitive_local` is enabled without an installed on-device model (Rung 1 arrives in U1). Unrecognized non-pattern secrets typed into remote chat remain subject to the user's explicit remote-AI consent, and already-transmitted provider data cannot be recalled by deleting local records.
- **Pre-U3 plain SQLite & no automatic backup:** Content relies on Android app-private storage (`noBackupFilesDir/wingman.sqlite3`) and the device's storage encryption configuration, which this build does not verify; SQLCipher whole-DB encryption and encrypted automatic backup ship in U3 (D20, D32). Credentials use separate Keystore AES-GCM encryption (`CredentialVault.kt`). Android cloud backup and device transfer are disabled in the manifest, so losing or resetting the phone erases unexported local data.
- **Reminder delivery depends on Android/OEM policies:** Exact alarms require user/OS permission where applicable; WorkManager fallback timing is approximate; OEM battery/autostart managers (vivo/iQOO, OPPO/Realme/OnePlus, Xiaomi/Redmi/POCO, Samsung) can delay or stop background reminders; and the phone cannot execute while switched off (D29). The cloud worker is independent, and Android has no cloud sync in L1 (R3).
- **No write tools enabled in L1:** Reminder receipts prevent duplicate supported database effects and `policy.rs` enforces the forbidden action class registry, while no external write tool (Gmail, calendar, browser, payment) is enabled in L1.
- **Export bounds & manual recovery:** Export caps the combined memory/message/conversation/task/activity/run count at 100,000; tombstones are additional. Each exported record section has a 32 MiB source-body cap and exceeding it returns a limit error. Streaming export and import/restore are deferred to U3 (`M5`). Local tombstones do not prove replica or third-party deletion.
- **Upgrade matrix:** Closed `v1.sqlite` and `v2.sqlite` fixtures, step-wise migrations, and `NewerSchema` refusal are tested on host (`migrate.rs`, `upgrade_matrix.rs`). Real historical Play-released databases will be added to the matrix once L1 ships.
- **No physical device lab (D28):** Host microbenchmarks and emulator matrix runs do not establish physical-device startup, FPS, RAM, or battery budgets. Representative devices remain unavailable; optional Firebase Test Lab Spark runs (`B13`) remain unexecuted.
- **Owner/legal decisions pending (B05):** Distribution license, publisher/privacy/grievance contact, lawyer DPDP review, Play Data Safety confirmation, and signing identity are owner decisions. Public visibility is not an open-source license. Dependency notice completeness needs its own review before production.
- **Windows-only portability gaps (local runs, not CI evidence):** `test_android_native.test_standalone_ndk_does_not_create_a_slash_leak_guard` and `test_cargo_inventory.test_license_evidence_hashes_real_text_and_rejects_path_escape` fail with `core.autocrlf=true`. Both reproduce on `main` while Linux CI handles LF bytes. (The Windows-only clippy `unreachable pattern` at `services/api/src/store.rs` was fixed on 2026-12-08.) On 2026-12-08 the `feat/l1-ci-port` branch added `.gitattributes` rules (CRLF for `*.bat`/`*.cmd`, LF for `gradlew`) and a drive-root guard in `scripts/android_native.py`, and its local release-suite run reported OK (61 tests). The merged `feat/l1-gate` tree still reported the two tests above failing on Windows in its local run (103 tests, 2 failures), so this entry stays open until a merged-tree run or CI shows them passing.
- **`releases/evidence_map.json`:** CI fails when files covered by a `Tested` entry change without new evidence. Such a pull request must demote the entry to `Planned` (or cite its own CI run after merge). On `feat/l1-gate` alone, `python scripts/evidence_map.py --check --strict` reports 3 entries and 0 stale. The `feat/l1-limits` review found `android-app-ci` stale once its Kotlin, strings and Gradle changes are included, so re-run the check after merging. Do not refresh that digest until the JVM unit tests, lint and a Gradle configuration for each `WINGMAN_RELEASE_CHANNEL` value (unset, `stable`, `closed-track`, invalid) have run in CI.

## L1 deferrals (D35)

Source: `releases/release_scopes.json` (scope table, `authority.status` `proposed` until the owner accepts D35 in a reviewed commit). Every entry below is a permitted L1 deferral, and each must be disclosed in-app and on `docs/launch/PLAY_STORE_LISTING.md`. Deferring fewer items is always allowed; no other item may be deferred at L1.

| Item (part) | Target | Decision | Disclosure key |
| --- | --- | --- | --- |
| G2 | U1 | D32 | known_limitations_item_ondevice |
| G3 | U2 | D32 | known_limitations_item_voice, known_limitations_item_spaces |
| G4 | U3 | D32 | known_limitations_item_encryption |
| G5 | U4 | D32 | known_limitations_item_tools_proactivity |
| G6 | R3 | D08 | known_limitations_item_cloud |
| G7 | U5 | D32 | known_limitations_item_tools_proactivity |
| G8 | U5 | D32 | known_limitations_item_tools_proactivity |
| G9 | U5 | D32 | known_limitations_item_tools_proactivity |
| G11 | U5 | D27 | known_limitations_intro |
| S06 | U1 | D32 | known_limitations_item_ondevice |
| S07 | U5 | D32 | known_limitations_item_tools_proactivity |
| S10 | R3 | D08 | known_limitations_item_cloud |
| S11 | R3 | D08 | known_limitations_item_cloud |
| S16 (cloud) | R3 | D08 | known_limitations_item_cloud |
| S17 (cloud) | R3 | D08 | known_limitations_item_cloud |
| S19 (restore) | U3 | D32 | known_limitations_item_encryption |
| S21 | U5 | D28 | known_limitations_item_device_testing |
| S22 | U5 | D28 | known_limitations_item_device_testing |

Counts: at L1, G0, G1 and G10 pass and 9 of 12 gates are deferred. Scenarios S06, S07, S10, S11, S21 and S22 are deferred whole, and S16, S17 and S19 are deferred in part only, so 17 scenarios must pass. The 1.0 and R3 scopes allow no deferrals. The U5 scope also permits the parts G8 `r3_integrations` and G9 `r3_multimodal` (D27, target R3) and G11 `hosted_service` (D08, target R3). Items that can never be deferred include G0, G1, G10, S01–S05, S08, S09, S12–S15, S18, S20 and S23 (see `never_deferrable` in the table).

## External inputs still needed

Owner personal free OpenRouter receipt (`B01`); official Play Console account and signing identity in a protected environment (`B02`); 12 closed testers for 14 days or organization Play account (`B12`); distribution license, publisher/privacy/grievance contact, hosted privacy URL, and lawyer DPDP review (`B05`); different-model-family independent release review (`B06`); optional Spark-plan Firebase project (`B13`); and R3 hosting/FCM/OAuth/pentest inputs (`B03`, `B09`, `B11`) when cloud work begins.
