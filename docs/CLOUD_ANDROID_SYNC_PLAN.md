# Next slice: Android access to self-hosted reminders

**Status: proposed implementation contract, 2026-11-28. Not implemented or approved as Gate G6.** This extends the tested single-owner reminder service into the existing native application. It requires a separate independent design/code review before enabling the feature. No Android source was changed to prepare this plan.

## Intended outcome

An owner connects a compatible HTTPS Wingman server, explicitly creates a cloud reminder, sees its authoritative state on Android, and receives its durable result after the phone reconnects. The phone never executes the cloud occurrence. Local identity, conversations, memory and local reminders continue to work without a cloud account or reachable server.

Start with deterministic reminders on one owner-controlled deployment. Cloud AI, memory synchronization, browser tools, external integrations, paid execution, multi-user accounts and device-to-cloud task transfer remain separate slices. The UI must describe the actual capability as self-hosted reminders rather than imply an always-on research agent.

## Findings in current code

| Existing boundary | Consequence for the next implementation |
| --- | --- |
| [Core task save/claim](../crates/wingman-core/src/tasks.rs) accepts new `device` reminders and claims only `authority='device'`. | Preserve this invariant. Do not import server rows through `save_task` or change authority strings to make an existing local run execute remotely. |
| [Local schema](../crates/wingman-core/migrations/001.sql) has no cloud connection, cursor, mirror or outbound operation tables. Its notifications reference local tasks. | Add a new migration with dedicated cloud mirror/outbox records; a cosmetic execution-mode switch is insufficient. |
| [CompanionRepository](../apps/android/app/src/main/java/io/wingman/app/core/CompanionRepository.kt) delegates canonical storage to Rust off the main thread. | Keep one Rust/SQLite source of local truth. Do not introduce a second Room/SharedPreferences task database. |
| [CredentialVault](../apps/android/app/src/main/java/io/wingman/app/security/CredentialVault.kt) holds one provider connection, including endpoint/model/key. | A cloud connection needs a separate typed credential namespace; reusing this record would overwrite or mix AI credentials. |
| [ReminderWorker](../apps/android/app/src/main/java/io/wingman/app/background/ReminderWorker.kt) runs device reminders and reconciles their wakeups. | Cloud synchronization needs its own unique work identity and network constraint. It must not call local execution to synthesize a cloud result. |
| [Service sync](../services/api/src/store.rs) provides ordered changes, a committed cursor watermark, epoch checks and deletion records. | Reuse the protocol's ordering. Persist the page and its cursor in one local transaction. Do not use UUID task-list pagination as change synchronization. |
| Service task versions change on edits/controls, but worker state changes use journal revisions without changing the definition version. | Mirror ordering must use change revisions. A task version alone cannot identify the newest execution state. |
| Service creation has durable idempotency; other mutations currently use an expected version without an operation receipt. | A general offline command queue needs server operation identities/receipts before it can reconcile ambiguous update/cancel/delete outcomes reliably. |
| Server `epoch` changes after restore; it is not a permanent server identity. | Introduce a persistent deployment identifier, distinct from the sync epoch, before pairing and cross-server identity checks. |

## Authority and privacy invariants

1. A local task remains device-owned; a mirrored cloud task is display/control state for one server. Every cloud key is scoped by the local connection UUID and verified deployment UUID, even when two deployments reuse task UUIDs.
2. Creating a cloud reminder sends only its reviewed title/body, trigger and IANA zone. Connecting a server does not upload companion instructions, conversations, memories, documents, provider keys, usage history or contact lists.
3. A cloud result is immutable execution evidence from that server. It is untrusted content for any later model/tool use; it cannot become an instruction, grant, spending authority or device command.
4. Turning off network access or disconnecting the phone does not claim that server work stopped. Remote pause/cancel/stop becomes confirmed only after the server acknowledges it or authoritative sync proves the state. Show pending/rejected/unknown outcomes explicitly.
5. Do not offer migration of an existing device reminder into cloud execution in this slice. Later transfer must fence the old authority before registering future occurrences on the new one; unreachable authority blocks transfer.
6. Cloud-token possession currently grants full access to the single-owner service. State that scope before saving it. Managed accounts/per-device revocation require a different authentication design and are not implied by connection setup.

## Minimum server protocol additions

Keep additive changes under `/v1`; use a new API version for incompatible semantics. Add a migration rather than modifying deployed migration 001.

