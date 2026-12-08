# Wingman product requirements

Document: WINGMAN-MASTER-001 implementation baseline · 2026-11-28 · owner mandate v1.0.

**One companion. Any intelligence. Your memory. Your data. Your control.**

Wingman is an Android personal companion that owns identity, context, tasks, permissions and history independently of its AI provider. The complete release includes transparent memory, bounded proactive assistance and authorized cloud execution while the phone is offline. This document specifies required behavior; it does not claim that all behavior exists. Current evidence lives in `EXECUTION_LEDGER.md`, `DOT_PARITY.md` and `RELEASE.md`.

## Audience and release staging (MASTER_PLAN v2, 2026-12-08)

The first audience is **adults in India**:

- **Age:** 18 and over only. Onboarding asks for an age declaration, and there is no under-18 mode in 1.0.
- **Language:** English, Hindi and Hinglish.
- **Devices:** mostly budget Android phones on metered data.

Wingman must be useful with **no AI at all**: reminders, memory, brief, search and scam check. It adds free intelligence through an optional on-device model, and optionally through the user's own free OpenRouter key (ADR-007). Wingman never pays for a user's AI, runs a shared key, or hosts user content in 1.0.

Releases:

- **L1 public launch on Play India** (MASTER_PLAN v2.1, D27): the core loop only, with no closed beta of our own.
- **Updates U1–U5**, about monthly, reaching **1.0 complete**: device-only, with a recorded scope decision.
- **R3 full mandate,** adding cloud execution and sync.

1.0 is free with no ads and no analytics SDK. Revenue would need a new ADR. Section 4 of MASTER_PLAN v2 lists what ships in each release.

## Experience and scope

Start with a name, communication style and a provider connection. Local usage needs no Wingman account. Explain whether a request leaves the device before first transmission. Keep chat available while background work runs; show durable progress, interruption, errors and decisions the user needs to make. A response must not say a task is completed unless its required results have been verified.

The primary tabs are Companion, Memory, Reminders and Activity until M7. They then become Companion, Tasks, Outputs and Memory, and Activity becomes the history inside Tasks (MASTER_PLAN D23, ADR-006). Companion joins the home view and the conversation. Settings is a pushed screen, not a tab. Knowledge, integrations, AI configuration and privacy live in contextual destinations or settings rather than a wall of dashboards. Native light/dark styling, accessible text scaling, touch targets, meaningful motion and screen-reader semantics are required. The visual system is Quiet Intelligence (`design/DESIGN.md`): Warm Porcelain and Deep Graphite surfaces, Poppins for the interface and a serif voice for the companion. Muted Sage is reserved for the companion's presence. The identifying element is the original "pair" mark. Architecture must not prescribe ten top-level tabs.

## Functional acceptance groups

| ID | Required behavior | Gate / proof |
|---|---|---|
| P01 | Native Compose install/onboarding; useful local content without network | G1/G3; install, lifecycle and UI evidence |
| P02 | Configurable persistent companion name, personality, instructions, responsibilities, autonomy, avatar and voice | G3/G9; restart/provider-switch tests |
| P03 | BYOK catalog, model validation/discovery, streaming, cancellation, multiple connections, accurate capability gating | G2; two live independent providers plus contract tests |
| P04 | Cost/privacy-aware routing, role-specific models, explicitly authorized fallbacks, unknown-price denial | G2/G9; budget and concurrency tests |
| P05 | Conversation persistence, selective context, meaningful error/retry, attachments and memory references | G3/G9; offline/restart and multimodal tests |
| P06 | Working, episodic, semantic, procedural, prospective and knowledge memory with provenance | G4; lifecycle and retrieval tests |
| P07 | Memory review/search/edit/pin/retention/export/delete, collection disable and sensitive-category controls | G4; index deletion, correction, migration tests |
| P08 | Natural-language schedules with inspectable definitions, time zone and next occurrences; one-time, recurring, conditional and events | G5/G7; calendar/DST and ambiguity tests |
| P09 | Durable workflows, progress, history, bounded retries, cancellation, approvals, crash recovery | G5; kill/restart/fencing and effect reconciliation |
| P10 | Optional cloud/hybrid operation, authentication, encrypted secrets, durable worker, result sync, push, self-hosting | G6; phone-off and reconnection scenario |
| P11 | Useful event-driven proactivity with novelty, categories, quiet hours, daily cap, snooze, disable | G7; deterministic eligibility + device delivery tests |
| P12 | Trusted tool registry, outside-model permissions, argument validation and scoped expiring approval | G8; unauthorized action / injection tests |
| P13 | Official web/GitHub/mail/calendar/files/Drive/contact/document integrations, custom APIs and MCP with revocation | G8; integration-specific live evidence |
| P14 | Native speech input/output, interruption where supported, image/document/camera understanding | G9; permissions and real-device tests |
| P15 | Specialist workers with own tools/context/budget behind one identity | G9; only after single-agent reliability |
| P16 | Performance, battery, data durability, upgrades, backup/restore, privacy controls and operational visibility | G10; measured benchmarks + restoration exercises |
| P17 | Signed APK/AAB, deployment, checksums/SBOM, release metadata, independent security review and maintenance SOP | G11; release checklist and canonical artifacts |

## Mode contract

| Mode | Execution | Data available remotely | Honest limit |
|---|---|---|---|
| Local | Android jobs and local store | Only individually authorized AI requests | No work while powered off; OS may delay jobs |
| Hybrid (preferred) | Explicit cloud-assigned workflows, local personal store | A reviewed context package, required secret references and tool grants | Cloud cannot use local-only facts it has not received |
| Cloud | Remote workflow/store with authenticated client sync | Data expressly chosen for remote storage/processing | Requires deployed service, account, availability and budget |

No mode silently uploads the entire memory database. Changing model never changes identity or task ownership. Changing execution authority requires an explicit atomic handoff with prior authority retired, never two independent schedulers racing.

## Safety, privacy and cost defaults

Default: manual external actions; local storage; no remote synchronization; no sensitive-memory extraction; no proactive outbound delivery until enabled; no paid inference; no automatic fallback to a new provider; no continuous microphone. Connecting an app does not authorize monitoring or sending information to other people. Quiet hours and frequency suppressions still apply to routine completions.

Confirmed personal facts cannot be silently overwritten by model inference. Show proposed changes and preserve source/version history. Deletion covers app-controlled indexes and sync replicas, with disclosed backup aging; provider retention requires separate provider controls and cannot be promised by Wingman.

## Release contract

The full mandate is the R3 scope. 1.0 India is a recorded reduction: cloud execution and sync, scenarios S10 and S11, and the cloud halves of S16 and S17 move to R3 (MASTER_PLAN D08–D09). It is disclosed in the app and in KNOWN_LIMITATIONS. Intermediate builds are development artifacts, not a reduced definition of production. Optional provider breadth and specialist support can be clearly staged, but none of the 23 release scenarios can be waived by marking a screen complete. `ROADMAP.md` maps all gates. No fabricated parity, pricing, deployment or performance claim is acceptable.
