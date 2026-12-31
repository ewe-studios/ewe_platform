# Database plan for action routing, scope filtering, and authorization

Feature: [01-action-routing-scope-and-auth.md](../../features/01-action-routing-scope-and-auth.md).
Data models: [01-action-routing-scope-and-auth.md](../data-models/01-action-routing-scope-and-auth.md).

## Glossary

| Term | Definition |
| --- | --- |
| Coordinated Universal Time (UTC) | The reference time standard used for Unix millisecond timestamps. |
| Data Definition Language (DDL) | Structured Query Language (SQL) statements that define tables, columns, constraints, and indexes. |
| Data Manipulation Language (DML) | SQL statements that insert, query, update, or delete rows. |
| JavaScript Object Notation (JSON) | A text data format stored in SQLite `TEXT` columns. |
| JavaScript Object Notation Binary (JSONB) | PostgreSQL's binary JSON column type. |
| Structured Query Language (SQL) | The relational database language used separately by SQLite and PostgreSQL stores. |

## Storage decision

Story 16 extends the existing durable promise storage backends inside `backends/foundation_db` and the in-memory store inside `backends/foundation_core`:

1. **SQLite durable promise store (`SqliteDurablePromiseStore`)**:
   - Engine: SQLite via `foundation_db::QueryStore` (`sqlite` feature).
   - Reason: matches the existing durable promise storage engine for single-node and embedded hosts.
   - Dialect rule: all SQLite SQL stays inside `backends/foundation_db/src/stores/durable_promises/sqlite/`.
2. **PostgreSQL durable promise store (`PostgresDurablePromiseStore`)**:
   - Engine: PostgreSQL via `foundation_db::QueryStore` (`postgres` feature).
   - Reason: matches the existing durable promise storage engine for multi-node hosts with `$1, $2, ...` parameters and `JSONB`.
   - Dialect rule: all PostgreSQL SQL stays inside `backends/foundation_db/src/stores/durable_promises/postgres/`.
3. **In-memory store (`MemoryPromiseStore`)**:
   - Mirrors the exact same scope filtering, approval state machine, and guard audit lifecycle in `foundation_core` for fast unit and deterministic simulation tests.
4. **Runtime routing tables (`ActionRoutingTable`)**:
   - Stored in memory inside each client or server instance with serialized concurrency (`RwLock`).
   - Reason: client and server routing tables are independent per-process runtime configurations, not shared database state.
5. **Approval event stream (`"approval-requests"`)**:
   - Persisted via the existing `DurableEventStreams` virtual file system layer in `foundation_durables` with an optional `.with_approval_stream_vfs(...)` override.

Shared helpers contain zero SQL strings.

## Storage and serialization

### `durable_promises.scope` column

- Additive nullable column `scope TEXT` on `durable_promises`.
- `NULL` represents an unscoped promise (`Promise.scope == None`).
- Non-null values store the validated lowercase dot-delimited scope string.
- Index `idx_durable_promises_scope` indexes non-null `scope` values for scoped worker polling.

### `durable_approvals` table

- Primary key: `approval_id` (`TEXT PRIMARY KEY`).
- Secondary indexes:
  - `idx_durable_approvals_status_expires` on `(status, expires_at_ms)` for expiry checks and listing.
  - `idx_durable_approvals_requester` on `(requester_kind, requester_subject, created_at_ms DESC)`.
- Atomic consumption guarantee:
  - `consume_approval` runs one conditional `UPDATE` inside a transaction checking `status = 'approved'`, `granted_expires_at_ms > :now_ms`, `requester_kind`, `requester_subject`, `action_name`, and scope match.
  - Only one concurrent caller observes `1` updated row; every replay observes `0` updated rows and fails.

### `durable_guard_audit_entries` table

- Primary key: `audit_id` (`TEXT PRIMARY KEY`).
- Reason for separate table: `durable_promise_audit_events.promise_id` enforces `NOT NULL REFERENCES durable_promises(id)`.
  `AuthorizationDenied`, stream server mutations, and pre-creation `ApprovalRequested` events have no promise row and must not leak target existence.
