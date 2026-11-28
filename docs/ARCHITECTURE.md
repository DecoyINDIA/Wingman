# Architecture — Phase 0 decision baseline

Status: G0 independently approved2026-11-28; see `reviews/G0_REVIEW.md`. All choices below are replaceable implementation decisions, not a claim about Dot internals. Component implementation and later gates remain separate.

## Current implementation versus design

The blueprint below is the long-term direction. Current source implements four substantive Rust boundaries plus Kotlin; it does not yet implement the full agent/tool/memory/cloud design. `wingman-core` contains SQLite v1 identity/history/manual memory/FTS/context, reminder leases/outbox and policy/budget primitives. `wingman-providers` contains real transport/protocols with strict development eligibility. `wingman-ffi` uses explicit coarse JNI methods and bounded streams. `services/api` runs single-user PostgreSQL reminders; Android sync, remote inference, managed auth and tools remain absent. `KNOWN_LIMITATIONS.md` is the complete gap register.

JNI is the implemented first boundary, using a stable JSON envelope and explicit exported methods. Both release libraries were built and independently inspected for ABI/symbol/hash/16 KB alignment. This supports packaging correctness, not a claim that JNI outperforms UniFFI. See ADR-002; physical boundary/startup measurements remain release work. Jiff bundles IANA time zones so Android does not depend on host zoneinfo files; the scheduler explicitly skips DST gaps and uses the first instant in a fold.

## Boundaries

Use a modular monolith with four substantive Rust boundaries initially:

1. `wingman-core`: provider-independent domain records, SQLite migrations, memory lifecycle/context, task state machine, permissions, budgets and proactive decisions. Modules precede extra crates.
2. `wingman-providers`: HTTP transports, native Gemini and OpenAI-compatible adapters, normalized events/errors/capabilities and routing. No companion identity storage in a provider.
3. `wingman-ffi`: narrow Android boundary exposing coarse operations with versioned records and explicit errors. No Android types in core.
4. `services/api`: Axum API and a worker binary sharing one service library and PostgreSQL schema. Split services only when operational ownership justifies it.

Kotlin owns Compose, ViewModel/Flow, lifecycle, WorkManager, Keystore, Android permission prompts, native speech, files, notifications and navigation. The core owns domain decisions. Platform scheduling invokes the same core decisions; it never invents independent task semantics. HTTP clients and DB connections are reused; initialization is lazy and all disk/FFI/network work is off the main thread.

## FFI decision protocol

ADR-002 selects a small explicit JNI API for the current Android boundary. UniFFI reduces binding drift and supports future Swift, but adds generator/runtime/packaging constraints. The implemented JNI surface has real host and installed Android round-trip/error tests, measured release-library size and diagnostic emulator call timings. This supports the foundation choice; it does not establish a physical-device performance advantage over UniFFI. Revisit the boundary when Swift or a larger typed surface justifies it. Do not grow a reflection-based untyped dispatcher. Public domain DTOs are versioned independently of the bridge. One call may batch a conversation snapshot/context; avoid token-by-token boundary crossings without batching. Physical request-preparation, startup and allocation budgets remain G10 work.

## Persistence

SQLite is the device authority. Use transactional migrations with a schema ledger, foreign keys, WAL, busy timeout and bounded queries; test existing databases, never recreate on migration failure. Conversations, messages, identities, memory records, tasks, run receipts, permissions and local activity are separate tables with stable UUIDs. Query active memory with indexed predicates and FTS; semantic vectors are replaceable derived data keyed by content hash + embedding model/version/dimension. An embedding migration must not destroy source records. Full export uses a versioned schema and excludes credentials by default.

Local credentials: Keystore-backed AES-GCM with authenticated alias/record metadata, unique nonce per encryption, invalidation recovery, no Android backup. User content begins in app-private SQLite under Android file-based encryption; this is **not database-level encryption**. Document that boundary, keep device backup disabled, and assess database encryption against native build/performance before declaring stronger protection. Cloud production needs encrypted disks/backups and TLS; the service must not claim end-to-end encryption for plaintext it needs to execute.

## Memory correctness

All six memory kinds share provenance, confidence, confirmation, sensitivity, retention, version and timestamps. Extractors create proposals, not authoritative fact replacement. Edits use expected versions; conflicting confirmed facts require review. Deletion transaction removes FTS/vector/relationship children and creates a content-free tombstone for sync. Recent history may be summarized with evidence but the summary cannot elevate confidence. Retrieval filters sensitive/expired/archived records before ranking. Sensitive facts require explicit sharing policy at context assembly, not only at UI capture.

## Provider gateway

Normalize model metadata, messages, content blocks, usage, finish/error events, streaming and cancellation while preserving optional capabilities. Initial independent protocols: Gemini native and OpenAI-compatible chat. Vendor aliases are not proof of tested compatibility. Discover models explicitly; do not ship a fictional universal model list. Unsupported image/tool/structured/embedding capabilities return actionable errors. Key validation must use a low/no-cost endpoint where available and disclose any paid probe.

Use TLS, finite connect/request/idle timeouts, bounded frame/body sizes and explicit redirect policy. Credentials are bound to a selected endpoint. Block credentials in URLs and prevent redirect credential leakage. Private/local endpoint access is an explicit device-only setting; cloud custom endpoints require strict egress policy/DNS validation and cannot reach metadata/private services. Logs contain request IDs and normalized status, not provider bodies.

