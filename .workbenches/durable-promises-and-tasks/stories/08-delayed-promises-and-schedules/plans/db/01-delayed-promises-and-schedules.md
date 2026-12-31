# Database plan for Delayed promises and recurring cron schedules

Feature: [01-delayed-promises-and-schedules.md](../../features/01-delayed-promises-and-schedules.md).
Data model plan: [01-delayed-promises-and-schedules.md](../data-models/01-delayed-promises-and-schedules.md).

## Storage decision

Persist delayed promise `start_at` timestamps and `durable_schedules` rows in both relational stores:
- SQLite (`backends/foundation_db/src/stores/durable_promises/sqlite/store.rs`)
- PostgreSQL (`backends/foundation_db/src/stores/durable_promises/postgres/store.rs`)

Both stores update their existing `0001_setup_tables.sql` schema files in place. Do not add a `0002` migration file.
Keep `SqlitePromiseStore` and `PostgresPromiseStore` strictly separate with zero Structured Query Language (SQL) strings in `backends/foundation_db/src/stores/durable_promises/shared/`.

## Storage and serialization

- `durable_promises.start_at`: nullable `BIGINT` storing Coordinated Universal Time (UTC) unix milliseconds (`NULL` for immediate promises).
- `durable_schedules`: stores one row per schedule keyed by `id TEXT PRIMARY KEY` with `unique_name TEXT NOT NULL UNIQUE`.
- SQLite stores `data`, `metadata`, and `misfire_policy` as `TEXT` JavaScript Object Notation (JSON) and `data_blob` as `BLOB`.
- PostgreSQL stores `data`, `metadata`, and `misfire_policy` as `JSONB` and `data_blob` as `BYTEA`.
- Both backends execute `tick_schedules` inside one database write transaction using internal create and cancel helpers so racing ticks never duplicate tasks or leave partial updates.

## Schema evolution

- Update `sqlite/migrations/durable_promises_sqlite/0001_setup_tables.sql` and `postgres/migrations/durable_promises_postgres/0001_setup_tables.sql` in place.
- Additive columns and tables preserve existing promise and task queries when `start_at IS NULL`.

## Executable definitions and queries

### SQLite (`sqlite/migrations/durable_promises_sqlite/0001_setup_tables.sql`)

Add `start_at BIGINT` to `durable_promises`, then add the index and `durable_schedules` table:

```sql
CREATE INDEX IF NOT EXISTS idx_durable_promises_start_at
    ON durable_promises(status, start_at);

CREATE TABLE IF NOT EXISTS durable_schedules (
    id                 TEXT PRIMARY KEY,
    unique_name        TEXT NOT NULL UNIQUE,
    cron               TEXT NOT NULL,
    timezone           TEXT NOT NULL,
    action_name        TEXT NOT NULL,
    version            TEXT NOT NULL,
    data               TEXT NOT NULL,
    data_blob          BLOB,
    data_hash          TEXT NOT NULL,
    metadata           TEXT NOT NULL,
    promise_timeout_ms BIGINT NOT NULL,
    overlap_policy     TEXT NOT NULL,
    misfire_policy     TEXT NOT NULL,
    status             TEXT NOT NULL,
    next_run_at        BIGINT,
    last_run_at        BIGINT,
    last_promise_id    TEXT,
    requester_identity TEXT NOT NULL,
    created_at         BIGINT NOT NULL,
    updated_at         BIGINT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_durable_schedules_due
    ON durable_schedules(status, next_run_at);
```

### PostgreSQL (`postgres/migrations/durable_promises_postgres/0001_setup_tables.sql`)

Add `start_at BIGINT` to `durable_promises`, then add the index and `durable_schedules` table:

```sql
CREATE INDEX IF NOT EXISTS idx_durable_promises_start_at
    ON durable_promises(status, start_at);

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
    updated_at         BIGINT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_durable_schedules_due
    ON durable_schedules(status, next_run_at);
```

### Key query semantics

- **`poll_pending_task`**: excludes any pending task whose parent promise has `start_at IS NOT NULL AND start_at > :now`.
- **`lock_task`**: checks `start_at > :now` before mutating task state; returns `NotReadyYet { start_at }` and writes zero audit rows.
- **`list_schedules`**: filters by optional `status` and `unique_name > :after_name`, orders by `unique_name ASC`, clamps `limit` to `config.max_schedule_page_size`, and returns empty page when `limit == Some(0)`.
- **`tick_schedules`**: runs in one write transaction, queries `status = 'active' AND next_run_at <= :now`, applies `MisfirePolicy` and `OverlapPolicy` using internal create/cancel helpers, collects `ready_delayed_promises` (`status = 'pending' AND start_at IS NOT NULL AND start_at <= :now`), and computes `next_wake_at = MIN(active next_run_at, pending future start_at)`.

## Owner approval

- Status: Approved (migrated from Story 08 approved specification).