- Columns record `event_type`, `status` (`pending`, `succeeded`, `failed`, `recorded`), `principal_kind`, `principal_subject`, `action_name`, `action_kind`, `resource_scope`, `approval_id`, `reason`, `occurred_at_ms`, `updated_at_ms`, and `details` (`TEXT` in SQLite, `JSONB` in PostgreSQL).
- Privacy rule: `AuthorizationDenied` rows never include target existence flags, row counts, or resource state in `reason` or `details`.

Example `AuthorizationDenied` details JSON:

```json
{"audience":"human","policy_source":"cedar"}
```

## Schema evolution

- Migration version: `0002_action_routing_scope_and_auth.sql` in both SQLite and PostgreSQL migration directories:
  - SQLite: `backends/foundation_db/src/stores/durable_promises/sqlite/migrations/durable_promises_sqlite/0002_action_routing_scope_and_auth.sql`.
  - PostgreSQL: `backends/foundation_db/src/stores/durable_promises/postgres/migrations/durable_promises_postgres/0002_action_routing_scope_and_auth.sql`.
- Existing rows in `durable_promises` receive `scope = NULL` automatically with zero backfill required.
- Rollback: reverting the application keeps the additive `scope` column (`NULL`), `durable_approvals`, and `durable_guard_audit_entries` tables intact without breaking prior readers.

## Executable definitions and queries

### SQLite (`SqliteDurablePromiseStore`)

Source: `backends/foundation_db/src/stores/durable_promises/sqlite/migrations/durable_promises_sqlite/0002_action_routing_scope_and_auth.sql` and `sqlite/store.rs`.

DDL:

```sql
ALTER TABLE durable_promises ADD COLUMN scope TEXT;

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
    details           TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_durable_guard_audit_occurred
    ON durable_guard_audit_entries(occurred_at_ms, audit_id);

CREATE INDEX IF NOT EXISTS idx_durable_guard_audit_event_type
    ON durable_guard_audit_entries(event_type, occurred_at_ms);

CREATE INDEX IF NOT EXISTS idx_durable_guard_audit_approval_id
    ON durable_guard_audit_entries(approval_id)
    WHERE approval_id IS NOT NULL;
```

DML (scoped vs unscoped worker polling filter):

```sql
-- Unscoped worker (`worker_scope` is None):
SELECT p.id
FROM durable_promises AS p
JOIN durable_tasks AS t ON t.promise_id = p.id
WHERE t.status IN ('pending', 'unlocked')
  AND p.scope IS NULL
  AND p.awaiting_trigger = 0
  AND (p.start_at IS NULL OR p.start_at <= ?1)
ORDER BY p.created_at ASC, p.id ASC;

-- Scoped worker (`worker_scope` is Some(ws), ?2 = ws, ?3 = ws || '.%'):
SELECT p.id
FROM durable_promises AS p
JOIN durable_tasks AS t ON t.promise_id = p.id
WHERE t.status IN ('pending', 'unlocked')
  AND (p.scope = ?2 OR p.scope LIKE ?3)
  AND p.awaiting_trigger = 0
  AND (p.start_at IS NULL OR p.start_at <= ?1)
ORDER BY p.created_at ASC, p.id ASC;
```

Note on SQLite `LIKE`: validated scopes allow `_`, which is a SQLite `LIKE` wildcard.
The SQLite store therefore uses `substr(p.scope, 1, length(?2) + 1) = (?2 || '.')` instead of `LIKE` so underscores match literally:

```sql
WHERE p.scope = ?2
   OR (length(p.scope) > length(?2) AND substr(p.scope, 1, length(?2) + 1) = (?2 || '.'))
```

DML (approval creation, rollback on stream failure, decision, and atomic consumption):

