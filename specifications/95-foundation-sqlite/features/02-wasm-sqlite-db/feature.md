---
feature: "WasmSqliteDB store"
status: "draft"
priority: "high"
model: "sonnet"
crates: ["foundation_db", "foundation_sqlite"]
---

# Feature 2. `WasmSqliteDB` store

_Written in Simplified Technical English (STE)._

**Terms.** A store is one type that implements the storage traits. A cursor guard is the counter that tracks open row streams.

## User flow

The application asks `foundation_db` for a database.
It gets a `WasmSqliteDB` with the core schema applied.
It reads and writes key-value records, blobs, rate limits and documents.
The same application code works on the server with Turso or libsql.

```mermaid
flowchart LR
    A[Application] --> T[foundation_db traits]
    T --> S[WasmSqliteDB]
    T --> D[SqlDocumentStore of WasmSqliteDB]
    S --> C[foundation_sqlite Connection]
    D --> S
    C --> E[sqlite-wasm-rs]
```

The store holds one connection. Every trait method uses it.

## Package changes

1. Add `foundation_sqlite` as an optional dependency for wasm targets.
2. Add the feature `sqlite-wasm = ["dep:foundation_sqlite", "wasm"]`.
3. Add `feature = "sqlite-wasm"` to the `any(...)` gate of `pub mod wasm` in `src/lib.rs`.
4. Add `pub mod sqlite;` to `src/wasm/mod.rs`, gated on the same feature.
5. Re-export `WasmSqliteConfig`, `WasmSqliteDB` and `WasmSqliteDocumentStore` from `src/lib.rs`.
6. Add the store arm to `StorageBackend` and `StorageProviderInner`.
7. Add the store arm to the `KeyValueStore`, `QueryStore`, `BlobStore` and `RateLimiterStore` match blocks in `src/storage_provider.rs`.

## Implementation contract

1. `WasmSqliteDB` holds one `SendWrapper<Connection>`, one `Arc<AtomicU32>` for open cursors, and one connection context.
2. `in_memory(ctx)` opens a memory database, then applies `DB_CORE`.
3. `open(config, ctx)` opens `config.name`, then applies `DB_CORE`. Feature 3 adds the snapshot load.
4. `migrate` calls `MigrationRunner::from_static(&DB_CORE).run_async(&EmptyFs::new(), self)`.
5. A migration error maps to `StorageError::Migration`.
6. The constructor stores no process-wide state.
7. The connection context comes from `Ctx`. The store uses `ctx.clock().wall_now()` for timestamps.
8. The store compiles only when `feature = "sqlite-wasm"` and `target_family = "wasm"` are true.
9. The store rejects an atomics build with `compile_error!`, because the trait streams are `Send`.

### `QueryStore`

1. `query` calls `Connection::query`, wraps `Rows` in `SendWrapper`, and returns an `AsyncQueryStream`.
2. The stream counts as one open cursor until it drops.
3. `execute` calls `Connection::execute` and returns the changed row count.
4. `execute_batch` calls `Connection::execute_batch`.
5. `execute_batch_statements` returns `StorageError::Generic` when a cursor is open.
6. `execute_batch_statements` runs `BEGIN IMMEDIATE`, then each statement, then `COMMIT`.
7. A failed statement runs `ROLLBACK` and returns the original error.
8. `batch_is_transactional` returns `true`.
9. Rows map to `SqlRow` with `sqlite3_column_name` and the column value.

### `KeyValueStore`

1. The table is `kv_store` from migration 001.
2. `set` serializes the value to JSON text.
3. `set` runs `INSERT ... ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at`.
4. `get` runs `SELECT value FROM kv_store WHERE key = ?` and deserializes the text.
5. `delete` runs `DELETE FROM kv_store WHERE key = ?`.
6. `exists` runs `SELECT 1 FROM kv_store WHERE key = ? LIMIT 1`.
7. `list_keys` runs `SELECT key FROM kv_store WHERE key LIKE ? ORDER BY key` with `{prefix}%`.
8. The `LIKE` pattern keeps the native store behavior. A `%` or `_` in a prefix is a wildcard there too.
9. `take` runs `DELETE FROM kv_store WHERE key = ? RETURNING value`.
10. `take_is_atomic` returns `true`.
11. `insert_if_absent_async` runs `INSERT ... ON CONFLICT(key) DO NOTHING` and returns `changed == 1`.

### `BlobStore`

1. The store creates `blobs (key TEXT PRIMARY KEY, data BLOB NOT NULL, size INTEGER NOT NULL, created_at INTEGER, updated_at INTEGER)` on first use.
2. The table has no migration. The libsql store uses the same rule.
3. `put_blob` runs an upsert and stores the byte length.
4. `get_blob` returns the bytes, or `None` when the key is absent.
5. `blob_etag` returns `content_etag(data)`.
6. `list_blobs_after` uses a key range and an optional limit.
7. `get_blob_stream` yields the whole value as one chunk. Blobs in a browser stay small.

### `RateLimiterStore`

1. The table is `rate_limits` from migration 027.
2. Add `all(target_family = "wasm", feature = "sqlite-wasm")` to the `cfg` gates in `src/core/rate_limit.rs`.
3. `check_rate_limit` calls `sql_check(self, ctx, key, max_count, window_seconds)`.
4. `record_rate_limit` calls `sql_record(self, ctx, key, window_seconds)`.
5. `reset_rate_limit` calls `sql_reset(self, key)`.
6. The shared statements keep the native behavior: one fixed window per key.
7. The window start and the clock come from `Ctx`.

### Documents

1. `WasmSqliteDocumentStore` is `SqlDocumentStore<WasmSqliteDB>`.
2. The documents table comes from migrations 020, 021 and 022.
3. The document store uses the existing SQL builders and row mapping.
4. A caller builds it with `SqlDocumentStore::new(db)`.

## `StorageProvider`

1. `StorageBackend::WasmSqlite` holds a `WasmSqliteConfig` and a `BackendCtx`.
2. `StorageProvider::new` opens the store and applies the migrations.
3. Each trait match forwards to the store.
4. `StorageProvider` does not implement `DocumentStore`. A caller uses `SqlDocumentStore` directly.

## Tests

Create `backends/foundation_db/integration/sqlite` as a standalone workspace, like `integration/browser`.

| Suite | Cases |
|---|---|
| `kv` | Set, get, overwrite, delete, exists, list order, JSON values, and absent keys. |
| `take` | Single use, a missing key, and `take_is_atomic() == true`. |
| `insert` | First insert returns `true`, the second returns `false`, and `insert_if_absent_async` is supported. |
| `query` | Parameters, typed rows, column names, and an empty result. |
| `batch` | Commit, and a rollback that leaves the table unchanged. |
| `blob` | Put, get, delete, etag, range read, and ordered listing. |
| `rate` | Window start, count, reset, and an elapsed window. |
| `documents` | Append, idempotent `append_with_id`, newest-first scan, inclusive `scan_from`, delete and count. |
| `migrations` | First run applies 28 migrations, and the second run applies none. |
| `cursors` | A batch during an open cursor returns an error, and a dropped cursor clears the counter. |

The document cases reuse the assertions of `tests/document_store_tests.rs`.
The take and insert cases reuse `check_take` and `check_insert_if_absent` when they compile for wasm.

## Done when

- The store passes every suite in Deno and Chromium.
- `foundation_db` builds for wasm32 with `--no-default-features --features sqlite-wasm`.
- `foundation_db` builds on native hosts without the new dependency.
- The provider selects the store and forwards every trait method.
