# Use the SQLite query store

Enable the `rusqlite` feature on native targets. Enable `rusqlite-browser` on browser WebAssembly (Wasm) targets.
Both targets export `RusqliteStore` and implement `QueryStore`.

On a native host, pass the host context and a file path.

```rust
use foundation_db::{QueryStore, RusqliteConfig, RusqliteStore};

let store = RusqliteStore::open(RusqliteConfig::file("example.sqlite3"), ctx).await?;
store.execute_batch("CREATE TABLE IF NOT EXISTS example (value TEXT)").await?;
store.close().await?;
```

Use `RusqliteConfig::memory()` for a temporary database on either target.
Use `RusqliteConfig::opfs("example.sqlite3")` for persistent storage in a browser.
The Origin Private File System (OPFS) keeps the file within the site's origin.

Build the browser worker with `foundation_db_sqlite_worker` for `wasm32-unknown-unknown`.
Run `wasm-bindgen --target web` on the worker Wasm file.
Serve the bindings, their snippets, and the worker Wasm from the application origin.
Set `with_worker_module` to the generated module's address, or serve it at the default `/rusqlite.js`.
Use a secure context and serve the document and worker assets with cross-origin isolation headers.
The browser needs OPFS synchronous access handles, Web Locks, and dedicated worker support.

Use the same origin and database name to share persisted rows across documents.
Consume or drop a query stream before waiting for another operation on the same connection.
The store releases a cursor after its idle limit and reports expiration on its next poll.
The store accepts 32 active or waiting operations by default.
Use `with_queue_capacity` to set the limit.
Use `execute_batch_statements` to commit parameterized statements together.
If the store reports an unknown write outcome, check the persisted rows before retrying the change.

## Keep native database engines separate

Link each native executable to one SQLite implementation.
The bundled SQLite and local libsql libraries export common C symbols.
`RusqliteStore::open` rejects the local libsql feature combination and checks the SQLite source identity before opening a file.
Use the native Cargo dependency graph to check for both `libsqlite3-sys` and `libsql-ffi`.
Linkers can report duplicate symbols before the runtime guard can run.
See [issue 2221](https://github.com/ewe-studios/ewe_platform/issues/2221).

## Run the contract tests

Run the native tests with the configured Cargo storage.

```sh
cargo test --locked -p foundation_db --features rusqlite --test rusqlite_storage_tests
```

For the browser contract, install the project's matching `wasm-bindgen` command and Chromium.
Build the guest and worker. Prepare both bindings under the fixture's `app` directory.

```sh
fixture=.gallery-acceptance.local/rusqlite-contract
mkdir -p "$fixture/app"
cargo build --locked --target wasm32-unknown-unknown \
  -p foundation_db_sqlite_worker
cargo build --locked --target wasm32-unknown-unknown \
  -p foundation_db_browser_rusqlite_tests
wasm-bindgen --target web --out-dir "$fixture/app" --out-name rusqlite \
  target/wasm32-unknown-unknown/debug/foundation_db_sqlite_worker.wasm
wasm-bindgen --target web --out-dir "$fixture/app" --out-name rusqlite_contract \
  target/wasm32-unknown-unknown/debug/foundation_db_browser_rusqlite_tests.wasm
FOUNDATION_DB_RUSQLITE_GUEST="$PWD/$fixture/app" PRIMAL_TEST_HEADFUL=0 \
  cargo test --locked -p foundation_db_browser_rusqlite_tests \
  --features live-browser --test browser_rusqlite -- --test-threads=1
```

Set `PRIMAL_TEST_CHROMIUM_BIN` if Chromium is at a custom path.
The browser tests use a private profile and local origin.
They verify transactions, cursor expiry, two tabs, and persistence across browser processes.