```sql
-- Insert pending approval request:
INSERT INTO durable_approvals (
    approval_id, requester_kind, requester_subject, action_name,
    target_scope, reason, expires_at_ms, status, created_at_ms, updated_at_ms
) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 'pending', ?8, ?8);

-- Delete orphaned pending approval if audit or approval-requests stream publish fails:
DELETE FROM durable_approvals WHERE approval_id = ?1 AND status = 'pending';

-- Read approval request by id:
SELECT approval_id, requester_kind, requester_subject, action_name,
       target_scope, reason, expires_at_ms, status,
       granted_scope, granted_expires_at_ms, decided_by_subject,
       decision_reason, created_at_ms, updated_at_ms
FROM durable_approvals
WHERE approval_id = ?1;

-- Human approves pending unexpired request:
UPDATE durable_approvals
SET status = 'approved',
    granted_scope = ?2,
    granted_expires_at_ms = ?3,
    decided_by_subject = ?4,
    decision_reason = ?5,
    updated_at_ms = ?6
WHERE approval_id = ?1
  AND status = 'pending'
  AND expires_at_ms > ?6;

-- Human denies pending unexpired request:
UPDATE durable_approvals
SET status = 'denied',
    decided_by_subject = ?2,
    decision_reason = ?3,
    updated_at_ms = ?4
WHERE approval_id = ?1
  AND status = 'pending'
  AND expires_at_ms > ?4;

-- Mark expired approval when now >= expires_at_ms or now >= granted_expires_at_ms:
UPDATE durable_approvals
SET status = 'expired', updated_at_ms = ?2
WHERE approval_id = ?1
  AND ((status = 'pending' AND expires_at_ms <= ?2)
    OR (status = 'approved' AND granted_expires_at_ms <= ?2));

-- Atomic Approved -> Consumed transition before executing guarded action:
UPDATE durable_approvals
SET status = 'consumed', updated_at_ms = ?6
WHERE approval_id = ?1
  AND status = 'approved'
  AND granted_expires_at_ms > ?6
  AND requester_kind = ?2
  AND requester_subject = ?3
  AND action_name = ?4
  AND (
      ?5 = granted_scope
      OR (length(?5) > length(granted_scope)
          AND substr(?5, 1, length(granted_scope) + 1) = (granted_scope || '.'))
  );
```

DML (guard audit pending insert and final transition):

```sql
INSERT INTO durable_guard_audit_entries (
    audit_id, event_type, status, principal_kind, principal_subject,
    action_name, action_kind, resource_scope, approval_id, reason,
    occurred_at_ms, updated_at_ms, details
) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?11, ?12);

UPDATE durable_guard_audit_entries
SET status = ?2, reason = ?3, updated_at_ms = ?4, details = ?5
WHERE audit_id = ?1 AND status = 'pending';
```

### PostgreSQL (`PostgresDurablePromiseStore`)

Source: `backends/foundation_db/src/stores/durable_promises/postgres/migrations/durable_promises_postgres/0002_action_routing_scope_and_auth.sql` and `postgres/store.rs`.

DDL:

```sql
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
```

DML (PostgreSQL uses `$1, $2, ...`, `left(scope, length($2) + 1) = ($2 || '.')` for exact underscore-safe prefix matching, and `$12::jsonb` for `details`):

```sql
-- Scoped worker filter in PostgreSQL:
WHERE p.scope = $2
   OR (length(p.scope) > length($2) AND left(p.scope, length($2) + 1) = ($2 || '.'))

-- Atomic Approved -> Consumed transition in PostgreSQL:
UPDATE durable_approvals
SET status = 'consumed', updated_at_ms = $6
WHERE approval_id = $1
  AND status = 'approved'
  AND granted_expires_at_ms > $6
  AND requester_kind = $2
  AND requester_subject = $3
  AND action_name = $4
  AND (
      $5 = granted_scope
      OR (length($5) > length(granted_scope)
          AND left($5, length(granted_scope) + 1) = (granted_scope || '.'))
  )
RETURNING approval_id;

-- Insert guard audit entry in PostgreSQL:
INSERT INTO durable_guard_audit_entries (
    audit_id, event_type, status, principal_kind, principal_subject,
    action_name, action_kind, resource_scope, approval_id, reason,
    occurred_at_ms, updated_at_ms, details
) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $11, $12::jsonb);

-- Update pending guard audit entry in PostgreSQL:
UPDATE durable_guard_audit_entries
SET status = $2, reason = $3, updated_at_ms = $4, details = $5::jsonb
WHERE audit_id = $1 AND status = 'pending';
```

## Owner approval

- Status: Pending owner review of the Story 16 plan set.
- Revision: Initial technical planning on branch `feat/story-16-action-routing-scope-and-auth`.
