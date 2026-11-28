---
feature: "Browser SQLite runtime"
status: "draft"
priority: "high"
model: "sonnet"
crates: ["foundation_wasm_ui"]
---

# Feature 3. Browser SQLite runtime

_Written in Simplified Technical English (STE)._

**Terms.** The adapter is the JavaScript file that connects the `EweSqlite` ABI to the SQLite library. The runtime bundle is the set of JavaScript files that a page loads at start.

## User flow

An application loads the `foundation_wasm_ui` runtime bundle.
The bundle includes one SQLite adapter file.
The adapter exposes `globalThis.EweSqlite`.
The Wasm code calls `EweSqlite.call` and receives a Promise.
The adapter loads the official SQLite library on the first call.
The library opens a database and runs the request.

```mermaid
sequenceDiagram
    participant W as Wasm
    participant A as EweSqlite adapter
    participant L as sqlite-wasm library
    participant D as SQLite database
    W->>A: call(request)
    A->>L: sqlite3InitModule (first call only)
    L-->>A: Sqlite3Static
    A->>D: oo1.DB.exec
    D-->>A: rows or changes
    A-->>W: Promise of JSON text
```

The adapter loads once. Each later call uses the open database.

## Asset layout

1. Add the git submodule `tools/sqlite-wasm` from `https://github.com/sqlite/sqlite-wasm.git`.
2. Pin the submodule to the release `3.54.1-build1`.
3. Add `runtimes/sqlite/index.mjs`, `runtimes/sqlite/sqlite3.wasm` and `runtimes/sqlite/sqlite3-opfs-async-proxy.js`.
4. The files come from `dist/` after `npm ci` and `npm run build` in the submodule.
5. The files are generated and committed. Do not edit them by hand.
6. Add a task `wasm-bundle:sqlite-assets` that rebuilds them and copies them into place.
7. The task supports `--check`. It fails when a committed file differs from the build.
8. Add `runtimes/foundation-sqlite.js`, the hand-written adapter.
9. Add `runtimes/sqlite/VERSION` with `3.54.1-build1`.

The upstream build uses Node 22 or later. It needs no Emscripten, because `src/bin/sqlite3.wasm` is a source file.

## Adapter contract

1. The adapter sets `globalThis.EweSqlite` with one function, `call`.
2. `call` accepts one JSON string. It returns a Promise of one JSON string.
3. The first call loads `runtimes/sqlite/index.mjs` with a dynamic `import(url)`.
4. The adapter never uses a static import for `index.mjs`, so the bundler keeps it separate.
5. The adapter uses `globalThis.EweSqliteWasmBase` as the base URL when it is set.
6. Without that global, the adapter uses `document.currentScript.src`.
7. Without a current script, the adapter uses `document.baseURI`.
8. The adapter calls `sqlite3InitModule({ locateFile: (file) => new URL(file, base).href })`.
9. The adapter keeps one open `sqlite3.oo1.DB` per database name.
10. `open` creates `new sqlite3.oo1.DB(name, "c", vfs)`.
11. A virtual file system value of `default` passes no third argument.
12. The default name `":memory:"` opens an in-memory database.
13. `execute` calls `db.exec({ sql, bind, returnValue: "this" })`, then returns `db.changes()`.
14. `query` calls `db.exec({ sql, bind, rowMode: "array", columnNames: columns, callback })`.
15. `batch` calls `db.exec(sql)` with no bindings.
16. `close` calls `db.close()` and forgets the name.
17. Every request catches errors and returns `ok: false`.
18. A `SQLite3Error` supplies `resultCode` and `message`.
19. The adapter never calls `eval`. The official library does not need it at runtime.
20. The adapter adds no new global other than `EweSqlite`.

### Value encoding

| SQLite value | JSON value |
|---|---|
| NULL | `{"type":"null"}` |
| Integer | `{"type":"integer","value":"42"}` |
| Real | `{"type":"real","value":1.5}` |
| Text | `{"type":"text","value":"hello"}` |
| Blob | `{"type":"blob","value":"AAEC"}` |

The integer value is decimal text. This keeps the full 64-bit range through JavaScript.
The blob value is base64 text.
The adapter converts a JavaScript `bigint` with `String(value)`.
The adapter converts a `Uint8Array` to base64.
A JavaScript number becomes `integer` when `Number.isSafeInteger` is true. It becomes `real` otherwise.

### Request handling

| `op` | Action |
|---|---|
| `open` | Create or keep the database. |
| `execute` | Run one statement and return the changed row count. |
| `query` | Run one statement and return the column names and rows. |
| `batch` | Run a multi-statement text. |
| `close` | Close and forget the database. |

An unknown `op` returns `ok: false` with code 1.

## Bundle entries

1. Import `./foundation-sqlite.js` from `runtimes/foundation-ui-actions.js`.
2. Import it from `runtimes/runtime-entry.js` too, for the classic bundle.
3. Add `foundation-sqlite.js` to the constants in `src/embedded.rs`.
4. Add `sqlite/index.mjs`, `sqlite/sqlite3.wasm`, `sqlite/sqlite3-opfs-async-proxy.js` and `sqlite/VERSION` to the same module. Use `include_str!` for text and `include_bytes!` for the Wasm file.
5. Add every file to `runtime_assets()` in `src/cli.rs`.
6. Add every file to the `prepare` list in `src/tasks/npm.rs`.
7. Add the `sqlite/` directory to the npm `files` list in `npm/package.json.template`.
8. The page loads no extra script tag. The bundle loads the adapter.

## Runtime limits

1. The library version is SQLite 3.54.1.
2. The main thread supports the default in-memory virtual file system only.
3. The `opfs` virtual file system requires a dedicated worker and cross-origin isolation.
4. The `opfs-sahpool` virtual file system requires a dedicated worker.
5. A worker request returns `ok: false` with the library message.
6. The library needs `sqlite3.wasm` next to the bundle.
7. A missing `sqlite3.wasm` returns `ok: false` with code 14 (`SQLITE_CANTOPEN`).

## Tests

| Suite | File | Cases |
|---|---|---|
| Adapter unit | `integration/test/sqlite-adapter.test.js` | Every operation, typed values, errors, and a missing database. |
| Wasm file | `integration/test/sqlite-assets.test.js` | The three files exist, the version file matches, and the WebAssembly file is valid. |
| Bundle | `tests/build_tools_tests.rs` | `runtime --check` includes the new files. |
| Node end-to-end | `integration/test/sqlite-node.test.js` | The real library runs in memory under Node 22. |

The Node tests load the real `index.mjs` and `sqlite3.wasm` from `runtimes/sqlite`.
They set `EweSqliteWasmBase` to the local directory.
They call the adapter exactly as the Wasm code does.

## Done when

- `globalThis.EweSqlite.call` runs every operation against the real library.
- The runtime bundle includes the adapter and the three SQLite files.
- `runtime --check` passes and the npm package contains `sqlite/`.
- The Node end-to-end test passes.
- The page needs no new script tag.
