---
id: browser-rusqlite
trigger: workbench
scope: browser SQLite ownership, isolation, recovery and typed queries
---

# Check browser SQLite storage

Run this check from the assigned worktree.
Use the configured Cargo storage and a matching `wasm-bindgen` tool.
Install the browser WebAssembly (Wasm) target and Chromium.
Set `PRIMAL_TEST_CHROMIUM_BIN` when Chromium uses a custom path.

Use the user acceptance testing (`uat`) profile for both builds.
Build the worker and client separately.
One Cargo build for both packages combines their features and includes the SQLite engine in the client.

```sh
fixture="$PWD/.gallery-acceptance.local/worker-check/assets"
mkdir -p "$fixture"
cargo build --locked --profile uat --target wasm32-unknown-unknown -p foundation_db_sqlite_worker
wasm-bindgen --target web --out-name rusqlite --out-dir "$fixture" \
  target/wasm32-unknown-unknown/uat/foundation_db_sqlite_worker.wasm
cargo build --locked --profile uat --target wasm32-unknown-unknown -p foundation_db_browser_rusqlite_tests
wasm-bindgen --target web --out-name rusqlite_contract --out-dir "$fixture" \
  target/wasm32-unknown-unknown/uat/foundation_db_browser_rusqlite_tests.wasm
export FOUNDATION_DB_RUSQLITE_GUEST="$fixture"
export PRIMAL_TEST_HEADFUL=0
cargo test --locked --profile uat -p foundation_db_browser_rusqlite_tests \
  --features live-browser --test browser_rusqlite -- --nocapture --test-threads=1
```

Set `PRIMAL_TEST_HEADFUL=1` for a visible local session.
The server and browser use isolated local sites and temporary profiles.

## Expected results

Both tests pass.
`typed_queries_rollback_and_restart` checks memory storage, private files and data types.
`two_tabs_share_the_database_and_release_cursors` checks the shared connection and browser recovery.

- A cloned memory handle reads the original rows. A separate memory store starts empty.
- Invalid storage combinations and full queues produce explicit errors.
- The Origin Private File System (OPFS) isolates two local sites.
- The second site changes the first byte of the SQLite header in its test file.
- Two attempts to open the damaged database fail. The test compares all file bytes after each failure.
- Rollback leaves earlier rows intact after restart.
- Signed integer limits, text, binary data, real numbers and nulls survive restart.
- The second tab reads a temporary table from the first tab. This proves that they use one connection.
- Both tabs submit updates while the first tab holds a cursor. Each update applies once after the cursor closes.
- The first tab exits during a write that returns rows. The second tab reports an unknown outcome.
- The successor rejects the earlier cursor. An integrity check succeeds. The database contains all or none of the interrupted rows.
- A stale reply uses the current request number and caller. Only its owner generation differs.
- The caller rejects the stale reply and accepts the actual result after the cursor closes.
- A waiting request reports a lock timeout. An idle cursor expires.
- A forced browser stop releases the file. A new process reads the committed data and writes another change.

The handoff time includes navigation, a driver click, recovery, an integrity check and a stale reply test.
It does not measure the lock alone.

## Verification on 14 December 2026

Both headless Chrome tests pass on macOS. The complete run takes 73.02 seconds.
The handoff and stale reply test take 333 milliseconds in this run.
The browser host, guest and worker pass strict Clippy checks.
Only the worker binary contains the SQLite engine signature.