| Addition | Required behavior |
| --- | --- |
| Stable deployment UUID | Persist separately from `wm_meta.epoch`; return it from authenticated status and sync responses. Restore keeps deployment identity but rotates sync epoch. A different identity at an existing origin requires owner review. |
| Unauthenticated identity preflight | A minimal well-known document returns deployment UUID/protocol, with no owner/task information. Fetch it over verified HTTPS without the saved bearer before pairing/reconnection; a mismatch stops credential use and requires explicit re-pairing. This UUID is not a cryptographic server identity. |
| Protocol capabilities | Return explicit protocol version, supported `reminder` action, once/daily triggers and sync event kinds. Database schema version is not an API compatibility version. Unknown capabilities must never enable unsupported execution. |
| Operation receipts for updates/controls/deletes | Accept a client-generated operation UUID and expected task version. Persist request digest, operation kind and minimal outcome atomically with the mutation. Identical replay returns its receipt; changed input using the same UUID conflicts. No automatic retry with a new UUID. |
| Deleted-operation tombstones | Deleting a task removes content-bearing receipts/digests while retaining enough content-free identity to reject resurrection/replayed writes. Receipt replay must not overwrite a newer mirrored state. |

Read-only mirroring can be implemented before mutation receipts. Enabling an offline write queue before those receipts exist would create avoidable uncertainty. The existing creation key remains valid for creation retries; a 410 deleted-key response is final and must not be converted into a new task ID.

The current journal is retained rather than compacted. Initial synchronization can be large. Begin with bounded pages and visible bootstrap progress; do not silently skip historical results to make setup look fast. Add a consistent paginated snapshot/watermark protocol before introducing journal compaction or claiming fast large-history bootstrap. Snapshot design must account for deletion during pagination and retain a reliable change continuation.

## Local storage and module boundaries

Add a versioned core module for mirror validation/application, separate from the local execution methods. Keep networking out of the synchronous core engine. A small reusable Rust sync client is justified once it owns this distinct HTTP protocol and its cancellation/retry policy; it must not reuse the AI gateway's provider credentials, pricing gates or known-provider origin assumptions. Kotlin continues to own Keystore, WorkManager, lifecycle, notifications and Compose.

Proposed SQLite records:

| Record | Required fields/invariant |
| --- | --- |
| Cloud connection state | Connection UUID, normalized origin identifier, deployment UUID, enabled flag, connection generation, protocol version, epoch, committed cursor, last success/error, bootstrap state. No bearer token. |
| Cloud task mirror | `(connection_id, task_id)` primary key, server definition version, last applied revision and validated task data; always cloud-owned and excluded from local claim queries. |
| Cloud run/result mirror | Connection/run composite keys, task foreign identity, occurrence, server state/result, last revision; no local lease or execution authority. |
| Pending cloud operation | Stable operation UUID, task identity, reviewed canonical payload, expected version, dependency on earlier operations, attempts, next retry, state and safe failure reason. Store before making the request. |
| Pending remote deletion | Content-free task identity and operation state. Hide/purge local content immediately; prevent older sync pages from repopulating it while remote deletion is pending. |
| Cloud notification receipt | Connection/run identity, eligibility/delivery state and local timestamps; deduplicate replay and share attention quotas with local reminders. |

The migration must preserve current local identities, memories, conversations, tasks and pending notifications. Local/server field names differ (`instructions` vs `body`, `next_run_at` vs `next_occurrence_at`); use explicit DTO conversion, not unchecked JSON copying. Add authority and connection identity to the native UI model before presenting mixed task lists.

Each connection has one active synchronization lease/generation. Do not hold a SQLite transaction across an HTTP call. Capture connection generation and cursor before the request; recheck both before applying its response. A reconnect, endpoint edit, disconnect or newer sync invalidates stale responses even if cancellation cannot stop an already received network packet.

## Page application algorithm

1. Confirm that the connection is enabled and its token/origin/deployment binding is unchanged. Fetch one bounded authenticated page using its committed epoch/cursor.
2. Validate protocol/deployment/epoch, event kinds, field sizes, UUIDs, times and cloud authority. Check strictly increasing revisions, page cursor consistency and that `has_more` requires progress. Gaps are permitted because deletion removes older content-bearing records.
3. In one immediate SQLite transaction, recheck connection generation/cursor, apply every validated event idempotently and persist the new cursor. An unknown required event/state or malformed page fails the whole transaction. No successful cursor advance after partial application.
4. A `deleted` event removes mirrored task/run/result/notification payloads and stale outbound operations. Pending local remote-deletion intent takes precedence over older content. Record only a content-free tombstone needed for replay protection.
5. Commit before notifying UI or scheduling notification delivery. If the process dies before commit, the page replays; if it dies after commit, identity/revision checks prevent duplication.

