# Database plan for Automatic task retries and scope quarantine

Feature: [01-retries-and-quarantine.md](../../features/01-retries-and-quarantine.md).
Data model plan: [01-retries-and-quarantine.md](../data-models/01-retries-and-quarantine.md).

## Storage decision

Persist task retry columns, schedule/promise policy columns, and the `durable_quarantines` table in both relational backends:
- SQLite (`backends/foundation_db/src/stores/durable_promises/sqlite/store.rs`)
- PostgreSQL (`backends/foundation_db/src/stores/durable_promises/postgres/store.rs`)

Update both `0001_setup_tables.sql` files in place. Do not create a `0002` migration file.
Keep `SqlitePromiseStore` and `PostgresPromiseStore` strictly separate with zero Structured Query Language (SQL) in `backends/foundation_db/src/stores/durable_promises/shared/helpers.rs`.

## Storage and serialization

- `durable_tasks`: adds `attempt`, `max_attempts`, `retry_policy`, `last_error`, `last_error_blob` with `CHECK (last_error_blob IS NULL OR last_error IS NOT NULL)`.
- `durable_promises`: adds `quarantine_policy` (`TEXT` in SQLite, `JSONB` in PostgreSQL).
- `durable_schedules`: adds `retry_policy` and `quarantine_policy` (`TEXT` in SQLite, `JSONB` in PostgreSQL).
- `durable_quarantines`: keyed by `PRIMARY KEY (action_name, version, scope_key)` with `idx_durable_quarantines_status` on `(status, action_name, scope_key)`.
- Quarantine admission, counter updates, and probe settlement run inside the same database transaction as `create_promise`, `create_task`, `settle_task`, `settle_promise`, `expire_deadline`, and `cancel`.

## Schema evolution

- Update both `0001_setup_tables.sql` files in place.
- Default `attempt = 1` and `max_attempts = 1` keep existing tasks non-retrying.

## Executable definitions and queries

### SQLite (`sqlite/migrations/durable_promises_sqlite/0001_setup_tables.sql`)

Extend `durable_tasks`:
- `attempt INTEGER NOT NULL DEFAULT 1`
- `max_attempts INTEGER NOT NULL DEFAULT 1`
- `retry_policy TEXT`
- `last_error TEXT`
- `last_error_blob BLOB`
- `CHECK (last_error_blob IS NULL OR last_error IS NOT NULL)`

Extend `durable_promises` with `quarantine_policy TEXT` and `durable_schedules` with `retry_policy TEXT` and `quarantine_policy TEXT`.

Add `durable_quarantines`:

```sql
CREATE TABLE IF NOT EXISTS durable_quarantines (
    action_name          TEXT NOT NULL,
    version              TEXT NOT NULL,
    scope_key            TEXT NOT NULL,
    status               TEXT NOT NULL,
    policy               TEXT NOT NULL,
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
```

### PostgreSQL (`postgres/migrations/durable_promises_postgres/0001_setup_tables.sql`)

Extend `durable_tasks`:
- `attempt INTEGER NOT NULL DEFAULT 1`
- `max_attempts INTEGER NOT NULL DEFAULT 1`
- `retry_policy JSONB`
- `last_error JSONB`
- `last_error_blob BYTEA`
- `CHECK (last_error_blob IS NULL OR last_error IS NOT NULL)`

Extend `durable_promises` with `quarantine_policy JSONB` and `durable_schedules` with `retry_policy JSONB` and `quarantine_policy JSONB`.

Add `durable_quarantines`:

```sql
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
```

### Key query semantics

- `settle_task`: on retryable failure within budget and deadline, updates `durable_promises.start_at = :next_attempt_at`, sets `durable_tasks` to `unlocked`, increments `fence` and `attempt`, stores `last_error` / `last_error_blob`, and inserts `AuditEventType::RetryScheduled`.
- `get_quarantine`: selects by `PRIMARY KEY (action_name, version, scope_key)`.
- `list_quarantines`: filters by optional `status`, `action_name`, `scope_key`, clamped by `config.max_quarantine_page_size`.
- `clear_quarantine`: resets `status = 'active'`, `quarantine_level = 0`, `consecutive_failures = 0`, `requests_since_probe = 0`, `probe_in_flight = 0`, `probe_promise_id = NULL`, `quarantined_at = NULL`, and emits `QuarantineAlert::Cleared` only (no promise-scoped audit row).

## Owner approval

- Status: Approved (migrated from Story 09 approved specification).
