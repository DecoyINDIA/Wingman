# Self-hosted execution service

Status: **implemented development foundation; not a production cloud release and not full Gate G6**. `services/api` contains a Rust Axum API and a separate durable reminder worker sharing PostgreSQL. Reminders can execute without the API process or an interactive client running. The Android application does not yet connect to this service. FCM, managed hosting, device synchronization, cloud AI, external integrations and multi-user tenancy remain unimplemented.

The only execution effect is a reminder result stored in PostgreSQL. The service does not send email, operate a browser, invoke AI, charge an account or claim delivery of a phone notification. API clients can inspect and synchronize stored results. Every service task has `execution_authority = "cloud"`, assigned by the service rather than accepted from a request.

## Components and boundaries

| Component | Implemented responsibility |
| --- | --- |
| `wingman-api` | Authenticated CRUD; pause/resume/cancel; emergency stop; execution history; ordered result/change synchronization; public liveness/readiness |
| `wingman-worker` | Bounded due-task dispatch, leases, recovery and transactional internal reminder results |
| PostgreSQL | Migration checksum, task definitions, immutable occurrence payloads, leases, attempt counts, results, creation idempotency tombstones and synchronization journal |
| `wingman_core::schedule::Trigger` | Shared once/daily schedules and IANA time zone rules, independent of Android presentation |

One owner controls the whole deployment with one bearer token. That token permits reading and changing every task. There is no account service, per-device credential scope, tenant isolation or automatic credential provisioning. Never share one deployment among unrelated users.

Each process uses one database connection. Short write transactions serialize on the metadata row, keeping change revisions in commit order. Due queries also use `FOR UPDATE SKIP LOCKED`; separate worker processes cannot claim the same active occurrence. This is a simple single-owner design, not a high-throughput claim. PostgreSQL's documented row-lock behavior supports this model.[1]

## Local verification

Requirements: the pinned Rust toolchain, Python 3 and installed PostgreSQL binaries. The helper starts a temporary cluster on an unused loopback port with test-only trust authentication, runs real database contracts and actual API/worker binaries, stops all processes, and removes the temporary directory. It never connects to an existing database.

```sh
PG_BINDIR=/path/to/postgresql/bin python3 scripts/test-cloud-local.py
```

The development workspace's separately installed PostgreSQL 17 binaries are recognized automatically. `--skip-smoke` runs only database contracts. `--cargo` selects Cargo. Run as a non-root OS user because PostgreSQL refuses root-owned clusters.

CI can supply its own disposable database:

```sh
cargo test --locked -p wingman-service --lib
WINGMAN_TEST_DATABASE_URL=postgresql://test_user:temporary_password@127.0.0.1:5432/wingman_test \
  cargo test --locked -p wingman-service --test postgres -- --ignored --test-threads=1
```

Database tests are ignored by an ordinary workspace run. Selecting them explicitly without configuration fails; missing database access is never counted as a passing test.

Contracts cover real Axum JSON creation/editing, idempotency, migrations, SQL constraints, concurrency, expired lease fencing, retry limits, pause/resume/cancellation, emergency stop, deletion, cursor ordering and recovery epochs. The process smoke creates a reminder, stops the API, runs the worker, restarts the API, retrieves the result and verifies worker restart does not duplicate it. It also checks graceful SIGTERM. This demonstrates service behavior, not Android synchronization or phone-off G6 acceptance. See the execution ledger and review reports for dated evidence.

## Container configuration

`infrastructure/Dockerfile` builds both binaries. The runtime is non-root. `infrastructure/compose.yaml` starts PostgreSQL, API and worker on a private container network and publishes only `127.0.0.1:8080`. PostgreSQL has no published port. API/worker filesystems are read-only except a small temporary filesystem; capabilities are dropped and process, CPU and memory limits are configured.

