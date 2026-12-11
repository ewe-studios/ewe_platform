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

## Set 3: agent RPC and native

## Build and test environment

- The CI container `ewestudios/ewe-platform-ci:linux-amd64-musl` runs under
  emulation on an arm64 Mac. `PTRACE_GETREGS` returns `EIO` there. Every ptrace
  spawn test then fails with the same symptom as issue #829: the tracer stops,
  the child runs on untraced and the notification pipe closes. Use the
  "Diagnose one test" workflow for a native amd64 Linux kernel.
- The container starts again for each `docker run`. Mount a persistent
  `CARGO_HOME` at `/opt/rust/cargo` and a target directory, or each run
  downloads the registry index again.

## Compiler and macro behaviour

- `#[tracing::instrument]` fails on a method that returns a boxed future with an
  elided lifetime when the future also borrows the arguments. The macro ties the
  return lifetime to `&self`. On the pinned `nightly-2026-09-20` this is a hard
  error (13 of them in `durable_file.rs`).
- Naming the lifetimes does not fix it: the impl then contradicts the trait's
  elided signature (`E0803`).
- The working form creates the span by hand, enters it for the synchronous work
  and attaches it to the returned future with `tracing::Instrument`.

## Context injection

- `Ctx::insert<T>` requires a sized `T`, so a trait object cannot be an entry.
  A host that injects a trait object wraps it in a named type. The archive uses
  `ArchiveSealer` for `Arc<dyn KeySealer>`.
- A side-effect source that a host has not configured must answer a typed error.
  The archive returns `AgentRpcError::ArchiveSealerMissing`; it never writes
  plain records.

## The traced-child race (#829)

