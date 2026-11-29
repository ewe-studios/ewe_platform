# Set 2: Wasm, HTTP and valtron

Owner branch: `fix/ws-wasm`. Related specs: 29, 85, 92.

| Issue | Severity | Problem | State |
|---|---|---|---|
| #699 | high | The valtron task runner lost compilation and child cleanup | fixed — `573db0c90`, `c94e8a25c`; verified |
| #1084 | high | The HTTP request logger prints query values when query logging is disabled | fixed — `7ab6612aa`; test in `6cffcfc6f` |
| #1199 | high | The provider fault-injection tests are SIGKILLed with slow-poll warnings | fixed — `9d9f70482`, `4365225c0`, `65859b139` |
| #1390 | medium | Request URL traces print raw query values | fixed — `0c2d44bcb` |
| #1391 | medium | The host signal task cancels only the first `Cancellation` | fixed — `22b37f2ef` |
| #1392 | medium | The async request task blocks a worker on the response head | fixed — `b824f36da` |
| #1345 | medium | The native SSE consumer drop keeps the socket open | fixed — `ca471fd3d` |
| #1346 | medium | The `foundation_netio` wasm suite needs two runners | fixed — `0021b8abd` |
| #1349 | low | The wasm `bindgen-web` SSE tests run only on Linux | fixed — `92f1f0f8b` |
| #1373 | low | Restore the optional model metadata lookup on wasm | fixed — `65859b139` |
| #1375 | low | `DataBytesIterator` still absorbs `Data::Retry` | fixed — `9aafd0c29` |
| #1399 | low | The discovery test fails with the ambient cargo configuration | fixed — `fd2eb35` |

## #699: the valtron task runner

The task runner lost two guarantees: it must compile, and it must clean up its children.

Steps:
1. Read the issue and the failing cases. Name what regressed.
2. Restore the compile path and the child cleanup. A child must be reaped on every exit path,
   including a panic and a drop.
3. Prove with a test that fails on the current code: a child is gone after the runner stops; the
   crate builds for each target the CI runs.

### What regressed

- The selection macro came from the private module path
  `futures_util::future::select_biased`, which does not exist. The public path is
  `futures_util::select_biased`.
- The second half of the issue (dropped futures, group identifier lifetime, macOS `EPERM`) was
  not implemented at all.

### Fix

`573db0c90` restores the public macro import, reads the exit status once, and adds `ChildOwner`.
`c94e8a25c` keeps the owner until the monitor starts. The owner keeps the termination authority
and releases it only after the last possible group signal. On Unix the group identifier stays
reserved with `WNOWAIT` until that decision. A macOS `EPERM` for a group with only its exited
leader is accepted only after the leader state and the real group membership are checked.

### Evidence

- Compile red: with the old import, `cargo check -p foundation_tasks --profile uat` stops with
  `error[E0432]` and "no `select_biased` in `future`". The compiler suggests the crate root.
- Cleanup red: with `impl Drop for ChildOwner` emptied, both drop tests fail:
  `process::dropping_the_run_terminates_a_silent_child` and
  `process::dropping_the_startup_handoff_terminates_a_silent_child`. The run logs a
  3,008,005 µs blocked poll and `test result: FAILED. 0 passed; 2 failed`.
- Green: `cargo test -p foundation_tasks --profile uat` passes 20 tests, 0 failed, in 150 s.
  The set includes both drop tests, `startup_reserves_the_exited_group_leader_until_completion`,
  `cancellation_stops_the_entire_child_tree` and `a_late_sink_failure_preserves_the_original_error`.
- `cargo check -p foundation_tasks --features install,scripts --profile uat` passes.

## #1084: the query leak in the logger

The logger prints query values even when query logging is disabled. That can put a token in a
log.

Steps:
1. Reproduce with a request whose query holds a secret and logging off.
2. Redact at the one place that formats the URI. Keep the path, the method and the status.
3. Prove with a test: the secret never appears; with logging on, the query appears only when the
   configuration allows it.

### Cause and fix

The method-and-path line used `request_url.url` whole. `7ab6612aa` splits the query off at that
one place. The `query=?…` field remains behind `include_query`.

### Evidence

