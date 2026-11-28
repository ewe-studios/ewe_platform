---
description: "Add a safe SQLite wrapper for wasm32-unknown-unknown and a foundation_db backend that runs in a browser."
status: draft
created: 2026-11-29
has_features: true
has_fundamentals: false
related_specs: ["69-foundation-ui-v2"]
tasks:
  completed: 0
  uncompleted: 4
  total: 4
  completion_percentage: "0%"
---

# Specification 95. Foundation SQLite

**Status: draft. The owner must approve this design before implementation starts.**

## Glossary

| Term | Meaning |
|---|---|
| WebAssembly (Wasm) | A portable binary format that runs in browsers and other hosts. |
| `wasm32-unknown-unknown` | The WebAssembly target with no operating system and no host interface. |
| Browser | A program that shows web pages and runs WebAssembly modules. |
| SQLite | A small relational database engine that stores data in one file. |
| Structured Query Language (SQL) | The text language that reads and writes a SQLite database. |
| Virtual file system (VFS) | The layer that gives SQLite its storage. |
| Origin private file system (OPFS) | A private file area that a browser gives to one web origin. |
| Dedicated worker | A browser thread that runs one script apart from the page. |
| IndexedDB | A browser database that stores key-value records and binary data. |
| Snapshot | A full copy of the database bytes at one moment. |
| Transaction | A group of SQL statements that apply together or not at all. |
| Prepared statement | A compiled SQL statement that runs many times with new values. |
| Migration | A numbered SQL change that moves a schema to its next version. |
| Foreign function interface (FFI) | The direct call between Rust code and C code. |
| Application programming interface (API) | The public functions and types that a crate exports. |
| Continuous integration (CI) | The service that builds the repository and runs its checks. |
| Secure context | A page served over Hypertext Transfer Protocol Secure (HTTPS) or from localhost. |

## Goal and stories

An application author adds SQLite to a browser application.
The author uses the same `foundation_db` traits as on the server.
The data survives a page reload.
A wasm crate author uses the same wrapper without a browser.
The author writes no `unsafe` code and no JavaScript.

The owner approved these choices on 2026-11-29:

- The new code serves `wasm32-unknown-unknown` only. Native hosts keep libsql and Turso.
- The first release keeps the database in memory and saves snapshots to IndexedDB.
- A later feature adds OPFS persistence inside a dedicated worker.

```mermaid
flowchart TB
    App[Browser application] --> Ui[foundation_wasm_ui storage]
    Ui --> Db[foundation_db WasmSqliteDB]
    Ui --> Snap[BrowserStore snapshot]
    Db --> Wrap[foundation_sqlite Connection]
    Wrap --> Ffi[sqlite-wasm-rs FFI]
    Ffi --> Mem[memvfs: database in memory]
    Ffi -. later feature .-> Opfs[opfs-sahpool VFS]
    Opfs -. requires .-> Worker[Dedicated worker]
```

The wrapper owns every unsafe FFI call. The store owns the mapping to the storage traits.

## Current state

`foundation_db` stores browser data in IndexedDB or localStorage through `BrowserStore`.
It implements only `KeyValueStore`. [Browser store](../../backends/foundation_db/src/wasm/browser.rs)

The `foundation_wasm_ui` runtime selects a storage provider at boot.
It offers `memory`, `indexedDB` and `localStorage`. [UI storage](../../backends/foundation_wasm_ui/src/storage.rs)

The native SQL stores implement `QueryStore`, `KeyValueStore`, `BlobStore` and `RateLimiterStore`.
They share one document store over any `QueryStore`. [SQL document store](../../backends/foundation_db/src/core/backends/sql_document_store.rs)

The crate defines the core schema as 28 numbered migrations in one group. [Migrations](../../backends/foundation_db/src/core/schema/migrations.rs)

No crate in the workspace uses SQLite on wasm today.

## Decisions

