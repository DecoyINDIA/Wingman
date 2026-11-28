# Dot capability and delivery matrix

Owner requirement: **WINGMAN-MASTER-001**. Research baseline: **2026-11-28**.

This matrix is a specification and evidence ledger. The [research report](research/DOT_RESEARCH.md) contains the source register, methodology, limits, and secondary comparison. No hands-on Dot session was performed. `Verified` below means **documented by an official primary source**, not independently tested by Wingman's team.

## Status rules

Two independent status axes are mandatory:

- **Reference evidence:** `Verified`, `Inferred`, or `Unverified`.
- **Wingman delivery:** `Planned`, `Implemented`, `Tested`, or `Independently verified`. A partial implementation must say which part exists. Promotion requires the evidence path and review identity, not a screen or compilation alone.

For every row below, initial **Wingman implementation status is Planned; test evidence is None — not executed; independent verification is Pending**. This explicit initial status applies to each row until replaced in the delivery ledger. No capability is complete at this research baseline.

Priority: **P0** release-critical under the mandate; **P1** required staged expansion; **P2** future extension outside the Android first-release path. These priorities order work; they do not waive the mandate's final release gates.

## Reference evidence

| ID | Capability | Reference product | Evidence and source | Reference status | Documented behavior or evidence limit |
| --- | --- | --- | --- | --- | --- |
| DP01 | Personal identity | ChatGPT Dot | [D02 — Getting started](https://learn.chatgpt.com/docs/dots/getting-started) | Verified | Setup includes a name and customizable appearance. |
| DP02 | Persistent instructions | ChatGPT Dot | [D06 — Controls](https://learn.chatgpt.com/docs/dots/controls) | Verified | Companion-specific preferences and scoped action rules. |
| DP03 | Ongoing responsibility | ChatGPT Dot | [D01 — Overview](https://learn.chatgpt.com/docs/dots) | Verified | Work continues between conversations; priorities can change. |
| DP04 | Selective context | ChatGPT Dot | [D03 — Tasks and memory](https://learn.chatgpt.com/docs/dots/tasks-and-memory) | Verified | Selected context and saved notes differ from full transcripts. |
| DP05 | Persistent personal memory | ChatGPT Dot | [D03 — Tasks and memory](https://learn.chatgpt.com/docs/dots/tasks-and-memory) | Verified | Notes preserve preferences, decisions, and ongoing work. |
| DP06 | Cloud execution | ChatGPT Dot | [D04 — Computers and apps](https://learn.chatgpt.com/docs/dots/computers-and-apps) | Verified | Remote work can continue with personal devices off. |
| DP07 | Fixed schedules | ChatGPT Dot | [D03 — Tasks and memory](https://learn.chatgpt.com/docs/dots/tasks-and-memory) | Verified | Recurrence records instructions, timing, time zone, and destination. |
| DP08 | Event monitoring | ChatGPT Dot | [D02 — Getting started](https://learn.chatgpt.com/docs/dots/getting-started) | Verified | Supported events can trigger explicitly configured work. |
| DP09 | Read-only proactive research | ChatGPT Dot | [D09 — Security](https://learn.chatgpt.com/docs/enterprise/dots-security) | Verified | Background research reads authorized sources and saves notes. |
| DP10 | Adaptive follow-up | ChatGPT Dot | [D01 — Overview](https://learn.chatgpt.com/docs/dots) | Verified | Companion can decide when to pause and resume. |
| DP11 | Parallel delegated work | ChatGPT Dot | [D03 — Tasks and memory](https://learn.chatgpt.com/docs/dots/tasks-and-memory) | Verified | Background agents and separate task conversations support parallel work. |
| DP12 | Mid-work steering | ChatGPT Dot | [D01 — Overview](https://learn.chatgpt.com/docs/dots) | Verified | User can provide new direction while work runs. |
| DP13 | Permission review | ChatGPT Dot | [D06 — Controls](https://learn.chatgpt.com/docs/dots/controls) | Verified | Action review can allow, request approval, or require handoff. |
| DP14 | Integrations and revocation | ChatGPT Dot | [D07 — Help Center](https://help.openai.com/en/articles/20001530-getting-started-with-your-dot) | Verified | Connections can be removed; previously obtained information may remain. |
| DP15 | Browser login and takeover | ChatGPT Dot | [D04 — Computers and apps](https://learn.chatgpt.com/docs/dots/computers-and-apps) | Verified | Private sign-in and explicit user control support blocked work. |
| DP16 | Activity and results | ChatGPT Dot | [D06 — Controls](https://learn.chatgpt.com/docs/dots/controls) | Verified | Activity exposes work, outputs, and outstanding input requests. |
| DP17 | Stop scope | ChatGPT Dot | [D06 — Controls](https://learn.chatgpt.com/docs/dots/controls) | Verified | Main-task pause, child cancellation, and recurrence cancellation differ. |
| DP18 | User-initiated voice | ChatGPT Dot | [D05 — Channels](https://learn.chatgpt.com/docs/dots/channels) | Verified | Calls coexist with messaging; assigned work may outlast calls. |
| DP19 | Cross-channel continuity | ChatGPT Dot | [D05 — Channels](https://learn.chatgpt.com/docs/dots/channels) | Verified | One companion uses selected context across distinct channel conversations. |
| DP20 | Attachments | ChatGPT Dot | [D07 — Help Center](https://help.openai.com/en/articles/20001530-getting-started-with-your-dot) | Verified | Conversation accepts file and photo attachments. |
| DP21 | Attention preferences | ChatGPT Dot | [D08 — Walkthrough](https://learn.chatgpt.com/training/walkthroughs/personalize-your-dot) | Verified | Users can refine which updates merit attention. |
| DP22 | Verify actual outcomes | ChatGPT Dot | [D08 — Walkthrough](https://learn.chatgpt.com/training/walkthroughs/personalize-your-dot) | Verified | Review sources and actual outputs despite run completion. |
| DP23 | Granular memory deletion | ChatGPT Dot | [D09 — Security](https://learn.chatgpt.com/docs/enterprise/dots-security) | Verified limitation | Individual Dot-owned memory deletion is not documented as supported; whole-Dot deletion is specified. |
| DP24 | Optional local computer | ChatGPT Dot | [D02 — Getting started](https://learn.chatgpt.com/docs/dots/getting-started) | Verified | Local device access is optional and separately connected. |
| DP25 | Outbound voice calls | ChatGPT Dot | [D05 — Channels](https://learn.chatgpt.com/docs/dots/channels) | Verified limitation | Dot-initiated calls are described as planned after launch. |
| DP26 | BYOK and provider switching | Wingman differentiation | Mandate §§12–15; no confirming Dot source | Unverified for Dot | No public BYOK or arbitrary provider switching established by this research. |
| DP27 | Semantic retrieval internals | ChatGPT Dot | [D03 — observable context only](https://learn.chatgpt.com/docs/dots/tasks-and-memory) | Inferred | Retrieval behavior does not establish embeddings, database, or ranking architecture. |
| DP28 | Deterministic quiet hours and quotas | Wingman differentiation | Mandate §§26–27; no confirming Dot source | Unverified for Dot | Exact notification gating algorithm and controls not established. |
| DP29 | Free-only budgets | Wingman differentiation | Mandate §§49–51; no confirming Dot source | Unverified for Dot | Free-provider budget guarantees not established. |
| DP30 | Self-hosting and local inference | Wingman differentiation | Mandate §§12, 31–33; no confirming Dot source | Unverified for Dot | Public self-hosted or on-device Dot distribution not established. |
| DP31 | Performance and battery targets | Wingman requirement | Mandate §§42–48; no reference measurements | Unverified for Dot | No comparable device benchmark or battery measurements collected. |
| DP32 | Quiet task/output separation | Claude Duet | [C01 — Official guide](https://support.claude.com/en/articles/17631495-get-started-with-claude-duet) | Verified | Dedicated task/results surfaces; user decides final task completion. |
| DP33 | Agent security boundaries | Grok Bot | [X01 — FAQ](https://docs.x.ai/grok-bot/faq) | Verified | Account Bots share a cloud computer; separate Bots are not isolation. |

## Wingman specification

The implementation approaches below are proposed Wingman decisions, not reverse-engineered internals of another product. Android limitations are engineering constraints to verify against platform documentation in the architecture review.

| ID | Expected Wingman behavior and proposed implementation | Technical dependencies | Android limitations | Priority | Acceptance criterion |
| --- | --- | --- | --- | --- | --- |
| DP01 | Persist companion UUID, name, avatar selection, personality, and preferences independently of provider. | Versioned local storage; Compose onboarding | Process death must not reset setup. | P0 | Rename, kill process, restart, and switch provider; identity and preferences remain identical. |
| DP02 | Store permanent instructions separately from enforceable grants; show editable settings. | Core identity/settings; permission evaluator | Secure settings must survive app upgrades. | P0 | Edit style without changing grants; untrusted content cannot modify either. |
| DP03 | Persist goals, responsibilities, tasks, and acceptance evidence; report unfinished work truthfully. | Core state machine; durable store; task UI | Local execution is not continuously available. | P0 | Return after restart and inspect the same responsibility, unresolved steps, and results. |
| DP04 | Assemble bounded relevant history and memory; label provenance and untrusted retrieval. | Retrieval; context budget; provider gateway | Retrieval stays off main thread and within RAM limits. | P0 | Unrelated sensitive memory is absent from request; context stays within configured budget. |
| DP05 | Structured memory types, source/confidence metadata, confirmation, edits, retention, and migrations. | Storage; memory processor; review UI | Durable local-first state; no synchronous UI database scans. | P0 | Confirmed fact persists; contradictory extraction becomes a proposal, not silent replacement. |
| DP06 | Run approved workflows remotely; retain results for later synchronization. | Rust API/worker; PostgreSQL; authentication; sync; credentials | A switched-off phone cannot run or receive push. | P0 | Turn phone off, execute a server task, reconnect, and reconcile one result without duplicate action. |
| DP07 | Parse natural language into inspectable normalized trigger definitions; persist next run and IANA zone. | Scheduler; time-zone database; WorkManager/cloud dispatcher | Local background timing is best effort; exact-time promises require separate support. | P0 | Daily and weekly fixtures survive restart, DST transitions, pause, and cancellation. |
| DP08 | Explicit source-scoped monitor definitions with event deduplication and webhook validation. | Integration APIs; event store; queue | Delivery can be delayed offline; wakeups are constrained. | P1 | Connecting a service alone starts no monitor; repeated signed event creates one run. |
| DP09 | Restrict spontaneous research to authorized read tools; persist findings; gate notifications separately. | Read-only tool scope; provenance; budget; notification policy | Heavy research belongs in cloud when phone unavailable. | P0 | A research result containing a send instruction cannot authorize any write. |
| DP10 | Persist bounded next-check decisions using deterministic triggers first; reject indefinite reasoning loops. | Scheduler; task limits; proactive policy | No always-running Android thinking process. | P0 | Each follow-up has a reason and next wakeup; budget exhaustion pauses visibly. |
| DP11 | Add specialists only after single-agent reliability; grants and budgets cannot exceed parent scope. | Agent registry; isolated task context; bounded concurrency | Limit native/FFI work and network concurrency. | P1 | Child request exceeding parent grant is denied; cancellation and budget propagate. |
| DP12 | Version task instructions and cancel/reconcile obsolete work at safe checkpoints. | Durable task versions; cancellation; event log | Reconnection must deliver steering in causal order. | P0 | A changed recipient or instruction invalidates stale pending approval and prevents stale writes. |
| DP13 | Evaluate scoped permissions outside models; bind approval to exact action, target, payload, and expiry. | Security policy; approval store; tool schemas | User authentication and foreground handoff may be required. | P0 | Unknown tool, revoked grant, modified payload, expired approval, and unpaid authorization all fail closed. |
| DP14 | Official APIs/OAuth where available; scoped credentials; explicit disconnect and derived-data deletion options. | OAuth clients; encrypted vault; integration adapters | Browser auth callback and OS permissions are separate. | P1 | Revocation blocks queued and fresh actions; disconnection screen states retained-data behavior. |
| DP15 | Separate browser execution boundary; hold workflows for secure manual login/takeover when required. | Isolated browser worker; session vault; handoff transport; egress policy | Human interaction requires foreground UI; no accessibility bypass. | P1 | Credentials never reach prompts/logs; control transfer suspends automation until returned. |
| DP16 | Activity records state changes, safe tool summaries, output links, approvals, failures, and recovery. | Event log; pagination; task/result models | Do not load entire history into memory. | P0 | User can trace a result to execution evidence and act on each blocking state. |
| DP17 | Separate pause/cancel controls plus explicit global emergency stop; explain completed side effects. | Cancellation tokens; durable stop epoch; scheduler and worker checks | Push may be unavailable; server must enforce remote stop. | P0 | Global stop blocks new actions and scheduled dispatch; narrow pause does not falsely claim global cancellation. |
| DP18 | Native speech input/TTS with text fallback; stop playback and recording explicitly; optional advanced voice. | Android speech APIs; lifecycle; microphone permission | Speech availability, language support, network needs, and audio focus vary. | P1 | Permission denial, incoming call, interruption, backgrounding, and unavailable voice all recover to text. |
| DP19 | Preserve identity across authorized clients; bind each conversation and destination to an audience. | Sync identity; channel adapters; disclosure policy | Push tokens rotate; mobile sessions can expire. | P1 | Private context cannot be sent to a group without matching disclosure authorization. |
| DP20 | Scoped file/photo import, bounded parsing, metadata checks, and explicit provider sharing. | Storage Access Framework; parsers; vision-capable provider | URI permissions can expire; large attachments need bounded processing. | P1 | Unsupported/encrypted/oversized files fail clearly; imported content cannot become authority. |
| DP21 | Categorized updates, useful change detection, deduplication, quiet hours, and pause. | Proactive engine; notification history; settings | Notification permission and Do Not Disturb affect delivery. | P0 | Routine duplicates are suppressed; important result remains visible in-app if notification is denied. |
| DP22 | Separate run outcome from verified goal completion; require evidence before completion claim. | Outcome model; verification checks; result links | Offline UI must show pending verification honestly. | P0 | Tool error or missing artifact cannot become completed work; user sees unresolved acceptance criteria. |
| DP23 | Exceed reference: inspect, edit, delete, export memories and derived indexes; propagate tombstones. | Memory/source links; FTS/vector indexes; sync; backup policy | Offline replicas require eventual deletion reconciliation. | P0 | Deleted memory vanishes from retrieval/export, queued context is invalidated, sync cannot resurrect it. |
| DP24 | Keep future desktop execution an optional adapter; first Android release has no arbitrary local-computer control. | Future paired runtime and explicit device grant | Android cannot stand in for an unrestricted desktop shell. | P2 | No UI claims device-control support until pairing, revocation, and unavailable-device scenarios pass. |
| DP25 | Do not require outbound calling for first release; use authorized notifications and user-started voice. | Optional future telephony service and consent | Calling, background audio, and store policies require separate design. | P2 | Product copy does not claim outbound calling; voice action starts only after user input. |
| DP26 | BYOK gateway; provider adapters; user-owned model choices and provider-independent state. | Keystore; HTTP; streaming parser; capability registry | Secrets excluded from backups/logs; network/cancellation handled. | P0 | Two live providers pass the same conversation contract; switch preserves identity, memory, tasks, and permissions. |
| DP27 | Select structured/full-text retrieval first; add portable embeddings only when justified by measured relevance. | SQLite FTS; embedding metadata/versioning; migration | Avoid whole-database RAM loads and excessive boundary crossings. | P0 | Fixed relevance fixtures and 1k/10k/50k/100k performance sets pass; embedding migration preserves facts. |
| DP28 | Enforce notification quotas and quiet hours deterministically before optional relevance scoring. | IANA zones; atomic quota counters; deduplication | OS may delay presentation; application cannot guarantee delivery. | P0 | Boundary times, travel/time-zone changes, duplicate events, and concurrent workers respect caps. |
| DP29 | Free-only mode denies unknown/paid routes; reserve budgets before requests; reconcile actual usage. | Price/capability metadata; usage ledger; routing policy | Provider quota APIs may not exist; estimates must be labeled. | P0 | Free exhaustion never silently selects paid; parallel requests cannot overspend reserved allowance. |
| DP30 | Local, hybrid, and self-hosted cloud modes with explicit data/credential requirements. | Docker; PostgreSQL; managed secrets; optional local-model runtime | On-device model size/RAM varies; offline mode has limited capabilities. | P1 | Deployment guide produces healthy service; UI accurately reports unavailable cloud/on-device features. |
| DP31 | Define device, dataset, build, and measurement procedure before claiming performance. | Benchmarks; Macrobenchmark; profiles; battery measurement | Host unit tests cannot establish Android startup/FPS/battery. | P0 | Published p95, APK-size, memory, and battery evidence satisfies documented device-class budgets. |
| DP32 | Keep main conversation quiet; task details hold routine progress; distinguish completion from acceptance. | Activity/task UI; evidence-backed outcome state | Navigation and state restoration must work after process death. | P1 | User finds pending decisions and outputs without scrolling through tool noise. |
| DP33 | Never treat a persona as isolation; explicitly constrain task tools, context, secrets, and execution resources. | Security scopes; sandbox boundary; tenant isolation | Sharing one app process does not imply safe tool isolation. | P0 | Specialist and tenant tests prove one scope cannot read or act through another's grants. |

## Delivery evidence ledger

All initial rows intentionally remain planned. Update each row only when the named evidence exists in the repository or an accessible CI/device report. A review of this plan does not promote implementation status.

| Capability IDs | Implementation status | Test evidence | Independent verification |
| --- | --- | --- | --- |
| DP01 | Planned | None — not executed | Pending |
| DP02 | Planned | None — not executed | Pending |
| DP03 | Planned | None — not executed | Pending |
| DP04 | Planned | None — not executed | Pending |
| DP05 | Planned | None — not executed | Pending |
| DP06 | Planned | None — not executed | Pending |
| DP07 | Planned | None — not executed | Pending |
| DP08 | Planned | None — not executed | Pending |
| DP09 | Planned | None — not executed | Pending |
| DP10 | Planned | None — not executed | Pending |
| DP11 | Planned | None — not executed | Pending |
| DP12 | Planned | None — not executed | Pending |
| DP13 | Planned | None — not executed | Pending |
| DP14 | Planned | None — not executed | Pending |
| DP15 | Planned | None — not executed | Pending |
| DP16 | Planned | None — not executed | Pending |
| DP17 | Planned | None — not executed | Pending |
| DP18 | Planned | None — not executed | Pending |
| DP19 | Planned | None — not executed | Pending |
| DP20 | Planned | None — not executed | Pending |
| DP21 | Planned | None — not executed | Pending |
| DP22 | Planned | None — not executed | Pending |
| DP23 | Planned | None — not executed | Pending |
| DP24 | Planned — future adapter | None — not executed | Pending |
| DP25 | Planned — future optional capability | None — not executed | Pending |
| DP26 | Planned | None — not executed | Pending |
| DP27 | Planned | None — not executed | Pending |
| DP28 | Planned | None — not executed | Pending |
| DP29 | Planned | None — not executed | Pending |
| DP30 | Planned | None — not executed | Pending |
| DP31 | Planned | None — not executed | Pending |
| DP32 | Planned | None — not executed | Pending |
| DP33 | Planned | None — not executed | Pending |

## Maintenance rules

1. Retain stable capability IDs when splitting or refining implementation work.
2. Record access date and source for newly verified reference behavior; explicitly label rollout or platform limits.
3. Link tests to the behavior they demonstrate. Contract fixtures are not live-provider evidence; host timings are not real-device timings.
4. Record the reviewer, reviewed commit, findings, and disposition. Independent plan approval is not release approval.
5. Do not downgrade unmet requirements to future work merely to pass a release gate. Scope changes require an explicit recorded product decision.
6. Reopen affected evidence after changes to permissions, data schemas, provider protocols, synchronization, or execution semantics.
