# Learnings. Specification 95. Foundation SQLite

_Written in Simplified Technical English (STE)._

## Static engine: `sqlite-wasm-rs` 0.6.3

1. The crate exports raw C bindings only. It has no `Connection`, `Statement`, `Row` or `Cursor` type.
2. Its own tests write small wrapper types around the raw handles. A safe layer is our work.
3. Every database call is synchronous. The crate has no `Future` and no `Stream` for queries.
4. `wasm32-unknown-unknown` has one thread. Async adds no concurrency, so the wrapper stays synchronous.
5. The `foundation_db` traits are async. The store adapter adds no yield point; each call runs to completion.
6. Async exists only for the origin private file system (OPFS) pool in `sqlite-wasm-vfs`.
7. The engine builds with `SQLITE_THREADSAFE=0`. It has no shared-memory callbacks, so write-ahead logging (WAL) cannot work.
8. The `wasm-bindgen` feature supplies the host functions for sleep, randomness and time.
9. The memory virtual file system (VFS) is the default. `sqlite3_open` works with no install step.
10. The crate has `links = "wsqlite3"`. One copy links in each dependency graph.
11. Dynamic extension loading is compiled out. The `sqlite-vec` extension links through `sqlite3_auto_extension`.
12. The C source builds with `clang` for `wasm32`. Homebrew clang 23 provides the target.
13. The wasm artifact is about 1.1 mebibytes (MiB) before dead-code removal.

## Browser engine: `@sqlite.org/sqlite-wasm` 3.54.1-build1

1. The package exports one default function, `sqlite3InitModule`. It resolves to a `Sqlite3Static` value.
2. `sqlite3.oo1.DB` gives a database object. It has `exec`, `selectArrays`, `selectObjects` and `prepare`.
3. Rows come back all at once. The library has no incremental row stream.
4. `db.exec({ sql, bind, rowMode: "array", columnNames, callback })` reads the column names and rows.
5. `db.changes()` returns the changed row count. `capi.sqlite3_last_insert_rowid` returns the last identifier.
6. An error is a `SQLite3Error` with `resultCode` and `message`.
7. The library is SQLite 3.54.1 with FTS5, rtree and math functions.
8. The WebAssembly file is loaded through `locateFile`. The default is `sqlite3.wasm` next to the module.
9. The bundle sets `globalThis.sqlite3InitModule` and leaves it in place.
10. The `opfs` virtual file system requires a dedicated worker and cross-origin isolation.
11. The `opfs-sahpool` virtual file system requires a dedicated worker and `createSyncAccessHandle`.
12. The main thread supports in-memory and JavaScript-storage databases only.
13. A separate Rust WebAssembly module cannot link to `sqlite3.wasm` directly. It must call through JavaScript glue.
14. The `sqlite3Worker1Promiser` interface is deprecated as of 2026-04-15.

## Repository integration facts

1. `foundation_wasm` declares one import module, `abi`, and one host function transport.
2. `HostFunction::register_function(source)` evaluates a JavaScript function expression and returns a handle.
3. `HostFunction::invoke_async(pointer, params, hints)` invokes a function that returns a Promise.
4. `register_internal_callback` returns the callback address that receives the reply.
5. The reply arrives as `Returns::One(ReturnValues::Text8(text))`.
6. `foundation_wasm_ui` embeds runtime files as `include_str!` constants in `src/embedded.rs`.
7. `runtime_assets()` in `src/cli.rs` and the `prepare` task in `src/tasks/npm.rs` list every shipped file.
8. `runtime-entry.js` is the input of the classic bundle. The browser application uses the module files directly.
9. The `ewe-wasm-bundle` and `BrowserPackage` steps copy the runtime files next to the application bundle.
10. The `foundation_wasm` e2e tests instantiate a real wasm fixture with `FoundationWasm` in Node.
11. The repository already tracks native tools as git submodules under `tools/`, with `depth = 1`.

## Dead ends

1. A native engine through `rusqlite` would give tests on Linux, macOS and Windows. It adds a second C SQLite. The owner chose Wasm only.
2. Linking the Rust WebAssembly module to the browser library's C exports is not supported.
3. OPFS on the main thread is impossible in both engines.
4. A true write-ahead log is not possible in the static engine.
5. An in-memory snapshot to IndexedDB was considered. The owner replaced it with the official browser engine, which owns its storage.
6. Loading the library from a content delivery network adds a network dependency. The runtime bundles it instead.
