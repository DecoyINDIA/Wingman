# Security and privacy engineering

Status: threat model and required controls, updated with implementation evidence in the ledger. This is not an independent penetration-test certificate.

## Assets and trust boundaries

Assets: BYOK/OAuth secrets, personal memory/conversations, files, task authority, account tokens, tool effects, signing key and money. Boundaries: Android UI↔core; app↔provider; app↔cloud; worker↔integration; untrusted content↔model; model proposals↔trusted authorization; tenant↔tenant; developer/CI↔release signing. Device users, malicious documents/websites/MCP servers, compromised providers, hostile tenants and dependency supply-chain changes are explicit adversaries.

| Threat | Required mitigation | Evidence needed |
|---|---|---|
| API key disclosure | Keystore AES-GCM, no backup/logs/export, redaction, scoped endpoint binding, revoke | ciphertext tamper/restore tests, APK secret scan |
| Prompt injection / tool escalation | content provenance, trusted registry, validated args, authorization outside model | malicious tool output cannot gain grants |
| Paid fallback / concurrency overspend | deny unknown price, approved model/data scope, atomic budget reservation, bounded estimates | parallel reservation/cancel tests, real account verification |
| SSRF / key exfiltration | HTTPS, disallow URL credentials, redirect policy, resolver+egress restrictions, device-only LAN opt-in | private/loopback/IPv6/rebinding/redirect cases |
| Duplicate external writes | stable occurrence/action receipts, downstream idempotency, reconcile or stop unknown outcomes | crash-window tests with fake/real endpoint |
| Cross-tenant access | managed mode off until auth-derived tenant and RLS/nonowner tests | direct API/SQL attack tests |
| Lost/reordered sync / resurrection | versions, tombstones, deletion epoch, cursor commit, forced resync for stale clients | offline edit/delete/restore conflict tests |
| Excessive background activity | bounded queue/concurrency, notification caps, quiet hours, no phone wake loops | real battery/permission tests |
| Data poisoning | extracted proposals, confidence/source, confirmed facts protected | contradiction/correction tests |
| Build compromise | locked deps, pinned actions, auditing, protected signing environment, SBOM/checksums | CI evidence and signed provenance |

## Permission model

Manual mode asks before external actions. Supervised mode allows explicitly granted low-risk actions. Autonomous mode means scoped preauthorized workflows, not unlimited access. A grant is tool+principal+workflow+argument scope+expiry+permission version. Sensitive writes always need appropriate explicit scope/approval. Approval records are single-purpose and invalidated by changes, expiry or revocation. Connecting a service is not permission to monitor, act, or disclose its content to another service.

Stop work, revoke grants, cancel a schedule and undo a remote action are distinct controls. Cancellation is checked before effects and commits; no claim that an already completed external action can be undone. Offline device revocation cannot reach the server until reconnected, so provide remote credential/account revocation and disclose propagation.

## Storage and transmission disclosure

Android app-private database relies initially on OS sandbox/file encryption; it is not SQLCipher. Disable platform backup for private content and key ciphertext. Provider credentials are separately encrypted by Android Keystore. Rooted/unlocked compromised devices are outside that protection; do not promise perfect secrecy. Exports are explicit user actions with warning about personal data and omit credentials. Export format is versioned; encrypted backups are separate from ordinary export.

Every AI call includes selected conversation/context plus user-approved attachments; show provider/account and privacy categories. Cloud tasks need a reviewed remote context package and server-managed encrypted credentials. Never state cloud tasks are end-to-end encrypted while the worker must read them. Production deployment requires TLS, encrypted volumes/backups, restricted administration, rotation and deletion procedures. Third-party retention/billing is controlled by the provider, not guaranteed by Wingman deletion.

## Platform and distribution

No accessibility-service automation, always-listening microphone, unnecessary exact alarms or unrestricted storage. Ask camera/microphone/notifications/location only at point of use. No runtime code downloaded for privileged execution. Target current Play SDK and validate 16 KB native libraries. Publisher identity, privacy policy URL, store declarations, OAuth verification, distribution license and official signing identity require owner input before release.

## Reporting

Do not post a secret or exploit against a live account in a public issue. Until an owner-designated private reporting route exists, report privately to the repository owner through an existing authorized channel. Never invent a security email address. The release gate remains closed until that route and incident owner are configured.

Sources: [Android Keystore](https://developer.android.com/privacy-and-security/keystore), [Android backup](https://developer.android.com/identity/data/autobackup), [PostgreSQL RLS](https://www.postgresql.org/docs/current/ddl-rowsecurity.html), [OWASP LLM prompt injection](https://genai.owasp.org/llmrisk/llm01-prompt-injection/).


## Implemented controls and limits (development checkpoint)

- Android API keys are encrypted using Keystore-backed AES-GCM with per-record associated data. Backups are disabled; invalidated keys require reconnection. There is no embedded shared API key.
- Device content uses app-private storage; whole-database/per-record content encryption is not implemented. No analytics/crash service or raw provider-body logging is enabled.
- Provider transport requires approved public HTTPS endpoints, validates/pins DNS resolution, refuses redirects and ambient proxies, bounds response bodies/streams/timeouts/concurrency, and normalizes errors. Private/self-host endpoints require a separately designed trust path; the public cloud adapter does not quietly allow localhost.
- Free-only generation requires explicit zero pricing across catalog fields. Unknown prices, paid routing and policy-held providers are refused. Remote context requires explicit consent. Sensitive-marked saved records are excluded from inference retrieval; this flag does not redact the same information independently supplied in conversation messages or permanent instructions.
- Context is assembled from a transactional snapshot with a memory epoch. Successful memory/settings/identity mutations cancel associated in-flight work; already-transmitted external data cannot be retracted.
- Permission checks bind tool/principal/workflow/environment/arguments/version/expiry and stop state. This is a tested primitive, not a complete single-use approval store or an enabled external tool executor. G8 remains blocked.
- Local and cloud reminder state uses database transactions, unique occurrence identities, fenced leases and durable results. Exactly-once claims apply only to supported transactional reminder effects; arbitrary external writes are absent.
- The cloud API is single-owner with scoped hash-checked bearer tokens and explicit deployment constraints. It is not a managed multi-tenant service; database access and operator privacy limitations are documented in CLOUD_DEPLOYMENT.
- A fresh RustSec scan and exact-Maven OSV inventory are evidence of known published advisories at collection time, not a penetration test or security certification. Independent production security review remains mandatory.

Release automation validates an owner-controlled external approval record using trusted workflow source before executing the selected candidate. Build/sign has read-only repository permissions; publication runs in a separate protected job, checks hashes/evidence, atomically creates the exact tag, and refuses to overwrite existing tag identities. Protected environment reviewers, branch/tag rules and owner keys must be configured before use; their presence is not asserted by adding workflow YAML.
