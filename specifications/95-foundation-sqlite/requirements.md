---
description: "Add a pure-Wasm SQLite engine for wasm32-unknown-unknown and a JavaScript-backed browser engine."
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
| Engine | The code that runs SQLite queries. This specification has two engines. |
| Static engine | The SQLite C code that the Rust compiler links into the Wasm binary. |
| Browser engine | The SQLite code that the page ships as a separate JavaScript module and Wasm file. |
| Application binary interface (ABI) | The fixed set of JavaScript functions that the Wasm code calls. |
| Virtual file system (VFS) | The layer that gives SQLite its storage. |
| Prepared statement | A compiled SQL statement that runs many times with new values. |
| Cursor | The object that reads the rows of one prepared statement. |
| Transaction | A group of SQL statements that apply together or not at all. |
| Migration | A numbered SQL change that moves a schema to its next version. |
| Foreign function interface (FFI) | The direct call between Rust code and C code. |
| Application programming interface (API) | The public functions and types that a crate exports. |
| Continuous integration (CI) | The service that builds the repository and runs its checks. |
| Hypertext Transfer Protocol Secure (HTTPS) | The encrypted web transfer protocol. |
| Secure context | A page served over HTTPS or from localhost. |

## Goal and stories

A crate author targets `wasm32-unknown-unknown` and gets SQLite in the binary.
The author calls a synchronous API and writes no `unsafe` code.
The same author, on a browser target, gets a second SQLite implementation.
That implementation uses the official SQLite JavaScript library.
The library comes from the `foundation_wasm_ui` runtime bundle.
The author calls an asynchronous API and awaits each result.

The owner defined two implementations on 2026-11-29:

1. `sqlite-wasm-rs`: pure Wasm SQLite, built into the binary, safe synchronous API.
2. `sqlite-wasm`: JavaScript SQLite, bundled in `foundation_wasm_ui`, safe asynchronous API.
   The API expects an ABI that the browser supplies.

```mermaid
flowchart TB
    subgraph Static["Static engine: no JavaScript"]
        C1[Application code] --> W1[foundation_sqlite Connection]
        W1 --> R[sqlite-wasm-rs FFI]
        R --> M[memvfs in memory]
    end
    subgraph Browser["Browser engine: JavaScript ABI"]
        C2[Application code] --> W2[foundation_sqlite BrowserSqliteDB]
        W2 --> A[foundation_wasm host function]
        A --> H[foundation_wasm_ui runtime]
        H --> J[sqlite-wasm JavaScript and Wasm]
    end
    W1 --> S[foundation_db WasmSqliteDB]
```

The static engine has no JavaScript dependency. The browser engine requires the runtime bundle.

## Current state

`foundation_db` stores browser data in IndexedDB or localStorage through `BrowserStore`.
It implements only `KeyValueStore`. [Browser store](../../backends/foundation_db/src/wasm/browser.rs)

The native SQL stores implement `QueryStore`, `KeyValueStore`, `BlobStore` and `RateLimiterStore`.
They share one document store over any `QueryStore`. [SQL document store](../../backends/foundation_db/src/core/backends/sql_document_store.rs)

The crate defines the core schema as 28 numbered migrations in one group. [Migrations](../../backends/foundation_db/src/core/schema/migrations.rs)

`foundation_wasm` declares one Wasm import module, `abi`, and one host function transport. [Host runtime](../../backends/foundation_wasm/src/host_runtime.rs)

`foundation_wasm_ui` owns the JavaScript runtime assets and their bundle. [Runtime assets](../../backends/foundation_wasm_ui/runtimes)

No crate in the workspace uses SQLite on Wasm today.

## Decisions

