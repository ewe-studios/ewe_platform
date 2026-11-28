---
feature: "OPFS worker persistence"
status: "draft"
priority: "medium"
model: "sonnet"
crates: ["foundation_sqlite", "foundation_db", "foundation_wasm_ui"]
---

# Feature 4. OPFS worker persistence

_Written in Simplified Technical English (STE)._

**Terms.** The origin private file system (OPFS) is a private file area for one web origin. A message port is a one-way channel between the page and a dedicated worker.

## User flow

The application starts a dedicated worker.
The worker installs the OPFS virtual file system (VFS) and opens the database.
The worker applies the migrations once.
The page sends each storage call to the worker.
The database keeps each write on disk.

```mermaid
sequenceDiagram
    participant Page as Page thread
    participant Client as WorkerSqliteDB
    participant Worker as Dedicated worker
    participant Db as WasmSqliteDB
    participant Opfs as OPFS
    Page->>Client: set(key, value)
    Client->>Client: create MessageChannel
    Client->>Worker: postMessage(request, port)
    Worker->>Db: set(key, value)
    Db->>Opfs: SQLite write
    Worker-->>Client: response on port
    Client-->>Page: Ok
```

Each request owns one message port. The responses cannot mix.

## Package changes

1. Add `sqlite-wasm-vfs = { version = "=0.3.0", default-features = false }` to the root `Cargo.toml`.
2. Add the feature `opfs = ["dep:sqlite-wasm-vfs", "dep:wasm-bindgen", "dep:js-sys", "dep:web-sys", "dep:serde", "dep:serde_json"]` to `foundation_sqlite`.
3. Enable the `sahpool` feature on `sqlite-wasm-vfs`.
4. Add the feature `sqlite-opfs = ["sqlite-wasm", "foundation_sqlite/opfs"]` to `foundation_db`.
5. Keep `sqlite-opfs` out of the default feature set.

## OPFS connection

```rust
#[derive(Debug, Clone)]
pub struct OpfsOptions {
    pub directory: String,
    pub capacity: u16,
    pub clear_on_init: bool,
}

impl Connection {
    pub async fn open_persistent(config: &Config, options: &OpfsOptions)
        -> Result<Self, SqliteError>;
}
```

1. `Connection::open_persistent` installs the pool when the store has no pool for that name.
2. The install calls `sqlite_wasm_vfs::sahpool::install::<sqlite_wasm_rs::WasmOsCallback>`.
3. The store keeps one pool per virtual file system name in a `OnceCell`.
4. The open call passes the virtual file system name to `sqlite3_open_v2`.
5. `OpfsOptions::default` uses `.opfs-sahpool`, capacity 6, and `clear_on_init = false`.
6. A database name longer than 499 bytes returns `SqliteError` with `SQLITE_MISUSE`.
7. A call outside a dedicated worker returns `SqliteError` with `SQLITE_MISUSE` and the pool error text.
8. A call in an insecure context returns the same error.
9. The journal mode is forced to `Delete`. The virtual file system has no shared memory.
10. `PRAGMA synchronous = NORMAL` applies after open.
11. Two tabs that open the same database can conflict. The design allows one tab at a time.
12. The pool capacity does not change after install. A later feature exposes `add_capacity`.

## Worker entry

```rust
#[wasm_bindgen]
pub async fn serve(name: String) -> Result<(), JsValue>;
```

1. `serve` runs in a dedicated worker.
2. It opens a `WasmSqliteDB` through `open_persistent` with `name`.
3. The store uses no snapshot in this mode. The virtual file system writes through to disk.
4. `flush` is a no-op in this mode.
5. It applies `DB_CORE`.
4. It sets the worker `onmessage` handler.
5. Each message holds a request object and a transferred `MessagePort`.
6. The handler runs the request and posts one response on the port.
7. A panic becomes an error response. The worker stays alive.

## Protocol

Requests and responses use JSON text.

```json
{"op":"kv_set","key":"a","value":"{\"n\":1}"}
{"ok":true,"changes":1}
```

Values use a tagged form.

