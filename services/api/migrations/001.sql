CREATE TABLE wm_schema_migrations (
    version INTEGER PRIMARY KEY,
    checksum TEXT NOT NULL,
    applied_at BIGINT NOT NULL
);

CREATE TABLE wm_meta (
    singleton BOOLEAN PRIMARY KEY DEFAULT TRUE CHECK(singleton),
    epoch UUID NOT NULL,
    revision BIGINT NOT NULL DEFAULT 0 CHECK(revision >= 0),
    stopped BOOLEAN NOT NULL DEFAULT FALSE
);

CREATE TABLE wm_request_keys (
    idempotency_key UUID PRIMARY KEY,
    payload_hash BYTEA,
    task_id UUID NOT NULL,
    deleted BOOLEAN NOT NULL DEFAULT FALSE,
    created_at BIGINT NOT NULL,
    CHECK ((deleted AND payload_hash IS NULL) OR (NOT deleted AND payload_hash IS NOT NULL AND octet_length(payload_hash) = 32))
);

CREATE TABLE wm_tasks (
    id UUID PRIMARY KEY,
    idempotency_key UUID NOT NULL UNIQUE REFERENCES wm_request_keys(idempotency_key),
    version BIGINT NOT NULL DEFAULT 1 CHECK(version > 0),
    title TEXT NOT NULL CHECK(octet_length(title) BETWEEN 1 AND 1024),
    body TEXT NOT NULL CHECK(octet_length(body) BETWEEN 1 AND 16384),
    timezone TEXT NOT NULL CHECK(octet_length(timezone) BETWEEN 1 AND 100),
    trigger JSONB NOT NULL,
    execution_authority TEXT NOT NULL DEFAULT 'cloud' CHECK(execution_authority = 'cloud'),
    state TEXT NOT NULL CHECK(state IN ('scheduled','paused','completed','failed','cancelled')),
    next_occurrence_at BIGINT,
    created_at BIGINT NOT NULL,
    updated_at BIGINT NOT NULL
);
CREATE INDEX wm_tasks_due ON wm_tasks(next_occurrence_at) WHERE state = 'scheduled';

CREATE TABLE wm_runs (
    id UUID PRIMARY KEY,
    task_id UUID NOT NULL REFERENCES wm_tasks(id) ON DELETE CASCADE,
    task_version BIGINT NOT NULL CHECK(task_version > 0),
    occurrence_at BIGINT NOT NULL,
    state TEXT NOT NULL CHECK(state IN ('pending','running','paused','retrying','completed','failed','cancelled')),
    payload JSONB NOT NULL,
    attempts SMALLINT NOT NULL DEFAULT 0 CHECK(attempts BETWEEN 0 AND 3),
    available_at BIGINT NOT NULL,
    lease_generation BIGINT NOT NULL DEFAULT 0 CHECK(lease_generation >= 0),
    lease_token UUID,
    lease_until BIGINT,
    failure_code TEXT,
    created_at BIGINT NOT NULL,
    finished_at BIGINT,
    UNIQUE(task_id, occurrence_at),
    CHECK ((state = 'running' AND lease_token IS NOT NULL AND lease_until IS NOT NULL)
        OR (state <> 'running' AND lease_token IS NULL AND lease_until IS NULL))
);
CREATE INDEX wm_runs_due ON wm_runs(available_at, id) WHERE state IN ('pending','retrying');
CREATE INDEX wm_runs_expired ON wm_runs(lease_until) WHERE state = 'running';

CREATE TABLE wm_results (
    run_id UUID PRIMARY KEY REFERENCES wm_runs(id) ON DELETE CASCADE,
    task_id UUID NOT NULL REFERENCES wm_tasks(id) ON DELETE CASCADE,
    occurrence_at BIGINT NOT NULL,
    completed_at BIGINT NOT NULL,
    output JSONB NOT NULL
);
CREATE INDEX wm_results_task ON wm_results(task_id, completed_at);

-- Revisions are allocated by locking wm_meta within the same transaction.
-- BIGSERIAL alone would allow a later committed revision to hide an earlier
-- uncommitted transaction from a cursor consumer.
CREATE TABLE wm_changes (
    revision BIGINT PRIMARY KEY CHECK(revision > 0),
    task_id UUID,
    kind TEXT NOT NULL CHECK(kind IN ('task','run','result','deleted','control')),
    data JSONB NOT NULL,
    changed_at BIGINT NOT NULL
);
CREATE INDEX wm_changes_task ON wm_changes(task_id);
