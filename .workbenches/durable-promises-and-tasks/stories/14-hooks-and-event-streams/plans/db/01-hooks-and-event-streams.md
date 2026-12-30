# Database plan for Server hooks, durable event streams, and paginated store streaming

Feature: [01-hooks-and-event-streams.md](../../features/01-hooks-and-event-streams.md).
Data model plan: [01-hooks-and-event-streams.md](../data-models/01-hooks-and-event-streams.md).

## Storage decision

Persist monotonic audit sequence allocation (`durable_promise_audit_seq`) and pagination indexes in both relational stores:
- SQLite (`backends/foundation_db/src/stores/durable_promises/sqlite/store.rs`)
- PostgreSQL (`backends/foundation_db/src/stores/durable_promises/postgres/store.rs`)

Update both `0001_setup_tables.sql` files in place. Keep zero Structured Query Language (SQL) strings in `backends/foundation_db/src/stores/durable_promises/shared/helpers.rs`.

## Storage and serialization

- `durable_promise_audit_seq`: single-row table (`id INTEGER PRIMARY KEY CHECK (id = 1)`, `next_seq BIGINT NOT NULL`) seeded at `1`.
- Every audit insert transaction atomically increments `durable_promise_audit_seq` (`UPDATE durable_promise_audit_seq SET next_seq = next_seq + 1 WHERE id = 1 RETURNING next_seq - 1`, or seeded from `COALESCE(MAX(seq), 0) + 1` when upgrading an existing database).
- `delete_audit_logs` never modifies `durable_promise_audit_seq`, guaranteeing strictly monotonic `seq` values even after `AuditDeleteFilter::All` or tail deletion.

## Schema evolution

- Update `sqlite/migrations/durable_promises_sqlite/0001_setup_tables.sql` and `postgres/migrations/durable_promises_postgres/0001_setup_tables.sql` in place with `durable_promise_audit_seq` and three covering indexes.

## Executable definitions and queries

### SQLite (`sqlite/migrations/durable_promises_sqlite/0001_setup_tables.sql`)

```sql
CREATE TABLE IF NOT EXISTS durable_promise_audit_seq (
    id       INTEGER PRIMARY KEY CHECK (id = 1),
    next_seq BIGINT NOT NULL
);

INSERT OR IGNORE INTO durable_promise_audit_seq (id, next_seq) VALUES (1, 1);

CREATE INDEX IF NOT EXISTS idx_durable_promises_created_id
    ON durable_promises(created_at, id);

CREATE INDEX IF NOT EXISTS idx_durable_promise_audit_occurred_seq
    ON durable_promise_audit_events(occurred_at, seq);

CREATE INDEX IF NOT EXISTS idx_durable_promise_audit_event_type_seq
    ON durable_promise_audit_events(event_type, seq);
```

### PostgreSQL (`postgres/migrations/durable_promises_postgres/0001_setup_tables.sql`)

```sql
CREATE TABLE IF NOT EXISTS durable_promise_audit_seq (
    id       INTEGER PRIMARY KEY CHECK (id = 1),
    next_seq BIGINT NOT NULL
);

INSERT INTO durable_promise_audit_seq (id, next_seq) VALUES (1, 1)
    ON CONFLICT (id) DO NOTHING;

CREATE INDEX IF NOT EXISTS idx_durable_promises_created_id
    ON durable_promises(created_at, id);

CREATE INDEX IF NOT EXISTS idx_durable_promise_audit_occurred_seq
    ON durable_promise_audit_events(occurred_at, seq);

CREATE INDEX IF NOT EXISTS idx_durable_promise_audit_event_type_seq
    ON durable_promise_audit_events(event_type, seq);
```

### Key query semantics

- **`list_promises_page`**: keyset predicate `(created_at > :c_ts) OR (created_at = :c_ts AND id > :c_id)`, `ORDER BY created_at ASC, id ASC`, fetch `effective_limit + 1`.
- **`list_audit_page`**: `seq > :after_seq`, `JOIN durable_promises` when `ancestry_group_id` is `Some`, `ORDER BY seq ASC`, fetch `effective_limit + 1`.
- **`delete_audit_logs`**:
  - `All`: deletes all rows from `durable_promise_audit_events` and returns deleted count.
  - `ByIds(ids)`: returns `Ok(0)` if empty; otherwise chunks into batches of `config.audit_delete_batch_size` inside one transaction and sums deleted row counts.
  - `Matching(filter)`: uses portable subquery `WHERE promise_id IN (SELECT id FROM durable_promises WHERE ancestry_group_id = ?)` (`$1` in PostgreSQL) rather than dialect-specific `DELETE ... USING` / `DELETE ... JOIN`.

## Owner approval

- Status: Approved (migrated from Story 14 approved specification).
