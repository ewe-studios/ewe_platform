# Query a private browser database

Enable the `browser-turso` feature for the single-threaded browser WebAssembly (Wasm) target.
Use `foundation_db::wasm::browser_turso::BrowserTursoStore` as a `QueryStore`.
The store uses the Origin Private File System (OPFS), which keeps files private to the site's origin.

Serve the pinned Turso browser bundle on the same origin as the application.
The bundle includes its worker and Wasm engine. Serve the generated binding snippets with the application.
The browser document needs cross-origin isolation to start the Turso worker.

```rust
let database = BrowserTursoStore::connect("example.sqlite3", "/turso/main.es.js").await?;
```

Keep the database file name and origin the same to reopen the same data.
Use a file name without directory separators. The browser needs the Web Locks application programming interface (API).
Each operation holds an exclusive browser lock until Turso closes the database and its write-ahead log.
Tabs on the same origin can share the file. A tab that uses an older adapter can still hold the file open.
Reload or close that tab if the browser reports that the file is already open.

Use `query` and poll the row stream for results. Turso supplies one row at a time.
Drain or drop a stream before waiting for another operation on the same file.
An idle stream releases its statement and database lock. The next poll reports an error.
The default lock wait and stream idle limits are 30 seconds each. Set other limits with `connect_with_config`.
Await `close` after dropping or draining all row streams.

Use `execute_batch_statements` to commit parameterized statements as one immediate transaction.
Put connection-local settings and their statements in one operation. Each operation opens a fresh database connection.
Track a reusable connection scope in [issue 2207](https://github.com/ewe-studios/ewe_platform/issues/2207).

The [browser contract](../../../.workbenches/foundation_ui_platforms/checks/browser-turso/check.md) checks the bundle and the storage behavior.