| Number | Decision | Reason |
|---|---|---|
| D1 | The new crate is `foundation_sqlite` in `backends/foundation_sqlite`. | The repository names packages with underscores. |
| D2 | The crate compiles only for `wasm32-unknown-unknown`. | Native hosts already have libsql and Turso. A second C SQLite adds cost. |
| D3 | `sqlite-wasm-rs` is the only engine, version 0.6.3, declared once in the workspace. | The crate has `links = "wsqlite3"`, so one copy links per graph. |
| D4 | The wrapper API is synchronous. | The engine is synchronous. On one thread, async adds no concurrency. |
| D5 | `foundation_db` wraps the wrapper in `async fn` methods with no yield point. | The storage traits are async by rule. On `wasm32-unknown-unknown` the code runs on one thread, so the adapter never parks. |
| D6 | The store is `Send + Sync` through `foundation_compact::SendWrapper`. | `wasm32-unknown-unknown` without atomics has one thread. [Send wrapper](../../backends/foundation_compact/src/send_wrapper.rs) |
| D7 | The journal mode is `DELETE`, never `WAL`. | The engine has no shared-memory callbacks, so `WAL` cannot work. |
| D8 | Persistence starts as a snapshot to IndexedDB. | The current browser application runs on the main thread. OPFS needs a dedicated worker. |
| D9 | OPFS support comes in feature 4 with a worker host and client. | The owner chose both persistence modes. |
| D10 | A database name is at most 499 bytes in OPFS mode. | The `opfs-sahpool` VFS enforces this limit. |
| D11 | The crate never loads a dynamic extension. | The engine compiles with `SQLITE_OMIT_LOAD_EXTENSION`. |

## Architecture and ownership

| Owner | Responsibility |
|---|---|
| `backends/foundation_sqlite` | Safe connection, statement, cursor, transaction, value types, errors, configuration, export and import. |
| `backends/foundation_db` | `WasmSqliteDB`: trait implementations, schema migration, snapshot policy, provider arm. |
| `backends/foundation_wasm_ui` | The `sqlite` storage provider and its boot sequence. |
| `backends/foundation_ci` | The wasm build and test entries for the new suites. |

The dependency direction is one way: `foundation_db` depends on `foundation_sqlite`.
`foundation_sqlite` depends on `sqlite-wasm-rs`, `foundation_compact` and, in feature 4, `sqlite-wasm-vfs`.

## Public API of `foundation_sqlite`

The crate exports these types. Every type is safe for a caller.
The API is synchronous by design. A call runs to completion and never yields.
`wasm32-unknown-unknown` has one thread, so an `async` signature adds no concurrency there.
The `async fn` methods in `foundation_db` only satisfy the trait contract.

