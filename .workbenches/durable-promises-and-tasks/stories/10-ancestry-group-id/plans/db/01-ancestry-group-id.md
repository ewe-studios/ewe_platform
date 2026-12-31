# Database plan for Flat ancestry group identifiers and ancestry snapshots

Feature: [01-ancestry-group-id.md](../../features/01-ancestry-group-id.md).
Data model plan: [01-ancestry-group-id.md](../data-models/01-ancestry-group-id.md).

## Storage decision

Persist `ancestry_group_id` on `durable_promises` and `durable_schedules` with dedicated partial indexes in both relational stores:
- SQLite (`backends/foundation_db/src/stores/durable_promises/sqlite/store.rs`)
- PostgreSQL (`backends/foundation_db/src/stores/durable_promises/postgres/store.rs`)

Update both `0001_setup_tables.sql` files in place. Do not create a `0002` migration file.
Keep `SqlitePromiseStore` and `PostgresPromiseStore` strictly separate with zero Structured Query Language (SQL) in `backends/foundation_db/src/stores/durable_promises/shared/helpers.rs`.

## Storage and serialization

- `durable_promises.ancestry_group_id`: nullable `TEXT` holding the normalized lowercase `[a-z0-9_-]` group identifier.
- `durable_schedules.ancestry_group_id`: nullable `TEXT` copied onto every spawned task during `tick_schedules`.
- UUID tie-breaking compares canonical lowercase hyphenated UUID text, matching `PromiseId` `Ord` order.
- Snapshot queries are strictly read-only and never mutate expired `Pending` promises.

## Schema evolution

- Update both `0001_setup_tables.sql` files in place with additive `ancestry_group_id TEXT` columns and two partial indexes.

## Executable definitions and queries

### SQLite (`sqlite/migrations/durable_promises_sqlite/0001_setup_tables.sql`)

Add `ancestry_group_id TEXT` to `durable_promises` and `durable_schedules`, plus two partial indexes:

```sql
CREATE INDEX IF NOT EXISTS idx_durable_promises_ancestry_latest
    ON durable_promises(ancestry_group_id, created_at DESC, id DESC)
    WHERE ancestry_group_id IS NOT NULL;

CREATE INDEX IF NOT EXISTS idx_durable_promises_ancestry_latest_resolved
    ON durable_promises(ancestry_group_id, settled_at DESC, created_at DESC, id DESC)
    WHERE ancestry_group_id IS NOT NULL AND status = 'resolved';
```

### PostgreSQL (`postgres/migrations/durable_promises_postgres/0001_setup_tables.sql`)

Add `ancestry_group_id TEXT` to `durable_promises` and `durable_schedules`, plus two partial indexes using `settled_at DESC NULLS LAST`:

```sql
CREATE INDEX IF NOT EXISTS idx_durable_promises_ancestry_latest
    ON durable_promises(ancestry_group_id, created_at DESC, id DESC)
    WHERE ancestry_group_id IS NOT NULL;

CREATE INDEX IF NOT EXISTS idx_durable_promises_ancestry_latest_resolved
    ON durable_promises(ancestry_group_id, settled_at DESC NULLS LAST, created_at DESC, id DESC)
    WHERE ancestry_group_id IS NOT NULL AND status = 'resolved';
```

### Key query semantics

- **`latest`**: `WHERE ancestry_group_id = :group_id [AND id <> :exclude_id] ORDER BY created_at DESC, id DESC LIMIT 1`.
- **`latest_resolved`**:
  - SQLite: `WHERE ancestry_group_id = :group_id AND status = 'resolved' [AND id <> :exclude_id] ORDER BY settled_at DESC, created_at DESC, id DESC LIMIT 1`.
  - PostgreSQL: `WHERE ancestry_group_id = $1 AND status = 'resolved' [AND id <> $2] ORDER BY settled_at DESC NULLS LAST, created_at DESC, id DESC LIMIT 1`.
- Validation runs in Step 1 before acquiring write locks or checking quarantine.

## Owner approval

- Status: Approved (migrated from Story 10 approved specification).
