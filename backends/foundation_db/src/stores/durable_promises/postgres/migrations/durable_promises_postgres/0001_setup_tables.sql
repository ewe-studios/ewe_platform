CREATE TABLE IF NOT EXISTS durable_promises (
    id                 TEXT PRIMARY KEY,
    unique_name        TEXT NOT NULL UNIQUE,
    root_scope         TEXT NOT NULL,
    root_id            TEXT,
    parent_id          TEXT,
    detached           INTEGER NOT NULL DEFAULT 0,
    action_name        TEXT NOT NULL,
    version            TEXT NOT NULL,
    data               JSONB NOT NULL,
    data_blob          BYTEA,
    data_hash          TEXT NOT NULL,
    metadata           JSONB NOT NULL,
    requester_identity TEXT NOT NULL,
    settled_by         TEXT,
    result             JSONB,
    result_blob        BYTEA,
    start_at           BIGINT,
    deadline           BIGINT NOT NULL,
    status             TEXT NOT NULL,
    created_at         BIGINT NOT NULL,
    settled_at         BIGINT,
    document_blob      BYTEA,
    document_metadata  JSONB,
    document_version   BIGINT NOT NULL DEFAULT 0,
    quarantine_policy    JSONB,
    ancestry_group_id    TEXT,
    awaiting_trigger     INTEGER NOT NULL DEFAULT 0,
    trigger_payload      JSONB,
    trigger_payload_blob BYTEA,
    triggered_at         BIGINT,
    CHECK (result_blob IS NULL OR result IS NOT NULL),
    CHECK (document_blob IS NULL OR document_metadata IS NOT NULL),
    CHECK (trigger_payload_blob IS NULL OR trigger_payload IS NOT NULL)
);

CREATE INDEX IF NOT EXISTS idx_durable_promises_created_id
    ON durable_promises(created_at, id);

CREATE INDEX IF NOT EXISTS idx_durable_promises_parent_id
    ON durable_promises(parent_id);

CREATE INDEX IF NOT EXISTS idx_durable_promises_root_id
    ON durable_promises(root_id);

CREATE INDEX IF NOT EXISTS idx_durable_promises_start_at
    ON durable_promises(status, start_at);

CREATE INDEX IF NOT EXISTS idx_durable_promises_claim_gate
    ON durable_promises(status, awaiting_trigger, start_at);

CREATE INDEX IF NOT EXISTS idx_durable_promises_dead_letters
    ON durable_promises(status, settled_at DESC NULLS LAST, id DESC)
    WHERE status IN ('rejected_failed', 'rejected_timeout', 'rejected_cancelled');

CREATE INDEX IF NOT EXISTS idx_durable_promises_ancestry_latest
    ON durable_promises(ancestry_group_id, created_at DESC, id DESC)
    WHERE ancestry_group_id IS NOT NULL;

CREATE INDEX IF NOT EXISTS idx_durable_promises_ancestry_resolved
    ON durable_promises(ancestry_group_id, settled_at DESC NULLS LAST, created_at DESC, id DESC)
    WHERE ancestry_group_id IS NOT NULL AND status = 'resolved';

CREATE TABLE IF NOT EXISTS durable_schedules (
    id                 TEXT PRIMARY KEY,
    unique_name        TEXT NOT NULL UNIQUE,
    cron               TEXT NOT NULL,
    timezone           TEXT NOT NULL,
    action_name        TEXT NOT NULL,
    version            TEXT NOT NULL,
    data               JSONB NOT NULL,
    data_blob          BYTEA,
    data_hash          TEXT NOT NULL,
    metadata           JSONB NOT NULL,
    promise_timeout_ms BIGINT NOT NULL,
    overlap_policy     TEXT NOT NULL,
    misfire_policy     JSONB NOT NULL,
    status             TEXT NOT NULL,
    next_run_at        BIGINT,
    last_run_at        BIGINT,
    last_promise_id    TEXT,
    requester_identity TEXT NOT NULL,
    created_at         BIGINT NOT NULL,
    updated_at         BIGINT NOT NULL,
    retry_policy       JSONB,
    quarantine_policy  JSONB,
    ancestry_group_id  TEXT,
    calendar_json      JSONB,
    holiday_policy     TEXT NOT NULL DEFAULT 'skip'
);

