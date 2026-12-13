# Use one Rust SQLite store for Gallery

This amendment covers storage in [Show and browse the gallery](../features/01-show-and-browse-the-gallery.md).
The owner requests a shared native and browser store. Implementation awaits review of this amendment.
It supersedes the Gallery Turso storage choices in the [original plan](01-show-and-browse-the-gallery.md) after approval.
It does not change the pending rapid selection proposal.

## Terms

- Structured Query Language (SQL) defines the database operations.
- WebAssembly (Wasm) runs compiled Rust in the browser.
- The Origin Private File System (OPFS) stores files for one browser site.
- A write-ahead log (WAL) holds changes before the database copies them to its main file.
- A checkpoint copies committed changes from the log to the main file.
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

## Existing data

The migration preserves the original files until the new database passes verification.

```mermaid
flowchart LR
    A[Acquire site lock] --> B{Verified destination exists}
    B -->|Yes| C[Open destination]
    B -->|No| D{Legacy files exist}
    D -->|No| E[Create new store]
    D -->|Yes| F[Prepare consistent snapshot]
    F --> G[Stream checked import into separate store]
    G --> H[Verify integrity and Gallery state]
    H --> I[Publish completion marker]
    I --> C
    F -->|Failure| J[Preserve source and report error]
    H -->|Failure| J
```

- Check both the existing database and WAL. Use the existing lock name for handoff with older tabs.
- Preserve committed WAL changes. Use a private copy for recovery and checkpointing when necessary.
- Keep a legacy reader available only during upgrades that require it. Never load it for a fresh or migrated store.
- Detect active older database owners. Prevent an older tab from writing an obsolete copy during the switch.
- Use the checked streaming importer. A raw copy of the WAL-mode file fails in the tested pool.
- Validate integrity, schema, triggers, rows, order, revisions, selection, theme and local file references.
- Reopen the destination before switching. Recover interrupted attempts without duplicating or replacing user data.
- Preserve the destination after successful migration. Never reimport an older source over new writes.
- Preserve native databases with a verified upgrade copy where a conversion is necessary.
- Prevent conflicting writes during upgrade. Stop with a visible recovery action if exclusive access fails.

## Delivery and verification

1. Add public store contract tests under `backends/foundation_db/tests`. Run the same behavioral cases against both targets.
   Exercise separate memory stores, cloned handles, file reopen, private origin separation and invalid storage combinations.
2. Verify cancellation, failed statements, rollback, concurrent callers, lock timeout, second-tab handoff, reload and process termination.
3. Test empty, migrated, interrupted, corrupt and uncheckpointed databases. Verify original file checksums after migration.
4. Switch Gallery native storage tests, browser startup and browser fixtures to the shared store.
5. Remove the normal Gallery Turso package dependency and startup import. Verify network traffic on fresh and migrated sites.
6. Keep the Rust server, private file references, supported headers and existing startup recovery controls.
7. Run Gallery unit tests and all headless Local and Remote browser acceptance cases with isolated profiles.
8. Include the ten thumbnail positions, queue pressure, runtime errors and the saved selection after restart.
9. Measure fresh and warm startup, repeated navigation, resource use, file operations and retained memory under sustained input.
10. Compare the same host, image set and build profile. Report raw samples and failures separately.
11. Check warm reload under 500 milliseconds and the 95th percentile of image selection under 100 milliseconds.
12. Verify native tests on macOS, Linux and Windows. Record missing hosts separately. Keep registry and browser builds distinct.
13. Update usage guides and workbench evidence. Verify signed commits on the consolidated branch.
14. Update the manual Gallery only after isolated migration and regression checks pass. Keep existing site addresses.