| Number | Decision | Reason |
|---|---|---|
| D1 | The new crate is `foundation_sqlite` in `backends/foundation_sqlite`. | The repository names packages with underscores. |
| D2 | One crate holds both engines, gated by target and feature. | Callers see one import path and two clear types. |
| D3 | The static engine is `sqlite-wasm-rs` 0.6.3 and the only C code. | It builds into the binary for `wasm32-unknown-unknown`. |
| D4 | The static API is synchronous. | The engine is synchronous. On one thread, async adds no concurrency. |
| D5 | The browser engine is the official `sqlite-wasm` JavaScript library. | It ships a tested JavaScript and Wasm pair and owns its own file storage. |
| D6 | The browser API is asynchronous. | Each call crosses the Wasm and JavaScript boundary and returns a Promise. |
| D7 | The browser engine expects the global ABI `EweSqlite` with one `call` function. | The Wasm side has one stable contract and no module loading code. |
| D8 | `foundation_wasm_ui` owns the JavaScript asset and its bundle entries. | That crate owns every runtime asset and the npm package. |
| D9 | The browser wrapper uses `foundation_wasm` host functions. | The repository has one Wasm-to-JavaScript transport. |
| D10 | The repository gains no native SQLite engine. | Native hosts keep libsql and Turso. |
| D11 | The static engine journal mode is `DELETE`, never `WAL`. | The engine has no shared-memory callbacks. |
| D12 | `foundation_db` adds `WasmSqliteDB` over the static engine only. | The browser store is a later step, after the async API lands. |
| D13 | Both upstream projects are git submodules under `tools/`. | The repository tracks the exact source of each engine. |
| D14 | The submodule tag matches the Cargo and runtime versions. | A version drift check catches an update in one place only. |

## Source tracking

Add two git submodules, with the same `depth = 1` style as `tools/dawn`.

```ini
[submodule "tools/sqlite-wasm-rs"]
	path = tools/sqlite-wasm-rs
	depth = 1
	url = https://github.com/Spxg/sqlite-wasm-rs.git
[submodule "tools/sqlite-wasm"]
	path = tools/sqlite-wasm
	depth = 1
	url = https://github.com/sqlite/sqlite-wasm.git
```

| Submodule | Pin | Checked against |
|---|---|---|
| `tools/sqlite-wasm-rs` | tag `v0.6.3` | the `sqlite-wasm-rs` workspace version |
| `tools/sqlite-wasm` | tag `3.54.1-build1` | `runtimes/sqlite/VERSION` |

1. The build uses the published crate and the generated runtime files.
2. The submodules record the exact upstream source for review and patches.
3. A version drift check fails CI when the three values disagree.
4. A patch flow is out of scope. A later feature can build from a submodule.

## Public API of `foundation_sqlite`

### Static engine: `Connection`

The crate exports these types on `wasm32-unknown-unknown`. Every type is safe for a caller.
The API is synchronous by design. A call runs to completion and never yields.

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
    pub name: String,
    pub busy_timeout: std::time::Duration,
    pub foreign_keys: bool,
    pub journal_mode: JournalMode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JournalMode { Delete, Persist, Memory, Off }

#[derive(Debug)]
pub enum SqliteError {
    /// The engine returned an error code.
    Engine { code: i32, extended: i32, message: String },
    /// The browser ABI is absent.
    AbiAbsent { message: String },
    /// The browser reply is not valid.
    InvalidReply { message: String },
    /// The operation is not possible.
    Unsupported { message: String },
}

impl SqliteError {
    pub fn code(&self) -> Option<i32>;
    pub fn message(&self) -> &str;
    pub fn is_busy(&self) -> bool;
}
```

`Config::default` uses the name `":memory:"`, a busy timeout of 5 seconds, foreign keys on, and `JournalMode::Delete`.

### Browser engine: `BrowserSqliteDB`

The browser engine is behind the feature `browser`. Its API is asynchronous.

```rust
pub struct BrowserSqliteDB { /* one database name and one host function handle */ }

impl BrowserSqliteDB {
    /// Open the named database through the browser ABI.
    pub async fn open(options: BrowserSqliteOptions) -> Result<Self, SqliteError>;
    /// Run one statement. Return the number of changed rows.
    pub async fn execute(&self, sql: &str, params: &[Value]) -> Result<u64, SqliteError>;
    /// Run one statement and return every row.
    pub async fn query(&self, sql: &str, params: &[Value]) -> Result<QueryResult, SqliteError>;
    /// Run several statements in one transaction.
    pub async fn execute_batch(&self, sql: &str) -> Result<(), SqliteError>;
    /// Close the database in the browser.
    pub async fn close(self) -> Result<(), SqliteError>;
}