- The whole `ptrace_vfs` suite failed at attempt 1 of 100 on native amd64 with
  `cat: /virtual/hello.txt: No such file or directory`. The tracer reported no
  error. The `openat` of the virtual path was passed through, so `cat` read the
  real filesystem. The mount table is constant; the tracee memory read that
  resolves the path is the only transient step. On a non-root host the memory
  read for a fork child is denied (issue #1393).
- The dup2 scenario failed when its `slot` fd reached 10 or more. Dash, the
  container's `/bin/sh`, parses `exec 27<file` as the command `27` and exits
  127. The test chose `slot = max(pipe fds) + 1`, and the parallel suite pushes
  the pipe fds above 9. The child then exits before its first redirection and
  the notification pipe closes: the reported symptom. Bash accepts multi-digit
  descriptors, so the scenario uses `/bin/bash`.
- Retry `process_vm_readv` and `process_vm_writev` on `EINTR`. For a stopped,
  attached tracee every other errno is a real failure.
- A tracer error must never leave the child running untraced. Keep a bounded
  trace of the last filesystem syscalls and the exec, fork, signal and exit
  events, and print it from the test on failure. The trace named the dash error
  in one run.

## Cargo target directories

- Cargo resolves `CARGO_TARGET_DIR` for each invocation. A task that runs Cargo
  in several directories must resolve the value once, against the package
  manifest, and pass the absolute path down.
- The compiler's JSON messages name each artifact. A consumer reads the path
  from the message instead of guessing `<target>/<triple>/<profile>/<name>`.
## Set 2: later findings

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

## Set 2: later findings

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

`wasm-testbed` collects every wasm test artifact and refuses two
(`AmbiguousTestArtifact`). A split into a browser target and a Deno target needs
a `--test` selector in the build and the bindgen CLI. Until then, record the
runner and tool each part needs instead of hiding one part behind a filter
(#1346).

## Set 2: runner split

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

## Set 1: a getter exception is a whole-isolate failure on wasm

`panic = "abort"` makes wasm-bindgen rethrow every JavaScript exception that
crosses an imported call as `Error("Critical error")`. workers-rs counts a wasm
failure as critical, replaces the module, and every object of the old module is
then stale. One throwing property read (`ctx.container`) therefore failed the
whole isolate, and the next calls threw "Cannot invoke closure from previous
WASM instance". Read a foreign getter through `js_sys::Reflect` when a throw is
possible; never let it cross into wasm.

A detached host future can also outlive the module. Register host work in the
request itself: a probe request for the create, a reaping pass on the request
and alarm for an exit, and a chunk touch for a stream. `waitUntil` owns the
promise but does not make its callbacks safe after a module replacement.

The local `wrangler dev` serves one container Durable Object per isolate (#1409).
A suite that creates several container DOs in one process passes only by
crashing the wasm module between them, which is not a fix. Run those tests
against a fresh Worker.

## Local macOS full run (2026-11-30)

- A container log line is not a readiness check. `wait_stdout = "Ready to
  accept connections"` does not prove that Docker published the host port.
  On macOS with OrbStack the port can refuse the next connection. Add
  `wait_port` and let the macro poll the published port within its existing
  timeout (#1451). Do not raise a timeout.
- Cargo releases the build-directory lock after the build phase. It then runs
  `rustdoc --test` with no lock, and rustdoc reads the `--extern` files under
  `target/uat/build/<crate>/<hash>/out/`. Cargo takes the build-directory lock
  exclusively for a build (fine-grained locking is not enabled by default in
  1.100). A build in another worktree therefore replaces those files while
  rustdoc reads them, and rustdoc answers `error[E0463]: can't find crate` for
  every replaced dependency. Every test target passes (#1452).
- The fix is in the runner, not the tests. The runner sets `RUSTDOC` to its own
  binary for the test step. For a doc-test, the wrapper takes a shared lock on
  the build directory and an exclusive lock on each build unit, then runs the
  real rustdoc. Cargo takes the build-directory lock exclusively, so a
  concurrent build waits; the unit locks also cover a host with fine-grained
  locking enabled. Try the locks without blocking and retry with a back-off,
  so a Cargo process that holds some locks cannot deadlock the wrapper. A
  shared build-directory lock lets two doc-tests run at once.
- Choose wrapper mode from the rustdoc arguments, not only from an environment
  variable. One local run lost the variable for the second doctest command, and
  the wrapper then ran its own command line. The arguments are stable, so they
  decide. When the variable is absent, the wrapper resolves rustdoc with
  `rustup which rustdoc`.
- Do not hide a Docker test behind a blanket `#[ignore]`. Check the daemon at
  run time and print the skip. The ignored Docker provider test passed as soon
  as it ran (#1454).
- Set `CARGO_PROFILE_UAT_DEBUG=0` and `CARGO_INCREMENTAL=0` for local runs,
  as the GitHub jobs do. The shared `uat` target holds debug artifacts for
  every profile tree, and the disk fills fast.

## Host checks for audit tests

The Unix-only test function and its import need the same platform condition.
A Docker daemon can answer on Windows while it can run only Windows images.
Check the engine operating system before the test tries to start the Linux emulator.

## Example target feature checks

Cargo checks example targets even when their optional APIs are off.
Declare the required features for each example that uses those APIs.

## Runner replacement during tests

Cargo can replace the CI runner executable when the runner starts its own package tests.
The documentation check needs the original runner path after Cargo finishes its build.
Keep the runner that starts these tests outside the build directory.

## Feature combination commands

Cargo Hack requires at least two alternatives for a group condition.
A requirement with one feature uses the same selection option as a normal Cargo build.

### Distinguish a Cargo workspace query from a build

- The workspace embed macro calls `cargo locate-project` under the documentation compiler.
- A process name alone cannot distinguish that query from a build. Check the first command argument.
- Preserve the build guard when process arguments are unavailable.

## Core examples and executor tests

A feature audit can enable the standard library without the Valtron executor.
Mark executor examples and tests with their required feature.
Keep the runtime-neutral durable protocol tests active in both modes.

## Audit task exposure

Task registration alone does not expose a public command.
The ConnectRPC fixtures need a native client in every host test configuration.
The fixture dependency enables that client without changing production features.

## Keep equivalent catalog assertions together

The catalog test exceeded its strict size check after it gained Python assets.
Check both archive arrays in their catalog order.
Keep explicit totals and all name and checksum assertions.
[Catalog test lint](https://github.com/ewe-studios/ewe_platform/issues/1809)

## The shared build path can change during a run

Cargo can replace a running executable in the shared target.
On Linux the old file then appears with a deleted path suffix.
A runner that uses that path as its rustdoc wrapper cannot start documentation tests.
Copy the running image into usual private scratch before starting Cargo.
Keep the copy until the last package check ends.
The documentation input locks and shared target continue to work as before.
[Runner executable defect](https://github.com/ewe-studios/ewe_platform/issues/1804)
