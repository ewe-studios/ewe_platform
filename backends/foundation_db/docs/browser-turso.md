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
Use a file name without directory separators. If the browser cannot open persistent storage, the call returns a connection error.
Hold one connection for the application's storage service. Drop or drain its row streams before closing the connection.

Use `query` and poll the row stream for results. Turso supplies one row at a time.
Dropping a stream releases its prepared statement. Await `close` when the application needs to reopen the file immediately.
Use `execute_batch_statements` to commit parameterized statements as one immediate transaction.

The [browser contract](../../../.workbenches/foundation_ui_platforms/checks/browser-turso/check.md) checks the bundle and the storage behavior.