The official register lists `rust:1.100.0-bookworm` and `postgres:17.12-bookworm`. The builder installs Rust `1.100.1` explicitly to match the repository instead of assuming that patch image tag exists.[2][3] `Cargo.lock` is enforced. **The canonical CI container build passed on 2026-11-28**, at source commit `c3144e4f67972122a0ad3f93832453c4fd0930b9`: [run 46132232765, cloud-container job 140939711198](https://github.com/DecoyINDIA/Wingman/actions/runs/46132232765/job/140939711198). That job builds the image; it does not run Compose or establish service/runtime health. Docker is unavailable locally. Base images remain version-tagged rather than digest-pinned; reviewed image digests, scanning/OS-level SBOM and a container runtime smoke remain release work.

The Dockerfile-specific ignore file permits only Cargo manifests and Rust source/test directories in the build context. Android artifacts, repository metadata, databases and environment secrets are excluded. Docker documents the adjacent `<Dockerfile>.dockerignore` convention.[4]

### Generate owner credentials

Run from the repository root. This creates ignored, owner-readable files and refuses to overwrite configuration. The API receives the token's SHA-256 digest; the raw token stays in the client file. The database password is a separate URL-safe random value.

```sh
python3 - <<'PY'
import hashlib, os, secrets
from pathlib import Path
token = secrets.token_hex(32)
files = {
    Path('infrastructure/.env'): (
        'POSTGRES_PASSWORD=' + secrets.token_hex(32) + '\n'
        'WINGMAN_AUTH_TOKEN_SHA256=' + hashlib.sha256(token.encode()).hexdigest() + '\n'
    ),
    Path('infrastructure/.env.owner-token'): token + '\n',
}
for path in files:
    if path.exists():
        raise SystemExit('Configuration exists; follow rotation instructions instead')
for path, contents in files.items():
    fd = os.open(path, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
    with os.fdopen(fd, 'w') as out:
        out.write(contents)
print('Created private service configuration and client token files')
PY
```

Do not commit these files or paste their contents into reports. Compose's `${VAR:?message}` rejects empty/missing configuration; there are no production dummy credentials.[5] Encode reserved URL characters when configuring a database URL manually; the generator avoids them.

```sh
docker compose --env-file infrastructure/.env -f infrastructure/compose.yaml up --build -d
```

This is a deployment instruction, not evidence of a deployment. It creates local containers and a durable `postgres_data` volume. Ordinary `docker compose down` retains the volume. Add `--volumes` only when intentionally deleting the database.

### Transport and secrets

The API defaults to loopback. Another interface requires `WINGMAN_PRIVATE_PLAINTEXT_LISTENER=true`. Compose sets this for its private network and host loopback mapping. Before remote access, put an operator-managed TLS reverse proxy or authenticated encrypted tunnel in front of it; keep plaintext inaccessible publicly. Configure proxy rate limits and avoid logging Authorization headers, bodies or task/query contents. Public TLS/domain infrastructure has not been provisioned.

The initial database client supports private/loopback IPs or an absolute Unix socket with **NoTLS**. It checks every resolved address and pins the selected private address; public/link-local/mapped addresses are rejected. Explicit `sslmode=require` is rejected rather than silently downgraded. Do not use this transport across an untrusted network. Public managed databases require a future verified TLS connector. Compose database traffic stays on its private network.

Reminder text is plaintext at the SQL layer. Encrypt the host volume/backups and restrict administrators/environment-file access before personal use. Docker environment variables remain visible to the host administrator. This foundation has no KMS, provider credential storage or application-level encrypted cloud memory.

Tokens must be 32 random bytes encoded as 64 hexadecimal characters. The API hashes one `Authorization: Bearer <token>` header and compares fixed-size digests in constant time. Duplicate authorization headers are rejected. Query/body values are never accepted as authentication; this is not a claim that every authenticated route rejects any additional query parameter. Clients must keep credentials out of URLs and request bodies. The service intentionally avoids raw database error, credential, task-body and reasoning logs. Responses carry `Cache-Control: no-store`.

## Run binaries without containers

Use a private PostgreSQL database and protected environment values. `WINGMAN_DATABASE_URL` is required. `WINGMAN_DATABASE_SCHEMA` defaults to `public`; use a dedicated database/schema and a role owning its tables. These migrations do not manage a shared application's schema.

```sh
cargo build --locked --release -p wingman-service --bins
target/release/wingman-api migrate
target/release/wingman-api check
target/release/wingman-api
```

Run `target/release/wingman-worker` separately under a process supervisor. Normal startup checks/applies the same checksum-verified migration. The local `migrate`, `check` and `rotate-sync-epoch` commands require database access and do not start HTTP. `check` verifies the database, not that another API is listening.

| Variable | Default / validation |
| --- | --- |
| `WINGMAN_DATABASE_URL` | Required; private/loopback transport in this version |
| `WINGMAN_DATABASE_SCHEMA` | `public`; simple lowercase identifier, at most 63 characters |
| `WINGMAN_AUTH_TOKEN_SHA256` | Required for API listener; 64 hexadecimal SHA-256 characters |
| `WINGMAN_BIND` | `127.0.0.1:8080` |
| `WINGMAN_PRIVATE_PLAINTEXT_LISTENER` | Must be `true` for non-loopback; does not enable TLS |
| `WINGMAN_POLL_SECONDS` | `2`; integer 1–60 |
| `WINGMAN_LEASE_SECONDS` | `30`; integer 5–300 |
| `RUST_LOG` | `info`; structured diagnostics without private task payloads |

## HTTP contract

All `/v1` routes require the owner token. Times are Unix seconds; identifiers/epochs are UUIDs; bodies are JSON. Task `version` is an optimistic edit/control precondition. Fetch current state after conflict instead of blindly overwriting. Server-controlled run transitions and next-occurrence advancement do not increment the definition version.

| Method and route | Input / behavior |
| --- | --- |
| `GET /health/live` | Public process liveness; no database |
| `GET /health/ready` | Public Boolean schema/readiness; 503 when unavailable |
| `GET /v1/status` | Schema version, sync epoch/revision, emergency-stop state and single-owner mode |
| `POST /v1/tasks` | `{ "idempotency_key": UUID, "task": TaskInput }`; create or return the existing identical creation |
| `GET /v1/tasks?after=UUID&limit=50` | UUID-keyset listing, maximum 200; use sync for changes |
| `GET /v1/tasks/{id}` | Current task |
| `PATCH /v1/tasks/{id}` | `{ "expected_version": N, "task": TaskInput }`; update scheduled/paused definitions, fence unfinished old runs, preserve pause |
| `POST /v1/tasks/{id}/pause` | `{ "expected_version": N }`; pause task/unfinished runs and fence leases |
| `POST /v1/tasks/{id}/resume` | Same body; explicitly resume a paused task and retained runs |
| `POST /v1/tasks/{id}/cancel` | Same body; clear schedule, fence unfinished runs, retain history |
| `DELETE /v1/tasks/{id}` | Same body; remove content and retain a content-free tombstone |
| `GET /v1/tasks/{id}/runs?limit=50` | Recent history, maximum 200; never exposes lease tokens |
| `GET /v1/sync?epoch=UUID&after=N&limit=50` | Ordered task/run/result/deletion/control changes, maximum 200 |
| `POST /v1/control` | `{ "stopped": true/false }`; persistent global emergency stop/resume |

`TaskInput` has `title`, `body`, `timezone`, `trigger`. Titles allow 256 characters/1,024 UTF-8 bytes; bodies 4,096 characters/16,384 bytes. Empty text/control characters are rejected except body newlines/tabs. Time zones must be IANA identifiers. A new schedule needs a future occurrence within 366 days.

```json
{
  "idempotency_key": "a8a09ac8-fdbb-42d7-9bbf-7c29e66d63d7",
  "task": {
    "title": "Plan the day",
    "body": "Review priorities and choose the next useful action.",
    "timezone": "Asia/Kolkata",
    "trigger": { "kind": "daily", "hour": 6, "minute": 0 }
  }
}
```

For once, use `{"kind":"once","at":<future Unix seconds>}`. Persist a fresh UUID for each deliberate creation and retain identical input/key for timeout retries. Changed input with the same key yields 409. A deleted creation key yields 410 and cannot recreate its task.

Example client, reading the protected token without exposing it as a command-line argument:

```sh
python3 - <<'PY'
import json, os, urllib.request, uuid
from pathlib import Path
request_file = Path('infrastructure/.env.reminder-request.json')
if not request_file.exists():
    data = {'idempotency_key': str(uuid.uuid4()), 'task': {
        'title': 'Plan the day', 'body': 'Review priorities.',
        'timezone': 'Asia/Kolkata', 'trigger': {'kind': 'daily', 'hour': 6, 'minute': 0}}}
    fd = os.open(request_file, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
    with os.fdopen(fd, 'w') as out:
        json.dump(data, out)
token = Path('infrastructure/.env.owner-token').read_text().strip()
req = urllib.request.Request('http://127.0.0.1:8080/v1/tasks',
    data=request_file.read_bytes(), headers={
        'Authorization': 'Bearer ' + token, 'Content-Type': 'application/json'})
with urllib.request.urlopen(req, timeout=12) as response:
    task = json.load(response)
print('Task:', task['id'], 'state:', task['state'], 'version:', task['version'])
PY
```

The API bounds bodies at 32 KiB, in-flight requests at 32, request duration at 10 seconds, database statements at 5 seconds and lock waits at 3 seconds. Errors have stable codes and safe local messages. A timeout/connection break can make commit outcome uncertain: inspect state and reuse the creation key before assuming failure. Writes are not automatically retried.

## Scheduling and recovery

Daily schedules use local calendar time: first instant in a DST fold, skip a nonexistent wall time. After downtime, missed daily runs coalesce into one catch-up run, then advance to the next future occurrence. This avoids a backlog of stale reminders. Worker polling and service availability affect timing; exact alarms are not promised.

Runs have unique `(task_id, occurrence_at)` identities, immutable reminder payloads, task versions and attempt counts. Claims assign random tokens and increasing fencing generations. Completion checks database clock, live lease, token/generation, task version/state in one transaction. Receipt occurrence comes from the locked row. Late workers cannot commit after pause, edit, cancellation, emergency stop or lease replacement. The clock is read after the write lock so waiting cannot preserve an expired authorization.

Result, run completion and journal commit atomically. Repeating completion does not create another internal result. This does **not** guarantee exactly-once future external actions. Email/browser/payment adapters would need separate authorization, idempotency/reconciliation design and evidence.

Expired leases retry after 2 then 4 seconds, with at most three claims per occurrence. A third expiry fails the run and, for a once task, the task. Each worker cycle dispatches at most 100 due definitions and processes at most 16 claims. Limits are 1,000 retained tasks and 100,000 retained runs. Limit errors are explicit; automatic archival/retention is absent. Review and delete unwanted tasks before storage is exhausted. Cloud throughput and journal growth are unbenchmarked.

Pause preserves unfinished runs/content; resume makes them eligible. Editing cancels old unfinished runs and schedules the new definition while preserving pause. Completed/cancelled/failed tasks cannot be edited into execution; create an explicitly scheduled new task. Cancel retains history. Delete removes task/run/result text and their previous journal records, retaining ID-only tombstones and creation keys with payload hashes removed.

Emergency stop persists across restarts. It fences active leases without consuming a failure attempt, retains pending work and blocks dispatch/claim/completion until resumed. A result committed before the stop transaction remains completed. Stop/cancel do not erase results already observed.

## Synchronization and deletion

Start with `GET /v1/sync?after=0`. Persist `epoch` and `next_cursor` atomically with the applied changes. Continue using both until `has_more=false`. An `after>0` requires an epoch. Result changes hold reminder output. Deleted changes require removing associated task/result/history copies under the client's control. Apply pages idempotently by identity/revision.

Revisions are allocated under the same transaction lock as writes; a later committed revision cannot skip an earlier uncommitted change. Reads use a repeatable-read snapshot and committed watermark. Deletion removes old content-bearing records and can create revision gaps: use the returned cursor, not row counts.

An epoch mismatch returns `resync_required`. Discard/reconcile the service-owned local mirror and restart from zero; appending to an old mirror is unsafe. Android has not implemented this protocol. There is no push delivery or offline client queue yet.

## Operations, migrations and rollback

Monitor both health routes, process exits, task/run failure, expired leases, queue age and disk usage. Diagnostics omit raw database errors. Readiness validates schema checksum and required tables. Missing/newer/modified migration state fails closed rather than being overwritten.

Add new numbered migrations and compatibility/recovery tests; do not edit deployed migration history to bypass checksums. Only schema version 1 is supported today. Both processes handle Ctrl-C/SIGTERM. Interrupted transactions roll back; committed unfinished claims recover after lease expiry.

For token rotation, stop execution if immediate revocation is needed, generate a new token/digest, replace the server digest, restart API, privately distribute the token and remove the old client secret. Worker operation has no API-token dependency. There is only one accepted token, no overlap and no per-client revocation. Rotate database credentials separately: changing Compose `POSTGRES_PASSWORD` does not change a password in an initialized PostgreSQL volume.

Use operator-managed authenticated backups and encrypted storage. Define retention, recovery point and recovery time before personal deployment. Backup automation and deletion from retained backups are not provided. Restore into an isolated database with worker stopped, validate schema and reconcile deletions under the retention policy, then run:

```sh
target/release/wingman-api check
target/release/wingman-api rotate-sync-epoch
```

Epoch rotation forces client reconciliation; it does not erase content restored from old backups. An old snapshot can resurrect deleted data unless the operator reconciles deletions. Automated deletion-ledger reconciliation and backup-retention enforcement remain release work. Verify schedules and desired stop state before reconnecting clients or starting worker execution.

Rollback to older code requires schema compatibility. Otherwise restore an appropriate isolated backup, reconcile state and rotate the epoch before making it authoritative. Keep the deployment unreachable during incompatible or uncertain restore states.

## Remaining Gate G6 / production blockers

These blockers include substantial implementation work. Providing a host, domain, token or Firebase project does not supply the absent client, execution policies or workflows.

| Category | Remaining work |
| --- | --- |
| Engineering | Android cloud authentication/pairing, durable client operations, result mirroring, deletion/epoch reconciliation and shared notification delivery; the [cloud-to-Android plan](CLOUD_ANDROID_SYNC_PLAN.md) is proposed, not implemented. |
| Engineering | FCM handling, per-device revocation, cloud provider/tool credential storage, delegated context grants, spending authority, research workers and external-action reconciliation. |
| Engineering | Managed authentication/tenant isolation, verified TLS database transport for public managed databases, automated backup/deletion reconciliation and operational recovery controls. The present service remains single-owner/private-database only. |
| Owner/deployment inputs | An authorized host/database, TLS/domain or approved encrypted transport, infrastructure/backup policy and required Firebase/OAuth/provider registrations. Paid infrastructure requires explicit owner authorization. |
| Verification | Actual Android phone-off/reconnection and delivery evidence, deployed TLS and container runtime checks, restore drill, monitoring/availability checks, image digest pinning/scanning, sustained load and independent production security review. |

Continue the reversible client/server implementation and deterministic failure tests before treating unavailable deployment inputs as the only barrier. Passing service tests, a container build and process smoke do not constitute production deployment, the full offline-phone experience or G6 approval.

## Primary technical sources

Accessed 2026-11-28. Implementation statements refer to repository source/tests; external sources support platform/dependency choices only.

1. [PostgreSQL 17 explicit locking](https://www.postgresql.org/docs/17/explicit-locking.html) and [SELECT locking clauses](https://www.postgresql.org/docs/17/sql-select.html).
2. [Official Rust image register](https://raw.githubusercontent.com/docker-library/official-images/master/library/rust).
3. [Official PostgreSQL image register](https://raw.githubusercontent.com/docker-library/official-images/master/library/postgres).
4. [Docker build context and ignore files](https://docs.docker.com/build/concepts/context/).
5. [Docker Compose required variables](https://docs.docker.com/compose/how-tos/environment-variables/variable-interpolation/).
6. [Axum](https://docs.rs/axum/0.8.9/axum/), [tokio-postgres](https://docs.rs/tokio-postgres/0.7.18/tokio_postgres/), [constant-time equality](https://docs.rs/subtle/2.6.1/subtle/trait.ConstantTimeEq.html).
