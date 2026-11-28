---
feature: "Snapshot persistence"
status: "draft"
priority: "high"
model: "sonnet"
crates: ["foundation_db", "foundation_wasm_ui"]
---

# Feature 3. Snapshot persistence

_Written in Simplified Technical English (STE)._

**Terms.** A snapshot is a full copy of the database bytes. A snapshot store is the interface that reads and writes snapshots.

## User flow

The application runs on the browser main thread.
It opens the SQLite store for its namespace.
The store loads the last snapshot from IndexedDB.
After a configured number of writes, the store saves a new snapshot.
A page reload restores every write up to the last snapshot.

```mermaid
sequenceDiagram
    participant App
    participant Db as WasmSqliteDB
    participant Snap as Snapshot store
    participant Idb as IndexedDB
    App->>Db: open(config)
    Db->>Snap: load(name)
    Snap->>Idb: getBytes
    Idb-->>Db: bytes or none
    App->>Db: set(key, value)
    Db->>Db: write count reaches threshold
    Db->>Snap: save(name, export())
    Snap->>Idb: putBytes
    Db-->>App: Ok
```

The snapshot saves before the write when the threshold is due.
A failed save stops that write.

## Snapshot store

Add this interface to `foundation_db`.

```rust
#[async_trait]
pub trait SnapshotStore: Send + Sync {
    async fn load(&self, name: &str) -> StorageResult<Option<Vec<u8>>>;
    async fn save(&self, name: &str, data: &[u8]) -> StorageResult<()>;
    async fn remove(&self, name: &str) -> StorageResult<()>;
}

pub struct BrowserSnapshotStore { /* one BrowserStore and one name prefix */ }
pub struct MemorySnapshotStore { /* one map behind a lock */ }
```

1. `BrowserSnapshotStore` uses IndexedDB only. It returns `StorageError::Unsupported` for localStorage.
2. `MemorySnapshotStore` serves the tests and a temporary session.

## Browser byte operations

1. Add `putBytes` and `getBytes` to `browser_storage.js`.
2. `putBytes` stores a `Uint8Array` as an IndexedDB record.
3. `getBytes` returns the `Uint8Array`, or absent.
4. The records use the key prefix `\u0000bytes:`.
5. The existing JSON records use other keys, so the two kinds never collide.
6. Add `BrowserStore::put_bytes(&self, key, data)` and `BrowserStore::get_bytes(&self, key)`.
7. A non-IndexedDB backend returns `StorageError::Unsupported("byte records")`.

## Store changes

1. `WasmSqliteConfig` gains a `snapshot: Option<Arc<dyn SnapshotStore>>` field.
2. `WasmSqliteConfig` gains a `policy: SnapshotPolicy` field.
3. `open` loads the snapshot before it applies the migrations.
4. A snapshot that `Connection::import` rejects returns `StorageError::Backend("snapshot is invalid")`.
5. The store never deletes an invalid snapshot on its own.
6. A store with no snapshot source starts with an empty memory database.
7. `flush()` exports the database and saves it.
8. The store counts writes between snapshots: `execute` with a changed row, a batch, and a transaction commit.
9. Before a write, the store checks the count and the elapsed time from `Ctx`.
10. When the count reaches `after_writes`, or the time reaches `after`, the store calls `flush` first.
11. A failed `flush` returns its error and skips the write.
12. After a successful `flush`, the count resets and the time resets.
13. A read never triggers a snapshot.
14. `export` runs only when no transaction is open. The store holds the only connection, so it enforces this rule.
15. The policy is configuration, not a constant.

```rust
pub struct SnapshotPolicy {
    pub after_writes: u32,
    pub after: std::time::Duration,
}

impl Default for SnapshotPolicy {
    fn default() -> Self {
        Self { after_writes: 256, after: std::time::Duration::from_secs(30) }
    }
}
```

The default of 256 writes bounds the lost window. The 30-second limit bounds the delay after a quiet write.

## Lifecycle rule

`Drop` cannot await a save.
The application calls `flush()` when the page becomes hidden.
`foundation_wasm_ui` registers that call on `visibilitychange` and `pagehide`.
A browser that closes without a `flush` loses the writes after the last snapshot.

## `foundation_wasm_ui` provider

1. Add the provider name `sqlite` to `configure_storage`.
2. Add `foundation_db/sqlite-wasm` and `foundation_db/sqlite-snapshot` to the crate features.
3. `configure_storage` stays synchronous. It stores `Provider::SqlitePending` with a `OnceCell` and the configuration.
4. `install` receives the `Ctx`. It builds the open future from the pending provider.
5. `install` chains that future after the current startup task and stores the chain.
6. `prepare_browser_host` awaits the chain before the application starts.
7. The open future uses `WasmSqliteConfig { name: "app", snapshot: Some(BrowserSnapshotStore), .. }`.
8. The open future fills the `OnceCell` with the store.
9. A storage call before the cell is full returns `StorageError::Unsupported("sqlite storage is not ready")`.
10. The open future returns a clear error when IndexedDB is absent.
11. `install` registers the `visibilitychange` and `pagehide` listeners after the store opens.
12. A listener failure is a log message, not a startup error.

## Tests

| Suite | Host | Cases |
|---|---|---|
| `snapshot` in `integration/sqlite` | Deno | Load, save, restore after a drop, policy by write count, and policy by time. |
| `snapshot_failure` | Deno | A failing snapshot store returns an error and skips the write. |
| `bytes` in `integration/browser` | Chromium | `putBytes` and `getBytes` round-trip, a large value, and a missing key. |
| `provider` in `examples/ui_todo/tests` | Chromium | Boot with `sqlite`, write a record, reload the page, and read the record. |

The reload test uses a fixed key and a fresh page load. It removes the record at the end.

## Done when

- A record survives a page reload in the browser test.
- A failing snapshot store returns an error and leaves the table unchanged.
- The `sqlite` provider boots the todo application.
- No test depends on the main thread for OPFS.