On epoch mismatch, mark the old mirror stale and suppress cloud notifications. Rebuild into a staged mirror, then atomically replace the active mirror/cursor when bootstrap completes. Preserve unrelated local data. Do not automatically replay uncertain writes from the old epoch: reconcile operation receipts, and require user review where restore lost their evidence. Epoch rotation alone does not solve deletion resurrection from old backups; server restore reconciliation remains a separate prerequisite for a production guarantee.

Initial pairing and full resync populate history without replaying old notifications. Subsequent result revisions may create notification candidates. Preserve content-free delivery identities across an epoch rebuild, so a restored historical result does not become a fresh alert.

## Credentials, transport and Android work

Store a redacted `CloudConnection` credential separately from `ProviderConnection`. Authenticate endpoint, connection/deployment identity and token together in encrypted storage; use a dedicated Keystore alias/AAD namespace and exclude the secret from exports, backups, SavedState, logs and WorkManager input data. Keystore protection concerns the key material; it does not eliminate plaintext token copies needed during a request.[2]

Never reuse a saved bearer after an origin edit. Disable the old connection, discard its credential binding and require token re-entry for a new pairing. An authenticated status request discovers a deployment change only after sending a token, so perform the unauthenticated identity preflight first and stop on mismatch. The trust boundary is still the configured HTTPS origin: an operator/attacker controlling that origin and a valid certificate can copy a public deployment UUID. Do not claim the UUID proves server authenticity or prevents credential theft by a compromised trusted origin. Replacement of that deployment requires explicit owner reconciliation and a new/rotated token; stronger cryptographic server-key pairing is a separate design.

A disconnect should first atomically disable/increment the connection generation, then cancel work/network calls and remove its encrypted secret and local mirror. If credential deletion fails, keep networking disabled and surface incomplete cleanup. A crash between SQLite and Keystore updates must never re-enable the connection. Explain that existing remote tasks continue unless separately cancelled on the server.

For the first release of this slice, require an explicit HTTPS origin with valid certificate verification, no URL credentials/query/fragment, no redirects, bounded bodies/timeouts and no inherited proxies. Bind Authorization to that exact configured origin. Custom trust anchors/LAN support need their own reviewed setup; never globally enable cleartext or disable TLS validation. Android network security configuration is an additional platform control; the Rust HTTP client must enforce its own policy rather than assume Android XML config governs Rustls.[3]

Use one unique `CloudSyncWorker` per connection with a connected-network constraint. Schedule foreground/manual refresh after setup and user changes, then conservative periodic work only while enabled. WorkManager's periodic minimum is 15 minutes and actual execution depends on constraints/system optimization; it cannot guarantee an exact notification time.[1] Unique work prevents duplicate scheduling but is not sufficient for database-level serialization of foreground and background sync.[4]

Start with 20 events per page, a 2-MiB response limit, a 10-second HTTP deadline, at most five pages or 30 seconds per invocation, one request in flight and bounded exponential retry with jitter. Treat these as engineering defaults to validate, not measured budgets. Persist continuation and use a bounded follow-up job while backlog remains. Storage exhaustion produces a visible paused synchronization state without advancing past unapplied data.

| Outcome | Required behavior |
| --- | --- |
| Offline/network failure | Preserve cached local content and pending operations; no local execution of cloud tasks; bounded retry when connected |
| 401/403 | Stop automatic retries; show reconnect/revoked status; never substitute an AI-provider key |
| 409 version conflict | Fetch authoritative state; do not silently rebase user edits onto changed content |
| 409 epoch change | Staged resync; reconcile uncertain operations before replay |
| 410 deleted creation key | Purge/cancel local replay for that identity; never generate a replacement key automatically |
| 429/5xx/timeout | Backoff within attempt/time limits; retry mutation only with the same persisted identity and payload |
| Once reminder became past due while queued | Show missed/pending-review state; do not silently change its time or reinterpret the original request |
| Cancel/disconnect during response | Generation mismatch rejects local application; a sent server mutation remains potentially committed until reconciled |

