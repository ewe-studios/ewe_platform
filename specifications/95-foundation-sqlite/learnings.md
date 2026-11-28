# Learnings. Specification 95. Foundation SQLite

_Written in Simplified Technical English (STE)._

## What the review found

1. `sqlite-wasm-rs` exports raw C bindings only. It has no `Connection`, `Statement`, `Row` or `Cursor` type.
2. Its own tests write small wrapper types around the raw handles. A safe layer is our work.
3. Every database call is synchronous. The crate has no `Future` and no `Stream` for queries.
4. `wasm32-unknown-unknown` has one thread. Async adds no concurrency, so the wrapper stays synchronous.
5. The `foundation_db` traits are async. The store adapter adds no yield point; each call runs to completion.
6. Async exists only for the OPFS pool: `install`, `add_capacity`, `reduce_capacity`, `ensure_capacity`, `resume`.
7. The engine builds with `SQLITE_THREADSAFE=0`. It has no shared-memory callbacks, so write-ahead logging (WAL) cannot work.
8. The `wasm-bindgen` feature supplies the host functions for sleep, randomness and time. A consumer makes no setup call.
9. The memory virtual file system (VFS) is the default. `sqlite3_open` works with no install step.
10. The OPFS pool requires a dedicated worker. It checks for `DedicatedWorkerGlobalScope` at install.
11. The OPFS pool also requires a secure context. A page on plain Hypertext Transfer Protocol (HTTP) fails.
12. An OPFS database name is at most 499 bytes.
13. The crate has `links = "wsqlite3"`. One copy links in each dependency graph.
14. Dynamic extension loading is compiled out. The `sqlite-vec` extension links through `sqlite3_auto_extension`.
15. The C source builds with `clang` for `wasm32`. Apple clang and Homebrew clang 23 both provide the target.
16. The wasm artifact is about 1.1 mebibytes (MiB) before dead-code removal.
17. The preferred SQLite journal mode for the OPFS pool is `DELETE` or `PERSIST`.

## What `foundation_db` needs

1. Every storage trait is async. The store wraps the synchronous engine in `async fn` methods.
2. Every trait has `Send + Sync`. `foundation_compact::SendWrapper` gives these bounds on wasm without atomics.
3. `AsyncQueryStream::new` also requires `Send + 'static` on its inner stream. A cursor needs the same wrapper.
4. `foundation_compact::SendWrapper` does not implement `Send` when `target_feature = "atomics"` is set. The store must reject that build.
5. The `wasm` module compiles only when `wasm-bindgen-bindings` or `browser-storage` is on. A new feature must extend that gate.
6. `MigrationRunner` takes any `QueryStore`. The store gets the core schema with no new migration code.
7. `SqlDocumentStore<Q>` gives `DocumentStore` from any `QueryStore`. The store needs no document code.
8. `StorageProvider` does not implement `DocumentStore`. A caller builds `SqlDocumentStore` itself.
9. The native stores use a connection lock and return `LockTimeout` on re-entry. On one thread, a cursor counter is enough.
10. The libsql store creates the `blobs` table on first use, not in a migration. We copy that rule.

## Dead ends

1. A native engine through `rusqlite` would give tests on Linux, macOS and Windows. It adds a second C SQLite to native builds. The owner chose wasm-only.
2. OPFS on the main thread is not possible. The pool checks for a dedicated worker.
3. A true write-ahead log is not possible. A caller that needs crash safety uses OPFS with the `DELETE` journal.
4. A full in-memory scan blocks the one thread. A caller bounds large reads with `LIMIT`. The OPFS mode moves the work to a worker.
5. `configure_storage` is synchronous and has no `Ctx`. It stores a pending provider. `install` builds the open future with its `Ctx` and chains that future after the current startup task.

## Open questions for the owner

1. The snapshot policy defaults are 256 writes and 30 seconds. The owner can change them at approval.
2. The worker protocol sends one message per trait call. A batch of many small calls is slower than one call. A later feature can add a batch operation.