```rust
pub struct Connection { /* one sqlite3 handle, shared by its cursors */ }

impl Connection {
    /// Open with the configuration. The default VFS keeps the database in memory.
    pub fn open(config: &Config) -> Result<Self, SqliteError>;
    /// Open with `Config::default()`.
    pub fn open_in_memory() -> Result<Self, SqliteError>;
    /// Run one statement. Return the number of changed rows.
    pub fn execute(&self, sql: &str, params: &[Value]) -> Result<u64, SqliteError>;
    /// Run several statements, separated by semicolons, in one call.
    pub fn execute_batch(&self, sql: &str) -> Result<(), SqliteError>;
    /// Prepare a statement and return a lazy cursor.
    pub fn query(&self, sql: &str, params: &[Value]) -> Result<Rows, SqliteError>;
    /// Start a transaction. `&mut self` allows one writer at a time.
    pub fn transaction(&mut self) -> Result<Transaction<'_>, SqliteError>;
    /// Read one pragma value.
    pub fn pragma(&self, name: &str) -> Result<Value, SqliteError>;
    /// Write one pragma value.
    pub fn set_pragma(&self, name: &str, value: &str) -> Result<(), SqliteError>;
    /// The row identifier of the last insert.
    pub fn last_insert_rowid(&self) -> i64;
    /// Copy the whole database into a byte vector.
    pub fn export(&self) -> Result<Vec<u8>, SqliteError>;
    /// Build an in-memory database from `export` bytes.
    pub fn import(data: &[u8]) -> Result<Self, SqliteError>;
}

pub struct Transaction<'c> { /* borrowed from one Connection */ }

impl Transaction<'_> {
    pub fn execute(&self, sql: &str, params: &[Value]) -> Result<u64, SqliteError>;
    pub fn query(&self, sql: &str, params: &[Value]) -> Result<Rows, SqliteError>;
    pub fn commit(self) -> Result<(), SqliteError>;
    pub fn rollback(self) -> Result<(), SqliteError>;
}
// Drop rolls back a transaction that did not finish.

pub struct Rows { /* owns the prepared statement and a connection handle */ }

impl Rows {
    pub fn columns(&self) -> &[String];
    pub fn next_row(&mut self) -> Result<Option<Row>, SqliteError>;
}
impl Iterator for Rows { type Item = Result<Row, SqliteError>; }

pub struct Row { /* column names and copied values */ }

impl Row {
    pub fn get<T: FromValue>(&self, index: usize) -> Result<T, SqliteError>;
    pub fn get_by_name<T: FromValue>(&self, name: &str) -> Result<T, SqliteError>;
    pub fn value(&self, index: usize) -> Option<&Value>;
}

#[derive(Debug, Clone, PartialEq)]
pub enum Value { Null, Integer(i64), Real(f64), Text(String), Blob(Vec<u8>) }

pub trait FromValue: Sized { fn from_value(value: &Value) -> Result<Self, SqliteError>; }
pub trait ToValue { fn to_value(&self) -> Value; }

#[derive(Debug, Clone)]
pub struct Config {
    pub busy_timeout: std::time::Duration,
    pub foreign_keys: bool,
    pub journal_mode: JournalMode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JournalMode { Delete, Persist, Memory, Off }

#[derive(Debug)]
pub struct SqliteError { /* code, extended code, message */ }

impl SqliteError {
    pub fn code(&self) -> i32;
    pub fn extended_code(&self) -> i32;
    pub fn message(&self) -> &str;
    pub fn is_busy(&self) -> bool;
}
```

`Config::default` sets a busy timeout of 5 seconds, foreign keys on, and `JournalMode::Delete`.
The 5-second default bounds a blocked writer and matches common SQLite bindings.
Feature 4 adds `Config::vfs` and `Connection::open_persistent`.

The wrapper applies these rules:

1. `Rows` prepares its statement once and steps it on each call.
2. `Rows` copies each value out of SQLite before the next step.
3. `Rows` finalizes its statement when it drops.
4. `Rows` holds a shared handle, so it can outlive the `Connection` value.
5. `Connection` closes the engine when the last handle drops.
6. `Transaction::commit` fails while a `Rows` from that transaction is open.
7. Every bound text and blob uses `SQLITE_TRANSIENT`.
8. Every engine call maps its result code to `SqliteError`.

## `WasmSqliteDB` in `foundation_db`

The store lives in `backends/foundation_db/src/wasm/sqlite.rs`. A new feature `sqlite-wasm` gates it.

```rust
pub struct WasmSqliteDB { /* one connection, one cursor counter, one name */ }

impl WasmSqliteDB {
    /// An in-memory database with the core schema applied.
    pub async fn in_memory(ctx: Ctx) -> StorageResult<Self>;
    /// Open the named database and apply the core migrations.
    /// The `open` call loads a snapshot when feature 3 supplies one.
    pub async fn open(config: WasmSqliteConfig, ctx: Ctx) -> StorageResult<Self>;
    /// Apply one more migration set after the core set.
    pub async fn migrate(&self, set: &MigrationSet) -> StorageResult<RunSummary>;
}

pub struct WasmSqliteConfig {
    pub name: String,
    pub engine: Config,
}

pub type WasmSqliteDocumentStore = SqlDocumentStore<WasmSqliteDB>;
```

