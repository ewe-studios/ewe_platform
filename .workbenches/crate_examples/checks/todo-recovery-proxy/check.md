# Check the Todo recovery proxy

The Todo recovery proxy forwards requests to the local Rust fixture.
The fixture reports its assigned loopback port. The proxy uses that port and a fixed loopback address.
Reject request targets that do not use origin form. An origin-form target starts with a local path.
Preserve the query, request body and recovery controls. See [issue 2236](https://github.com/ewe-studios/ewe_platform/issues/2236).

## Verify on macOS

Run the isolated Node.js regression.

```sh
node --test backends/foundation_ui_native/examples/ui_todo/tests/recovery-proxy.test.mjs
```

Build the actual Rust fixture after preparing Todo browser resources.

```sh
cargo build --locked --offline --profile uat -p ui_todo --features server --example todo_replay_fixture
target/uat/examples/todo_replay_fixture 1
```

The first line has the form `Open http://127.0.0.1:<port>/`.
To check the proxy, stop the direct fixture and start the proxy with the same binary.

```sh
EWE_TODO_REPLAY_BIN=target/uat/examples/todo_replay_fixture \
  node backends/foundation_ui_native/examples/ui_todo/tests/recovery-proxy.mjs 0 1
```

Use the local address that the proxy reports. Send a request to `/` and to `/test/status`.
Both requests return Hypertext Transfer Protocol (HTTP) status 200.

The independent regression passes. The actual Rust fixture prints the expected first line.
The proxy also forwards an actual fixture request and answers the recovery status request.
The local evidence is in `.gallery-acceptance.local/todo-recovery-proxy/`.

## Verify the fixed test responses on 14 December 2026

[Issue 2285](https://github.com/ewe-studios/ewe_platform/issues/2285) covers the response in the isolated fixture.
The fixture checks the loopback host and port, HTTP method, path, query and streamed action bytes.
It returns only fixed plain text. The proxy implementation stays unchanged.

The previous fixture failed the fixed response assertion.
The updated check passes on macOS with Node.js 24.21.0.
The fixture accepts the expected live request and action. It rejects a different cursor and a different action of the same length.
Both rejected requests return 422 and the same fixed message. The original three invalid request targets still return 400.
The existing Rust replay executable also passed the direct startup and proxy checks.
The root path and the recovery status route both returned 200.

The evidence is in `.gallery-acceptance.local/todo-recovery-proxy/response/`.
Use the hosted CodeQL analysis to verify the original finding in check 151319077707.
