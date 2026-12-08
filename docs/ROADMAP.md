# Delivery roadmap and gates

No calendar promise substitutes for evidence. G0 design approval authorizes implementation, not production. Incremental branches are reviewed and merged only after their relevant tests pass. Full release stays blocked until G11.

| Gate | Deliverable and dependency | Acceptance proof | Current status |
|---|---|---|---|
| G0 | Repository inspection; Dot/competitor research; architecture; risks; dependencies; cost/performance/security; roadmap | independent plan review with blocking findings resolved | Passed — `reviews/G0_REVIEW.md` |
| G1 | Native Android + Rust bridge, store/migrations, CI, errors, config | reproducible APK build, bridge roundtrip, host/Android foundation tests | Passed — independent review of e70fc79; clean cross-host native/unsigned APK/AAB equality and exact API26/API36 installed suite in CI46143582324 |
| G2 | Shared AI gateway, two protocols, discovery, streaming/cancel, limits/errors/usage | mock contracts **and two actual authorized, terms-eligible independent provider connections** | Partial protocols tested; blocked on two live eligible providers and remaining capabilities |
| G3 | Companion/onboarding/conversations/context | identity/history survives restart and switching providers | Partial identity/history/context implemented; native creation and Activity/ViewModel reopen tested; process-death and live-switch acceptance pending |
| G4 | Memory lifecycle/management/knowledge/hybrid retrieval | correctness, confirmed fact protection, index deletion, persistence, representative performance | Manual lifecycle/FTS and installed corrections/JNI deletion tested; semantic extraction/consolidation/knowledge and full acceptance incomplete |
| G5 | Natural-language proposals, scheduling, durable runs/budgets/cancel | process kill/restart, no duplicate external effects, timezone/recurrence | Durable once/daily reminders, installed review/save and WorkManager reconciliation tested; general workflows and process-death/device delivery acceptance pending |
| G6 | Authenticated cloud API/queue/worker/secrets/push/sync/self-host | device powered off during run, reconnection reconciles results, isolation evidence | Single-user reminder server tested; Android sync/FCM/context/cloud acceptance incomplete |
| G7 | Proactive decision engine, events/follow-ups/control | relevant authorized updates, quiet hours/caps/dedupe/disable verified | Deterministic notification policy tested; autonomous relevance/follow-ups incomplete |
| G8 | Tools and official integrations/MCP | live authorized success plus unauthorized/injection denial | Policy primitive tested; integrations/tools/executor incomplete |
| G9 | Voice/multimodal/documents/specialists/advanced routing | real device usability, interruption, bounded collaboration, no core regression | Planned — advanced interaction not implemented |
| G10 | Product, security, accessibility/performance/battery | agreed real device targets, measured battery, recovery/security review | Blocked — representative device/performance/battery/upgrade evidence absent |
| G11 | Signed APK/AAB, hosted service, documentation/SBOM/release | all 23 scenarios + independent verification; owner publication inputs | Blocked — full scope, independent production review and owner inputs absent |

## Releases and scope decisions (MASTER_PLAN v2, 2026-12-08)

MASTER_PLAN v2 is the single plan, and its decision log governs sequencing and scope. Gate definitions above are unchanged except as follows:

- **G2 second connection.** The on-device LiteRT-LM route (ADR-007) is the second independent connection. Scenario 3 is met by OpenRouter free. The Gemini free tier is excluded by its terms (D04, D05). No paid route is built for 1.0 (D06).
- **Releases** (D27, v2.1; replaces D09's R1 closed beta):
  - **L1 public launch on Play India**, about W+10, a smaller first release with no beta of our own;
  - **updates U1–U5**, about monthly; **1.0 complete** (G11 at 1.0 scope) is reached at U5;
  - **R3 full mandate**.
- **G2 closes at U1**, when the on-device route ships. L1 runs on rungs 0 and 2.
- **Device evidence without a device lab** (D28, D29). G10's "real device targets" are measured where possible on Firebase Test Lab's free quota or the owner's phone; otherwise they stay targets, and the emulator matrix plus the in-app Reminder health page carry release decisions. Staged rollouts and Play vitals catch field failures (D33).
- **1.0 scope exceptions.** 1.0 needs every release scenario except S10 and S11, and except the cloud halves of S16 and S17. Those four belong to G6 and move to R3 (D08). This is an explicit, recorded scope decision under maintenance rule 5 of DOT_PARITY, not a silent deferral. The app and KNOWN_LIMITATIONS must state it.
- **Audience.** 1.0 targets adults in India: English, Hindi, Hinglish, budget phones, 18+ only (D01, D02).

## Coherent implementation increments

The list below is the original G0 ordering, kept for history. The current order is MASTER_PLAN v2 section 10.


1. **Local correctness:** real SQLite identity/conversation/memory, versioned export, deterministic scheduling/policy/proactive engines, migration/recovery tests. Establish bridge and native UI with functional local actions.
2. **Connected conversation:** Gemini/OpenAI-compatible protocol code, model discovery, streaming/error/cancel, explicit data-sharing and free/paid configuration. Test synthetic contracts then authorized eligible live endpoints. Gemini consumer configuration remains on policy hold under current terms; select eligible consumer providers independently of protocol support.
3. **Durable responsibilities:** local task occurrence ledger/WorkManager; reminder proposal/confirmation; activity and notification controls. Add pure research tools before external writes.
4. **Cloud continuity:** server auth and PostgreSQL queue with lease fencing, context grants/secrets, results/outbox/sync and FCM. End-to-end offline-phone tests before claiming always-on behavior.
5. **Memory depth and tools:** proposal extraction/review, semantic retrieval/model migration, knowledge ingestion, OAuth/MCP integrations with scoped grants.
6. **Advanced experience:** speech/attachments/specialists after earlier reliability gates; polish, accessibility, performance and battery profiling.
7. **Release:** independent audits, upgrade/restore exercise, signing, release artifacts/metadata and Play readiness. A development APK does not become official by renaming it.

## Pending feature: personal messaging replies (G8 follow-up)

**Status: Planned.** Start with personal WhatsApp on Android, then evaluate other messengers individually. Do not imply universal messenger support or make this a requirement for the first Android release.

- **Ask first by default.** With separately granted notification access, prepare a reply for an enabled chat. Show the exact app, chat and editable reply; send only after explicit approval, or let the user skip it.
- **Optional advance permission.** The user can pre-approve a revocable, time-limited rule for a specific app and chats, trigger and fixed reply. Start with one-to-one chats. Skip ambiguous, group or sensitive messages by default. Permission to read notifications is not permission to send or to share message contents with a cloud model.
- **Verify per app.** Test Android's notification direct-reply action on a real phone where the messenger exposes it. If unavailable, stale or ambiguous, leave a draft for manual sending. Do not use accessibility auto-tapping as a fallback.
- **Acceptance.** Using fictional messages, verify approved and pre-approved sends, edit and skip, duplicate event handling, rule expiry/revocation, no send to the wrong chat, and clear send receipts. Treat uncertain delivery as uncertain and do not blindly retry. Keep message contents local unless the user separately authorizes cloud processing.

## Pending feature: Claude Duet workspace behaviors (DP34–DP41)

**Status: Planned; ADR-006 accepted 2026-12-08.** It covers:

- a main thread with spaces, whose memory is shared or isolated;
- incognito conversations;
- past-conversation search;
- a daily brief;
- versioned private outputs;
- on-demand skills;
- research on shared material;
- approvals that do not block other work, plus a forbidden action class.

MASTER_PLAN v2.1 section 4 places each item in L1, an update U1–U5, or R3. The deterministic brief v0 (E1) starts now (D14).

## All 23 release scenarios

| # | Scenario | Gate | Required artifact |
|---|---|---|---|
| 1 | New user installs | G1/G11 | signed install video/log/device matrix |
| 2 | Creates companion | G3 | UI test + persisted record |
| 3 | Supported free API connected | G2 | live account/model free-tier evidence |
| 4 | Reliable conversation | G2/G3 | stream/error/cancel + live transcript with secrets removed |
| 5 | Memory across conversations | G4 | source-aware retrieval tests |
| 6 | Provider switch preserves identity | G3 | two-provider restart scenario |
| 7 | Relevant proactivity | G7 | eligibility and device-delivery cases |
| 8 | Natural-language schedule | G5 | parsed proposal, confirmed next occurrence |
| 9 | Process survival | G5 | kill/restart occurrence history |
| 10 | Cloud while phone offline | G6 | remote worker log with device off |
| 11 | Reconnection sync | G6 | cursor/duplicate/conflict results |
| 12 | Rate-limit recovery | G2 | Retry-After/backoff/cancel contracts + live where safe |
| 13 | Unauthorized paid usage blocked | G2/G9 | atomic reservation and route rejection tests |
| 14 | Unauthorized tools blocked | G8 | adversarial grant/schema tests |
| 15 | Memory inspection/correction | G4 | UI/version/conflict evidence |
| 16 | Memory deletion | G4/G6 | FTS/vector/replica deletion and backup disclosure |
| 17 | Workflow recovery | G5/G6 | crash window and lease fencing suite |
| 18 | No duplicate external actions | G5/G8 | receipts, provider idempotency/reconciliation |
| 19 | Data export | G4/G11 | schema/content/integrity and restore validation |
| 20 | Safe upgrades | G10 | prior realistic database migration/rollback |
| 21 | Performance budgets | G10 | physical-device raw results |
| 22 | Battery acceptable | G10 | controlled physical-device workload |
| 23 | Independent verification | G11 | reviewer identity, findings, fixes, exact reviewed commit |

## External prerequisites, not assumed away

Authorized provider API keys and account billing classification; Play/publisher and privacy/legal details; long-lived release signing identity in a protected environment; chosen distribution license; deployment owner/TLS/domain/PostgreSQL credentials/secret key; FCM project/config/service identity; OAuth registrations for integrations; representative physical devices. No charges or secret/signing identities are created silently. Continue all reversible implementation/testing while these are unavailable; record exact blocked scenarios.

## Additional scope beyond the 23 scenarios

The 23 scenarios are minimum release checks, not the entire mandate. Every P01–P17 requirement and P0/P1 parity row must have a disposition and evidence before release. Cloud browser operations/manual takeover (DP15, mandate§31/35) belong to the integration/security owner at G8: isolated browser, no credential exposure, explicit control handoff, resumption/revocation/egress tests; currently planned. Cross-device identity and audience restrictions (DP19,§16/32/55) belong to sync/security at G6/G8: private context never crosses to another audience without a grant. Third-party messaging channels themselves are optional future adapters because the mandate requires Android, not a Slack/SMS client. DP24 desktop control and DP25 outbound phone calls are future capabilities rather than first Android-release claims. Optional specialist complexity is G9 after single-agent reliability. Mandatory cloud/offline/sync, provider, memory and control requirements cannot be silently deferred.
See `MASTER_PLAN.md` for the sequenced owner plan and workflow operating model (Planned).