Feature 3 adds `snapshot` and `policy` fields to `WasmSqliteConfig`.

The store implements four traits: `QueryStore`, `KeyValueStore`, `BlobStore` and `RateLimiterStore`.
`SqlDocumentStore<WasmSqliteDB>` gives `DocumentStore` from the same connection.

| Trait | Storage | Notes |
|---|---|---|
| `QueryStore` | any SQL | `batch_is_transactional()` returns `true`. A batch uses `BEGIN`, then `COMMIT` or `ROLLBACK`. |
| `KeyValueStore` | `kv_store` from migration 001 | Values are JSON text. |
| `KeyValueStore::take` | `DELETE ... RETURNING` | `take_is_atomic()` returns `true`. |
| `KeyValueStore::insert_if_absent_async` | `INSERT ... ON CONFLICT DO NOTHING` | `true` when one row changed. |
| `BlobStore` | `blobs` table, created on first use | Mirrors the libsql store. |
| `RateLimiterStore` | `rate_limits` from migration 027 | Same fixed-window rules as the native stores. |
| `DocumentStore` | `documents` from migrations 020 to 022 | Through `SqlDocumentStore`. |

The store applies `MigrationRunner::from_static(&DB_CORE)` before the first use.
The migration runner needs a `Ctx` clock, so `open` takes one.

A row stream stays open across `await`. The store counts open cursors.
`execute_batch_statements` returns `StorageError::Generic` when a cursor is open.
The native stores use a lock timeout for the same case.

## Persistence stage 1: snapshots

The store loads one snapshot at open and saves one after a configured number of writes.
A write count or a time limit triggers a save. Both are configuration fields.

```rust
#[async_trait]
pub trait SnapshotStore: Send + Sync {
    async fn load(&self, name: &str) -> StorageResult<Option<Vec<u8>>>;
    async fn save(&self, name: &str, data: &[u8]) -> StorageResult<()>;
    async fn remove(&self, name: &str) -> StorageResult<()>;
}

pub struct SnapshotPolicy {
    pub after_writes: u32,
    pub after: std::time::Duration,
}
```

`SnapshotPolicy::default` uses 256 writes and 30 seconds.
The clock comes from `Ctx`.
The application calls `flush()` when the page becomes hidden, because `Drop` cannot await a save.
`BrowserSnapshotStore` uses IndexedDB through two new JavaScript operations, `putBytes` and `getBytes`.
`MemorySnapshotStore` serves the tests.

A crash between snapshots loses the writes after the last snapshot. The design accepts this loss.
A caller that needs every write saved uses the OPFS mode in feature 4.

## Persistence stage 2: OPFS in a worker

`opfs-sahpool` needs a dedicated worker and a secure context.
It also needs one `install` call per page load.

The feature adds:

- `Connection::open_persistent(config, options)` in `foundation_sqlite`.
- `WasmSqliteDB::open_persistent(config, options, ctx)` in `foundation_db`.
- `foundation_sqlite::worker::serve(name)`, the dedicated-worker entry point.
- `WorkerSqliteDB` on the main thread, which forwards each trait method over `postMessage`.

The worker protocol uses `serde_json` messages.
Each request carries its own `MessagePort`.
The worker sends exactly one response on that port.
Binary values use base64 text.
A request that fails returns the engine code and message.

## Error mapping

| Condition | `foundation_sqlite` | `foundation_db` |
|---|---|---|
| Engine call fails | `SqliteError` with the code | `StorageError::Backend(message)` |
| Open fails | `SqliteError` | `StorageError::Connection(message)` |
| Value conversion fails | `SqliteError` | `StorageError::SqlConversion(message)` |
| Migration fails | not applicable | `StorageError::Migration(message)` |
| Operation not possible | `SqliteError` | `StorageError::Unsupported(name)` |

