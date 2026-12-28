# Technical Plan: Story 1 — SQL PromiseStore, Dialect-Aware Migrations, and PostgreSQL

## Goal

Add a production SQL `PromiseStore` backend in `backends/foundation_db` covering SQLite-family engines (`turso`, `rusqlite`, `libsql`, `d1`, `cf_do`) and PostgreSQL (`postgres`), organized by **purpose -> `shared/` + dialect -> engine**, with module-scoped migrations and live verification on macOS, Kiri Linux (including a real PostgreSQL container), and WebAssembly.

## Architecture

```text
backends/foundation_db/src/
├── core/
│   ├── storage_provider.rs                 # SqlDialect { Sqlite, Postgres } + QueryStore::dialect()
│   ├── schema/migrations.rs                # Dialect-aware MigrationRunner (SQLite + PostgreSQL)
│   └── backends/
│       └── durable_promises/
│           ├── mod.rs                      # Public exports
│           ├── shared/
│           │   ├── mod.rs
│           │   └── store.rs                # SqlPromiseStore<Q: QueryStore> implementing PromiseStore
│           ├── sqlite/
│           │   ├── mod.rs
│           │   ├── migrations/
│           │   │   ├── mod.rs              # MigrationSet ("durable_promises_sqlite")
│           │   │   └── files/
│           │   │       ├── mod.rs
│           │   │       └── 01-setup-tables.sql
│           │   ├── turso/mod.rs            # #[cfg(feature = "turso")]
│           │   ├── rusqlite/mod.rs         # #[cfg(feature = "rusqlite")]
│           │   ├── libsql/mod.rs           # #[cfg(feature = "libsql-local")]
│           │   ├── d1/mod.rs               # #[cfg(feature = "d1")]
│           │   └── cf_do/mod.rs            # #[cfg(feature = "do-sql")]
│           └── postgres/
│               ├── mod.rs                  # #[cfg(feature = "postgres")]
│               └── migrations/
│                   ├── mod.rs              # MigrationSet ("durable_promises_postgres")
│                   └── files/
│                       ├── mod.rs
│                       └── 01-setup-tables.sql
└── native/
    └── postgres_store.rs                   # #[cfg(all(not(target_arch = "wasm32"), feature = "postgres"))]
```

## Schema Design (Two Tables, Binary IDs)

### `durable_promises`
- `id`: 16-byte `UuidV8` (`BLOB` on SQLite, `BYTEA` on Postgres), `PRIMARY KEY`
- `unique_name`: `TEXT NOT NULL UNIQUE` (exact case-sensitive UTF-8 byte match)
- `root_scope`: `TEXT NOT NULL`
- `root_id`: nullable 16-byte `UuidV8` (`BLOB` / `BYTEA`), indexed
- `parent_id`: nullable 16-byte `UuidV8` (`BLOB` / `BYTEA`), indexed
- `detached`: `INTEGER NOT NULL DEFAULT 0` (SQLite) / `BOOLEAN NOT NULL DEFAULT FALSE` (Postgres)
- `action_name`: `TEXT NOT NULL`
- `version`: `TEXT NOT NULL`
- `data`: `BLOB NOT NULL` / `BYTEA NOT NULL`
- `data_hash`: 32-byte BLAKE3 digest (`BLOB NOT NULL` / `BYTEA NOT NULL`)
- `metadata`: canonical JSON `TEXT NOT NULL`
- `requester_identity`: `BLOB NOT NULL` / `BYTEA NOT NULL`
- `result`: nullable `BLOB` / `BYTEA`
- `deadline`: `BIGINT NOT NULL` (epoch milliseconds)
- `status`: `TEXT NOT NULL` (`pending`, `resolved`, `rejected_failed`, `rejected_timeout`, `rejected_cancelled`)
- `created_at`: `BIGINT NOT NULL`
- `settled_at`: nullable `BIGINT`

### `durable_tasks`
- `promise_id`: 16-byte `UuidV8` (`BLOB` / `BYTEA`), `PRIMARY KEY REFERENCES durable_promises(id) ON DELETE CASCADE`
- `task_id`: 16-byte `UuidV8` (`BLOB` / `BYTEA`), `NOT NULL UNIQUE`
- `task_name`: `TEXT NOT NULL UNIQUE`
- `action_name`: `TEXT NOT NULL`
- `version`: `TEXT NOT NULL`
- `fence`: `BIGINT NOT NULL DEFAULT 0`
- `locked_by`: nullable `BLOB` / `BYTEA`
- `lock_expires_at`: nullable `BIGINT`
- `status`: `TEXT NOT NULL` (`pending`, `locked`, `unlocked`, `blocked`, `fulfilled`, `failed`, `expired`, `cancelled`)
- Index on `(status, action_name, version)` for fast worker polling.

## Execution Steps

1. **Step 1 (`SqlDialect`, `MigrationRunner`, `PostgresStore`)**:
   - Add `SqlDialect` + `QueryStore::dialect()`.
   - Make `MigrationRunner` dialect-aware (SQLite + Postgres).
   - Add optional `postgres` feature (`postgres = "0.19"`, non-WASM) and `PostgresStore` implementing `QueryStore` with real transactions.
2. **Step 2 (`durable_promises` module & `SqlPromiseStore<Q>`)**:
   - Create `durable_promises/{shared/, sqlite/{migrations/files/, turso/, rusqlite/, libsql/, d1/, cf_do/}, postgres/{migrations/files/}}`.
   - Implement all 13 `PromiseStore` methods (`name_limits`, `create_promise`, `create_task`, `get_by_name`, `get_by_id`, `lock_task`, `renew_lease`, `release_lock`, `expire_lease`, `settle_promise`, `settle_task`, `cancel`, `expire_deadline`, `wait_settled`) in `shared/store.rs` using atomic `execute_batch_statements` and `Waker`-based settlement notifications.
3. **Step 3 (Cross-Engine Test Suite)**:
   - Run the full lifecycle, naming, and Resonate-inspired conformance/edge-case test suite against:
     - `TursoPromiseStore` (in-memory Turso)
     - `RusqlitePromiseStore` (in-memory Rusqlite)
     - `PostgresPromiseStore` (real PostgreSQL container on Kiri when `POSTGRES_TEST_URL` is set)
4. **Step 4 (Cross-Platform Verification)**:
   - Run `rustfmt --check`, `clippy -D warnings`, macOS tests, Kiri Linux tests (including live PostgreSQL), and all 6 `foundation_db` WebAssembly checks.

## Follow-Up (Dedicated PR After Story 1)

Apply this same `purpose -> shared/ + dialect -> engine` restructure across the rest of `foundation_db` (`DB_CORE` migrations 001–028, document store, auth store, rate limit, state).