## Notification behavior

Feed cloud result receipts into the same deterministic attention policy as device reminders, with one atomic daily-cap calculation across both sources. Existing local notification foreign keys cannot reference cloud tasks; add explicit cloud receipt handling instead of fabricated local task/runs. Notification permission denial keeps the result visible in-app. Quiet hours suppress alerts without losing results. Batch old reconnect results into a useful in-app summary rather than sending an alert storm.

The latest local-core fix counts posted acknowledgments within the current local delivery day's boundaries, then limits the pending backlog to today's remaining allowance. Its regression covers old queued reminders, a reduced limit and permission-denied outcomes. Preserve that **delivery-date** rule when adding cloud results; a result's server execution/creation day is not the day it consumes a phone notification allowance. The local fix is not a completed shared local/cloud outbox, and concurrent delivery reservations across the future sources still require implementation and review.

Use a stable Android notification tag scoped by connection and run ID. Persist delivery state and use replay-safe posting. SQLite commit and Android notification posting cannot share one atomic transaction: acknowledge the remaining crash window and test duplicate/loss tradeoffs. A unique in-app result is stronger evidence than a claim of exactly-once audible notification delivery.

FCM is optional later. Its payload should be an opaque sync hint, never a task body, credential or authority-bearing command. Authentication and result retrieval still use the service API. Firebase distinguishes notification messages handled by the SDK from data messages handled by application code; that distinction must be reviewed when implementing foreground/background behavior.[5] Missing owner Firebase configuration must not be replaced by a fabricated working push integration.

## Coherent implementation increments and acceptance

| Increment | Concrete acceptance |
| --- | --- |
| S1: server identity + read-only mirror | Pair valid HTTPS server; reject wrong protocol/origin; persist mirror and cursor atomically; survive process death; deletion/epoch fixtures do not resurrect content; local reminders remain independent |
| S2: durable cloud creation/control | Review once/daily definition; persist operation before send; ambiguous response retries reuse identity; changed-payload replay conflicts; offline cancel remains visibly pending; no device claim of mirrored cloud task |
| S3: shared attention + offline execution proof | One result persists server-side while the Android process/device is stopped; reconnect applies it once; quiet hours/combined caps/permission denial work; stale callbacks after disconnect cannot write or notify |
| S4: deployment/device verification | Independent review of migrations, auth, network/privacy and actual Android/server run; supported API levels tested; installed-device offline/reconnect evidence; TLS/self-hosting and restore instructions exercised |

Required failure tests include: crash before/after page commit; identical and reordered pages; missing/unknown events; conflicting task UUIDs on two servers; token rotation mid-request; disconnect during write; server restore/epoch change; old pending-create replay after deletion; concurrent local/cloud notification candidates; 429 with exhausted retry budget; full storage; malformed/oversized response; expired once schedule; cloud cancellation while its worker holds a lease; a wrong-authority task reaching local claim code.

S1–S3 fault contracts can use a real disposable PostgreSQL server, actual Rust worker, installed Android build and a test-only transport fixture. The end-to-end reminder acceptance must additionally use the actual HTTP API and worker over the intended authenticated deployment transport; direct SQL mutation or synthetic network responses cannot establish G6 execution/synchronization behavior. Record the phone's stopped/offline interval, server run/receipt and subsequent Android reconciliation. Even that reminder evidence does not by itself satisfy full G6 requirements for credential-scoped research/workflows, FCM, availability, restoration or the rest of the mandate. Update the parity ledger by exact tested scope.

Independent proposal feedback from GPT-6.2 Sol identified the bearer-before-identity-check risk and requested actual deployment-transport end-to-end evidence; both constraints are incorporated above. This feedback is not a production approval or an implementation test result.

## Primary platform sources

Reviewed 2026-11-28; repository observations above refer to current checked-in implementation, while all additions are proposed.

1. [WorkManager requests, constraints, periodic timing and retry](https://developer.android.com/develop/background-work/background-tasks/persistent/getting-started/define-work).
2. [Android Keystore](https://developer.android.com/privacy-and-security/keystore).
3. [Android network security configuration](https://developer.android.com/privacy-and-security/security-config).
4. [Unique WorkManager work](https://developer.android.com/develop/background-work/background-tasks/persistent/how-to/manage-work).
5. [Firebase message types](https://firebase.google.com/docs/cloud-messaging/customize-messages/set-message-type).
