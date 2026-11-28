# Cloud deployment contract

Current status: planned until implementation/build/test entries in the execution ledger. No public Wingman deployment is created by this document.

Start a single-user modular Rust API plus worker and PostgreSQL with private database networking. A queue is a PostgreSQL table with a due index, lease generation and stable occurrence/action keys; it is not an in-memory timer. Use transaction-bound claims and result/outbox commits. Limit concurrency and connection pools. A health endpoint must distinguish liveness from database readiness without leaking configuration.

Public deployments require TLS termination, authenticated routes, owner-controlled high-entropy secrets, encrypted disks/backups and explicit firewall/egress rules. Never bind an unauthenticated development service to a public interface. The API authenticates the principal before resource lookup. Managed multi-user mode stays unavailable until tenant/RLS tests pass. Browser automation must run in a separate restricted environment with explicit handoff and no host secrets.

For a cloud task the owner supplies its schedule/time zone, required context snapshot, data-sharing grants, tool grants, execution/spend budget and encrypted provider/integration credentials. The phone only mirrors cloud task state; it cannot execute the same occurrence locally. The cloud budget authority handles shared paid accounts; unreachable authority means no paid call.

FCM setup requires an owner Firebase project and service identity. Push contains opaque identifiers; results are retrieved through authenticated sync. A missing token or delivery failure must not discard a result. Device-off proof requires recording remote task execution while the device is actually disconnected, followed by cursor-based result reconciliation.

Operations: restrict administrative access; rotate auth/encryption keys with overlap and versioned ciphertext; keep PostgreSQL backups encrypted; routinely restore to an isolated instance and verify checksums, migrations and tombstones. Monitor overdue queues, lease expiry, auth failures and redacted error rates. Set concrete retention/restore objectives with the deployment owner before production; no free-tier uptime guarantee.