pub struct BrowserSqliteOptions {
    pub name: String,
    pub vfs: BrowserVfs,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrowserVfs { Default, Opfs }

pub struct QueryResult {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<Value>>,
}
```

`BrowserSqliteOptions::default` uses the name `foundation` and `BrowserVfs::Default`.

## Browser ABI contract

The browser engine expects one global object, `EweSqlite`, on `globalThis`.
The object has one function, `call`. The function receives one JSON string and returns a Promise.
The Promise resolves to one JSON string.

```javascript
globalThis.EweSqlite = {
  /** @param {string} request  @returns {Promise<string>} */
  call(request) { /* the foundation_wasm_ui adapter */ }
};
```

The Wasm side registers a small shim as one host function:

```javascript
function (request) {
  var api = globalThis.EweSqlite;
  if (!api || typeof api.call !== "function") {
    return Promise.reject(new Error("EweSqlite ABI is absent; load the foundation-wasm-ui SQLite runtime"));
  }
  return api.call(request);
}
```

`foundation_sqlite` registers this source with `foundation_wasm::internal_api::HostFunction::register_function`.
It invokes the function with `HostFunction::invoke_async`.
It receives the reply through `foundation_wasm::internal_api::register_internal_callback`.
It unregisters the callback after the reply.

### Request

```json
{"db":"foundation","op":"execute","sql":"INSERT INTO t (a) VALUES (?)","params":[{"type":"integer","value":1}]}
```

### Response

```json
{"ok":true,"changes":1}
```

```json
{"ok":false,"code":2067,"message":"UNIQUE constraint failed: t.a"}
```

### Operations

| `op` | Request fields | Success fields |
|---|---|---|
| `open` | `db`, `vfs` | none |
| `execute` | `db`, `sql`, `params` | `changes` |
| `query` | `db`, `sql`, `params` | `columns`, `rows` |
| `batch` | `db`, `sql` | none |
| `close` | `db` | none |

Values use one tagged form:

```json
{"type":"null"}
{"type":"integer","value":42}
{"type":"real","value":1.5}
{"type":"text","value":"hello"}
{"type":"blob","value":"AAEC"}
```

The `blob` value is base64 text.

## `WasmSqliteDB` in `foundation_db`

`WasmSqliteDB` implements `QueryStore`, `KeyValueStore`, `BlobStore` and `RateLimiterStore` over the static engine.
`SqlDocumentStore<WasmSqliteDB>` gives `DocumentStore`.

```rust
pub struct WasmSqliteDB { /* one connection and one cursor counter */ }

impl WasmSqliteDB {
    pub async fn in_memory(ctx: Ctx) -> StorageResult<Self>;
    pub async fn open(config: WasmSqliteConfig, ctx: Ctx) -> StorageResult<Self>;
    pub async fn migrate(&self, set: &MigrationSet) -> StorageResult<RunSummary>;
}

pub struct WasmSqliteConfig {
    pub engine: Config,
}

pub type WasmSqliteDocumentStore = SqlDocumentStore<WasmSqliteDB>;
```

The store applies `MigrationRunner::from_static(&DB_CORE)` before the first use.

| Trait | Storage | Notes |
|---|---|---|
| `QueryStore` | any SQL | `batch_is_transactional()` returns `true`. |
| `KeyValueStore` | `kv_store` from migration 001 | Values are JSON text. |
| `KeyValueStore::take` | `DELETE ... RETURNING` | `take_is_atomic()` returns `true`. |
| `KeyValueStore::insert_if_absent_async` | `INSERT ... ON CONFLICT DO NOTHING` | `true` when one row changed. |
| `BlobStore` | `blobs` table, created on first use | Mirrors the libsql store. |
| `RateLimiterStore` | `rate_limits` from migration 027 | Shared statements in `core/rate_limit.rs`. |
| `DocumentStore` | `documents` from migrations 020 to 022 | Through `SqlDocumentStore`. |

A row stream stays open across `await`. The store counts open cursors.
`execute_batch_statements` returns `StorageError::Generic` when a cursor is open.

## `foundation_wasm_ui` runtime asset

The crate ships one new file, `runtimes/foundation-sqlite.js`.
The file loads the official library once and installs `globalThis.EweSqlite`.
The official library files join the runtime asset list.
The adapter keeps one open database per name.
The adapter returns a rejected Promise when the library fails to load.
The adapter never calls `eval` and never writes to the document.

## Error mapping

| Condition | `foundation_sqlite` | `foundation_db` |
|---|---|---|
| Static engine call fails | `SqliteError::Engine` | `StorageError::Backend(message)` |
| Browser ABI is absent | `SqliteError::AbiAbsent` | not applicable in feature 2 |
| Browser reply is `ok:false` | `SqliteError::Engine` with the reply code | not applicable in feature 2 |
| Value conversion fails | `SqliteError` | `StorageError::SqlConversion(message)` |
| Migration fails | not applicable | `StorageError::Migration(message)` |
| Operation not possible | `SqliteError` | `StorageError::Unsupported(name)` |

The static error keeps the SQLite code in the message text, for example `SQLITE_CONSTRAINT_UNIQUE (2067)`.

## Testing

| Suite | Where | Host |
|---|---|---|
| Static wrapper tests | `backends/foundation_sqlite/tests/` | Deno, then Chromium |
| Store contract tests | `backends/foundation_db/integration/sqlite/` | Deno |
| Browser wrapper tests | `backends/foundation_sqlite/integration/browser/` | Chromium |
| Runtime adapter tests | `backends/foundation_wasm_ui/integration/test/` | Node |
| Real runtime test | `examples/ui_todo/tests/` | Chromium |

The store contract reuses the existing generic helpers where they compile for Wasm.
This covers `check_take`, `check_insert_if_absent`, the blob contract macro and the document store cases.
The browser wrapper test supplies a mock `EweSqlite` global that records requests and returns fixed replies.
The real runtime test writes a row, reloads the page, and reads the row.

## CI

`foundation_sqlite` compiles to an empty library on native hosts.

- Add `[packages.foundation_sqlite]` with `wasm = "enforce"`, `wasm-runs = ["", "browser"]`, and `test = "off"`.
- Set `macos-tests = "none"` and `windows-tests = "none"` with the reason "wasm32-only crate".
- Add the crate to the `wasm_build` list in `recipes.rs` for the default tree and the `browser` tree.
- Add the Deno run and the Chromium run to `wasm_suite`.
- Add `--no-default-features --features sqlite-wasm` to `foundation_db`'s `wasm-runs`.
- Add the new runtime asset to the `wasm-bundle:runtime` check and the npm package file list.
- Add a drift check that compares each submodule tag with its version file.

The static build needs a clang that targets `wasm32`. The Linux CI image has one.
A local macOS host uses Homebrew clang, version 23 or later.

## Verification commands

```sh
cargo fmt --all --check
cargo clippy -p foundation_sqlite --all-targets -- -D warnings
cargo check -p foundation_sqlite --target wasm32-unknown-unknown
cargo check -p foundation_sqlite --target wasm32-unknown-unknown --features browser
cargo check -p foundation_db --target wasm32-unknown-unknown \
  --no-default-features --features sqlite-wasm
cargo run -p foundation_wasm_ui --features tasks --bin ewe-wasm-bundle -- \
  task run wasm-bundle:runtime --check
cargo run -p foundation_testbed --features wasm --profile uat \
  --bin wasm-testbed -- test bindgen-deno ./backends/foundation_sqlite
cargo run -p foundation_testbed --features wasm --profile uat \
  --bin wasm-testbed -- test bindgen-deno ./backends/foundation_db/integration/sqlite
cargo run -p foundation_testbed --features wasm --profile uat \
  --bin wasm-testbed -- browser ./backends/foundation_sqlite/integration/browser --headless
```

## Out of scope

- Native Rust engines and a native test engine.
- Cloudflare Workers. D1 and Durable Object SQL serve that host.
- Encryption at rest through SQLite3MultipleCiphers or SQLCipher.
- Vector search through `sqlite-vec`.
- A query builder, an object-relational mapper (ORM), or compiled statement caching.
- A browser store in `foundation_db`. Feature 4 delivers the async Rust API only.
- Multi-tab coordination.

## Feature order

| Feature | Depends on | Scope |
|---|---|---|
| [1. Static wrapper](features/01-foundation-sqlite-wrapper/feature.md) | none | Safe synchronous API over `sqlite-wasm-rs`. |
| [2. Store backend](features/02-wasm-sqlite-db/feature.md) | 1 | `WasmSqliteDB`, four traits, documents, migrations, provider arm. |
| [3. Browser runtime](features/03-browser-runtime/feature.md) | none | The `foundation_wasm_ui` asset, the `EweSqlite` ABI, and the bundle entries. |
| [4. Browser wrapper](features/04-browser-sqlite-db/feature.md) | 1, 3 | `BrowserSqliteDB`, the host-function call, and the async reply. |

Features 1 and 3 are independent. Feature 4 needs both.

## Implementation checklist

- [ ] Feature 1: build the static wrapper and its Wasm test suite.
- [ ] Feature 2: build the store, its trait contract tests, and the provider arm.
- [ ] Feature 3: add the JavaScript adapter, the ABI, and the bundle entries.
- [ ] Feature 4: add the async wrapper and the host-function reply path.
- [ ] Add the CI entries and prove the build on Linux and macOS.
