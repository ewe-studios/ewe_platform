# Use one Rust SQLite store for Gallery

This amendment covers storage in [Show and browse the gallery](../features/01-show-and-browse-the-gallery.md).
The owner requests a shared native and browser store. The owner approves this amendment on 13 December 2026.
It supersedes the Gallery Turso storage choices in the [original plan](01-show-and-browse-the-gallery.md).
It does not change the pending rapid selection proposal.

## Terms

- Structured Query Language (SQL) defines the database operations.
- WebAssembly (Wasm) runs compiled Rust in the browser.
- The Origin Private File System (OPFS) stores files for one browser site.
- A lease gives one caller temporary exclusive use of a database.

## Scope and interfaces

Use the [storage diagram and screen comparisons](../design/sqlite-storage.md).
Keep the public async `foundation_db::QueryStore` interface and Gallery schema.
Add the optional `rusqlite` feature and export `RusqliteStore` on both targets.
Keep Turso available for other consumers. Do not change the workspace default database.
Use one workspace version for each shared dependency. Protect native processes from duplicate SQLite symbols when Cargo combines features.
Verify both engines with real queries in a mixed executable before permitting a shared linkage strategy.
Keep optional libSQL consumers working. Isolate incompatible native libraries when necessary.

### Storage selection

Require an explicit location when constructing the configuration. Never infer a mode from a file name.

| Constructor | Native | Browser | Lifetime |
| --- | --- | --- | --- |
| `RusqliteConfig::memory()` | Yes | Yes | One store. Its clones share state until close. A new store starts empty. |
| `RusqliteConfig::file(path)` | Yes | No | Reopen the same native path after the process exits. |
| `RusqliteConfig::opfs(name)` | No | Yes | Reopen by logical database name on the same site after restart. |

Reject invalid paths, reserved memory names in file mode and unsupported target combinations with typed errors.
Never change to a different mode after an error. Memory mode needs no persistent directory or file permission.
Keep the browser memory connection alive across operations. Closing a persistent file pool must not erase an in-memory database.
Use OPFS in Gallery Local and Remote delivery. Use memory in isolated native tests and files in native persistence checks.
The current standalone server supplies the browser document. It does not own the browser database.

```rust
pub enum RusqliteLocation {
    Memory,
    File(std::path::PathBuf),
    Opfs(String),
}
```

```rust
impl RusqliteStore {
    pub async fn open(config: RusqliteConfig, ctx: Ctx) -> StorageResult<Self>;
    pub async fn close(&self) -> StorageResult<()>;
}
```

1. Share parameter binding, row conversion, statement execution and rollback logic in `backends/foundation_db`.
2. Support null, signed 64-bit integers, real numbers, text and binary values. Preserve column names and order.
3. Stream query rows with bounded demand. Cancel and release the statement when a caller drops the stream.
4. Use one immediate transaction for a parameterized batch. Report failure and verify rollback.
5. Run synchronous SQLite operations on a native database thread or a dedicated browser worker.
6. Keep connections, statements and file handles on their owning thread. Use typed messages and asynchronous replies.
7. Configure limits, idle cursor expiry and lock timeouts. Use the injected host context for effects.
8. Use bundled SQLite on native hosts. Test memory and disk stores. Preserve existing files on open failure.
9. Use `rusqlite`, `sqlite-wasm-rs` and the persistent `sqlite-wasm-vfs` pool on browser Wasm.
10. Keep browser startup bindings in shared infrastructure. Keep application code, database policy, fixtures and assertions in Rust.
11. Serialize same-site access with Web Locks. Close statements and pause the pool before handing access to another tab.
12. Keep the lease through a transaction or row stream. Avoid opening the pool separately for each adjacent query.
13. Report lost permissions and initialization errors. Never silently replace private storage with memory.

## Development data

The owner permits deletion of the old Gallery development database. Start with an empty collection.
Keep cleanup separate from the application. Remove only the old Gallery database and its related journal files on the local demo sites.
Keep photos, file permissions and unrelated databases. Never remove the new store during startup.
Remove Turso from the Gallery build. Keep other applications unchanged.

## Delivery and verification

1. Add public store contract tests under `backends/foundation_db/tests`. Run the same behavioral cases against both targets.
   Exercise separate memory stores, cloned handles, file reopen, private origin separation and invalid storage combinations.
2. Verify cancellation, failed statements, rollback, concurrent callers, lock timeout, second-tab handoff, reload and process termination.
3. Test empty and corrupt stores. Check committed changes after forced termination. Verify cleanup preserves unrelated files.
4. Switch Gallery native storage tests, browser startup and browser fixtures to the shared store.
5. Remove the normal Gallery Turso package dependency and startup import. Verify network traffic on fresh and returning sites.
6. Keep the Rust server, private file references, supported headers and existing startup recovery controls.
7. Run Gallery unit tests and all headless Local and Remote browser acceptance cases with isolated profiles.
8. Include the ten thumbnail positions, queue pressure, runtime errors and the saved selection after restart.
9. Measure fresh and warm startup, repeated navigation, resource use, file operations and retained memory under sustained input.
10. Compare the same host, image set and build profile. Report raw samples and failures separately.
11. Check warm reload under 500 milliseconds and the 95th percentile of image selection under 100 milliseconds.
12. Verify native tests on macOS, Linux and Windows. Record missing hosts separately. Keep registry and browser builds distinct.
13. Update usage guides and workbench evidence. Verify signed commits on the consolidated branch.
14. Update the manual Gallery only after isolated storage and regression checks pass. Keep existing site addresses.

## Shared handle for browser tabs

The owner approves one shared owner for browser tabs.
Give each tab a local handle to one owner for each site and private database name.
Use the [shared handle diagram](../design/sqlite-storage.md#shared-handle).
Keep memory stores private to each open call.

1. Elect one owner with an exclusive Web Lock. Keep the connection open across requests.
2. Route requests from other tabs to that owner through a named browser channel.
3. Bind each request and cursor to the caller, request number and current owner generation.
4. Keep each transaction on the owner. Apply bounded demand and release abandoned cursors.
5. Close the connection and pause the pool before a normal handoff.
6. Elect a successor after an owner exits. Reject replies from previous owners.
7. Report an unknown result if a write loses its reply. Never repeat that write automatically.
8. Test simultaneous writes, owner exit during commit, stale replies, abandoned cursors and restart.
9. Check that two active tabs reuse one connection. Measure handoff time and request latency.
