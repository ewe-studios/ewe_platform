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
    deadline           BIGINT NOT NULL,
    status             TEXT NOT NULL,
    created_at         BIGINT NOT NULL,
    settled_at         BIGINT,
    document_blob      BYTEA,
    document_metadata  JSONB,
    document_version   BIGINT NOT NULL DEFAULT 0,
    CHECK (result_blob IS NULL OR result IS NOT NULL),
    CHECK (document_blob IS NULL OR document_metadata IS NOT NULL)
);

CREATE INDEX IF NOT EXISTS idx_durable_promises_parent_id
    ON durable_promises(parent_id);

CREATE INDEX IF NOT EXISTS idx_durable_promises_root_id
    ON durable_promises(root_id);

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
    status          TEXT NOT NULL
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

CREATE INDEX IF NOT EXISTS idx_durable_promise_audit_promise_seq
    ON durable_promise_audit_events(promise_id, seq);

CREATE INDEX IF NOT EXISTS idx_durable_promise_audit_root_scope_seq
    ON durable_promise_audit_events(root_scope, seq);
