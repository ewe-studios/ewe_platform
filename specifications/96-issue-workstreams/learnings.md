# Specification 96 learnings

## Set 2: wasm, HTTP and valtron

### #699: the task runner

The repair is smaller than the report suggests. The public macro import is
`futures_util::select_biased`; the private module path
`futures_util::future::select_biased` does not exist. The standard child
identifier is a number, so `pid()` returns `Option<u32>` and maps
`Child::id`.

The exit status arrives on one channel. The cleanup path must drain the pipes
first, then read that single status; a second read reports a false cleanup
failure. The `ChildOwner` value keeps the termination authority and releases
it only after the last possible group signal. A dropped run future therefore
terminates a silent child.

On macOS, a signal to a process group whose leader has exited returns
`EPERM`. The group identifier must stay reserved (`WNOWAIT`) until the owner
decides, and the leader state plus the real group membership decide whether
the case is safe to accept.

### #1084: the logger

The parsed request target keeps its query string. The separate query field
was gated by `include_query`, but the method and path line used the whole
target. Split the query off at the one place that formats the target. Test the
secret as a value, not only the `?` marker.

### #1199: the slow poll

The root cause is a loop that does not park. The synchronous body collector
walked a `Data::Retry` item with an empty arm. On a nonblocking response
socket the item repeats until bytes arrive, so one task poll holds a worker
for the whole body transfer. The same loop burned the wasm Worker central
processing unit (CPU) budget (#1357).

Two fixes are needed:

1. The collector now returns a typed would-block result on the first retry
   (`9d9f70482`, `4365225c0`).
2. The provider metadata lookup reads its body with the asynchronous collector
   (`collect_string_async`, `collect_bytes_bounded`). The lookup runs as a
   valtron task, so the poll parks and the worker is free. The same change
   allows the wasm lookup task to run again.

Do not raise a timeout. Measure the longest single poll of the lookup future;
a parked poll is milliseconds, a blocking poll is the body delay. On the old
code the red run measured 995.5 ms and the watchdog warned at 1,000,400
microseconds; on the fixed code the same test parses a one-second body with
every poll under 500 ms.

The group passes 20 of 20 runs. A loaded host can still push a blocking
socket poll just past the 100 ms warning line: one run logged 101.3 ms under
host load 845. That is the blocking response-head read, not the removed spin,
and it is filed as #1392.

### Keep the assertion on the logger's own target

The request builder traces the full target at TRACE (`.url_with_query`).
`tracing-test` with `no-env-filter` captures every crate, so a test that
searches all lines for the secret fails on that dependency line. Filter by
the logger target and file the builder leak separately (#1390).

### Test modules that link into two binaries

`tests/providers/mod.rs` is both the `provider_tests` root and a module of
`foundation_ai_tests`. The same fault-injection tests are named
`provider_fault_injection_tests::…` in the first binary and
`providers::provider_fault_injection_tests::…` in the second. The issue's
filter names the second form.

### Trace lines must take the path, not the target

The query is part of the request target. Two places traced the target: the URL
builder and the native connection. A redaction at the logger alone leaves both.
Add one `SimpleUrl::path()` and use it at every trace that names the target.
Trace the query *keys* when the keys help; never the values (#1390).

### A host signal needs every registration

`OnceLock` is the wrong shape for a signal bridge that outlives one run. Keep a
list of live cancellations and remove an entry with a guard when its run ends.
Test with two concurrent runs: the first-only behavior is invisible with one
(#1391).

### A task poll may not wait for its child

The request task pulled its child with the blocking recv iterator. A 10 ms
inline wait looks harmless on a quiet host, but the operating system can
stretch it past the 100 ms slow-poll line, and the worker is held for the
whole wait. `try_next` answers an empty child queue at once and the executor
parks the task. Measure the primitive with a 200 ms wait cycle: the old pull
waited 20 s in the test (100 spins), the new pull answers in microseconds
(#1392).

A response-head delay test alone does not catch this, because the head read
already parks and the blocking wait is in the parent's child pull. The
provider group's slow-poll count is the wider check: 3 of 20 runs warned
before, 0 of 20 after.

### A consumer guard must own the socket

Dropping a driven iterator does not stop the spawned task. Keep a guard with the
consumer that holds the cancel flag and the connection; shutting the socket
down ends the parked read at once. Setting the flag alone leaves a TLS reader
parked until the next server write (#1345).

### Test children need the repository toolchain

`env!("CARGO")` may be the toolchain binary, which resolves `rustc` from `PATH`.
Run a child build through the rustup proxy and drop the parent's
`CARGO_PROFILE_*_CODEGEN_BACKEND` and `CARGO_UNSTABLE_*` variables; otherwise a
stable `rustc` receives `-Z codegen-backend` (#1399).

### Give the wasm runner a target selector, not a filter

`wasm-testbed` collected every wasm test artifact and refused two
(`AmbiguousTestArtifact`). A case filter hid the second runner instead of
splitting it. `--test <target>` makes the build pass `cargo build --test
<target>` and pick that artifact, so a crate can keep a browser target and a
Deno target side by side. Each target states its own
`wasm_bindgen_test_configure!`, and the CI runs each with its own runner
(#1346).

Run the child builds through `CARGO_TARGET_DIR` when it is set: the testbed
passed its own `--target-dir` before, which created a second target tree on a
machine with one central build directory.
