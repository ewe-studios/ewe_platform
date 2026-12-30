# Database plan for External-trigger promises and operational failure metrics

Feature: [01-external-triggers-and-metrics.md](../../features/01-external-triggers-and-metrics.md).
Data model plan: [01-external-triggers-and-metrics.md](../data-models/01-external-triggers-and-metrics.md).

## Storage decision

Persist trigger gate columns and dead-letter indexes in both relational stores:
- SQLite (`backends/foundation_db/src/stores/durable_promises/sqlite/store.rs`)
- PostgreSQL (`backends/foundation_db/src/stores/durable_promises/postgres/store.rs`)

Update both `0001_setup_tables.sql` files in place. Keep zero Structured Query Language (SQL) strings in `backends/foundation_db/src/stores/durable_promises/shared/helpers.rs`.

## Storage and serialization

- `durable_promises` adds `awaiting_trigger`, `trigger_payload`, `trigger_payload_blob`, and `triggered_at` with `CHECK (trigger_payload_blob IS NULL OR trigger_payload IS NOT NULL)`.
- Pure helpers in `shared/helpers.rs` handle `CreateSpec`, `decode_promise_row`, `encode_create_promise_params`, `encode_dead_letter_cursor` / `decode_dead_letter_cursor` (`"{settled_at}_{promise_id}"`), and `MetricsTimeFilter` bounds.

## Schema evolution

- Update `sqlite/migrations/durable_promises_sqlite/0001_setup_tables.sql` and `postgres/migrations/durable_promises_postgres/0001_setup_tables.sql` in place with additive columns, check constraint, and two indexes.

## Executable definitions and queries

### SQLite (`sqlite/migrations/durable_promises_sqlite/0001_setup_tables.sql`)

Add four columns and one constraint on `durable_promises`:

```sql
    awaiting_trigger     INTEGER NOT NULL DEFAULT 0,
    trigger_payload      TEXT,
    trigger_payload_blob BLOB,
    triggered_at         BIGINT,
    CHECK (trigger_payload_blob IS NULL OR trigger_payload IS NOT NULL)
```

Add two indexes:

```sql
CREATE INDEX IF NOT EXISTS idx_durable_promises_claim_gate
    ON durable_promises(status, awaiting_trigger, start_at);

CREATE INDEX IF NOT EXISTS idx_durable_promises_dead_letters
    ON durable_promises(status, settled_at DESC, id DESC)
    WHERE status IN ('rejected_failed', 'rejected_timeout', 'rejected_cancelled');
```

### PostgreSQL (`postgres/migrations/durable_promises_postgres/0001_setup_tables.sql`)

Add four columns and one constraint on `durable_promises`:

```sql
    awaiting_trigger     INTEGER NOT NULL DEFAULT 0,
    trigger_payload      JSONB,
    trigger_payload_blob BYTEA,
    triggered_at         BIGINT,
    CHECK (trigger_payload_blob IS NULL OR trigger_payload IS NOT NULL)
```

Add two indexes:

```sql
CREATE INDEX IF NOT EXISTS idx_durable_promises_claim_gate
    ON durable_promises(status, awaiting_trigger, start_at);

CREATE INDEX IF NOT EXISTS idx_durable_promises_dead_letters
    ON durable_promises(status, settled_at DESC NULLS LAST, id DESC)
    WHERE status IN ('rejected_failed', 'rejected_timeout', 'rejected_cancelled');
```

### Key query semantics

- `lock_task`: when claiming a fallback-ready gated task (`awaiting_trigger = 1 AND start_at <= :now`), sets `awaiting_trigger = 0` and leaves `triggered_at = NULL` and `trigger_payload = NULL`.
- `list_dead_letters`: requires `settled_at IS NOT NULL`, applies keyset predicate `(settled_at < :c_ts) OR (settled_at = :c_ts AND id < :c_id)`, orders by `settled_at DESC, id DESC` (SQLite) or `settled_at DESC NULLS LAST, id DESC` (PostgreSQL), clamps `limit` to `config.max_list_limit`, and fetches `effective_limit + 1` rows.
- `get_operational_metrics`: filters non-terminal counts by `created_at` and terminal counts by `settled_at`, plus live `durable_quarantines` count where `status = 'quarantined'`.

## Owner approval

- Status: Approved (migrated from Story 13 approved specification).