The store keeps the SQLite code in the message text, for example `SQLITE_CONSTRAINT_UNIQUE (2067)`.

## Testing

| Suite | Where | Host |
|---|---|---|
| Wrapper unit and contract tests | `backends/foundation_sqlite/tests/` | Deno, then Chromium |
| Store contract tests | `backends/foundation_db/integration/sqlite/` | Deno |
| Snapshot tests | `backends/foundation_db/integration/browser/` | Chromium |
| OPFS tests | `backends/foundation_db/integration/sqlite_opfs/` | Chromium, dedicated worker |

The store contract reuses the existing generic helpers where they compile for wasm.
This covers `check_take`, `check_insert_if_absent`, the blob contract macro and the document store cases.
A test that needs threads stays out of the wasm suites.

## CI

`foundation_sqlite` is a wasm-only crate. It compiles to an empty library on native hosts.

- Add `[packages.foundation_sqlite]` with `wasm = "enforce"`, `wasm-runs = ["", "opfs"]`, and `test = "off"`.
- Set `macos-tests = "none"` and `windows-tests = "none"` with the reason "wasm32-only crate".
- Add the crate to the `wasm_build` list in `recipes.rs` for the default tree and the `opfs` tree.
- Add the Deno run and the Chromium run to `wasm_suite`.
- Add `--no-default-features --features sqlite-wasm` and `--no-default-features --features sqlite-wasm,browser-storage` to `foundation_db`'s `wasm-runs`.

The wasm build needs a clang that targets `wasm32`. The Linux CI image has one.
A local macOS host uses Homebrew clang, version 23 or later.

## Verification commands

```sh
cargo fmt --all --check
cargo clippy -p foundation_sqlite --all-targets -- -D warnings
cargo check -p foundation_sqlite --target wasm32-unknown-unknown
cargo check -p foundation_db --target wasm32-unknown-unknown \
  --no-default-features --features sqlite-wasm
cargo run -p foundation_testbed --features wasm --profile uat \
  --bin wasm-testbed -- test bindgen-deno ./backends/foundation_sqlite
cargo run -p foundation_testbed --features wasm --profile uat \
  --bin wasm-testbed -- test bindgen-deno ./backends/foundation_db/integration/sqlite
cargo run -p foundation_testbed --features wasm --profile uat \
  --bin wasm-testbed -- browser ./backends/foundation_db/integration/browser --headless
```

## Out of scope

- Native Rust engines and a native test engine.
- Cloudflare Workers. D1 and Durable Object SQL serve that host.
- Encryption at rest through SQLite3MultipleCiphers or SQLCipher.
- Vector search through `sqlite-vec`.
- A query builder, an object-relational mapper (ORM), or compiled statement caching.
- Multi-tab coordination. Each tab owns its own database copy.

## Feature order

| Feature | Depends on | Scope |
|---|---|---|
| [1. Wrapper crate](features/01-foundation-sqlite-wrapper/feature.md) | none | Safe API, memory VFS, errors, transactions, export and import. |
| [2. Store backend](features/02-wasm-sqlite-db/feature.md) | 1 | `WasmSqliteDB`, four traits, documents, migrations, provider arm. |
| [3. Snapshots](features/03-browser-snapshot/feature.md) | 2 | IndexedDB bytes, snapshot policy, `sqlite` UI provider. |
| [4. OPFS worker](features/04-opfs-worker/feature.md) | 2, 3 | OPFS install, worker host, main-thread client. |

## Implementation checklist

- [ ] Feature 1: build the wrapper crate and its wasm test suite.
- [ ] Feature 2: build the store, its trait contract tests, and the provider arm.
- [ ] Feature 3: add the snapshot store, the policy, and the UI provider.
- [ ] Feature 4: add OPFS, the worker host, and the client.
- [ ] Add the CI entries and prove the build on Linux and macOS.