Protocol support and provider eligibility are separate. [Gemini terms](https://ai.google.dev/gemini-api/terms), effective2026-03-23 and checked2026-11-28, describe professional/business use and prohibit personal/confidential/sensitive information on unpaid services. Gemini's native protocol can be developed with synthetic contract fixtures, but the consumer companion route stays disabled pending applicable terms clearance; consent alone cannot waive provider terms. Initial release providers must be eligible for the actual audience/data/region. [OpenAI key guidance](https://help.openai.com/en/articles/5112595-best-practices-for-api-key-safety) recommends a user-controlled backend rather than mobile deployment of keys. No shared developer key is ever packaged; direct device BYOK and provider-specific terms/security require review, with a user-controlled gateway path preferred where required. A generic compatible endpoint is not automatic commercial/privacy clearance.

Free-only permits a route only with authoritative zero-price evidence and request-side price constraints, or a separately implemented provider-enforced guarantee that the request cannot debit the account. An account allowance, user attestation or preflight plan check alone cannot establish that guarantee across account changes. Unknown pricing is denied. The implemented gateway enables only the constrained zero-price OpenRouter route; account-allowance routes remain unimplemented and held. A model name or Gemini API key alone does not establish that requests cannot bill. Paid routes require authorization scoped to connection/model and a budget reserved atomically before the call; settle reported use afterward and retain uncertainty on cancellation. No cross-provider transmission on fallback unless that provider is already approved for the data class. Route attempts have finite count/deadline; never retry after a partial stream as though it were a new successful answer.

Each paid-capable billing account has one budget authority. In local-only use that is its device database; if the same account is used remotely, all paid dispatches reserve with the cloud authority and offline device calls fail closed. Future offline paid support requires explicitly disjoint signed allocations with total allocations within the account cap, no replenishment until reconciliation, and no duplicate allocation replay. Independent SQLite and PostgreSQL counters are never represented as a shared cap. Wingman caps cover only calls dispatched by Wingman; spend through other applications must be controlled by provider limits.

## Task and effect semantics

A task definition contains version, owner, trigger, IANA zone, execution authority, required grants, budget, retry policy and explicit supported action. State: pending, scheduled, running, awaiting_approval, paused, retrying, completed, failed, cancelled. Occurrence identity is stable across retries. A run result is separate from the task schedule. Completion requires validated result evidence, not only a worker exit code.

Local runs live in SQLite with transactional claim/lease tokens. Cloud runs live in PostgreSQL. Every occurrence has exactly one authority (`device:<id>` or `cloud:<deployment>`). Android never executes a cloud occurrence offline; it displays cached state. A mode transition pauses old scheduling, fences old leases and only then registers new future occurrences. Defer handoff if the old authority is unreachable; do not guess it stopped.

Workers claim due jobs transactionally, record an expiring lease and monotonic fencing generation, and update results only while holding the matching lease. Use unique occurrence/action keys, a transactional result/outbox write and bounded exponential backoff. Recovery can rerun pure reads/computation. For external writes use downstream idempotency keys and receipts. If the remote service has no safe idempotency/reconciliation API and a request outcome is ambiguous, persist `awaiting_approval`/unknown outcome and stop automatic retries. Exactly-once effects across arbitrary external services are not promised.

Natural-language task creation produces a typed proposal, displays interpretation/time zone/next occurrences and requires user confirmation before scheduling a side effect or ambiguous date. Start with deterministic supported reminder patterns; structured-model planning later is validated by the same parser/schema. Unsupported instructions remain conversation, never silently create a different task.

## Cloud and synchronization

Single-user self-hosting comes first. Authenticate with owner-provisioned high-entropy credentials over TLS, store only hashed authenticators, support revocation, limit request sizes/rates and never expose unauthenticated task/memory APIs. Managed multi-user support stays disabled until tenant-scoped composite keys, authorization and nonowner PostgreSQL RLS tests pass. Tenant identity comes from authenticated context, never a trusted body parameter.

Sync uses ordered server revisions, client operation IDs, tombstones and cursor acknowledgements. Reject stale edits to confirmed facts; append conversations; cancellation/deletion wins over stale replay. Persist acknowledgements only after transaction commit. Tombstones may expire only after all valid replicas acknowledge or old clients are forced through a clean resync with a new epoch. A deletion generation prevents a restored backup resurrecting deleted data. Encrypted backups have bounded retention and documented purge limits.

FCM is an optional delivery hint containing opaque IDs, not private text. Poll/sync is the authoritative path if push is unavailable. Cloud execution requires an explicit context snapshot, server-side encrypted required secrets and narrowed task grants. An offline device revocation takes effect remotely when received; expose this limitation and allow server-side account/credential revoke. An online kill switch blocks new claims and signals cancellation; already sent external actions may not be undone.

## Policy and observability

Tool metadata comes from a trusted registry: schema, risk, environment, timeout, retry safety and required grants. Bind approvals to canonical argument digest, identity, workflow, scope, expiration and permission version. Reevaluate at execution, after resume and before effects. Model text never supplies its own grant/risk. Read-only proactive research cannot mutate connected services. Budgets cover tokens, requests, wall time, steps, tools, bytes and notifications; default deny on untrusted cost/authority. Privacy-aware events expose actions/results/decisions, never hidden reasoning or raw secrets.

## Recovery and compatibility

Version APIs and exports; use additive schema changes before removals. Rollbacks must account for data schema changes; restore tested backups to a separate deployment if destructive downgrades are unsafe. Retain compatibility tests for supported prior versions. No permanent branch or microservice is needed for each future platform.

Primary rationale sources: [UniFFI](https://mozilla.github.io/uniffi-rs/latest/), [Keystore](https://developer.android.com/privacy-and-security/keystore), [WorkManager periodic work](https://developer.android.com/reference/androidx/work/PeriodicWorkRequest), [PostgreSQL locking](https://www.postgresql.org/docs/current/sql-select.html), [row security](https://www.postgresql.org/docs/current/ddl-rowsecurity.html). Verified dependency/build choices and remaining deviations belong in ADRs and the ledger.