`backends/foundation_http/tests/middleware_logger_tests.rs` drives
`/example?token=synthetic-logger-secret` at INFO level and reads only the logger target (the
request builder has a separate TRACE leak, issue #1390).

- Red with the old line: `the method and path line carries the query: … logger: GET
  /example?token=synthetic-logger-secret`; `test result: FAILED. 3 passed; 1 failed`.
- Green: `test result: ok. 4 passed; 0 failed`.
- Clippy: `cargo clippy -p foundation_http --profile uat --tests --no-deps -- -D warnings`
  passes. Format check passes.

## #1199: the flaky fault-injection tests

The tests die with `SIGKILL` and slow-poll warnings. The runtime kills a task that holds the
thread too long.

Steps:
1. Reproduce on Linux with the crate's test command. Record the warning and the poll that
   takes long.
2. Find the blocking or spinning poll. It is the same class as the wasm spin: a loop that does
   not park.
3. Fix the poll; remove the ignore or the opt-out that hides it. Do not raise a timeout as the
   fix.
4. Prove: the tests pass 20 runs in a row, and the warnings are gone.

### Cause

The synchronous body collector walked `Data::Retry` with an empty arm. On a nonblocking socket
the item repeats until bytes arrive, so one task poll held a worker for the whole body transfer.
The provider metadata lookup task used that collector: `get_model` starts the lookup, and the
lookup ran `model_info::parse` over the body.

### Fix

- `9d9f70482` and `4365225c0` stop the collector on the first retry with a typed would-block
  result.
- `65859b139` reads the metadata body asynchronously (`collect_string_async`,
  `collect_bytes_bounded`), so the lookup poll parks. The same change restores the metadata
  lookup on wasm.
- No timeout or test opt-out changed.

### Evidence

Test: `backends/foundation_ai/tests/providers/model_info_tests.rs` serves the response head at
once and the body after one second, records the longest single poll of the lookup future, and
asserts that the delayed body still parses.

- Red on the old code: `one lookup poll held a worker for 995.500208ms, the body needs 1s; the
  poll must park instead of blocking`, plus
  `WARN … a task poll blocked a worker … micros=1000400`.
- Green: the lookup parses the delayed body in 1.07 s and every poll is under 500 ms.
- 20 runs of `provider_fault_injection_tests` (35 tests each): 20 passed, 0 failed; run times
  12.80 s to 13.34 s. The four tests named in the issue pass every run. One run logged a
  101.3 ms poll at the 100 ms warning line under host load 845
  (`dependent_lift::FinishChildBeforeParentTask micros=101307`). The blocking response-head read
  is filed as #1392.
- The wasm32-unknown-unknown check of `foundation_ai` (no default features) passes.
- Clippy of `foundation_ai` with `--features testing --tests --no-deps` completes with the
  crate's existing warnings (CI sets `clippy-deny-warnings = false` for this crate) and no
  warning from `model_info.rs` or `model_info_tests.rs`. The format check passes.

## #1390: query values in the request URL trace

### Cause

`SimpleUrl::url_with_query` traced the whole target and the parsed query map at
TRACE, and the native connection traced `request_url.url` whole. A token in a
query reached the log even with the request logger's query field off.

### Fix

The trace names the path and the query keys only. A new `SimpleUrl::path()`
returns the target before the first `?`; the four connection trace lines use it.

### Evidence

- Red: the old trace logged `request_url_str: "/example?token=synthetic-url-secret" … queries=Some({"token": "synthetic-url-secret"})`; the test failed with "a trace line printed the query value".
- Green: `request_path: "/example" … query_keys=Some(["token"])`; `test result: ok. 2 passed` (`url_trace_tests`).

## #1391: one signal cancellation

### Cause

The host signal task held one `Cancellation` from the first registration in a
`OnceLock`, so a second run with its own cancellation never saw a signal.

### Fix

`NativeProcess` keeps every live registration in one list. The signal task
cancels each entry, and a `SignalRegistration` guard removes its entry when the
run or service ends. `with_host_signals` is the public host constructor.

### Evidence

- Red with the first-only cancel: the two-run test hit its 10 s deadline and failed with "the signal must cancel both runs without help".
- Green: `a_signal_cancels_every_registered_run` passes in 0.11 s; both runs return `TaskError::Cancelled`.

## #1392: the request task's blocking child pull

### Cause

`SendRequestTask` pulled its child through the blocking recv iterator. An empty
child queue waited the whole inline cycle (10 ms) inside the poll, and the
operating system can stretch that past the 100 ms slow-poll line under load.
The response-head read itself already parks on socket readiness.

### Fix

`DrivenRecvIterator` and `NotifyRecvIterator` gain `try_next`, which answers an
empty queue at once. `SendRequestTask` uses it for the connecting and intro
states, so the task yields `Wait` and the executor parks.

### Evidence

- Red primitive (the blocking pull): "try_next waited 20.008152s; it must not wait for the wait cycle"; FAILED.
- Green primitive: passes in 0.00 s.
- The new `response_head_parking_tests` serves the head after 500 ms; the longest single send poll is 1.36675 ms against the 100 ms line.
- The 35-test provider fault-injection group passes 20 of 20 runs with no "a task poll blocked a worker".

## #1345: the SSE consumer drop keeps the socket open

### Cause

The spawned `EventSourceTask`/`ReconnectingEventSourceTask` had no cancel state.
Dropping the consumer dropped only the driven iterator; the task kept the
connection and kept reading while the server wrote.

### Fix

``ca471fd3d`` adds `SseCancellation`, one guard that holds a cancel flag and the
connected socket. The task records the connection, checks the flag each poll,
and the guard's `Drop` sets the flag and shuts the socket down. `send_sse`,
`send_sse_async`, `SseStream` and `ReconnectingSseStream` keep the guard with
the consumer.

### Evidence

`dropping_the_consumer_closes_the_server_connection` (netio event_source tests)
passes: the server's next write fails after the consumer drops. The existing
`dropping_the_consumer_is_clean` still passes.

## #1346: two wasm runners

### Cause

One wasm test target mixed cases that need different runners. `sse.rs` and
`sse_wake.rs` use `web_sys::window()`; `body_stream.rs` reads
`globalThis.__FWT_BASE_URL__`, which only the Deno runner sets. The runner
could not select one target, so the suite never ran as one unit.

### Fix

`0021b8abd`:

- `wasm-testbed` takes `--test <target>` on `test bindgen-web|bindgen-deno` and
  on `bindgen`. `build::run_with_tests` passes `cargo build --test <target>`
  and selects that target's wasm artifact.
- `foundation_netio` has two targets: `wasm_browser` (sse, sse_wake,
  sse_provider, websocket, exchange_client, http_exchange_task) and
  `wasm_deno` (body_stream). `tests/wasm/mod.rs` is gone.
- The daily CI runs both targets on Linux and macOS. The `sse_coverage` filter
  is gone.
- The testbed honours `CARGO_TARGET_DIR`, so a machine with one central build
  directory does not grow a second target.

### Evidence

- Deno target: `test result: ok. 6 passed` under the Deno echo server.
- Browser target: `test result: ok. 11 passed` in headless Chromium,
  including the three provider SSE cases the old filter held out.
- `cargo check -p foundation_testbed --features wasm`, the wasm32 check of the
  two netio test targets, and `cargo check -p foundation_ci` pass.

## #1349: the macOS bindgen-web SSE run

### Cause

The `foundation_ci` macOS branch ran only `browser_cases`, and the macOS job
did not install the wasm-bindgen CLI the bindgen runner needs.

### Fix

``92f1f0f8b`` adds the same `bindgen-web` netio SSE run to the macOS branch and
a macOS job step that installs the pinned wasm-bindgen CLI and Deno and adds
both to `PATH`, when the shard contains `wasm-tests`.

### Evidence

CI configuration only; it cannot run on this machine. `cargo check -p
foundation_ci` passes and the workflow YAML parses. The Linux run of the same
filtered command is green today.

## #1373: the wasm metadata lookup

Fixed in `65859b139`, as the issue prescribes: `model_info::parse` reads the
async body (`into_async_parts`, `collect_string_async`,
`collect_bytes_bounded`), `spawn_lookup` is one implementation for every
target, and the wasm no-op is gone.

Evidence: the wasm32 check of `foundation_ai` passes with no new warning, and
the native `model_info_tests` proves the lookup parses a delayed body while its
polls park.

## #1375: DataBytesIterator absorbs retries

### Cause

`DataBytesIterator` looped on `Data::Retry`, and the `SendSafeBody` to
`SimpleBody` conversion used it. A wasm body reports a retry until the event
loop runs, so one poll could never return.

### Fix

``9aafd0c29`` adds `DataBytesUntilBlock`/`DataBytesError`, which report a retry
at once. `DataBytesIterator` and `IntoDataBytes` are deprecated with a pointer
to the safe type. The `SimpleBody` conversion and the testbed wasm server use
the new type.

### Evidence

`data_bytes_until_block_reports_retry_without_polling_again` (foundation_core)
and `simple_body_conversion_reports_a_retry_without_looping` (foundation_netio)
pass; the netio wasm32 check passes.

## #1399: the discovery test and the ambient cargo configuration

### Cause

The child ran `env!("CARGO")`, which can resolve `rustc` from `PATH`; the
workspace `CARGO_PROFILE_DEV_CODEGEN_BACKEND=cranelift` then passed `-Z
codegen-backend` to a stable `rustc`.

### Fix

``fd2eb35`` runs the child through the rustup proxy and removes the
`CARGO_UNSTABLE_*` and `CARGO_PROFILE_*_CODEGEN_BACKEND` variables from it.

### Evidence

Red: `error: the option 'Z' is only accepted on the nightly compiler` and
`error: 1 nightly option were parsed`. Green: the discovery test passes
(`1 passed`).

## Finish

Do not open a pull request for this workstream; the coordinator asked for a report instead. The
branch `fix/ws-wasm` is pushed with each fix.