```json
{"type":"null"}
{"type":"integer","value":42}
{"type":"real","value":1.5}
{"type":"text","value":"hello"}
{"type":"blob","value":"AAEC"}
```

The `blob` value is base64 text.

| Operation | Request fields | Response fields |
|---|---|---|
| `query` | `sql`, `params` | `columns`, `rows` |
| `execute` | `sql`, `params` | `changes` |
| `batch` | `sql` | none |
| `batch_statements` | `statements` | none |
| `kv_get` | `key` | `value` or `null` |
| `kv_set` | `key`, `value` | none |
| `kv_delete` | `key` | none |
| `kv_exists` | `key` | `exists` |
| `kv_list` | `prefix` or `null` | `keys` |
| `kv_take` | `key` | `value` or `null` |
| `kv_insert_if_absent` | `key`, `value` | `stored` |
| `blob_put` | `key`, `data` | none |
| `blob_get` | `key` | `data` or `null` |
| `blob_delete` | `key` | none |
| `blob_exists` | `key` | `exists` |
| `blob_list` | `prefix`, `start_after`, `limit` | `keys` |
| `rate_check` | `key`, `max_count`, `window_seconds` | `allowed` |
| `rate_record` | `key`, `window_seconds` | `count` |
| `rate_reset` | `key` | none |
| `doc_append` | `key`, `json` | document |
| `doc_append_with_id` | `key`, `id`, `json` | document |
| `doc_scan` | `key`, `limit`, `from` | documents |
| `doc_delete` | `key`, `id` | none |
| `doc_delete_all` | `key` | `count` |
| `doc_count` | `key` | `count` |
| `flush` | none | none |

A failed request returns `{"ok":false,"code":2067,"message":"..."}`.

## Main-thread client

1. `WorkerSqliteDB` holds one `web_sys::Worker` handle.
2. `WorkerSqliteDB::new(worker_url, name)` starts a module worker and waits for its ready message.
3. Each trait method builds a request and calls one private `call` future.
4. `call` creates a `MessageChannel`, transfers the second port, posts the request, and awaits the first port.
5. `call` drops both ports after the response.
6. The client implements `QueryStore`, `KeyValueStore`, `BlobStore` and `RateLimiterStore`.
7. `SqlDocumentStore<WorkerSqliteDB>` gives `DocumentStore`.
8. The client is `Send + Sync` through `foundation_compact::SendWrapper`.
9. A missing ready message within 10 seconds returns `StorageError::Connection("the SQLite worker did not start")`.
10. The 10-second bound is a configuration field on `WorkerConfig`.

## `foundation_wasm_ui` provider

1. Add the provider name `sqlite-opfs`.
2. Add the export `configureSqliteWorker(workerUrl)`.
3. The application calls `configureSqliteWorker` before `configure_storage("sqlite-opfs", namespace)`.
4. A missing worker URL returns `StorageError::Unsupported("sqlite worker URL")`.
5. The provider holds `WorkerSqliteDB` and forwards each trait call.
6. The worker script is a module worker. It imports the crate output and calls `serve`.
7. The build copies the worker script and its WebAssembly module next to the application bundle.

## Tests

Create `backends/foundation_db/integration/sqlite_opfs` as a standalone workspace.

| Suite | Host | Cases |
|---|---|---|
| `install` | Chromium, dedicated worker | Install, open, write, close, reopen, and read the same row. |
| `wrong_context` | Chromium, page thread | `open_persistent` returns `SQLITE_MISUSE`. |
| `protocol` | Chromium, dedicated worker | Every operation in the table returns the expected response. |
| `client` | Chromium, page thread | A page uses `WorkerSqliteDB` through the traits and reads its own write. |
| `persistence` | Chromium, page thread | A reload keeps a record written before the reload. |
| `limits` | Chromium, dedicated worker | A 500-byte name fails, and a 499-byte name opens. |

The client test uses a real `worker.js` file from the integration directory.
The testbed serves that file and the built module.

## Done when

- A record survives a page reload with the `sqlite-opfs` provider in Chromium.
- The wrong-context test returns a typed error, not a panic.
- The OPFS suite runs in the dedicated-worker executor.
- The snapshot provider from feature 3 still passes its tests.
