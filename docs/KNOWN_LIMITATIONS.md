# Known limitations and release blockers

The code is a functional development foundation, not the finalized WINGMAN-MASTER-001 product. G0 plan approval and independent implementation tests are separate. No missing requirement is silently waived. MASTER_PLAN v2 (2026-12-08) records one explicit scope reduction: the planned 1.0 India release is device-only. Cloud execution and sync (G6; scenarios S10 and S11, and the cloud halves of S16 and S17) move to release R3. The 1.0 known-limitations page must say so. MASTER_PLAN v2.1 (D27–D33) adds two more disclosures: the L1 launch is smaller than 1.0 and the in-app known-limitations page lists what arrives in updates U1–U5; and there is no physical-device test lab, so device performance, battery and OEM reminder delivery are verified on emulators (and Firebase Test Lab where available) only. Each user's real reminder delivery is shown on their own Reminder health page and is never claimed as a fleet-wide figure.

## Implemented scope and gaps

| Area | Current behavior | Remaining release-critical work |
| --- | --- | --- |
| Android | Native companion/memory/reminder/activity/settings under the Quiet Intelligence design system; Keystore; WorkManager; two native ABIs | Complete onboarding/accessibility/device UX, state restoration, rich text/attachments, voice, knowledge and integrations |
| Gateway | Real protocols, discovery, streaming, cancellation and limits; zero-price OpenRouter generation only | Two eligible live providers; more native capabilities; tool/structured/vision/embedding support; authorized paid routing; usage UI |
| Identity | Stored independently of provider; name/style/instructions/history | Avatar/voice/responsibilities; authorized device sync; live provider-switch proof |
| Memory | Six record types, source/confidence, edits, exact dedupe, retention/pin/archive, FTS, sensitive filtering, deletion/export | Extraction/review, consolidation, embeddings/migration, knowledge ingestion, relationships, replica deletion and backup/restore |
| Tasks | Explicit once/daily reminder grammar, confirmation, durable leases/receipts, retries, pause/cancel, outbox | General workflows, weekly/conditional/event triggers, research/tools, approval UI and remote context grants |
| Proactivity | Deterministic reminder eligibility, quiet hours, pause, daily cap and dedupe | Autonomous research/follow-ups, goal relevance/novelty, category controls and physical notification evidence |
| Cloud | Single-user reminder API/worker with PostgreSQL recovery and ordered cursor | Android sync, FCM, managed auth, model/secret/context execution, browser/tools, tenant isolation and deployed phone-off acceptance |
| Security | Endpoint checks, safe errors, Keystore, deterministic policy primitives, tests/audits | Full penetration review, durable single-use tool approval/executor, production auth/rotation, backup and device gates |
| Release | CI, inventories, exact-source external approval, protected signing/publication and metadata | All G0–G11 evidence, owner signing/publisher/license/privacy inputs, proven official workflow, container publishing and Play readiness |

## Practical constraints

- No provider keys were supplied. Protocol fixtures are not live provider/billing/quality evidence. Gemini consumer personal-context generation is disabled under the terms review. Free tiers/data policies require account/model checks.
- Paid generation is disabled. The tested reservation primitive is not an enabled paid integration or a cross-device spending guarantee.
- Sensitive-marked saved records are excluded from inference retrieval. The same information separately included in conversation messages or permanent instructions can still be sent with remote-AI consent; there is no general content-redaction system. Already transmitted provider data cannot be recalled by deleting local records.
- Content relies on Android app-private storage and the device's storage encryption configuration, which this build does not verify; it has no SQLCipher or per-record content encryption. Credentials use separate Keystore encryption. Authorized cloud/database operators can read cloud reminder text.
- WorkManager timing is approximate; the phone cannot execute while switched off. The cloud worker is independent, but the Android app has no cloud mode or FCM sync yet.
- Reminder receipts prevent duplicate supported database effects. No external write tool is enabled. Tests do not establish exactly-once Gmail, calendar, browser or payment actions.
- Export caps the combined memory/message/conversation/task/activity/run count at 100,000; tombstones are additional. Each exported record section has a 32 MiB source-body cap and exceeding it returns a limit error. Streaming export and import/restore are not implemented. Local tombstones do not prove replica or third-party deletion.
- Database v1 initialization/reopen and newer-schema refusal are tested. A supported-version upgrade/rollback matrix needs historical released databases.
- Host microbenchmarks and emulator correctness do not establish physical-device startup, FPS, RAM or battery budgets. Representative devices remain unavailable.
- Distribution license, publisher/privacy/security contact, store declarations and signing identity are owner decisions. Public visibility is not an open-source license. Dependency notice completeness needs its own review.

- Windows-only portability gaps found during I1 (local runs, not CI evidence): `cargo clippy --locked --workspace --all-targets -- -D warnings` fails with `unreachable pattern` at `services/api/src/store.rs:102` because the `#[cfg(unix)]` arm is compiled out; `test_android_native.test_standalone_ndk_does_not_create_a_slash_leak_guard` and `test_cargo_inventory.test_license_evidence_hashes_real_text_and_rejects_path_escape` fail with `core.autocrlf=true`. All three reproduce before I1 and Linux CI run `46797465273` is green.
- `releases/evidence_map.json` makes CI fail when files covered by a `Tested` entry change without new evidence. Such a pull request must demote the entry to `Planned` (or cite its own CI run after merge). Linux digest parity is inferred from a git-blob check and is not yet observed on CI.

## External inputs still needed

Two terms-eligible provider accounts/keys with explicit free/paid classification; official signing identity in a protected environment; distribution license and publisher/privacy contact; approved deployment/TLS/database/secret infrastructure and FCM/OAuth registrations when implemented; representative low/mid Android devices. These inputs do not replace the unfinished implementation above.
