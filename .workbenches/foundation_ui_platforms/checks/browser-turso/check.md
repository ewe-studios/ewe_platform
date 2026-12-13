---
id: browser-turso
trigger: workbench
scope: persistent browser SQL, typed rows, rollback and reopen
---

# Check browser Turso storage

Run from the assigned worktree. Use its Cargo storage and the pinned Rust tools.
Use Chromium in an isolated browser session. Leave continuous integration (CI) headless.
The fixture runs SQL assertions in Rust compiled to WebAssembly (Wasm).

Obtain the browser package. Verify its checksum before serving the bundle.

```sh
output="$PWD/.artefacts/foundation-ui-platforms/browser-turso"
mkdir -p "$output"
archive="$output/database-wasm-0.8.4.tgz"
curl --fail --silent --show-error --location \
  https://registry.npmjs.org/@tursodatabase/database-wasm/-/database-wasm-0.8.4.tgz \
  --output "$archive"
test "$(openssl dgst -sha512 -binary "$archive" | openssl base64 -A)" = \
  'CEKddmuTWGvmNwNVfzYNzPzIV+dRQsYxGuAp+lnQ5PeVbBSP7SDEphpZrZJIBcrj6j6DSoL4azMB31jzIuXOeA=='
tar -xf "$archive" -C "$output" package/bundle/main.es.js
```

Build the Rust guest and its browser bindings. Provide the module to the Rust fixture server.

```sh
cargo clippy --locked -p foundation_db --lib --no-default-features \
  --features browser-turso --target wasm32-unknown-unknown --no-deps -- -D warnings
cargo build --locked -p foundation_db_browser_turso_tests --target wasm32-unknown-unknown
wasm-bindgen --target web --out-name turso_contract --out-dir "$output/guest" \
  target/wasm32-unknown-unknown/debug/foundation_db_browser_turso_tests.wasm
export FOUNDATION_DB_TURSO_GUEST="$output/guest"
export FOUNDATION_DB_TURSO_MODULE="$output/package/bundle/main.es.js"
export PRIMAL_TEST_HEADFUL=0
cargo test --locked --profile uat -p foundation_db_browser_turso_tests \
  --features live-browser --test browser_turso -- --nocapture --test-threads=1
```

On a Linux container, select the container's Rust target for the native test command.
Set `PRIMAL_TEST_HEADFUL=1` only when the test has its own display.
The server supplies its own local origin and the isolated browser profile takes no personal data.

The contract reads a prior Gallery schema from the Origin Private File System (OPFS).
It checks signed 64-bit integers, real numbers, text, binary values and nulls.
It sees an error after a successful row and releases a dropped row stream.
It verifies rollback before and after restarting Chromium with the same profile.

## Same-origin tab correction

Use one exclusive browser lock for each database name. Keep the same file and the same query interface.
Open the persistent file after the lock is available. Release the lock after Turso closes the file and write-ahead log.
The lock covers a whole statement, transaction or row stream. A cursor that stops advancing releases its lease.
Use a bounded lock wait. Report contention and storage errors to the caller.
Test two tabs in one fresh profile. Verify committed updates, rollback, cancellation and tab exit.

## Verified results

| Host | Mode | Browser | Result |
| --- | --- | --- | --- |
| macOS 27.2.1, Arm 64-bit | Headless | Google Chrome 158.0.8127.108 | One test passes in 2.81 seconds. |
| Kiri Linux, x86-64 | Isolated Xvfb display | Google Chrome 158.0.8127.107 | One test passes in 43.67 seconds. |

These runs verify the first Turso delivery. See `turso-live-macos-headless.log` and `turso-live-kiri.log`.
The correction for [issue 2205](https://github.com/ewe-studios/ewe_platform/issues/2205) passes both tests in 17.27 seconds on headless macOS Chrome.
See `turso-2205-macos-headless.log` for strict lint, the guest build and both test results.
Three single-tab reruns pass for each build. Median run time is 4.72 seconds before the correction and 5.93 seconds after.
The run includes two browser launches. It does not measure individual statement latency.
See `turso-2205-macos-latency-comparison.log`.