CREATE INDEX IF NOT EXISTS idx_durable_schedules_due
    ON durable_schedules(status, next_run_at);

CREATE TABLE IF NOT EXISTS durable_tasks (
    promise_id      TEXT PRIMARY KEY REFERENCES durable_promises(id) ON DELETE CASCADE,
    task_id         TEXT NOT NULL UNIQUE,
    task_name       TEXT NOT NULL UNIQUE,
    action_name     TEXT NOT NULL,
    version         TEXT NOT NULL,
    fence           BIGINT NOT NULL DEFAULT 0,
    locked_by       TEXT,
    lock_expires_at BIGINT,
    settled_by      TEXT,
    status          TEXT NOT NULL,
    attempt         INTEGER NOT NULL DEFAULT 1,
    max_attempts    INTEGER NOT NULL DEFAULT 1,
    retry_policy    JSONB,
    last_error      JSONB,
    last_error_blob BYTEA,
    CHECK (last_error_blob IS NULL OR last_error IS NOT NULL)
);

CREATE INDEX IF NOT EXISTS idx_durable_tasks_poll
    ON durable_tasks(status, action_name, version);

CREATE TABLE IF NOT EXISTS durable_promise_audit_events (
    seq            BIGINT PRIMARY KEY,
    event_id       TEXT NOT NULL UNIQUE,
    promise_id     TEXT NOT NULL REFERENCES durable_promises(id) ON DELETE RESTRICT,
    root_scope     TEXT NOT NULL,
    task_id        TEXT,
    event_type     TEXT NOT NULL,
    actor_identity TEXT,
    fence          BIGINT,
    from_status    TEXT,
    to_status      TEXT NOT NULL,
    occurred_at    BIGINT NOT NULL,
    details        JSONB NOT NULL
);

CREATE TABLE IF NOT EXISTS durable_promise_audit_seq (
    id       INTEGER PRIMARY KEY CHECK (id = 1),
    next_seq BIGINT NOT NULL
);

INSERT INTO durable_promise_audit_seq (id, next_seq) VALUES (1, 1)
    ON CONFLICT (id) DO NOTHING;

CREATE INDEX IF NOT EXISTS idx_durable_promise_audit_promise_seq
    ON durable_promise_audit_events(promise_id, seq);

CREATE INDEX IF NOT EXISTS idx_durable_promise_audit_root_scope_seq
    ON durable_promise_audit_events(root_scope, seq);

CREATE INDEX IF NOT EXISTS idx_durable_promise_audit_occurred_seq
    ON durable_promise_audit_events(occurred_at, seq);

CREATE INDEX IF NOT EXISTS idx_durable_promise_audit_event_type_seq
    ON durable_promise_audit_events(event_type, seq);

CREATE TABLE IF NOT EXISTS durable_quarantines (
    action_name          TEXT NOT NULL,
    version              TEXT NOT NULL,
    scope_key            TEXT NOT NULL,
    status               TEXT NOT NULL,
    policy               JSONB NOT NULL,
    consecutive_failures INTEGER NOT NULL DEFAULT 0,
    quarantine_level     INTEGER NOT NULL DEFAULT 0,
    requests_since_probe INTEGER NOT NULL DEFAULT 0,
    requests_rejected    BIGINT NOT NULL DEFAULT 0,
    probe_in_flight      INTEGER NOT NULL DEFAULT 0,
    probe_promise_id     TEXT,
    last_failure_at      BIGINT,
    quarantined_at       BIGINT,
    updated_at           BIGINT NOT NULL,
    PRIMARY KEY (action_name, version, scope_key)
);

CREATE INDEX IF NOT EXISTS idx_durable_quarantines_status
    ON durable_quarantines(status, action_name, scope_key);
