ALTER TABLE durable_promises ADD COLUMN IF NOT EXISTS scope TEXT;

CREATE INDEX IF NOT EXISTS idx_durable_promises_scope
    ON durable_promises(scope)
    WHERE scope IS NOT NULL;

CREATE TABLE IF NOT EXISTS durable_approvals (
    approval_id           TEXT PRIMARY KEY NOT NULL CHECK (length(approval_id) > 0),
    requester_kind        TEXT NOT NULL CHECK (requester_kind IN ('human', 'agent', 'worker')),
    requester_subject     TEXT NOT NULL CHECK (length(requester_subject) > 0),
    action_name           TEXT NOT NULL CHECK (length(action_name) > 0),
    target_scope          TEXT NOT NULL CHECK (length(target_scope) > 0),
    reason                TEXT NOT NULL CHECK (length(reason) > 0),
    expires_at_ms         BIGINT NOT NULL,
    status                TEXT NOT NULL CHECK (status IN ('pending', 'approved', 'denied', 'consumed', 'expired')),
    granted_scope         TEXT,
    granted_expires_at_ms BIGINT,
    decided_by_subject    TEXT,
    decision_reason       TEXT,
    created_at_ms         BIGINT NOT NULL,
    updated_at_ms         BIGINT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_durable_approvals_status_expires
    ON durable_approvals(status, expires_at_ms);

CREATE INDEX IF NOT EXISTS idx_durable_approvals_requester
    ON durable_approvals(requester_kind, requester_subject, created_at_ms DESC);

CREATE TABLE IF NOT EXISTS durable_guard_audit_entries (
    audit_id          TEXT PRIMARY KEY NOT NULL CHECK (length(audit_id) > 0),
    event_type        TEXT NOT NULL,
    status            TEXT NOT NULL CHECK (status IN ('pending', 'succeeded', 'failed', 'recorded')),
    principal_kind    TEXT NOT NULL CHECK (principal_kind IN ('human', 'agent', 'worker', 'anonymous')),
    principal_subject TEXT NOT NULL,
    action_name       TEXT NOT NULL,
    action_kind       TEXT NOT NULL CHECK (action_kind IN ('read', 'write', 'destructive')),
    resource_scope    TEXT,
    approval_id       TEXT,
    reason            TEXT,
    occurred_at_ms    BIGINT NOT NULL,
    updated_at_ms     BIGINT NOT NULL,
    details           JSONB NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_durable_guard_audit_occurred
    ON durable_guard_audit_entries(occurred_at_ms, audit_id);

CREATE INDEX IF NOT EXISTS idx_durable_guard_audit_event_type
    ON durable_guard_audit_entries(event_type, occurred_at_ms);

CREATE INDEX IF NOT EXISTS idx_durable_guard_audit_approval_id
    ON durable_guard_audit_entries(approval_id)
    WHERE approval_id IS NOT NULL;
