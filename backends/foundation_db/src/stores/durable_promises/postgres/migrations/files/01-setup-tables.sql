CREATE TABLE IF NOT EXISTS durable_promises (
    id                 BYTEA PRIMARY KEY,
    unique_name        TEXT NOT NULL UNIQUE,
    root_scope         TEXT NOT NULL,
    root_id            BYTEA,
    parent_id          BYTEA,
    detached           INTEGER NOT NULL DEFAULT 0,
    action_name        TEXT NOT NULL,
    version            TEXT NOT NULL,
    data               BYTEA NOT NULL,
    data_hash          BYTEA NOT NULL,
    metadata           TEXT NOT NULL,
    requester_identity BYTEA NOT NULL,
    result             BYTEA,
    deadline           BIGINT NOT NULL,
    status             TEXT NOT NULL,
    created_at         BIGINT NOT NULL,
    settled_at         BIGINT,
    document_blob      BYTEA,
    document_metadata  TEXT,
    document_version   BIGINT NOT NULL DEFAULT 0,
    CHECK (document_blob IS NULL OR document_metadata IS NOT NULL)
);

CREATE INDEX IF NOT EXISTS idx_durable_promises_parent_id
    ON durable_promises(parent_id);

CREATE INDEX IF NOT EXISTS idx_durable_promises_root_id
    ON durable_promises(root_id);

CREATE TABLE IF NOT EXISTS durable_tasks (
    promise_id      BYTEA PRIMARY KEY REFERENCES durable_promises(id) ON DELETE CASCADE,
    task_id         BYTEA NOT NULL UNIQUE,
    task_name       TEXT NOT NULL UNIQUE,
    action_name     TEXT NOT NULL,
    version         TEXT NOT NULL,
    fence           BIGINT NOT NULL DEFAULT 0,
    locked_by       BYTEA,
    lock_expires_at BIGINT,
    status          TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_durable_tasks_poll
    ON durable_tasks(status, action_name, version);
