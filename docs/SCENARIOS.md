# Release scenarios and DOT_PARITY milestone mapping

Status: **Planned mapping; no scenario or DP row is advanced by I1.** This file only maps the 23 release scenarios (ROADMAP) and the 41 DOT_PARITY rows (DP34–DP41 added 2026-12-08 with ADR-006) to the milestones of MASTER_PLAN section 5. It records no implementation, test or verification evidence. Scenario names, gates, artifacts, capabilities and priorities are copied from `docs/ROADMAP.md` and `docs/DOT_PARITY.md` and are checked for drift by `tests/release/test_planning_tables.py`.

S19 note (2026-12-09): restore from an export ships at L1, so S19 has no deferral (the former `S19.restore` allowance is removed from `releases/release_scopes.json`). Implemented with unit, FFI and JVM tests; the on-device run and independent review are still pending, so S19 is not verified.

Milestone rule: a gate maps to milestones G1 -> M0, G2 -> M2/M3, G3 -> M4, G4 -> M5/M6, G5 -> M7, G6 -> M10, G7 -> M9, G8 -> M8/M11 (G8a = M8), G9 -> M12, G10 -> M13, G11 -> M14. A scenario with several gates lists every milestone. Only P2 DP rows may be deferred, each with a reason; mandatory (P0/P1) scope is never deferred.

## Release scenarios

| ID | Scenario | Gate | Milestone | Required artifact | Deferral reason |
|---|---|---|---|---|---|
| S01 | New user installs | G1/G11 | M0, M14 | signed install video/log/device matrix |  |
| S02 | Creates companion | G3 | M4 | UI test + persisted record |  |
| S03 | Supported free API connected | G2 | M2, M3 | live account/model free-tier evidence |  |
| S04 | Reliable conversation | G2/G3 | M2, M3, M4 | stream/error/cancel + live transcript with secrets removed |  |
| S05 | Memory across conversations | G4 | M5, M6 | source-aware retrieval tests |  |
| S06 | Provider switch preserves identity | G3 | M4 | two-provider restart scenario |  |
| S07 | Relevant proactivity | G7 | M9 | eligibility and device-delivery cases |  |
| S08 | Natural-language schedule | G5 | M7 | parsed proposal, confirmed next occurrence |  |
| S09 | Process survival | G5 | M7 | kill/restart occurrence history |  |
| S10 | Cloud while phone offline | G6 | M10 | remote worker log with device off |  |
| S11 | Reconnection sync | G6 | M10 | cursor/duplicate/conflict results |  |
| S12 | Rate-limit recovery | G2 | M2, M3 | Retry-After/backoff/cancel contracts + live where safe |  |
| S13 | Unauthorized paid usage blocked | G2/G9 | M2, M3, M12 | atomic reservation and route rejection tests |  |
| S14 | Unauthorized tools blocked | G8 | M8, M11 | adversarial grant/schema tests |  |
| S15 | Memory inspection/correction | G4 | M5, M6 | UI/version/conflict evidence |  |
| S16 | Memory deletion | G4/G6 | M5, M6, M10 | FTS/vector/replica deletion and backup disclosure |  |
| S17 | Workflow recovery | G5/G6 | M7, M10 | crash window and lease fencing suite |  |
| S18 | No duplicate external actions | G5/G8 | M7, M8, M11 | receipts, provider idempotency/reconciliation |  |
| S19 | Data export | G4/G11 | M5, M6, M14 | schema/content/integrity and restore validation |  |
| S20 | Safe upgrades | G10 | M13 | prior realistic database migration/rollback |  |
| S21 | Performance budgets | G10 | M13 | physical-device raw results |  |
| S22 | Battery acceptable | G10 | M13 | controlled physical-device workload |  |
| S23 | Independent verification | G11 | M14 | reviewer identity, findings, fixes, exact reviewed commit |  |

## DOT_PARITY DP -> milestone

| ID | Capability | Priority | Milestone | Deferral reason |
|---|---|---|---|---|
| DP01 | Personal identity | P0 | M4 |  |
| DP02 | Persistent instructions | P0 | M4, M8 |  |
| DP03 | Ongoing responsibility | P0 | M4, M7 |  |
| DP04 | Selective context | P0 | M5 |  |
| DP05 | Persistent personal memory | P0 | M5 |  |
| DP06 | Cloud execution | P0 | M10 |  |
| DP07 | Fixed schedules | P0 | M7 |  |
| DP08 | Event monitoring | P1 | M9 |  |
| DP09 | Read-only proactive research | P0 | M8, M9 |  |
| DP10 | Adaptive follow-up | P0 | M7, M9 |  |
| DP11 | Parallel delegated work | P1 | M12 |  |
| DP12 | Mid-work steering | P0 | M7 |  |
| DP13 | Permission review | P0 | M1a, M8 |  |
| DP14 | Integrations and revocation | P1 | M11 |  |
| DP15 | Browser login and takeover | P1 | M11 |  |
| DP16 | Activity and results | P0 | M7 |  |
| DP17 | Stop scope | P0 | M7, M10 |  |
| DP18 | User-initiated voice | P1 | M4, M12 |  |
| DP19 | Cross-channel continuity | P1 | M10, M11 |  |
| DP20 | Attachments | P1 | M12 |  |
| DP21 | Attention preferences | P0 | M9 |  |
| DP22 | Verify actual outcomes | P0 | M7 |  |
| DP23 | Granular memory deletion | P0 | M5, M6 |  |
| DP24 | Optional local computer | P2 | - | ROADMAP 'Additional scope': future capability, not a first Android-release claim |
| DP25 | Outbound voice calls | P2 | - | ROADMAP 'Additional scope': future capability, not a first Android-release claim |
| DP26 | BYOK and provider switching | P0 | M2, M3 |  |
| DP27 | Semantic retrieval internals | P0 | M6 |  |
| DP28 | Deterministic quiet hours and quotas | P0 | M9 |  |
| DP29 | Free-only budgets | P0 | M2, M3 |  |
| DP30 | Self-hosting and local inference | P1 | M3, M10 |  |
| DP31 | Performance and battery targets | P0 | M13 |  |
| DP32 | Quiet task/output separation | P1 | M7 |  |
| DP33 | Agent security boundaries | P0 | M8, M12 |  |
| DP34 | Topic spaces with scoped memory | P1 | M4, M5, M6 |  |
| DP35 | Incognito conversations | P1 | M4, M5 |  |
| DP36 | Past-conversation search | P1 | M4, M8 |  |
| DP37 | Daily brief | P1 | M7, M8, M9, M11 |  |
| DP38 | Versioned outputs | P1 | M7, M8, M12 |  |
| DP39 | On-demand skills | P1 | M5, M8, M11 |  |
| DP40 | Multi-step research reports | P1 | M7, M8, M10 |  |
| DP41 | Non-blocking approvals and refused actions | P0 | M1a, M7, M8, M11 |  |
