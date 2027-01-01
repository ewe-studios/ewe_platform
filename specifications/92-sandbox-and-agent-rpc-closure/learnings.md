# Spec 92 Learnings

## Why this spec exists (2026-11-27)

Specs 77 and 83 merged with three kinds of debt:

1. **Proof debt.** The real Cloudflare container path was red, and no live run had used the
   owner's account. The real AWS and GCP KMS paths had never run.
2. **Fidelity debt.** The DST harness used a scripted registry, so the production registry
   code was not under simulation.
3. **Small correctness debt.** Eleven findings stayed open because each feature could land
   without them.

This spec exists to pay those debts. A feature of this spec is done when its issues are
closed, not when its code compiles.

## Feature 00 tasks T5 and T6 (2026-11-28)

- **A skip can look like a pass.** The Vault test started a dev container, but a Vault dev
  server mounts no secrets engine. The key call returned 404, the test returned, and the run
  was green. The test now enables Transit, and the job fails when the output names a skip.
- **`up --wait` fails on a one-shot service.** The `vault-init` service exits 0 after it
  enables Transit, and compose treats the exited container as a failed service. The job now
  waits for `vault` only and runs `vault-init` with `run --rm`.
- **A test filter can match no case and still pass.** The `kms_tests` target root is
  `tests/kms/mod.rs`, so its cases are top-level modules. The filter `kms::kms_vault_transit`
  selected nothing; the filter `kms_vault_transit` selects the test. The job now also fails
  when the output does not name the case.
- **A wasm test build compiles every target of the crate.** `wasm-testbed ... bindgen-web`
  runs `cargo build --tests` for the package, so every native test target and
  dev-dependency must also build for wasm32. The native suites now declare
  `cfg(not(target_arch = "wasm32"))`, and their file-system and database dev-dependencies
  use the same cfg. `socket2` (through `foundation_testing`) was the first failure.
- **Cranelift cannot build wasm.** mise sets `CARGO_PROFILE_DEV_CODEGEN_BACKEND=cranelift`.
  A direct `cargo build --target wasm32-unknown-unknown` then fails with "Support for this
  target has not been implemented yet". Use `--profile uat`, or unset the variable; the
  wasm-testbed tool removes it for its nested build.

## Feature 02: sandbox follow-ups (2026-11-28)

- **A plain layer body hides the decode.** The layer stream test must serve a real gzip
  layer, so one test proves the stream bound and the gzip decode. A plain body tests only
  the download.
- **Two flattened generated structs shadow a field.** The Docker `HostConfig` is an `allOf`
  of `Resources` and the other fields, so the generated `HostConfig` already holds
  `Devices`. Flattening the generated `Resources` again wrote `Devices: null`. One generated
  struct is enough.
- **A missing child is not a transport error.** The nested watcher treated every `get`
  error as a stopped child. Only `NotFound` and `SandboxStopped` mean gone; a transport
  error is retried for the child's boot timeout. A nested stop must also respect the outer
  grace and kill a child that outlasts it.
- **A real socket needs the host clock.** The serve token tests ran a real server on a
  simulated clock that no thread advanced. They now use the host clock and close the client
  before shutdown. A 30 s watchdog exits the test binary, so a wedged stream fails the job
  in seconds instead of after the job timeout.
- **Two pools in one test process deadlock.** The slave tests started a second valtron
  pool and leaked its process-wide lifecycle guard. Every later `crate::pool::pool()` call
  then blocked on the gate, so the serve token tests and the new unpack test waited until
  the job was cancelled. The slave tests now use the one shared test pool with
  `block_on_future`, and the serve tests pass (issue #1104).
- **A test timeout hides the cause.** The first Linux run of the branch showed the compile
  error and then a hang. The hang was the leaked pool gate, not a slow test. A test that
  waits on a shared gate needs a report that names the gate, or the log shows only
  "running for over 60 seconds".
- **A plain root must not change the mode of a directory it did not make.** The slave
  tests used `/tmp` as the work directory. `mkdir_p` called `chmod` on it, and the runner
  user does not own `/tmp`, so `Prepare` failed with `EPERM` (os error 1) in 56 tests. The
  same call would have removed the sticky bit of `/tmp` for a root caller. `mkdir_p` now
  sets the mode only on the directory that it creates. The harness takes its work
  directory from `EWE_SANDBOX_WORK_ROOT`, then `RUNNER_TEMP`, then the system temporary
  directory, and makes a directory it owns (issue #1105).
- **A pipe write must park.** The unpack child writes to a pipe. A blocking `write_all`
  holds a valtron worker for the whole unpack. The fix uses `FdReadiness` and a readiness
  future, and reads the `ready` line the same way. The multi pool has at least two task
  workers, so a one-worker engine is not available; the test fills every task worker and
  shows that a queued task still runs.
- **A test that needs a registry should start one.** The differential listing never ran
  because no host set `EWE_TEST_REGISTRY`. It now starts a local `registry:2` and pushes
  Alpine. The BusyBox forms were checked on Alpine 3.22.
- **Bare links and empty assertions are pedantic lints.** The wasm clippy run catches
  lints that the host run does not, such as missing `# Errors`/`# Panics` sections and
  unchecked `Duration` subtraction. Run the crate's wasm feature sets before an override
  is removed.
- **The Firecracker network is a separate change.** The existing smoltcp data plane is
  Layer 3, and virtio-net is Layer 2. It needs a TAP device in a private namespace and a
  Linux host with KVM, so #1095 waits.

## The DST turn hang is a `Wait` re-drive (2026-11-27)

`Stream::Wait` is not `Pending`. It means "run the producer and check again". On a
multi-threaded pool another worker sends the wake. On the single-threaded simulation engine
nobody else runs, so a parked `Wait` never wakes. The layer was the stream-to-future
adapter, not the readiness harness: `sim_honours_depends_readiness` passed, and the control
test passed with a producer thread.

The fix is a signal, not a new engine. `drives_its_producer()` is `true` for a stream whose
`next()` runs the engine. The adapter re-polls such a stream with a bounded budget. A stream
that never makes progress still parks after it wakes itself. The wasm budget is 1, so the
adapter yields to the event loop at once.

Two traps:

1. A wrapper that forwards `wake`/`wake_send` but not `drives_its_producer` or
   `can_make_progress` hides the fix or the regression. Every forwarding combinator now
   forwards both.
2. A `Wait` does not always mean "run again". The single-threaded driver also returns `Wait`
   after it sleeps out its wait budget for a parked task. Re-driving that `Wait` 100 times
   cost 10 s and broke `depends_on_wake_signal_parks_then_resumes`. The driver now answers
   `can_make_progress()`, and the adapter re-drives only when the engine has runnable work.
3. `foundation_core`'s default and `multi` CI steps were already red (#1108, #1109): the
   `sim_tests` target imported a module gated on `testing`, and `SimRuntime::start` had no
   `# Panics` section. Run clippy on the crate you change, not only on your own targets.

## The create stream carries its engine wake (2026-11-28)

`CreateStream` boxes `Box<dyn Iterator<Item = Stream<...>> + Send>`. A trait object over
`WakeableStream` cannot keep the wake. `StreamIterator` is a supertrait with a blanket
implementation, so the projection through the wrapper does not resolve (E0284). The type
must name the concrete item type. `CreateSource` names
`Stream<SandboxResult<SandboxHandle>, CreateProgress>` once, and the boxed `SendWrapper<T>`
forwards `wake`, `wake_send`, `announce`, `drives_its_producer` and `can_make_progress`. On
wasm the wrapper needs no `Send` bound; on a native target it needs `T: Send`.

`StreamParkingFutureStream` treats `Stream::Pending` as a control state on a driving stream:
it re-drives and never yields the progress point. A create that feeds the raw `CreateStream`
straight into the adapter loses every progress event. A local `CreateSteps` adapter first
turns the progress point and the result into one step type, so the adapter surfaces both and
keeps the park on `Wait`. The stock `map_pending_and_done` combinator does this too, but its
non-`multi` form is not `Send`, so the wasm check rejects it. `CreateSteps` holds the
already-`Send` `CreateStream` directly.

A drop hook cancels the create. The guard ignores the drop after the create finishes, so a
consumed stream does not cancel its own sandbox.

## A `Drop` that blocks a pool worker deadlocks the pool (2026-11-28)

The KMS local test hang (#1169) looked like a stuck error-body read. A trace shows that the
`400` body read ends. The hang starts one step later, when the test cleans up its keys. The
old `KeyCleanup::drop` spawned a thread that ran `block_on_future`, then joined. The `Drop`
runs on the pool worker that polls the test future. The join blocked that poll. The nested
drive inside the cleanup could not schedule its request. The workers only parked and
unparked until the watchdog fired.

Two lessons:

1. Run cleanup in the async body, not in `Drop`. Await the work on the same future. Wrap the
   assertions in `catch_unwind` when a failed assertion must still clean up. A blocking wait
   in `Drop` runs on a pool worker. A worker that never returns from a poll stops the pool.
2. The error-body path was healthy. Read the trace before you change the layer that the
   symptom names. The `400` response had `Content-Length: 34` and `Connection: close`. The
   body reader returned all 34 bytes, then `None`.

## Feature 05: the auth layer moves above the RPC crate (2026-11-28)

- **An optional dependency still closes a package cycle.** Cargo rejects
  `foundation_gcp_kms -> foundation_auth -> foundation_connectrpc ->
  foundation_auth` even when the last edge is optional and its feature is off.
  The edge must be deleted, not disabled (#1107).
- **A feature that carries wasm glue pollutes every consumer.** The old `auth`
  feature sat in `rpc`, so every wasm build of `foundation_connectrpc` linked
  `foundation_auth` and its `wasm` feature. The auth code now lives in
  `foundation_connectrpc_auth`, so `rpc` has no `foundation_auth` dependency
  (#756).
- **A module move must move its tests.** The two suites moved with the file and
  changed only their import paths. The old `#![cfg(feature = "auth")]` gate went
  away: the new crate always compiles auth.
- **A moved module still names its old internals.** Every `crate::shared::...`
  path became `foundation_connectrpc::shared::...`. The connectrpc modules are
  public, so the new crate needs no new re-exports.
- **A nested workspace pins the old edge too.** `cargo metadata --locked` fails
  for every nested `Cargo.lock` that lists `foundation_auth` under
  `foundation_connectrpc`. Regenerate each lockfile after the manifest change.
- **A pipe hides the exit code of `cargo fmt --check`.** `cargo fmt ... | head`
  reports the exit code of `head`. Run the check without a pipe, or read zsh's
  `pipestatus`, or a formatting failure looks like a pass.
- **A shared dependency change must refresh every nested lock.** The spec 71
  merge changed the workspace dependencies and left 17 nested `Cargo.lock` files
  stale. `check-lockfiles` checks every tracked nested lock, so one workspace
  change can fail the gate repo-wide (#1239). Run the command before a merge,
  not only after a feature change.
- **A signature change must move every caller.** Master's `guarded_turn` lost
  the `env` argument, but `native_shutdown_tests` still passed it, so the
  `foundation_ai_agentrpc` test suite did not compile on master (#1236). A merge
  that changes a public function must run the crate's tests, not only the tests
  of the crate it adds.

## macOS refuses a timeout on a peer-closed socket (2026-11-28)

The focused local-server test failed before it reached the body read. The server wrote the
whole response and closed. macOS then answered `EINVAL` to `SO_RCVTIMEO` in
`Connection::set_read_timeout_as`, and `send_request::hand_off` turned that into a failed
request (#1172). The Unix-domain arm already mapped this error through
`unix_timeout_result`. The TCP and TLS arms did not.

Lesson: BSD sockets reject a socket option after the peer shuts the socket down, even when
the option cannot matter. Map `EINVAL` for every socket arm, not only the Unix-domain one.
The response bytes and EOF are already at hand, so the missing timeout changes nothing.


## A TAP device has one holder, so Firecracker cannot share it (2026-11-28)

The issue text for #1095 proposed a stack in the control plane on the TAP side and
Firecracker on the same TAP device. A Linux TAP device attaches to one descriptor. A
second `TUNSETIFF` without `IFF_MULTI_QUEUE` returns `EBUSY`. Multi-queue divides the
frames between queues, so it cannot give the same frame to both ends either.

The working design is a helper process in the namespace. `agent-fc-net` creates the
namespace and a persistent TAP device, then reads and writes the device frames with an
`AF_PACKET` socket. A packet socket does not hold the TAP device, so Firecracker can
open it. The helper copies frames to the control plane over a Unix datagram pair,
where the existing smoltcp Ethernet stack and its port relays run. The helper needs no
root: the new user namespace gives it `CAP_NET_ADMIN` and `CAP_NET_RAW`.

A second trap: Firecracker has no `--tap-device` argument. The interface is
`PUT /network-interfaces/{iface_id}` with `host_dev_name` and `guest_mac`. A failed
device attach is a missing configuration step, not a missing command-line flag.

A third trap: the guest kernel does not configure its own interface. The driver writes
`ewe.net=<address>/<prefix>,<gateway>` to the kernel command line, and the slave sets
the address, netmask, up flag and default route before it serves.

## The create burns the Durable Object CPU (2026-11-28)

The deployed Worker answered `starting` and then the Durable Object was reset
after 66.5 s. The limit is 60 s. A direct deployed `sandbox_worker` reproduced
it: `outcome=exceededCpu`, `cpuTime=62000`.

**The readiness wait is not the burn.** A fake container that answers
`NotListening` 40 times and then serves the slave (`tests/cloudflare/control.rs`)
shows 42 fetches (two per attempt, because the typed `Info` client retries one
transport error), 41 timer waits, 28 `CreateStream` pulls, 4 progress points
and 21 ms. Each retry parks on the injected timer.

**Two bridge bugs.** The stream-to-future bridges re-drove a driving stream on
`Wait` and, when the bounded budget was spent, registered the wake and still
called `cx.waker().wake_by_ref()`. A driving stream that yields `Ignore`
forever also kept the host inside one poll because `Ignore` reset the budget.
Both are fixed on `fix/create-cpu` with red/green tests.

**The remaining stall is a Durable Object storage write.** Console probes on a
preview Worker show that the create stops at
`storage put enter sandbox bytes=795` inside `DoRecordStore::put`, awaited from
the valtron create task. The same `Storage::put` from the Durable Object's own
coroutine (`sandbox_id`, `idle_deadline_ms`) completes. The storage `JsFuture`'s
waker never fires and no executor resume runs for the rest of the 60 s. #1283
records it.

**The demo cannot show the create.** Its `/api/sandboxes` forwards a bare JSON
body to the streaming `Create` procedure, so the server decodes `"spe` as a
frame length (`envelope length 577990757 exceeds read_max_bytes`). #1284.

**A live probe needs the right tail invocation.** `wrangler tail --name X` is
invalid in wrangler 4; the Worker is positional. The Durable Object's own
invocation appears as a second tail event with its `outcome`, `wallTime`,
`cpuTime` and its `console.log` lines.

## A demo command line has no shell (2026-11-28)

The sandbox `Exec` service takes an argument vector and runs no shell. The
Evidence panel therefore cannot run `cat /etc/os-release | head -3`. It runs
`head -n 3 /etc/os-release`, which shows the same three lines. A page command
that needs a pipeline must pass the pipeline as program arguments, or the
service must gain a shell mode. The demo does not want a shell mode.

## Worker headers carry the model metadata before the body (2026-11-28)

The demo page must show the model path, the service, the address and the
protocol above each answer. It must not guess them. The Worker sets them as
response headers on the streamed chat response. Headers arrive before the first
body byte, so the page builds the line while the answer streams. The same
values are JSON fields in `GET /api/sandboxes`, so a tab shows the line before
its first turn.

## `mise run deploy` ignores the preview name (2026-11-28)

The `deploy` task always uses `wrangler.toml`, whose names are the persistent
demo. A preview deploy must write its own config, as `test/live.sh` does.
Issue #1266 tracks the fix. A user who sets `EWE_DEMO_NAME` and runs
`mise run deploy` changes the public demo.

## The container-hosted agent-rpc path (deferred, 2026-11-28)

The owner discarded the deterministic echo server in the demo container. The
slave must not have a model mode. The right third model path is the agent-rpc
capability path. `foundation_ai_agentrpc` has `NativeHost`, `LocalCatalog`,
`ModelSource::Gguf` (in-process llama.cpp), `GetCapabilities` with
`ModelKind::{Api, Candle, Gguf}` and `Device::{Cpu, Gpu, Metal}`,
`CreateInstance` and `ChatStream`. `AgentContainer` and `AGENT_RPC_PORT`
already describe the container host. Issue #1276 tracks the work and lists the
four gaps:

1. No `serve` command starts `NativeHost` with a GGUF file. The `agent-rpc`
   binary only runs `keys`.
2. No container entrypoint starts that host beside `agent-slave`.
3. No Worker or Durable Object (DO) client carries `GetCapabilities`,
   `CreateInstance` and `ChatStream` through `ContainerService/Fetch`.
4. No container-network auth mode fits a Worker. `InsecurePlaintext` refuses a
   non-loopback bind, and certificate (mTLS) enrolment is not possible from a
   Worker `ContainerFetch`.

Do not build the GGUF image on this host. Kiri emulates linux/amd64 on two
virtual CPUs (vCPUs) and compiled 26 crates in 24 minutes. Build it on native
amd64 continuous integration (CI), or use a prebuilt image.

Do not pass `--target x86_64-unknown-linux-gnu` in the CI-image Docker builder.
It fails with "invalid metadata for crate std". The build without `--target`
proceeds.

Model research for when the path lands:

- Gemma 3 270M Instruct QAT `Q4_0`: 241,410,624 bytes, SHA-256
  `3626e245220ca4a1c5911eb4010b3ecb7bdbf5bc53c79403c21355354d1e2dc6`, under the
  Gemma Terms of Use.
- Apache-2.0 fallback: SmolLM2-360M-Instruct `Q4_K_M`, 270,590,880 bytes.
- Use the `standard-1` container class (4 GiB). The `basic` class (1 GiB) is
  too small.

A slave `--model` mode is the wrong design. `foundation_ai` owns models and
`foundation_ai_agentrpc` owns instances and turns.

## The nested stop hang was a fixture, not a lost wake (2026-11-29, #1281)

`control::nested::stop_parent_stops_children` hung in about 10 to 15 percent of
runs. A `sample` stack of a hung process showed the test thread parked in
`futures_executor` `block_on`, every `valtron-worker` idle, and no task queued.
That looked like a lost wake in the in-memory transport. A trace of the stop
ends the guess.

The test gave the two inner sandboxes one shared `ScriptedSlave`. A `Shutdown`
request names no sandbox, so the fixture exited the next queued substrate, in
call order. The two child stops run in parallel, so the call order need not
match the launch order: one sandbox's `Shutdown` exited the other sandbox's
substrate. The watcher of the second sandbox then failed its record, its stop
returned early and sent no `Shutdown`, and the first sandbox's substrate never
exited. The first sandbox waited on it, and the grace timer runs on the
simulated clock, which the test never advances. The hang needed no lost wake.

The fix gives each per-launch sandbox its own substrate, slave and endpoint
(`SimDriver::with_substrate_per_launch`), and a routed connector
(`in_memory_routed_connector`) sends each endpoint to that sandbox's slave. A
`Shutdown` now exits the sandbox that sent it. 300 of 300 runs of the single
test and 80 of 80 runs of the nested filter pass.

`nested_terminate_kills_after_the_outer_grace` failed for a second reason. Its
50 ms deadline is already due (the recording timer answers short waits at
once), but `select` polled the inner stop first, so a stop that answered in the
same poll won. `NestedHandle::terminate` now polls the deadline first: when the
grace has gone by, the kill is the safe answer, and the result is repeatable.
Both tests are unignored.

The `dual-container` probe also showed that `wrangler` 4.144.0 starts one
container per Durable Object and serves each over its own transmission control
protocol (TCP) port, locally and deployed. The second-container port theory in
issue #1221 is therefore wrong.

## The container supervisor (for review, 2026-11-28)

The finished specifications 78 and 82 hold the design. Specification 78 gives
the manifest `entries` with `probes`. Specification 82 runs an `ewe-registrar`
sidecar that runs startup, liveness and readiness probes.
`foundation_registrar` has `ManifestView` and `ProbeSpec`.

`agent-slave` does not use any of it. The sandbox image manifest has no
`entries` and no probes.

Proposed next step, for review only: one manifest shape for the image, and
`agent-slave` as the supervisor. It reuses the probe runner of
`foundation_registrar` and restarts a process when a probe fails. This is not
implemented now.

## The record write belongs at the host boundary (2026-11-28)

The probes of #1283 showed the last stall: the 795-byte record write, awaited
inside the create task. The same write from the Durable Object's own async
future settled. A valtron task parks on a queue wake. The workerd promise never
sends that wake. No wake experiment moved the stall, because the layer was
wrong.

The record write now sits at the host boundary. The create task queues a write
and returns at once. The host writes the queue on its own async task, before it
reports success. The seam is the `RecordWriter` trait in the shared layer, so
the create task never names a store, a key or the `worker` crate.

Two traps:

1. A native host has no foreign promise. It must keep the same observable
   result, so the default writer writes through the manager's own store. The
   create method flushes it at the end, and the streaming path keeps its direct
   write.
2. A failed flush must not resurrect a failed record on a later flush. The
   writer keeps the failed operation and its tail, as the feature requires, so
   the host also queues one removal after it removes the record. The next flush
   writes the failed operation and then removes it.

A fake wake must fire its callback. `StreamParkingFutureStream` returns
`Poll::Pending` when a `wake` answers `WakeResult::Successful`, and it assumes
the source fires the callback. A fake source that answers `Successful` and
drops the callback parks the test for ever. The adapter also rechecks the
stream once after a successful wake, so a ready source needs one wake for the
run, not one for each progress point (#1296).

The record seam is not the last foreign promise. On a deployed preview, the
host prepare wrote the record and the index entry, and the create task then
burned the DO CPU at its first slave call: `info()` from `await_slave`. The
probe before the call printed; the probe after it did not, and the exit, cancel
and timer probes never ran. The `ContainerPortTransport` request is a
JavaScript promise. From the host it works (a live `Exec` passes); from the
valtron create task it spins. The same seam that moved the record write must
move `Info` and `Prepare`: start them on the host and hand the result back
through a valtron-safe channel (#1301).

## The slave calls belong at the host boundary (2026-11-29)

The record write seam was not the last foreign promise. On a deployed preview,
the create task wrote no record and then burned the Durable Object (DO) central
processing unit (CPU) time at its first slave call. A temporary probe printed
`info call` and then stopped; the exit, cancel and timer probes never ran. The
create task awaited `SlaveClient::info` from inside valtron. That call becomes a
`ContainerPortTransport` request: `worker::Container::get_tcp_port` and `fetch`,
a JavaScript promise. The promise settles in the workerd event loop. A valtron
task parks on a queue wake that the promise never sends. The same `Exec` from
the host works, because the host coroutine drives its own promise.

**Dead ends.** A second transport that parks under valtron on wasm repeats the
wake-bridge problem of #1283. A fixed timeout hides the stall and adds a wrong
deadline. A sleep or a busy loop burns the same CPU and needs a limit that the
design does not have. Moving the typed `SlaveClient::info` call to the host is
also not enough: the live probe showed `port tcp ready 1024` and then 32 s of
CPU. The HTTP/1.1 client starts its exchange with `valtron::send(drive)`, so the
container fetch promise is still woken through a valtron task queue even when a
host coroutine awaits the client future.

**The landed seam.** The shared layer gains `SlaveProbe` and `SlaveCaller`, next
to `RecordWriter`. The create task calls `probe.info` or `probe.prepare` and
waits on a plain in-process cell. The host calls `take` while it drives the
create stream, runs the request through its `SlaveCaller` on the host coroutine,
and calls `complete`. `ControlService::create` selects between the stream read
and `probe.requested`, so it parks until the create task asks for a call and
then runs it. After an answer, the loop drives the stream again, so the task
reads the cell. No wake must cross from workerd into valtron: the host coroutine
that fills the cell also re-polls the stream.

**The direct caller.** `CloudflareHost` builds `DirectSlaveCaller`. It sends the
`Info` and `Prepare` messages as Connect JSON unary calls with
`ContainerApi::fetch` or `ServiceBinding::fetch`, and it awaits the JavaScript
promise directly on the host coroutine. It uses the generated request and answer
types. A fetch error becomes a retryable `unavailable` error, so the readiness
wait still retries a container that is not listening. The call deadline runs on
the injected host timer, not on a valtron timer. The create task carries the
slave endpoint in the `AwaitSlave` and `Prepare` states, so the caller knows
whether to use the container port or a service binding.

**A shared cell needs a reset.** A cancelled create can leave an answer that no
task reads. `create_on_host` calls `reset` before it builds the task. The probe
also keeps `inflight`, so a second poll of the same call does not ask again.

**What stays native.** `create_stream` and `create_ready` keep the direct slave
call. Only `create_on_host` carries a probe, so a native host keeps the same
observable result and no test needs the host loop to drive a call it does not
make.

**Live proof.** The preview Worker `ewe-sandbox-info-check` ran the fixed build.
One enveloped `Create` answered 200 in 1.65 s with `preparing`,
`substrate_started`, `slave_connected`, `slave_ready` and `created`. A later
`List` returned the sandbox `13a8ac3f4b19` in the `ready` state. The Worker log
held no `exceededCpu` event; the most CPU that the sandbox Durable Object used
in the window was 6 ms, against the 32,000 ms limit of the failed run. The
message reported the Linux kernel `6.18.64-cloudflare-microvm-2026.11.44`. The
sandboxes, the Worker and its container were then deleted, and
`wrangler containers list` held no matching entry.

**Remaining host awaits in the create task.** The readiness wait also awaits
`SubstrateHandle::exited`, which wraps `Container::wait_for_exit`. The failure
paths await `log_tail`, `kill` and `cleanup`. The boot deadline and the retry
back-off await the injected timer. Each is a host promise or a host timer on the
create task. The `Info` call blocked the live create first, and `Prepare` was
next; both now use the probe. The rest are #1308 (the exit wait), #1309 (the
failure-path cleanup) and #1310 (the Worker timer).

## The demo on the fixed create path (2026-11-29)

- **The Workers AI binding turns a JSON map into a JavaScript `Map`.**
  `worker::Ai::run` serializes its input with `serde_wasm_bindgen`. A
  `serde_json::Value` object becomes a `Map`, and the model schema reads a plain
  object, so it answers `5006: oneOf at '/' not met`. A typed struct serializes
  as an object. The current models also take a chat `messages` list, not the
  legacy `prompt` field.
- **A deprecated model pin is a live outage.** The catalog is the source of
  truth: `wrangler ai models` or the account `ai/models/search` call lists the
  models that still answer. A free OpenRouter model can be rate-limited upstream
  even when its list entry is present.
- **Every typed slave call parks under valtron on wasm, not only `Info`.** The
  create fix moved `Info` and `Prepare` to a direct fetch. A live `Exec` and
  `FileWrite` showed that the same promise wake is lost for the streaming and
  unary calls of the `SandboxService`. The host now runs `Exec`, `FileRead` and
  every unary file call with a direct `ContainerApi::fetch`, and parses the
  Connect frames itself. A `CallsFactory` seam wraps the record's typed client;
  it does not replace it, so a native host keeps its behavior.
- **`RecordState::calls` is not a general "use these calls" slot.** It marks a
  nested child (feature 11). Setting it for a normal sandbox made `stop_record`
  take the nested path and report `killed`. A separate `host_calls` field keeps
  the two meanings apart.
- **A Connect unary call takes a bare JSON body; a streaming call takes an
  envelope.** The demo's one `forward` helper framed every request. `Stop` and
  the file writes answered `json codec: decode failed`. The helper now frames
  only the server-streaming calls.
- **`wrangler tail --format json` did not show the Durable Object console
  lines.** The Worker request event `logs` array stayed empty while the DO was
  parked. A debug step that answered per stage isolated `open`, `restore` and
  dispatch faster than the tail did. Remove such a route after the diagnosis.
- **The idle stop and the container sleep race.** The sandbox idle timeout is
  600 s and the container `sleepAfter` is about 10 minutes. When the container
  sleeps first, `attach` returns `None`, the restore removes a `Ready` record,
  and the index entry disappears on the next scoped call.

## The idle stop, the model path and the third button (2026-11-29)

- **The container sleep has no knob in this stack.** `worker` 0.8.7 exposes only
  `entrypoint`, `enableInternet` and `env` in `ContainerStartupOptions`, and the
  wrangler 4.144 schema has no `sleepAfter`. A proof cannot shorten the sleep.
  Restart-on-attach is the fix that does not depend on the sleep value.
- **A `Ready` record is the truth.** When the DO evicts and the container has
  slept, `attach` must start the container again; deleting the record makes a
  live sandbox vanish and removes its index entry on the next scoped call.
  `restore_ready` must retry `Info` until the slave listens, because a restart
  is not ready in the first call.
- **A model-only chat does not touch the sandbox DO.** The tab chat reached the
  model path and nothing else, so the idle alarm stopped the sandbox while the
  page still showed it. A `Get` before the turn moves the idle deadline; a page
  refresh after the turn removes a stopped tab.
- **Index parity is not storage.** The model path followed the list position,
  so a destroy moved a tab to the other path. A `labels` map on the spec, copied
  into the index entry, stores the choice. The list and the tab read the same
  value after any reorder.
- **A disabled button still needs its code path.** The container model button
  stays in the page with a note that names #1276; the handler is absent until
  that path exists, so a click cannot create a sandbox with no model.
## The wasm SSE promise belongs to the iterator (2026-11-29)

- **A detached task owns the promise waker.** `spawn_local` gives the JavaScript
  promise a waker for the spawned task. A valtron task that parks on the
  iterator registers a different wake callback. On workerd the promise wake can
  stop at the detached task, so the parked task never runs and the turn burns
  its CPU budget (#1327). Poll the future in the iterator. Forward the promise
  wake to the `WakeRegistry` that holds the valtron wake callback.
- **One helper serves both host awaits.** The fetch head and the body read loop
  have the same shape. `InlineHostFuture` covers both, so the fix does not
  duplicate the read loop. `WasmByteStream` and `WasmSseIterator` share one
  body read loop.
- **An inline reader must stay cancelable.** The reader now lives in a shared
  `Rc<RefCell<Option<ReadableStreamDefaultReader>>>`. The read loop borrows it
  only to call `read()`, then releases the borrow before the await, so `Drop`
  can take it and call `cancel()`. Without that, a dropped body would not stop
  its source.
- **Register-then-check needs a settled flag.** The promise can settle between
  `next()` returning `Wait` and `wake` registering. The waker stores a settled
  flag, and `register` fires the registry at once when the flag is set.
- **The fix does not change the wait.** There is no busy loop, no fixed sleep
  and no shorter timeout. Only the owner of the promise waker changes.
- **A native-only test file breaks the wasm `--tests` build.** The
  `foundation_netio` wasm suite built `tests/raw_stream_shutdown.rs` and
  `tests/read_wake_source_tests.rs`, which use `std::net` and `RawStream`, so
  the suite never ran. A `#![cfg(not(target_arch = "wasm32"))]` gate fixes it
  (#1344).

## The native SSE consumer needed the same failures as wasm (2026-11-29)

- **A non-200 status was a silent end.** The native SSE task closed with
  `ConnectionError`, and the reconnect loop retried a `429` five times. It now
  returns `Pending(Failed)` once and stops. The provider maps it to one
  `TurnFailed`.
- **The SSE body ignored the client caps.** `ClientConfig::frame_limits` and
  `ClientConfig::max_body_size` never reached the SSE task, and the SSE
  extractor ignored `max_body_size`. Both now apply. A test that sets a cap sees
  a typed `EventSourceFailure`.
- **Only a configured cap adds the counting reader.** A second buffered layer
  on the uncapped path would absorb a reset that arrives with the last data
  bytes (#1252). The uncapped path keeps the direct transport chain.
- **A cancelled native consumer keeps the socket.** Dropping the iterator drops
  the handle, but the spawned task keeps the connection until the stream ends.
  The wasm reader cancels its JS stream on drop; the native path needs the same
  (#1345).
- **The netio wasm suite has two runners.** `tests/wasm/sse.rs` uses
  `web_sys::window`, which is browser only. `tests/wasm/body_stream.rs` needs
  the Deno runner's echo server. No single runner runs both (#1346). The host
  SSE wake case uses the browser runner and a filter.
- **The InlineHostFuture waker fires a private registry.** A host-timer test and
  a valtron-task consumer prove that a parked consumer never wakes: the promise
  waker fires the registry that `InlineHostFuture::new` made, while the consumer
  registered on the iterator's registry (#1358). The read loop runs only when
  polled, so no chunk is pushed and nothing fires the consumer's registry.
- **The host path hides the bug.** A host loop that re-polls on `Wait` reads
  every frame. Only a parked consumer exposes the empty-registry wake: the
  `wasm_bindgen_test` wait, or a valtron task that parks with `park_on`.
- **A hanging wasm test has no stack.** `bindgen-web` reports "test did not
  produce results within 30s". Bound every wait loop and race the parked task
  against a host timer so the failure names the cause.
- **A synchronous body collector spins on wasm and hides every other bug.**
  `collect_strings_from_send_safe` reads a wasm body with `DataBytesIterator`,
  which loops at once on `Data::Retry`. The body is a `WasmByteStream` that the
  JavaScript event loop fills, so one poll never returns. The first live hit was
  the optional model metadata lookup that `get_model` spawns: the executor
  stuck inside that task's `iter.next()` and burned the CPU budget before the
  SSE resume path could run (#1350, #1327). Dead end: tracing the fetch
  promise, `request_resume` and `parked_on_readiness_only` found nothing wrong
  on the SSE path, because the run never reached it. The `do_work start` with
  no `do_work end` in the logs named the spinning task.
- **An optional lookup must not run a blocking collector on wasm.** The fix
  skips `spawn_lookup` on wasm and keeps the placeholder metadata. The general
  synchronous collector spin is still open (#1357). The restoration plan is to
  attach the `WasmByteStream` wake source to the response, read the body with
  `collect_string_async`, and delete the wasm no-op.
- **`SimpleResponse::new` drops the read wake source.** `response_from_web`
  builds every wasm response with `SimpleResponse::new`, so `into_async_parts`
  produces an `AsyncSendSafeBody` with no source. Without a source that stream
  self-wakes, which is another busy loop. Attach the source before any async
  collector is used (#1357).
- **A blocking queue wait is wrong on wasm.** `DrivenStreamIterator::next`
  fell through to `NotifyQueueStreamIterator::next`, a timed `CondVar` wait.
  The only thread then cannot turn the event loop, and workerd can keep the
  host clock fixed for the whole microtask, so the wait never ends. The driver
  now reports `Wait` and lets the async consumer park. Test:
  `driven_stream_reports_wait_instead_of_blocking`.
- **A test mock must survive the consumer dropping the stream.** The SSE mock
  called `controller.close()` from a timer. The consumer drops the reader
  first, and a close on a cancelled controller throws. The uncaught error
  stopped Deno before the test summary, so the run looked like a hang. Guard
  `enqueue` and `close` in every stream mock.
- **A `WakeableStream` wrapper must forward the driving-stream flags.** A
  wrapper that forwards `wake` but not `drives_its_producer`,
  `can_make_progress` and `announce` hides the inline fetch and read loop. The
  parking adapter then treats the stream as passive and parks instead of
  re-driving it before it parks. `LazySseIterator`, `WasmSseIterator` and
  `OpenAIStream` now forward all four.
- **The typed client replaces the direct callers.** A container fetch promise
  now wakes the parked valtron task, so `SlaveClient` over
  `ContainerPortTransport` carries every slave call. The transport's
  `request_streaming = false` makes the generated client refuse a
  client-streaming call before the fetch.
**The owner rejected this proposal on 2026-11-28.** `agent-slave` stays a program
runner. The registrar supervises the declared services (feature 09).

## The plan of 2026-11-28: names, layering and supervision

The owner approved three changes on 2026-11-28. Features 08 and 09 carry them.

**The rename.** The names now say what each program does:

| Name before | Name after |
|---|---|
| crate `foundation_agent_rpc` | crate `foundation_ai_agentrpc` |
| binary `agent-rpc` | binary `ai_agentrpc` |
| crate `foundation_agent_rpc_dst` | crate `foundation_ai_agentrpc_dst` |

The three programs have three separate jobs:

- `agent-sandbox` is the sandbox master (`SandboxService`).
- `agent-slave` runs inside one sandbox (`SlaveService`). It runs programs on request. It is
  not a supervisor and it knows no models.
- `foundation_ai_agentrpc` (`ai_agentrpc`) is the model and agent server. It serves instances,
  turns and `GetCapabilities`. It is the only crate that wraps `foundation_ai`.

**D16 is superseded.** The useful part stays: a model runtime may be a Durable Object (DO).
The wrong part goes: that DO is not a sandbox, and a turn does not travel on `exec`. The
model code leaves `foundation_sandbox`: `ModelSlave`, `ModelBackend`, `ModelClient`,
`open_router_delta` and `ModelSecrets`. The DO class hosts the agent-rpc service instead. The
capability channel is `GetCapabilities`, and `SlaveInfo` gains no model field.

**The registrar supervises.** Manifest version 2 adds a `services` list with endpoints and
startup, readiness and liveness probes. The registrar starts each service, probes it, keeps
it alive with exponential backoff and stops it in reverse order. This resolves the open
question of spec 82 feature 01.

Completed specs 78 and 82 keep their original names and text. Their `requirements.md` ends
with a dated addendum that points here.


## A binding input stays a typed struct (#1359, 2026-11-29)

`worker::Ai::run` serializes its input with `serde_wasm_bindgen`. A
`serde_json::Value` map becomes a JavaScript `Map`. The model schema reads a
plain object, so it refuses the `Map` with a `oneOf` error. A typed struct
becomes an object. The trait therefore takes `AiBindingInput`, not
`serde_json::Value`.

A model stream over a host promise must own the promise and expose a wake.
`execute(from_future(future))` returns a `DrivenStreamIterator`. Its `next()`
drives the future and its `wake` reaches the same consumer. A detached
`spawn_local` task keeps the promise waker, so the parked consumer never wakes.
## The no-substrate record (2026-11-29)

- **A sandbox can have a record and no substrate.** `SubstrateKind::None` and
  `DriverId::None` let the control plane write a `Ready` record without a
  driver, a launch or a slave. The `MissingCalls` seam is the right place for
  the typed `NoContainer` error, so `exec`, `file` and evidence agree.
- **The restore must branch before the driver lookup.** A `None` record has no
  driver to attach. The branch runs after the expiry check so a `Ready` record
  is rebuilt and an expired one is removed.
- **The host path writes the record.** `create_on_host` calls `create_none` on
  the host coroutine, where the DO storage promise settles. The stream then
  carries the ready handle. A valtron task would park on that promise again.
- **The Worker-only row needs more than a record.** The host must run the agent
  service in the Worker, and the same-isolate caller needs a path into it. The
  HTTP host's auth interceptors stop a local call; a principal-injected local
  dispatch is the missing seam.
## A binding input stays a typed struct (#1359, 2026-11-29)

`worker::Ai::run` serializes its input with `serde_wasm_bindgen`. A
`serde_json::Value` map becomes a JavaScript `Map`. The model schema reads a
plain object, so it refuses the `Map` with a `oneOf` error. A typed struct
becomes an object. The trait therefore takes `AiBindingInput`, not
`serde_json::Value`.

A model stream over a host promise must own the promise and expose a wake.
`execute(from_future(future))` returns a `DrivenStreamIterator`. Its `next()`
drives the future and its `wake` reaches the same consumer. A detached
`spawn_local` task keeps the promise waker, so the parked consumer never wakes.

## The local dispatch, the DO agent route and the Worker-local substrate (2026-11-29)

- **A checked identity beats a header.** The `ClientAuthInterceptor` now keeps
  an `AuthInfo` that the request already holds. A local caller builds the
  `Principal` itself and puts it into the request, so no header carries an
  identity. The HTTP bridge copies only the body and the connection facts, so
  an external request can never reach that branch.
- **The external providers stay strict.** `SignedSecretAuth` and `CfMtlsAuth`
  never read `EWE-FORWARDED-PRINCIPAL`, so an external request with a forged
  forwarded header has no credential and the call fails `Unauthenticated`. The
  test proves both paths behind the real interceptor.
- **The path list belongs to the core.** The Worker-only `host::worker` module
  owned `SERVICE_PATHS`. A sandbox Durable Object that is not the Worker host
  cannot name it, so the list and `is_agent_path` moved to `core::paths`. The
  Worker module re-exports the list, so no caller changes.
- **The Durable Object state is not `Clone`.** `SandboxDo` and
  `AgentInstanceObject` need the same state. The agent object owns it and
  exposes `state()`, and the sandbox control plane borrows it. Cloning the
  state is not possible.
- **The router reads the request URL as a Connect path.** A request built with
  an absolute URL misses every route and answers 404. The test builds the
  request with `with_plain_url`, as the Cloudflare bridge does (issue #988).
- **The Worker-local store is per manager.** `SandboxManager::worker_local`
  owns a `MemoryRecordStore`, so a restart or a new isolate loses every record.
  The library says so, and the test asserts the loss instead of hiding it.
- **The agent turn needs the isolate executor.** `SandboxDo::new` calls the
  sandbox `ctx()` before it builds the agent object, so the single-threaded
  valtron pool is ready when a turn runs. The call is idempotent on wasm.

## The six-row deployment matrix (2026-11-29)

- **Two hosts built two catalogs.** `WorkerHost::new_orchestrator` used the
  entry `build_catalog`; `AgentInstanceObject` built a `RemoteCatalog` itself.
  The binding model appeared in the Worker host and not in the DO host. One
  shared `build_catalog` gives both hosts the same catalog.
- **The binding model is a catalog wrapper.** The `BindingAiProvider` needs a
  `ProviderRouter` and a `ModelHandle`. `RoutableProviderBox` +
  `ProviderRouter::single` + `ModelHandle::from_router` make the handle without
  a Worker type in the core.
- **A Worker-local record needs the shared index.** The isolate manager record
  is invisible to the next request if it lands in another isolate. The index
  entry is the durable part; the manager record keeps the in-isolate get and
  command proof. The typed `NoContainer` answer comes from the manager when the
  request lands in the same isolate and from the API deployment check otherwise.
- **A silent create hides the cause.** `run_chat` first ignored the DO
  `CreateInstance` error; the chat then failed with `instance not found`. The
  create error and the chat error now both reach the page.
- **A container start can fail once.** `the substrate exited during the start`
  is transient. The live script retries the row once.

## The text delivery of a row (2026-11-29)

- **A snapshot is provider data, not a client shape.** Some HTTP providers
  re-send the text so far; local backends send new text. The library owns the
  rule that turns both into one shape, and the client chooses the shape.
- **Complete needs event boundaries.** A raw byte stream cannot carry them:
  the network may join or split events. A Complete row sends one JSON line per
  turn event, so the page can replace on each event.
- **Store the shape with the instance.** The create call sends it, the
  registry keeps it, and `ChatStream` uses it for every turn. The unary `Chat`
  reads deltas, because it collects the answer itself.
- **Name the instance with the shape in the demo.** An existing instance keeps
  its stored shape, so a mode change must create a new instance; the demo uses
  `<sandbox>-<shape>`.
- **The page reads the shape from the row.** The header and the tab metadata
  carry it. The page never hard-codes append or replace.
- **The DO SQL table needs a migration.** `CREATE TABLE IF NOT EXISTS` does not
  add a column to an existing table; a best-effort `ALTER TABLE ... ADD COLUMN`
  gives an older table the Delta default.
- **The framing header is part of the contract.** A Complete row sends one JSON
  line per event. The row chat route must send `x-ewe-text-framing: json-lines`
  with the delivery header. Without it, the page reads the JSON text as the
  answer. The live proof found the missing header on the row route; both the
  row route and the direct DO route set it now.
- **A Worker-only provider must not compile in the native no-thread build.**
  The `AI` binding provider drives a `worker::Ai` future on the valtron pool.
  On native without `multi`, the driven iterator holds a `WakeRegistry` that
  is not `Sync`, so a `Send` stream fails. The provider is wasm-only in
  practice and native tests use `multi`, so the gate is
  `any(feature = "multi", target_family = "wasm")`.

## The master sweep finds two netio regressions (2026-11-30)

- **A cap layer above the transport can swallow a reset.** The
  `max_body_size` cap wrapped the SSE transport in a second
  `SharedByteBufferStream`. The inner `read_size` then filled the outer
  buffer, read one reset past the last data byte, and dropped the error
  because data was available. The next read looked like a clean end of
  stream, so the reconnecting task did not retry (#1413). The iterator
  now counts the parsed bytes, so the transport stream passes straight to
  the parser.
- **A global tracing dispatcher races a parallel test.** The URL trace
  test installed a global default subscriber. A parallel test could set
  one first, and the install then aborted before the redaction check
  (#1414). A scoped `tracing::subscriber::with_default` subscriber with
  an in-memory sink removes the shared state.
- **Doc tests fail on the pinned macOS toolchain.** Every package test
  command ends with E0463 from the doc-test process, while the
  integration tests pass. The cause is the pinned toolchain's split
  metadata, not the crate. This is open issue #1394 (low). It is not
  specific to the spec 92 crates.
- **The dev profile on Cranelift cannot build wasm.** A local `cargo build --target
  wasm32-unknown-unknown` in the examples fails with "Support for this target has not been
  implemented yet". The mise shell sets `CARGO_PROFILE_DEV_CODEGEN_BACKEND=cranelift`, and
  Cranelift has no wasm backend. `cargo check` still passes because it emits metadata only.
  The example build with `CARGO_PROFILE_DEV_CODEGEN_BACKEND=llvm` passes.
- **A driver that resets its substrate needs a shutdown exit for each stop.**
  The images harness builds `SimDriver::with_fresh_substrate` and registers one
  `with_shutdown_exit(driver.substrate())`. The driver reuses one substrate and
  resets it at each launch. The first stop popped the one queued exit. The
  second stop found no exit, and the grace timer ran on the frozen simulated
  clock, so the stop never returned. A test with two imports then hung with all
  valtron workers parked (#1426). A slave used with a reused substrate registers
  a repeating exit with `with_repeating_shutdown_exit`. A test that hangs on a
  simulated clock gives no error stack; compare the test thread walk with the
  parked workers and check which `await` has no wake.
- **A one-import test can pass while a two-import test hangs.** The leak or the
  missing signal often needs a second cycle. The shared-layer test, the blob
  cache tests and the one-import test prove this: only the tests with two
  imports hung.

## One signer, one provider crate per cloud (2026-12-01)

- **A second signer is a second defect.** `foundation_auth` and the AWS
  deployment provider each built the canonical request and the `SigV4` key
  chain. `foundation_infracore::signer::SigV4` now holds the one definition. It
  takes the service, region, host, method, path, query, headers, body and
  timestamp, and returns the `Authorization` header and the signed date. The
  `get-vanilla` vector of the AWS documentation and a KMS-shaped vector lock it.
- **A central crate that names a cloud is not central.** `foundation_deployment`
  keeps the `Deployable` trait, the state store and the shared KMS types. The
  providers live in `foundation_deployment_aws` and `foundation_deployment_gcp`.
  A consumer depends on the platform crate, and the platform crate depends on
  the central one.

- **A test that starts its own emulator hides a deployment gap.** The old moto
  test read `AWS_ENDPOINT_URL_KMS`, and the workflow started the container. The
  new provider starts the service, makes the keys and removes them, so the test
  only proves the backend.
- **Two localgcp instances cannot run in one test binary.** localgcp binds fixed
  ports for its other services (4443, 8085, 8088, 8090, 8092, 8093) and takes
  only the KMS port as an option. The GCP emulator scenarios therefore run in
  one test, and the provider takes a free KMS port.
- **The credentials of the KMS backends came from global variables.** The
  provider returns typed credentials, and the new `with_credentials` and
  `with_token` builders pass them without touching the process environment.
- **A live test needs an explicit cleanup path.** A failed assertion must not
  leave keys in the account. The live tests catch the panic, destroy the
  deployment, then resume the panic.
- **The shared Cargo target serialises every worker.** A queued build waited
  more than fifteen minutes for `foundation_sandbox` to finish. The one-target
  rule is still correct; measure a red/green cycle with the lock in mind.
- **A killed child that is not reaped still answers `kill -0`.** The GCP emulator teardown
  waited 60 s and then reported "the localgcp process did not stop". The provider had dropped
  the `Child`, so the killed localgcp stayed a zombie and `kill -0` kept succeeding. The
  provider now keeps the `Child` in a map and reaps it in `destroy`. A `Drop` on the last
  clone stops a process that a failed test left behind.

- **A new shared crate makes every nested lockfile stale.** Adding
  `foundation_infracore` to `foundation_auth` changed nine nested workspaces
  that depend on it. `check-lockfiles` stops at the first stale lock, so one
  failure hides the rest. Regenerate each one with `cargo metadata` in its
  directory, as `scripts/ci/sync_release_tree.py` does, then run the task again.
- **The pinned protoc checksum turns a corrupt download into a clear failure.**
  The `Durable conformance` job downloaded the pinned `protoc-36.2` zip and its
  sha256 did not match. The same step passed in `kms-gcp-local` in the same run,
  and a fresh local download matches the pin. The guard failed closed on a
  transient download; the step is unchanged.

## A parked adapter must not trust a wake that no event fires (2026-12-01)

- `DrivenStreamIterator::wake_send` reported `Successful` when it armed the
  output queue, the executor wake and the sleeper timer. Runnable engine work on
  the same thread is none of these events. The engine runs only inside
  `DrivenStreamIterator::next`. A parked consumer runs that work never, so on the
  single-threaded engine the task parks forever (#1475).
- The re-drive budget is not the fix. A spent budget parked the consumer on the
  same dead wake. #1287 correctly removed the self-wake for the queue case.
- The boundary now reports `NotSupported` when `single::has_runnable_work()` is
  true. The adapters already self-wake on `NotSupported`, so they re-poll and run
  the work. Every other state still arms a real event.
- Test shape: the simulation engine, a producer parked on a readiness, and a
  sibling task that stays runnable. A `Pending` with runnable work and no wake is
  the defect.
- **A published test vector in Rust source trips the hard-coded-secret scan.** The
  `get-vanilla` example key and the dummy moto credential are not secrets, but
  CodeQL reports them as hard-coded cryptographic values. Keep the values in
  `tests/fixtures/sigv4_vectors.txt` and read them with `include_str!`. The test
  stays deterministic, and the scan is quiet.
- **A stale pull request merge base hides failures that master already fixed.**
  The four Python CI tests and the `sandbox-e2e` Vault test failed on the PR
  merge ref because it was built on the old base. Both pass on current master.
  Merge master into the branch before you diagnose a failure as yours.
- **A test dev-dependency changes the build of every target in the crate.**
  `foundation_auth`'s KMS tests need `foundation_deployment_gcp`, which depends
  on `foundation_connectrpc`. Every job that builds a `foundation_auth` test,
  including the Vault Transit test of `sandbox-e2e`, now compiles the Durable
  Streams protos and needs protoc. Add the pinned protoc step to each such job.

## Feature 15: the UI and dependency group (2026-12-01)

- **The Todo lints were already fixed.** `c7ab4d38f` changed five `assert!` calls
  that checked `is_empty`, one owned `Value` parameter and two `Default::default()`
  arguments. The issue opened hours before that commit. Check master before you
  reproduce an issue.
- **The wasm-bindgen schema check is exact.** The CLI refuses a module whose schema
  differs from its own. A 0.2.126 CLI prints both versions and exits 1. Install the
  version that `Cargo.lock` names. The Linux job now does what the macOS and Windows
  jobs do.
- **Cargo keeps a second `prettyplease` version only when you force it once.** The
  resolver reuses the locked `prettyplease` 0.2.37 for `bindgen` 0.73.2, although
  0.3.0 fits. Add a temporary direct `prettyplease = "=0.3.0"` edge, run
  `cargo update -p prettyplease`, then remove the edge. Cargo keeps the split: 0.3.0
  for `bindgen` 0.73.2, and 0.2.37 for the old 0.66/0.69/0.72 edges.
- **The remaining Rust advisories have no fixed release.** `deno_tls` 0.247 still
  pins `rustls =0.23.40`, and `deno_fetch` 0.284 still needs `hickory ^0.25.2`. A
  deno bump does not clear them.

- **A demo can answer 404 with `error code: 1042` while its Worker and version exist.**
  The account had disabled the script's workers.dev route: the account interface reported
  `"enabled": false`. The wrangler OAuth login cannot change the route with the account HTTP
  interface; it answers "Method not allowed for this authentication scheme". A deploy with
  `workers_dev = true` enables the route again, and the Worker secret survives the deploy.
  Check the route first when the demo URL returns 404 and `wrangler tail` shows no request
  (#1482).
- **The container runs the slave of the tree that deploys it.** The image copies
  `agent-slave`. Cross-build the slave for `x86_64-unknown-linux-musl` in the fix worktree,
  then deploy. The proof on 2026-12-01 ran `uname -a`, and the answer named
  `6.18.64-cloudflare-microvm`.
- **`test/live.sh` refuses the installed wrangler.** `ci/sandbox.toml` pins 4.144.0 and the
  workspace installs 4.168.0, so the live proof exits 2 before it deploys (#1481).
- **Linux `accept(2)` does not inherit `O_NONBLOCK` from the listener.** A server that sets
  only the listener non-blocking leaves each accepted socket blocking. An idle keep-alive
  connection then blocks a valtron worker (#1455). Set the mode on every accepted connection.
- **A doc test that starts a Cargo build deadlocks the rustdoc wrapper.** The wrapper holds
  the build inputs while rustdoc runs; the nested build waits for them; the wrapper waits for
  rustdoc (#1463). The wrapper now watches its child and fails at once with a typed message.
  Move such coverage to an integration test.
- **A completed outcome needs a live caller.** A producer that stores every result keeps the
  result of an append whose future was dropped. Register each ticket at enqueue, and remove
  the ticket, its outcome and its waker when the caller future ends or drops (#1478).
- **Container input/output must stay in the Durable Object that owns it.** Await the
  container promise in the Durable Object's own async handler. That await pauses only the
  handler; the runtime keeps the owner context on the call stack. If a valtron task is
  needed, run it on the result (bytes, status, progress), never on the future that talks to
  the container. Valtron is for CPU work, not for moving input/output handles. Awaiting in
  place was always sufficient. The local runtime refused 27 cross-Durable-Object operations
  (18 storage, 9 container running) before the create was driven in-request, and zero after.
  The reproduction confirms the rule: the `mixed` mode, where another object first polls the
  fetch, fails; the `started` mode, where the owner first polls it, passes (#1515).
- **Windows refuses a directory rename while a file in it is open.** The artifact store
  renamed the temporary directory after `Download::finish`. `finish` checked the hash but
  left the writer open. Unix allows the rename. Windows returns `Access is denied (os error
  5)`. Make `finish` consume the download, so the writer drops first (#1539).
- **A guest path must not use the host path type.** `Path::push` adds `\` on Windows. A
  guest path is a POSIX path on every host. Split the parts on `/` and join them with `/`
  (#1540).
- **A `cfg(unix)` constructor needs a non-Unix twin when a binary builds everywhere.** The
  `cli` feature builds `agent-sandbox` on Windows, and the binary calls
  `SandboxHost::native` (#1541).


## Firecracker DNS and guest ports

The existing link forwards configured ports. It does not accept an internet destination.
The stack can accept packet destinations that use its own address as their gateway.
This lets the host open a separate Transmission Control Protocol (TCP) connection per guest request.

A Firecracker guest must use the link address as its name resolver.
The host forwards name queries to the selected upstream server.
The slave receives the link address when it prepares the guest root.

## Firecracker command-line demo

The [demo](../../examples/firecracker-sandbox-demo/README.md) checks each Python service inside its guest before it tests the published port.
The Transmission Control Protocol (TCP) relay must wait for the guest handshake before it sends data.
A pending connection now reports that the write must wait. A closed connection still reports a broken pipe.
[Hosted runtime proof](https://github.com/ewe-studios/ewe_platform/actions/runs/47819503002/job/146633983907)
[Relay issue](https://github.com/ewe-studios/ewe_platform/issues/1579)

## Dependency constraints for feature 15 (2026-12-07)

Deno TLS and Deno Fetch both select the same exact `rustls` release.
A dependency update must satisfy both constraints. [Deno TLS dependencies](https://crates.io/api/v1/crates/deno_tls/0.247.0/dependencies) · [Deno Fetch dependencies](https://crates.io/api/v1/crates/deno_fetch/0.284.0/dependencies)

Tauri 2.13.0 changes its Linux `gtk` dependency. The new `gtk` release permits a fixed `glib` version.
Several packages in the current lock file still select the older `gtk` or `glib` release.
Check those paths after a targeted update. [Tauri dependencies](https://crates.io/api/v1/crates/tauri/2.13.0/dependencies) · [GTK dependencies](https://crates.io/api/v1/crates/gtk/0.19.0/dependencies)

## Producer results after detach

Dropping a waiting call removes its ticket from the live set.
When the leader drops, the detach path used to store results for the full in-flight batch.
The old producer retained seven results with six live callers in one generated case.
The detach path now checks the live set before it stores a result.

## Feature 08: agent host separation

The Cloudflare agent object already builds the shared model catalog. It uses
Workers AI and OpenRouter through the provider stack.

The mixed preview stores sandbox state and agent rows in one namespace.
Renaming that namespace would also move the sandbox records. The new agent
object copies its rows through a private binding before it opens a session.
The proof Worker can rename its whole namespace because it has agent data only.

The wire types also compile without a model backend. Text delivery uses a
registry type in those builds. Inference builds share the provider type.

The Worker has its own Cargo workspace. It must declare the same user
acceptance test (UAT) profile that the continuous integration jobs use.

The local runtime uses the Miniflare version that ships with Wrangler.
The migration fixture uses its explicit module list and one persistence directory
across each start. This keeps the source and destination databases in place.

A plaintext agent listener needs an HTTP public URL when the manifest omits it.
The service now sets the default URL from the authentication mode (#1576).

## Shared native key storage

The service did not open the records that the migration command wrote.
Both commands now use the same state directory and key source resolver.
An old key file identifier can contain a relative path.
The selected file can open that record if the key authenticates its ciphertext.
The host does not read a path from the record or rewrite its contents.
The diagnostic runner needs the Protocol Buffers compiler to build the service.
[Initial diagnostic build](https://github.com/ewe-studios/ewe_platform/actions/runs/47835258804)
[Legacy enrollment helper](https://github.com/ewe-studios/ewe_platform/issues/1594)
[Signing key rotation](https://github.com/ewe-studios/ewe_platform/issues/1589)

## 2026-12-07 macOS migration and restart

The old test stopped an in-process listener before it opened the same data directory in a new service process.
On macOS, the second service could not open the trusted client database because the file lock was still held.
Waiting for the first service process to exit removes this test lifecycle overlap.
The [hosted macOS run](https://github.com/ewe-studios/ewe_platform/actions/runs/47855482614) verified the operator's process restart path.

## 2026-12-08 Container model routing

The demo's existing command console runs commands with the container's permissions.
The model tab exposes chat only. This leaves the service credential and process under the sandbox controller.
The loopback service accepts the model calls listed in its manifest.
The preview checks the sandbox identifier on each reply and rejects public maintenance calls.
The first Linux image loads the native program. Its top-level help exits with status 2.
Use a real model turn as the image check. [Command help issue](https://github.com/ewe-studios/ewe_platform/issues/1643).
Cloudflare expects startup environment variables in a JavaScript record.
The Worker wrapper supplies a map. Its entries are absent when a record reader enumerates properties.
Pass plain startup options through the typed container binding. [Container startup API](https://developers.cloudflare.com/containers/api/durable-object-container/).
The nested global task stalls on a Worker request. Use the current request to forward the streamed call.
The Cloudflare Lite container reports one processor. Valtron panics before the agent starts its listener.
The default pool can share that processor between its task and shutdown threads.
Use the provider memory and processor limits when checking the Linux container locally.
[Worker request issue](https://github.com/ewe-studios/ewe_platform/issues/1646) · [Processor issue](https://github.com/ewe-studios/ewe_platform/issues/1650).

A five-second wait for response headers is too short for the first model turn on a fractional processor.
The same package streams text with one full processor.
Raising the memory limit leaves the fractional-processor failure unchanged.
The relay passes through the transport error and waits for the manifest's configured time.
The first successful constrained turn takes about 29 seconds.
[Processor comparison](https://github.com/ewe-studios/ewe_platform/actions/runs/48005295922) · [Response header issue](https://github.com/ewe-studios/ewe_platform/issues/1653).

Cloudflare can reject a container allocation after it deploys the image.
A bounded retry acquires a container from the same image.
Check the reply sandbox identifier and text chunks after allocation.
Verify preview Worker removal and container application removal separately.
The shared demo check stops only the sandbox that the check creates.

## Feature 09 service supervision

The installer and registrar share a manifest parser.
Each keeps its own checks for deployment fields.
The registrar checks local processes on a separate schedule from its reports to the registration authority.
The host starts each service in a process group so shutdown reaches its child processes.
The Linux compiler requires explicit raw pointers for the account lookup output.
[Unix account lookup issue](https://github.com/ewe-studios/ewe_platform/issues/1593).

## Feature 07 Cloud Run ingress and streams

Cloud Run checks the Google identity token in `X-Serverless-Authorization`.
The native application checks a separate bearer token in `Authorization`.
Use HTTP/2 without transport encryption only from the trusted Cloud Run ingress to the container.
The application rejects missing tokens and tokens for the other service.
The command-line identity-token mint first obtains an access token when it impersonates a service account.
Grant the token creator role on the dedicated caller account.
The identity-token-only role does not permit the access-token step.

A permissive local model fixture accepted the native client's duplicated HTTP Host value.
OpenRouter rejected the identical model request with status 400 when it contained the duplicate value.
The request with a single authority returned status 200 and streamed data.
The client preserves the prepared authority on initial and replayed requests.
[Native server-sent events issue](https://github.com/ewe-studios/ewe_platform/issues/1682).

## Sandbox package lint checks

All seven named Linux lint profiles compile the kernel build function.
The function grows past the lint limit as it adds recipe lock checks.
Move those checks into a separate function and keep the lock held through publication.
Keep ownership of the Firecracker frame channel in the helper so each exit closes it.
The installer can select the driver separately and still collect host check errors in the same order.
Pass the small installer options by value so the new selection function passes Clippy.
The testing feature uses control records, so it must enable control when default features are off.
The feature combination check ends with signal 9 independently of these source diagnostics.
The first local Linux containers stop with status 255 before they report source results.
[Linux job](https://github.com/ewe-studios/ewe_platform/actions/runs/48191907250/job/147923662830) · [Finite lint findings](https://github.com/ewe-studios/ewe_platform/issues/1699) · [Feature combination check](https://github.com/ewe-studios/ewe_platform/issues/1561).

## Firefox checks the owner of its home directory

The timeout can occur before Firefox opens its remote control port.
In the Linux runner, Firefox refuses a root process with a home that belongs to a different user.
Set the home for the Firefox child to its private profile directory.
The launch keeps Chromium and the parent environment independent of this setting.

## Give the wake counter a distinct name

The Loom test checks that a shutdown signal wakes a task when registration and shutdown occur at the same time.
Strict Clippy requires distinct local names for the wake counter and the waker.
The wake counter name keeps the same count assertion.

## Preserve the first failure in the reconnect fixture

The assertion kept a mutex guard while its error message tried to take the same lock.
A channel transfers each captured request and avoids a second lock in the failure path.
The fixture waits for the first event before a socket reset. The reset can discard queued bytes.
The asynchronous stream follows executor waits and retry delays.
The fixture uses an elapsed-time limit instead of a poll count.
The Apple Silicon retest exercises scheduling in separate process runs and in the full event-source module.
Those runs confirm the corrected fixture completes under both schedules.
[macOS reconnect fixture](https://github.com/ewe-studios/ewe_platform/issues/1684)

## Empty request framing during Google Cloud key teardown

Google Cloud requires an empty teardown request and rejects the missing length field with HTTP 411.
The request send path declares zero length for an empty POST without transfer coding.
The same path continues to provide chunked framing for streamed request bodies.
The provider's create path succeeds before the teardown fails.
The cleanup check only acts on the two successful test creates that the initial inventory excludes.
[Google Cloud teardown method](https://docs.cloud.google.com/kms/docs/reference/rest/v1/projects.locations.keyRings.cryptoKeys.cryptoKeyVersions/destroy)
[Framing issue](https://github.com/ewe-studios/ewe_platform/issues/1775)


## Feature 15 scope and upstream requirements

A resolver dry run proves which Rust version Cargo uses. It does not prove that Dependabot can update upstream pins.
The merged entropy guard checks four crates. Its result does not cover the wider entropy issue.
The named sandbox profiles report individual lint failures. A completed run of those profiles distinguishes lint failures from the former signal 9.


## Arm64 Firecracker host on Apple Silicon

Apple Virtualization accepted nested virtualization on M5 with macOS 27.2.1.
The Debian 13 host reported Linux 6.12.121.
The Kernel-based Virtual Machine (KVM) device returned interface version 12 and created a virtual machine.
The container host did not expose that device. A separate temporary Linux host did.
The first firmware boot gave no console output. The matching Debian kernel and initial RAM disk gave a working console.
The test reused the normal Linux Firecracker operator and the existing two-agent script.
[Repeat the test](../../ci/sandbox-agent-demo/nested-arm64.md)

## Keep feature-specific suites reachable

The authentication credential store suite uses Turso. Gate that suite with the Turso feature.
The Agent RPC suite keeps pure naming tests in the minimal profile. Worker HTTP tests need the HTTP client feature.
Native rotation and migration tests keep their assertions in smaller helpers.
The platform container start future is large at each call site. Box it at the start boundary.
The browser action macro omits server bodies. Keep server-only imports inside those bodies.
[Issue #1782](https://github.com/ewe-studios/ewe_platform/issues/1782)

## Cargo Hack ends before compilation

The hosted logs show signal 9 before the first compile step for each failed powerset.
NetIO declares 32 features, Docker declares 67, and Cloudflare deployment declares 49.
The Cloudflare deployment job already restricts Cargo to one build job.
The logs show where each process ended. Runner memory telemetry is unavailable.
The isolated native Cloudflare `zones` trial exposed separate unresolved generated-type imports.
The complete native profile and the existing WebAssembly profiles remain in the plan.
[Issue #1781](https://github.com/ewe-studios/ewe_platform/issues/1781) · [Issue #1783](https://github.com/ewe-studios/ewe_platform/issues/1783)

## Feature-specific strict lint

The errstacks serialization code used the standard library prelude to find its string conversion.
The serde-only build needs the trait from the allocation library.
The vectors check reached a separate assertion only after the store slice checks passed.
The Linux commands retain all targets and warnings as errors for the checked feature sets.
[Strict lint issue](https://github.com/ewe-studios/ewe_platform/issues/1785)

## Kernel and target checks in crate lint

The Reactor completion queue reported conversions from kernel results that could lose sign or width.
Checked conversions now keep the error and completion paths distinct.
The separate send and receive handlers retain their existing completion and rearm order.
The Testbed feature check exposed two tests that imported the optional module without its feature.
The HTTP host build must exclude web bindings that compile only on WebAssembly.
[Repair issue](https://github.com/ewe-studios/ewe_platform/issues/1787)

## Generated shared types need their own feature

The native Cloudflare zone profile imported DNS and Worker types from the generated module.
The module depended on the full provider feature, which enables every generated group.
The generator now gives the shared module its own gate, separate from endpoint groups.
The `zones` profile keeps the groups used by the native deployment and DNS interfaces.
The `workers` feature selects the WebAssembly Worker interface.
The native build alone uses `foundation_compact` directly. The manifest now declares it on that target.
[Issue #1783](https://github.com/ewe-studios/ewe_platform/issues/1783)

## Keep guide and guest proof separate

An HTTP status and an anchor match verify that the guide destination exists.
The release recipe and actual guest result need their own checks.
[Feature 17 evidence](features/17-release-and-pages/feature.md#published-guide-link-verification)

## Check downloaded Firecracker artifacts with a real boot

The artifact job completes before the separate runtime job can start.
The runtime job verifies both guest certificates and both host service responses.
A skipped dedicated variant gives no test result for that variant.
[Hosted run](https://github.com/ewe-studios/ewe_platform/actions/runs/48431071697)

## Simulated readiness after an early exit

Create races the slave readiness reply, substrate exit, cancellation, and the boot deadline.
When the substrate exits first, Create drops the losing readiness future and retries.
The simulated slave used to suppress a fixed number of requests.
Cancellation can prevent an old request from reaching the slave.
The fixture then suppresses the valid request on the last start, and its simulated long timer stays pending.

Make readiness depend on completed restarts instead of requests received.
The single-processor run makes this test stall repeatable.
The other three cases share the executor lock and cannot start while the first case waits.
Keep the separate intermittent macOS issue open until repeated evidence covers it.

## Resolve the authentication key graph together

Older Rivest-Shamir-Adleman (RSA) code uses a digest trait that differs from the workspace Secure Hash Algorithm 256 trait.
Update RSA and both OpenSSH key consumers together.
Keep the injected signing entropy and the existing key encoding.
The linked operator has its own lock. Its older message authentication dependencies also constrain resolution.
The final graph uses RSA 0.10.0 in each lock that contains RSA.
[RSA build defect](https://github.com/ewe-studios/ewe_platform/issues/1805)

## Resolve the Deno extension set together

The earlier Deno transport pins Rustls 0.23.40. The newer extensions pin Rustls 0.23.48.
Deno also needs the asynchronous descriptor registration in Tokio 1.54.
Deno Fetch now calls the span exit hook even when tracing is disabled.
Provide the no-operation hook and leave both tracing and header propagation disabled.
Hickory remains at 0.25.2 because the current Deno network extension requires its 0.25 series.
Rustls 0.22.4 remains in another dependency graph. The platform library GLib remains at 0.18.5.
A Tauri 2.13 resolution selects GLib 0.22.11. Application compatibility remains unverified.

The default updater run encounters a dirty `tools/dawn` submodule and fails without a staged change.
The grouped updater reports a missing manifest while it handles a package inside the root workspace.
Neither result proves that resolving the Rust packages repairs the updater.
[Root updater job](https://github.com/ewe-studios/ewe_platform/actions/runs/48268620433/job/148180367263) · [Grouped updater job](https://github.com/ewe-studios/ewe_platform/actions/runs/48268620535/job/148180367108)

## Declare the host entropy required by authentication

The previous token dependency selected the JavaScript entropy backend through an indirect dependency.
The updated key graph no longer selects it.
Declare that backend for WebAssembly (Wasm) in authentication, where the token graph needs it.
The Worker already enabled the backend. Standalone minimum builds therefore exposed the missing dependency edge.
Native builds keep their existing entropy path.
[WebAssembly entropy defect](https://github.com/ewe-studios/ewe_platform/issues/1810)

### Measure wakeup from the stop signal

The old test started the clock after it started the sleeper.
The two start times can differ by one millisecond.
The corrected test waits for readiness registration before signaling stop.
It measures the wake delay from the signal and preserves the readiness check bound.
The Linux fixture failure is separate from the passing native Windows access control tests.
[Issue #1812](https://github.com/ewe-studios/ewe_platform/issues/1812) tracks strict lint in the optional ptrace profile.

## Check each package operation independently

The platform package job checks the archive and runs the extracted operator.
The installed boot job checks the named release assets and the derived program image.
The publication dry run exercises Cargo packaging with the local dependency graph.
Use the job that runs the failing operation when closing its issue.
[Feature 15 packaging evidence](features/15-open-high-issues/feature.md#later-sandbox-packaging-follow-ups)

### Keep the binding parser and formatter type compatible

Cargo accepts the parser versions allowed by bindgen's broad dependency range.
The formatter's unparse function requires the File type of its own syn dependency.
The lock must select the same type version for these two dependencies.
The older formatters retain their own compatible parser versions.

The native Windows runner skips a package when its fixture opts out.
The shard continuation test must enable both packages.
Windows junction creation needs a local drive path. Containment checks still
use the canonical path. The Clippy powerset scenario belongs to Linux tests.

A nested Cargo process can exit after the process table reports it.
If the guard cannot read a live argument list, it must not classify that
process as a build. The deterministic fixture shows that the former decision
stopped an otherwise valid rustdoc process.

## Create Windows submodule junctions through the native application programming interface

The local-drive path repair in [#1824](https://github.com/ewe-studios/ewe_platform/issues/1824) reaches the command interpreter.
The interpreter rejects the quoted command line in the native Windows job.
Standard argument escaping applies to Windows executables.
The command interpreter uses different rules for its command tail.

Use the native junction library that the workspace already resolves for Deno.
Deno fixes that dependency at version 1.2.0.
The Windows-only dependency edge keeps one version.
The same fixture exercises paths with spaces, ampersand, percent, and exclamation characters.
The existing destination preservation checks still apply.

## Separate a compatible dependency update from the updater failure

The exact `cookie` version 0.18.3 fits the existing UI dependency constraints.
Android already selects that version.
The workspace, iOS example, and Todo example need only their lock entry updates.
A general lock refresh also changes a bindgen edge. This repair keeps that edge unchanged.

The root Dependabot job tries to commit a rand update with no staged files.
Dawn appears as a dirty submodule in that job's status.
The current jwt-simple version fixes rand at 0.8.5, so Cargo rejects a direct move to 0.8.6.
The grouped member job reports a missing manifest even though the checkout tracks it.
These updater outcomes need independent verification for [#447](https://github.com/ewe-studios/ewe_platform/issues/447).

### Boot screen and Secure Shell (SSH) record different boundaries (#444)

The same Windows Boot Manager messages precede both the hosted stall and a successful local SSH connection.
A screen from the guest monitor shows whether Windows Setup or local provisioning has started.
The collector uses the container-local monitor and runs only when explicitly requested for a fresh hosted Windows guest.
A failed capture preserves the original SSH error.
The local test stopped deliberately after early provisioning, so its disk does not establish full provisioning success.

### Git local paths on Windows (#1824)

Canonical Windows paths use a verbatim prefix that the Git URL parser does not accept for a local checkout.
The checkout reuses the local drive path conversion that the junction uses.
Canonical paths still control filesystem containment.

### Feature 15 dependency and audit evidence

The registry confirms that Deno TLS 0.248.0 requires Rustls 0.23.48.
Deno Fetch and Deno Net continue to require Hickory 0.25.2 or a compatible
0.25 patch. libSQL 0.10.0 still requires `hyper-rustls` 0.25 and its
SQLite parser 0.13. The lock file changes in the pull request do not
change the default branch's dependency updater result.

The passing Linux audit uses named all-target checks. It checks the
default sandbox, guest, command-line tool, installer, Cloudflare, Docker,
and libkrun profiles without enumerating every feature combination.
[Linux audit](https://github.com/ewe-studios/ewe_platform/actions/runs/48439464237/job/148797724371)

### Keep encrypted URI requests off the cleartext transport

The Cloud Run example uses two transport legs.
It uses HTTPS to the ingress and cleartext HTTP/2 from the ingress to its service.
That receipt does not verify a direct TLS connection by the native HTTP/2 transport.
The regression now checks that encrypted URI schemes fail before address resolution.
[Issue #1883](https://github.com/ewe-studios/ewe_platform/issues/1883)

## Feature 14 transport verification

The injected TLS endpoint binds a resolved address to an expected authority.
The server sees no remote procedure call (RPC) if trust or name verification fails.
The pump completes protocol negotiation before sending any HTTP/2 bytes.
A caller can configure one authority without adding TLS to the static guest.
The local test uses zero shutdown grace to bound cleanup for rejected handshakes.

### Read the complete failed step before classifying a failure

The scoped Linux log arrives in sections. An early read stopped at a test that later passed.
The complete log shows one named discovery test fails because its server exits before discovery.
The report-only formatter result and the aggregate job report separate outcomes.
The PR job rollup also mixes test evidence with runner queues and event-based skips.
Read the workflow event and exact revision before using a newer run as repair evidence.

### AgentRPC Loom check environment

The exact feature combination includes the local model backend.
A repository archive needs a separate copy of the pinned llama.cpp submodule for that check.

### Firefox checks the owner of its home

Firefox refused to start as root with another account's home.
The smoke harness reported a remote debugging port timeout after the process exited.
The same container opened the port when the Firefox child used its own profile as its home.
Both trials logged the same user namespace warning.

### Match the AI feature profiles to runner tools

The full feature matrix selects CUDA through both llama.cpp and Candle.
The default CPU image cannot compile these variants.
Name the verified CPU profiles in the package plan.
Use a CUDA image for checks that require its compiler.

### A browser feature still needs a target boundary

Cargo can enable a browser feature on a native build.
That feature does not make the browser's storage bindings available on the native target.
Make the module target boundary explicit.
Name the key-value trait so alternate credential adapters cannot select another method.

### Windows guest provisioning and scoped test results

The Windows native Rust toolchain reached the configured sandbox test profile.
The wider provisioning step reported GitHub download errors for other tools.
The test archive also had two file paths that differed only in letter case.
The scoped extraction excluded the unused uppercase record and retained the lowercase one.
See [issue #1891](https://github.com/ewe-studios/ewe_platform/issues/1891).

### A short prefix cannot predict a large download

Several Linux profiles run the real Firecracker artifact test in fresh processes.
A fast prefix does not guarantee that a complete transfer fits the command budget.
Reuse the verified bytes across profiles in a private test directory.
Check the pinned length and digest each time a test reads the reused file.

### A feature dependency can make the Rustls default ambiguous

A downstream application can enable two providers through feature unification.
A constructor without an explicit provider can panic before it handles certificate data.
Keep the caller's installed provider, or select the repository's configured provider.
The linked release uses a separate lock and has its own Rustls feature edges.

### Windows Worker cleanup timeout

The complete operator profile passed the publication and cleanup test.
The same unchanged test timed out when it ran alone.
The wrong-project request can time out, so a general error assertion does not prove the intended permission check.
The instrumented authorized request reached the provider and issued the expected delete operation.
The client still timed out before it received the response.

### Repeat the Linux package profiles with a verified fixture cache

The test-only cache avoids download delays between profiles.
The first fetch took 13.93 seconds. A second process reused the bytes in 1.20 seconds.
The required network check used a separate cache and verified a fresh download in 9.42 seconds.
The complete Linux runner returned success.
Hosted jobs still supply native macOS and Windows tests and installed release archive boot.
See [issue #1897](https://github.com/ewe-studios/ewe_platform/issues/1897).

### Private header tracing

A redacted header summary cannot protect raw lines logged during parsing.
The parser now logs the validated field name. The server reader logs the number of headers.
A captured trace test covers parsing in both directions.

### Windows publication transport

The old cleanup assertion accepted any error, including a timeout.
A completed chunked response left four delimiter bytes on the connection.
The next request read them as an empty status line.
Draining the socket masked those bytes and waited three seconds on a complete response.
The chunk reader now consumes the delimiters, and a complete response can return directly to the pool.
The client drives streaming request input while the transport sends it.
The server uses elapsed time when it waits for the first body byte.

The Windows launcher called an undefined disk check when it found existing storage.
The launcher moved the original guest disk to backup and started a fresh installation.
The QEMU image provides `hasDisk`. All three checks now use this function.

The entropy guard matches four dependency names and their import paths.
It misses identifiers that allocate entropy internally, such as `Uuid::new_v4`.
It also misses `fastrand` in a crate that it scans.
The compact byte-fill helper returns errors, but the nonce helper still assumes success.

PowerShell can return multiple applications for one name when the command specifies an application type.
A process start request needs one executable path.
Check for duplicate executable names when testing Windows provisioning.

Windows starts the Secure Shell service before provisioning installs the toolchain.
The guest passes inventory in the installer shell. A new remote command can still inherit an old process path.
Refresh the provisioned machine paths and tool settings before running each build script.

Windows Vulkan builds exposed two independent failures in the nested shader generator.
The Visual Studio generator started installation before configuration created the install script.
With Ninja and a long target directory, the compiler tried to write a 262-character debug filename.
A short shared target and Ninja passed the full native example build.

### Diagnose an empty dependency update

GitHub run 48715440876 continued after the nested test checkout failed.
The updater tried to commit an update to rand. The only reported change was uncommitted work inside the Dawn submodule.
A submodule stores its own files. The parent repository can stage only its commit identifier.
Use `git -C tools/dawn status` to inspect uncommitted vendor work.

## Hosted Windows tools and image fixtures

A fresh Windows Secure Shell (SSH) session can retain its earlier environment after tool installation.
Refresh the configured paths before starting Cargo. A short build directory and Ninja let the Vulkan generator finish.

Image import tests share a temporary directory with simulated image tests. Keep that fixture independent of simulation features.

## Split the signing rotation test at the server restart

The first phase enrolls a client with the original server.
The restarted server checks the previous credentials and issues new ones.
Keep expiry checks with the test clock that advances them.
The Linux package audit checks these test functions with the same strict lint settings as the library.
## Strict Clippy must lint the path dependencies too

`cargo clippy -p foundation_sandbox` without `--no-deps` also lints the workspace path
dependencies. Warnings in `foundation_macros`, `foundation_nativeapis` and `foundation_iogate`
fail the check on `-D warnings`.

- Run the `--no-deps` command and the with-dependencies command. They find different causes.
- A `dead_code` field can appear in one feature profile only. Gate the field on the features
  that read it.
- A function with eight arguments fails `too_many_arguments`. Group the related values in one
  struct.
- Clippy reports the first error of a crate and stops. Run the command without `-D warnings`
  to list every warning in one pass.
- On this Mac, the shell sets `CARGO_HOME` to an external path. Confirm that path exists before
  a local Cargo run, or set `CARGO_HOME` to the default `~/.cargo`.

The strict Linux check is green after the split. The failing revision had a 153-line function and a 900-second issuer limit.
The Linux audit also runs the GGUF profile. That profile now stops in `bindgen` before the test compiles.
Issue #1986 tracks the `bindgen` `syn` edge. Pull request #1975 fixes it.

## Entropy guard (#453, 2026-12-12)

- The pattern must catch the call forms that the real backend uses. A pattern for
  `getrandom::getrandom(` alone misses `libc::getrandom(`. Add `getrandom(` and `getentropy(`
  so the backend directory entry matches and the ratchet does not call it stale.
- Strip the `//` part of a line before the entropy scan. A doc comment that names
  `getrandom` is not a read.
- A seeded ChaCha8 generator keeps the retry jitter deterministic. The executor passes its
  run seed, so a replay repeats the jitter. A fixed default seed keeps a test repeatable.

## Dependency migration findings (2026-12-12)

- **Tauri 2.13.0 clears the glib advisory.** Tauri 2.13.0 requires gtk 0.19.
  gtk 0.19 requires glib 0.22. glib 0.22.11 is patched for RUSTSEC-2024-0429.
  Tauri 2.12.5 and earlier require gtk 0.18, which keeps glib 0.18.5.
- **The Tauri bump changes the WebKit binding major.** Tauri 2.13.0 requires
  `webkit2gtk` 3. Tauri 2.12.5 uses `webkit2gtk` 2. The Linux build needs
  WebKitGTK 4.1. Dark Tower has it.
- **A host check of `platform_ios` needs an icon.** The crate reads
  `src-tauri/icons/icon.png` at compile time. The repository does not track that
  file. A temporary copy of the Android icon lets the check pass. The gap
  predates this change.
- **A normal `cargo update -p zip` moves unrelated package edges.** It re-pointed
  some packages from `syn` 2 to 3 and from `windows-sys` 0.52 to 0.59. A
  lock-only bump must not carry that churn. The zip target is already met at
  9.4.1.
- **The Deno family is at its latest release.** `deno_tls` 0.248.0 pins
  `rustls =0.23.48`. `deno_fetch` 0.285.0 and `deno_net` 0.253.0 need
  `hickory ^0.25.2`. No released Deno crate permits hickory 0.26.4 or rustls
  0.23.49.
- **libSQL 0.10.0 is the latest release.** It still uses `hyper-rustls` 0.25,
  which selects rustls 0.22.4 and `rustls-webpki` 0.102.8.

## Entropy injection findings (#453, 2026-12-12)

- **A `dyn` trait method needs no trait import.** A call on
  `Arc<dyn EntropySource>` resolves without `use ... as _`. An import for the
  method alone is an unused import, and strict Clippy fails it.
- **`foundation_compact` cannot name `EntropySource`.** `foundation_context`
  depends on `foundation_compact`. The key helper takes a `fill` closure, and
  the callers pass the context entropy.
- **`ssh-key` hides its RNG.** `PrivateKey::random` matches the guard and takes
  a `CryptoRng`. Build the key data instead: `Ed25519Keypair::from_seed` for
  Ed25519, and `RsaKeypair::random` with a seeded `ChaCha12Rng` for RSA.
- **A WebAuthn user handle must be stable.** A version four UUID user id is its
  own handle. A user id in another format gets a stable hash, not a new random
  UUID for each registration.
- **The guard has gaps.** The regex misses `foundation_compact::rng::rng()`,
  `entropy::fill_uninit`, `uuid::new_v4()` and `rcgen::KeyPair::generate`.
  These calls still read a global source. Issue #2055 records the gap.

## Indirect entropy findings (#2055, 2026-12-12)

- **A pathspec scan can miss files.** A `git grep` with `backends/*/src/**/*.rs`
  missed `foundation_netio/src/websocket/shared/handshake.rs`. Scan all tracked
  `.rs` files and filter the paths in the shell.
- **`rcgen` accepts an injected key.** Generate a P-256 key from
  `EntropySource`, encode it as PKCS#8 PEM, and pass it to
  `KeyPair::from_pkcs8_pem_and_sign_algo`.
- **`UuidV4::from_entropy` replaces the global UUID helper.**
  `foundation_compact::uuid::new_v4` is gone. A caller passes the context
  entropy, and `into_uuid` gives the plain value.
- **Public generators need the effect source.** `IdpConfig::new`,
  `OAuthManager::generate_state`, `UpstreamOidcClient`, `TOTPSecret::generate`
  and `BackupCodeSet::generate` now take a `Ctx` or an `EntropySource`.
- **Test contexts need the effect environment.** Keychain and HTTP tests call
  `Ctx::store(env::simulated(..))` before they use a service that generates an
  identifier or a key.
- **A shared target can reuse a stale crate artifact.** Two Dark Tower
  worktrees shared one `target`. A test in another worktree rebuilt
  `foundation_netio` from an older commit and made its artifact newer than this
  worktree's source. Cargo reused it, and the test compiled against the old
  function signature. Touch the crate sources or clean the package before a
  test run that shares a target.

## Host effect bundle findings (#2061, 2026-12-12)

- **A bare `Ctx` installs the effects.** `Ctx::host`, `fixed` and `with_seed`
  now store an `Env` with the entropy and ID sources. A host adds the timer
  when it installs the full bundle with `foundation_core::env`.
- **`Env::timer` is optional.** The bare bundle has no timer. A caller that
  needs a wait treats a missing timer as a host configuration error. The
  first-party callers in `foundation_sandbox` and `foundation_ui_native` do
  that.
- **The wasm session feature has a compile gap.** `wasm-bindgen-session`
  does not compile for a pre-existing `foundation_db` reason; issue #2071
  records it. The native `create_session` test proves the migrated path.
- **The local Mac volume failed.** A `stat` took eight seconds, so a branch
  checkout with `preload_index` could not finish. The fix and the checks moved
  to Dark Tower.

## Central effect environment findings (#2073 review, 2026-12-12)

- **One module owns the environment.** The owner rejected the same two-step
  setup in each host. `foundation_context::env` now owns the builders and the
  installation logic. It holds `Env`, the timer trait, the entropy sources and
  `EnvError`, so it needs no new dependency.
- **The timer stays in `foundation_core`.** `ValtronTimer` needs the valtron
  engine, so `foundation_context` cannot build it. The context builders take
  an `Arc<dyn Timer>`, and `foundation_core::env` passes `ValtronTimer`.
- **The simple API does not change.** `foundation_core::env` keeps `host`,
  `try_host`, `simulated_ctx`, `system`, `wasm`, `simulated` and `install`.
  A custom bundle keeps the two-step form.
- **The target chooses the backend at one place.** `host` uses the operating
  system on native and `WebCrypto` on wasm. A host entry point no longer names
  `system` or `wasm`.
- **The optional timer broke three callers.** `foundation_tasks/tests/runner.rs`
  called `Env::timer().sleep_until`. So did
  `foundation_ui_native/src/tasks/device.rs` and the `ui_todo` countdown service.
  All three now unwrap the option. Issues #2081, #2084 and #2085 record them.
- **Some lint debt remains.** `foundation_ai` reports `unused_self` under the
  `multi` feature set (issue #2082). `foundation_sandbox` reports two unused
  `env` variables (issue #2083). Neither is the current work.

## Backlog fixes (#2082, #2071, #2066, 2026-12-12)

- **The Workers AI helper needs no receiver.** The private `request` helper is
  now an associated function. The two call sites use `Self::request`. The
  public API does not change.
- **The Turso gate follows the native target.** `foundation_auth` gated its
  Turso code on the `turso` feature alone. `foundation_db` also gates it on
  `not(target_family = "wasm")`. The crate now uses the same gate, so the
  `wasm-bindgen-session` feature builds for `wasm32-unknown-unknown`.
- **The wasm feature has a CI run.** The `wasm-runs` of `foundation_auth` now
  includes `wasm-bindgen-session,turso`. The `turso` flag keeps the native-only
  gate covered.
- **A blank line is not always the trailer end.** The chunked trailer parser
  reads the next buffered line after a blank line. It continues when that line
  is a trailer field (it has a colon). It stops for any other line, such as the
  next response status line. The next response stays unread.


## Cloud KMS method names

The Rust key interface and the provider use different method names.
The Cloud KMS adapter passes a caller-provided data key to Encrypt.
Its key metadata call uses GetCryptoKey.
Use the vendored protocol to verify names in the operator specification.


## Reuse the image when a Worker receives a new namespace

A surviving container application can still reference a removed Durable Object namespace.
Cloudflare rejects deployment when the application name is already bound to that namespace.
A distinct temporary application can use the existing image digest and bind to the new namespace.
Deleting the Worker leaves the application in the account. Remove the owned application by its verified identifier.
The Worker injects an event-loop timer. `Ctx::try_timer` reports a missing timer without a panic.


## End a failed control read at its byte limit

A control response can leave its body open after it sends the required diagnostic bytes.
The demo checks the status before reading. It stops reading an error at the configured limit.
The successful JSON path checks whether the response exceeds its separate read allowance.


## Keep each deploy target with its credentials and audience

Renaming the Worker also changes its container name and agent public address.
Use the same private temporary configuration for deployment and secret setup.
Remove the temporary file on both success and failure.

### Manual live key service command

The manual command provisions keys before it runs the authentication tests.
The command enables only the testing feature and expects four tests.
The current source has one live test for each provider.
Each test provisions and removes its own resources when its provider feature is active.
Enabling the two features in the manual command could provision a second set of keys.

[#2133](https://github.com/ewe-studios/ewe_platform/issues/2133)

### localgcp listener isolation

On macOS, the second default localgcp 0.6.0 process exited because port 4443 was in use.
The option for additional services controls Docker services. It cannot disable native listeners.
The pinned release accepts port zero for unused listeners. The operating system assigns a free port.

[localgcp 0.6.0 command options](https://github.com/slokam-ai/localgcp/blob/v0.6.0/README.md#cli-reference)

### Emulator integrity checks

The latest localgcp release stays at 0.6.0.
The pinned upstream main snapshot does not pass additional authenticated data (AAD) to the symmetric store.
The store uses exclusive OR. The wrong key can return different bytes with a successful response.
The local envelope regression checks that the application rejects those bytes.
Cloud Key Management Service (KMS) requires the same AAD for encryption and decryption.

[Upstream service](https://github.com/slokam-ai/localgcp/blob/851a7e08bb0981b207139131c8207f1bd10cd5b2/internal/kms/service.go#L157-L190) · [Cloud KMS documentation](https://cloud.google.com/kms/docs/additional-authenticated-data)

A direct decrypt check distinguishes the emulator's successful response from the application's envelope rejection.
The same test uses the right key with changed authenticated data and the wrong key with the original data.
Both calls return a successful response from localgcp 0.6.0.

### Unary call cancellation

A deadline and a caller cancellation can wake the same request.
Poll caller cancellation before opening a transport.
A deadline detected inside the request still returns its deadline error.

[#1564](https://github.com/ewe-studios/ewe_platform/issues/1564)

### Live key service test selection

Cargo returns success for both an empty exact test filter and a test that skips in its body.
The selector checks the listed test name before execution and requires a completion line afterward.
The tests only enable live work when the selector sets an explicit provider value.
The shared helper runs cleanup once after a successful deployment, including after a test panic.
When deployment fails, the typed provider keeps responsibility for partial cleanup.

[#1483](https://github.com/ewe-studios/ewe_platform/issues/1483) · [#2133](https://github.com/ewe-studios/ewe_platform/issues/2133)

### Emulator authentication coverage

The localgcp Key Management Service (KMS) emulator omits additional authenticated data (AAD) in its symmetric handlers.
The envelope regression checks application authentication and emulator cleanup.
Use the live service check to verify rejection by Google Cloud KMS.

[Issue 1117](https://github.com/ewe-studios/ewe_platform/issues/1117) · [Upstream release](https://github.com/slokam-ai/localgcp/releases/tag/v0.6.0) · [Symmetric handlers](https://github.com/slokam-ai/localgcp/blob/851a7e08bb0981b207139131c8207f1bd10cd5b2/internal/kms/service.go#L157-L190)

### Retry ownership after key service cleanup

The typed Google Cloud provider keeps its state when a version request fails.
It still tries the other recorded version.
Replay checks the current state and skips a version already scheduled for destruction.
The live test drops its temporary directory on failure and loses that record.
The Amazon Web Services (AWS) test provider also stops at its first failed key.

[#1114](https://github.com/ewe-studios/ewe_platform/issues/1114) · [#2278](https://github.com/ewe-studios/ewe_platform/issues/2278) · [#2279](https://github.com/ewe-studios/ewe_platform/issues/2279)

### AWS key deletion state

The AWS model and the application programming interface (API) reference give different invalid-state status codes.
The provider requires the exact modeled error name with either documented status.
A read of the same owned key must confirm pending deletion before cleanup can record success.
The provider keeps both key identifiers. Separate flags record confirmed deletion.

[#2279](https://github.com/ewe-studios/ewe_platform/issues/2279) · [#2281](https://github.com/ewe-studios/ewe_platform/issues/2281)

### Private live key recovery state

A temporary directory can allow group and other access under the default file-creation mask.
Set mode 0700 on Unix and write each state file with the owner-only creator.
Windows uses the protected file access list. The test does not depend on the directory's inherited access list.
The original provider state contains resource ownership and cleanup progress.
The state stores no provider credential. Dropping the live proof retains those files.
Hosted storage lasts only for the runner lifetime.

[#2278](https://github.com/ewe-studios/ewe_platform/issues/2278) · [#2281](https://github.com/ewe-studios/ewe_platform/issues/2281)

### Unconfirmed AWS creation

An unconfirmed CreateKey response leaves a recorded phase.
The request has no idempotency token.
Cleanup uses only the resource identifiers that a successful response confirms.
Later cleanup can complete known keys and still report the unconfirmed creation.
A failed record write also triggers cleanup of the known resources in memory.

[Issue 2281](https://github.com/ewe-studios/ewe_platform/issues/2281)

### Key service credential boundary

The native host resolves environment and file references only when it loads the selected key service.
The configuration description can run without reading the credential.
The request backend refuses absent, empty, or invalid credentials before a key service request.
A metadata source must be selected explicitly. A failed supplied source never selects metadata.

[Issue 1484](https://github.com/ewe-studios/ewe_platform/issues/1484)

### Secure key service transport

The selected HTTP/2 transport can supply its own secure origin.
The origin, socket address, and certificate name come from one injected endpoint.
A port or name mismatch ends the call before a dial.
The client sends a token only after TLS and HTTP/2 negotiation.
A remote error can include credential text. The adapter returns the status code alone.
The cleartext path is for loopback emulators.

[Issue 1122](https://github.com/ewe-studios/ewe_platform/issues/1122)

### Feature 15, dependency audit, 14 December 2026

The resolver uses Rust 1.98. Deno still requires exactly `rand` 0.8.5.
The linked operator excludes Deno. Updating `jwt-simple` there permits `rand` 0.8.8.

Both product locks reject a direct update to patched `crypto-bigint`.
The operator fix needs both `p256` and `jwt-simple` upgrades.
The workspace also needs changes in the proxy and keychain.

The older JWT dependency requires all three elliptic curve packages.
Its features cannot disable the old curve dependency.

The passphrase fixture from `age` 0.12.1 verifies decryption with `age` 0.13.0.
The all-target workspace tree verifies that the keychain update removes the old curve dependency.

On master, dropping a live proof future leaves the original owner-only file.
Successful cleanup removes the test state, even when the test itself fails.
The retained file supplies a record for recovery. The command to reopen and replay it remains open in [#2278](https://github.com/ewe-studios/ewe_platform/issues/2278).

## Cleanup replay on master

A partial cleanup keeps the unfinished key and skips confirmed deletion on replay.
An uncertain create result requires a retained uncertainty marker, even if cleanup succeeds for every known key.
The mock transport proves both cases without a live provider or an emulator.

## Test selection and completion

Preflight lists each exact provider test before either test body can run.
The test runner can put its test name on the same line as test output.
A leading newline lets the selector see the exact completion line with one test thread.
An authorized test that prints a skip still fails the selector.

## Refresh nested locks after the P-256 update

Nested example and infrastructure workspaces keep independent lockfiles.
A root workspace lock check does not validate those files.
Run locked, offline Cargo metadata on each affected root and refresh only the stale lockfiles.
The six sandbox and agent graphs now resolve the same P-256 0.14.0 version as the main workspace.
The `jwt-simple` dependency still retains the older curve family in the checked graphs.

The CI lockfile gate checks every tracked nested lock, including UI examples.
The approved sandbox scope can refresh only non-UI locks.
The two newly stale non-UI examples were Cloud Provider and AgentRPC web.
The remaining full-gate failure is the excluded Component Explorer lock.

## Secure key transport and live proof

The local Google Cloud job tests the same secure transport that a live endpoint needs.
It proves certificate checks, endpoint constraints and token redaction with a fake credential.
The historical live cloud test exercises the REST backend.
Keep the secure gRPC live acceptance separate from the transport fix.

## Real Google Cloud gRPC acceptance budget

The public workflow has a credential input for the older live REST test.
No approval or credential availability is recorded for the new gRPC proof.
The proof needs a billed test project, an enabled API, a dedicated ring and a scoped test identity.
The typed provider creates two software key versions and schedules destruction for each version.
Scheduled versions continue to incur charges until destruction finishes.
The current request uses the default window.
At 30 days, the two versions cost approximately USD 0.1184 before test operation charges.
[Pricing](https://cloud.google.com/kms/pricing) · [Destruction timing](https://docs.cloud.google.com/kms/docs/key-states) · [#2362](https://github.com/ewe-studios/ewe_platform/issues/2362)

## First ownership write in Google Cloud provisioning

The test-state guard retains files that exist on failure.
Before the repair, the Google Cloud provider first saved ownership after provisioning.
If this save and direct rollback both fail, the guard has no durable record to retain.
[#2363](https://github.com/ewe-studios/ewe_platform/issues/2363) tracks the provider fix.

## Google Cloud teardown after removing the legacy command

The selector runs the typed provider test after exact test selection.
It no longer submits the former billing setup and key-version listing commands.
Replay skips a version when the service confirms destruction is pending.
The tests use fake responses. They require no cloud project.

## Feature 11 Linux strict checks on 15 December 2026

Use `--no-deps` for the strict package profiles. This matches the continuous integration (CI) lint scope.
A run without it can report warnings from dependency crates before it reaches the selected package.
The existing installer fix replaces the two `map` and `unwrap_or` chains.
After that exact installer profile passes on master, close #1588.

Use explicit raw pointers at the Linux process interface.
Keep the snapshot stream behavior when it receives a standard error event.
Preserve the first six digest bytes and the twelve hexadecimal characters in an accepted creation identifier.
The image import error helper has no callers and can be removed.

## Feature 11 Apple Silicon strict profiles on 15 December 2026

The exact-master installer profile has eight sandbox lint errors after dependency linting is suppressed.
They cover private package path checks, retained library handles, mount preparation, and helper annotations.
The exact-master CLI profile passes with `--no-deps`.

The local full profiles also exposed dependency documentation lints in `foundation_auth` and
`foundation_tasks`. The scoped edits repair those comments and replace one unnecessary clone.
The library-handle fix must preserve Rust's field drop order. Use struct update syntax to add retained handles.
Do not use an explicit destructor, because it can unload libkrun before its dependencies.

The private runtime test proves dynamic dependency loading with loader variables cleared.
No static libkrun archive was available for the Apple Silicon static link path.
The separate Dark Tower run verifies the same seven-file source patch on Linux x86_64.

## Docker index verification for feature 17

An index can contain both required architectures but refer to different images.
Compare each index entry with the digest from the producer for that architecture.
Hash the verified index bytes to get the digest for the release catalog.
The producer disables provenance attestations so each upload supplies a single platform manifest.

### Installed agent capability check

A guest that runs a shell command does not prove that the installed agent can answer a request.
Start the agent from the Firecracker catalog image before libkrun can register the same name.
Use loopback and a simulated model credential to request capabilities without a model provider.
The guest mounts writable temporary storage even when the root disk is read-only.
Check the response status and body. A model name in a response header cannot satisfy the probe.

## Release verification on master

The index tests check that each image digest matches its producer.
The tests use local data. A full installation check still needs a signed catalog and matching guest files.

## Candidate inputs on 16 December 2026

The old draft source takes external preset inputs. Its build has no preset disks or image records.
The manual package workflow skips the protected Cloudflare upload and the combined preset catalog.
A valid signing session cannot supply those files. All inputs must match one revision.

## Docker Hub staging on 16 December 2026

The existing build image uses a public repository.
The preset needs a separate private repository. Verify its visibility before setting the release destination.
Manual runs can push each native image when the destination exists.
The protected release step combines both image references.

## Runtime compatibility on 16 December 2026

The Arch Linux build needs version 2.44 of the GNU C Library.
The Ubuntu 24.04 image supplies version 2.39.
Build with the pinned Ubuntu image and run the model check inside the target container before upload.
An explicit empty array in the client test reports any unexpected database calls.

## Provider test checks

The live provider test needs the model trait in scope even when the test does not run.
The Mac build uses a command-specific compiler cache version. This lets the native build find the installed compiler wrapper.

## Image manifest checks

The container image digest includes each line ending.
The Windows checkout added a carriage return before each line feed.
The test now uses the same bytes on all systems.

## Native image verification

The native Arm64 builder in Kiri uses a Linux compiler cache wrapper.
The Mac wrapper cannot run inside that container. A command-specific setting preserves the shared host configuration.
Check each child digest in the remote image index after upload.

## Block range reads

The Cloudflare object metadata does not carry the response body.
Use the object body stream after checking for a missing object.
Limit the stream to the requested length. Report a short range separately from a missing object.

## Worker startup time

The original timeout also measured the first optimized compilation.
Prepare the Worker before the test starts. Keep the runtime readiness deadline unchanged.

## Native cloud test selection

The existing live workflow exercises the web service backend. The native client needs an independent selector and certificate bundle.
A skipped test can exit successfully. Record the two owned key version states before accepting a live result.

## Recovery from retained key service state

The file store keeps a lock next to the resource directory.
The first replay check rejects this valid layout before it reaches the fake provider.
Check the lock type, owner, length and permissions. Reject unknown entries.
Remove the lock only after the provider confirms that the original record is absent.

## Rename checks

The implementation commit changes the negative example in scenario B6 along with the package references.
Compare negative examples with the original goal table after a package rename.

The original files in both formatter reports already pass. Check each full package with the pinned formatter.
A method chain in the wire adapter and imports in the Worker storage module still fail on the candidate.

The public version 6 catalog and Worker archive come from the same signed release.
The local capability check needs no model provider credential.

A successful update of one unrelated package does not test the security update for the workspace.
The linked operator requires the prepared Firecracker and utility crate paths before Cargo can resolve dependencies.
The unmodified upstream source lacks the local patches.

## Reactor formatting on 16 December 2026

The pinned formatter orders the channel import before the shared pointer import in the lost-read test.
It also removes the trailing comma after the empty cancellation arm.

## Provider fixture on 16 December 2026

A zero processor limit rejects the request before root validation. One virtual processor lets the test reach the expected root error.

## Signed installation guide on 16 December 2026

The installer needs a file path, a trusted public key and an explicit tag.
Sending its contents directly to Bash loses the path to the public key.
The former site path returns status 404. The current site still serves an earlier installer.
A successful installation from a release archive alone does not verify the website.

## Registry package verification on 16 December 2026

The package dry run builds the archive against registry dependencies. Workspace tests alone can use a local method before its release.
The nested example and test locks do not select packages for the signed Sandbox release.

## Public website on 16 December 2026

The privileged installer checks each parent of its package directory. The runtime home uses mode 0700.
Use separate package and binary directories under the root-owned prefix. Keep the runtime home and jail private.

The registry build verifies the published dependency versions together. The earlier grouped test results do not provide a separate count for each adapter version.

## Cloudflare deployment archive on 16 December 2026

The generated module requires the shared client feature. Each adapter also needs its own client group.
A workspace build can use generated source that differs from the published archive at the same version.
Check the generated request alias and the edit request type together before changing package versions.

The registry build compiles the client crates before the deployment adapter. A later adapter failure can identify a separate request type mismatch.

## Public Linux sample on 16 December 2026

[Run 49704645862](https://github.com/ewe-studios/ewe-sandbox/actions/runs/49704645862) verifies the released guest and kernel.
Firecracker returns `Hello from the sandbox.`
The privileged installer checks package directory ownership. Separate the package paths from the private home and keep its permissions.

## Two-agent Firecracker check on 16 December 2026

The [failed hosted build](https://github.com/ewe-studios/ewe_platform/actions/runs/49700324346/job/153095795665) sent the example directory to Docker.
Cargo needs the root workspace to resolve inherited settings. Export tracked workspace inputs from the selected commit.
The disk builder starts a guest to add files. Configure the jail before building the disk.
Bind the empty storage directories before installation writes assets.

[Agent guest guide](../../backends/foundation_sandbox/docs/guides/local/how-to-run-guests-with-a-selected-kernel.md#start-an-agent-guest) · [Issue 2585](https://github.com/ewe-studios/ewe_platform/issues/2585)

## Linux libkrun and stable Cargo on 16 December 2026

The [hosted reader build](https://github.com/ewe-studios/ewe_platform/actions/runs/49707480764) loads nightly compiler settings from mise.
Stable Cargo rejects these settings before compilation. Install the checksum-verified protocol compiler separately.
Use the release toolchain for the linked operator.

[Agent guest guide](../../backends/foundation_sandbox/docs/guides/local/how-to-run-guests-with-a-selected-kernel.md#start-an-agent-guest) · [Issue 2587](https://github.com/ewe-studios/ewe_platform/issues/2587)

## Registry compatibility on 16 December 2026

Withdrawing a package prevents new selections. It leaves existing lockfiles unchanged.
Check both the registry index and each tracked lockfile before closing a compatibility report.
The strict catalog reader has a separate version line.

The Worker creation request and the edit request previously shared a generated type.
Changing the creation schema can rename the type used by edits and responses.
Check the request bytes and assignments to existing public types in the same consumer.

## Firecracker build libraries on 16 December 2026

The build script links the shared system call filter library. The static operator needs the archive.
Check both paths before compiling the linked operator.

## Cloudflare package checks on 16 December 2026

A workspace test uses the local generated clients. An extracted package resolves published dependencies.
The same deployment source can pass all workspace tests and fail archive compilation.
A consumer that passes a group object between two clients detects a split in their shared type versions.

## Partial ownership on 16 December 2026

A list of confirmed versions alone cannot distinguish a rejected second request from a lost response.
The original provider also kept both versions in memory until the last write.
When that write and cleanup failed, a new client found no record and sent no cleanup request.
Reserve the record first. Record the next intent with the confirmed version.
A persistent storage failure can prevent confirmation from reaching disk. Keep the earlier intent and report the errors.

The hosted client job and the provider suite exercise different boundaries.
The provider suite verifies that stopping one emulator leaves a second instance available.
The hosted client job checks communication with the emulator.

The linked operator needs generated manifests before Cargo can read its local dependencies.
A prepared checkout can pass the locked dependency check while a clean update stops before resolution.

## Published type names on 16 December 2026

The first request in a group can change when one operation receives its own type.
Keep the published name of the shared type for the remaining operations.
Cargo needs the real source targets for dependency resolution. Copying only the manifests does not prepare a clean checkout.

## Authentication profiles on 16 December 2026

The native route fixture checks the relying party domain during startup. The standard server-test profile skips this initialization.

## Compile conditions on 19 December 2026

The Worker entry feature controls the only caller of the personal host helper.
Runtime Access settings cannot remove an unused function from a build.
The sandbox package also has distinct failures in test compilation, naming, function length and formatting.
Run 50254630647 shows why a single profile cannot verify the package.

## Worker build verification on 19 December 2026

The no-default build reproduces the unused helper failure. The default build includes its caller.
The Mac toolchain linker cannot load its compiler library. The Homebrew WebAssembly linker builds the offline fixture.
Use the repository package recipe for strict Clippy. Its dependency exclusion keeps the separate drawing warning in #2557 outside this check.

## Sandbox feature checks on 19 December 2026

The status test dispatches an in-memory request. The same executor as the container contract keeps it available without the optional pool.
Extracting the identifier logic alone leaves the opening function above the line limit.
The router helper preserves the order of service registration and the direct container calls.
The pinned formatter reproduces all 43 formatting-only changes. The package checks also require explicit conversion of a test index.

## WebAssembly network clock

The native clock uses the standard instant type. The WebAssembly clock uses a distinct instant type.
Both the data plane and its callers must use the clock abstraction to keep the deadlines compatible.

## Artifact cache feature selection

The Firecracker feature can build without the control feature. The previous fallback method always returned an empty result.
Selecting the lookup at compile time keeps the native path and removes the unused method receiver.

## Deployment test dependencies

The deployment features omit the optional control test module. A registry test can supply its own host interfaces.
The Access setup helper needs the same feature condition as its only test.

## Independent operator test

The operator includes image verification without the optional image test module on macOS.
A private directory inside the package keeps each corruption test independent of other feature selections.

## Linux guest authentication

The Mac excludes the native authentication module when only `guest-services` is active. Linux includes it.
The old helper returns the input context without using its receiver. The guest can forward the context directly after authentication.

## Cloudflare publisher naming

The new recovery path uses a deployment object and a deployment state. Their old names differ by one letter.
The strict lint check rejects the names in multiple profiles. The publisher name now identifies its role.

## Provisioning test setup

The command profile includes the interruption test. The narrower deployment profile excludes it.
A separate helper prepares the upload steps and keeps the test below the function length limit.

## Linux profile coverage

The Linux guest build and the command profile expose different lint failures.
The final Linux run includes the guest, operator, installer and Cloudflare profiles. It needs no warning exceptions.

## Shared Cloudflare proof boundaries

The same-name workload check verifies both saved owner routes and independent cleanup.
Agent model completion needs a separate proof through the agent service.
Use separate agent storage and deterministic model routes for both projects.
See the [personal agent prerequisites](../completed/83-agent-rpc-serving-system/progress.md#hosted-personal-agent-prerequisites-on-20-december-2026).

The native paired runner uses each disposable Worker's saved owner profile and verifies its exact Access application.
Distinct model replies check routing. The exact prompt and answer history check upstream state isolation.
The local paired proof sends a second turn through one owner and checks that both sessions can be removed.
[Paired personal agent guide](../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-verify-paired-personal-agent-workers.md)

## The linked operator has a separate lock file

A direct dependency can already exist in the workspace lock and still change the linked operator graph.
Regenerate the operator lock when a dependency changes in a crate it uses.
Check the pinned source first. Then check the locked graph for both Linux targets.
A clean checkout fails earlier because it lacks the generated monitor and event library sources.
[Prepared lock issue #2759](https://github.com/ewe-studios/ewe_platform/issues/2759) · [Clean checkout issue #2577](https://github.com/ewe-studios/ewe_platform/issues/2577)

## Managed update jobs and prepared product graphs

A sibling updater job can succeed while the Cargo update job fails.
Read the failed Cargo job before drawing a conclusion about the workspace resolver.
Its MiniJinja attempt selects a major version that removes a named Cargo feature.
The checked-in 2.21.0 lock still resolves.
[Failed Cargo updater](https://github.com/ewe-studios/ewe_platform/actions/runs/50123020067/job/154549930105)

The Firecracker preparation command uses a pinned upstream revision and a verified event library archive.
A clean Actions checkout can run this command before it resolves the linked operator.
This preserves the release dependency graph.
A managed updater cannot use that job result as its own successful run.
[Clean graph issue #2577](https://github.com/ewe-studios/ewe_platform/issues/2577)

## The Windows shell changes during provisioning

OpenSSH starts before the guest selects PowerShell 7.
Start Windows PowerShell explicitly for the readiness command.
PowerShell 7 can reduce a child process exit status to 0 or 1.
Read a checked status byte for the three provisioning states. Preserve connection failures as errors.
The local fixture verifies the host task. The hosted guest then passes readiness, package checks, and shutdown.
[Passing guest job](https://github.com/ewe-studios/ewe_platform/actions/runs/50675851496/job/156387638608)
[Issue #2747](https://github.com/ewe-studios/ewe_platform/issues/2747)

## MiniJinja uses owned templates without the loader flag

MiniJinja 2.21 defines the loader flag as an empty feature.
The owned-template method works with the default features and retains the template data after the function returns.
MiniJinja 3.1 keeps that method and changes the argument type for rendering.
The packager still uses the 2.21 rendering interface.
[MiniJinja issue #2764](https://github.com/ewe-studios/ewe_platform/issues/2764)

## Registrar supervision uses the default feature set

The current registrar has no Cargo feature named `testing`.
Use the default feature set. The nine focused supervision tests pass with it.
[Verification command issue #2765](https://github.com/ewe-studios/ewe_platform/issues/2765)

## Check every nested lock after a shared dependency change

The Plan task stops at the first stale nested lock.
After repairing one edge, check all the tracked locks with the same full metadata command.
The Cloudflare demo and linked Linux operator use different lock files.
Both must record the direct dependency of the Cloudflare deployment library.
[Demo lock issue #2788](https://github.com/ewe-studios/ewe_platform/issues/2788)

## Generated client packages and transport releases must match

The source workspace can use a new transport method from a path dependency.
The normalized Deployment archive uses the public version of that transport package.
The published NetIO version lacks the redirect control for authenticated provider requests.
The private grouped archive check must include all changed producer packages.
Compare the locked candidate checksums with the actual archives to confirm the dependency selection.
The three-package check passes. Public registry acceptance still needs compatible published versions.
[NetIO issue #2792](https://github.com/ewe-studios/ewe_platform/issues/2792) · [Workers issue #2586](https://github.com/ewe-studios/ewe_platform/issues/2586)

## Acceptance evidence has a revision and scope

A passing Plan confirms the planner and dependency resolution.
The package audit also needs its remaining jobs to finish successfully.
A canceled matrix fails the aggregate even when the Plan succeeds.

The original Google Cloud feature accepts the localgcp and REST proofs.
The later native live check has an explicit separate provider test.
The two-agent guest feature requires the four host combinations. The later hosted repeat has its own issue.
Keep both later verification records open until they have results.

A green credential gate can report a skipped live test.
The historical real service proof runs locally. The manual hosted run has no receipt.
At this review, Feature 00 still requires the hosted result. The owner later changes that condition.

## Prepare the pinned source before the operator dependency update

The clean hosted check prepares the linked Firecracker source before Cargo resolves the operator lock.
Both Linux target graphs pass before and after the registry update.
The check preserves Git source revisions and limits tracked changes to the operator lock.
The separate workspace Dependabot requirement still needs its own successful update.
[Hosted operator check](https://github.com/ewe-studios/ewe_platform/actions/runs/50722186837) · [Operator lock patch](https://github.com/ewe-studios/ewe_platform/actions/runs/50722186837/artifacts/17405344151) · [Issue #2577](https://github.com/ewe-studios/ewe_platform/issues/2577) · [Issue #447](https://github.com/ewe-studios/ewe_platform/issues/447)

## Local live proof and optional hosted repetition

On 21 December 2026, the owner accepts the four real key service tests from 28 November.
The [original receipt](progress.md#feature-04-result-2026-11-28) records results and provider cleanup.
A green credential gate confirms the skip behavior when credentials are absent.
The [optional hosted check](../../.workbenches/sandbox-agent-closure/tasks/06-release-and-safety/task.md#optional-hosted-key-service-check) can repeat the live proof when the owner supplies credentials.
The current Feature 00 acceptance uses the earlier real provider results.

## High-severity acceptance scope

On 21 December 2026, the owner confirms the scope of Feature 15.
Keep the 17 original issue rows and their evidence, including #447.
For additional high-severity issues, check the direct effect on sandbox or agent serving.
Include shared dependency defects with that effect.
Unrelated user interface (UI) and other lane defects have separate acceptance conditions.
The repository-wide issue counts record the former scope.

The issue scope does not change the full master audit in Feature 11.
The [acceptance ledger](acceptance.md) keeps these two gates separate.
[Feature 15 scope](features/15-open-high-issues/feature.md#1-goal)

## Accept the local network clock and firmware proofs

The owner accepts the local checks for #2641 and #2456 on 21 December 2026.
Both issues close as completed.
The clock repair passes ten native tests and five sandbox WebAssembly profiles.
The firmware repair passes both strict feature profiles.
A separate hosted audit reports an unused receiver and an unused import.
The two closed issues have direct passing evidence. The full master audit remains a separate acceptance condition.
[Closure record](progress.md#close-the-network-clock-and-private-firmware-issues-on-21-december-2026)

## Public request type alignment on 21 December 2026

A new NetIO archive can verify independently while its generated clients fail against an earlier public API common archive.
The request types differ between the two versions.
The new grouped archive check reports 232 type mismatches in Workers 0.3.0.
The earlier #2307 repair updates API common, the shared Deployment re-export and the generated consumers together.
The [seven-package plan](progress.md#targeted-seven-package-release-on-21-december-2026) repeats that dependency-boundary verification.
[Issue #2810](https://github.com/ewe-studios/ewe_platform/issues/2810)
The public NetIO 0.0.22 checksum matches the verified temporary registry archive.
[Publication receipt](progress.md#public-netio-0022-on-21-december-2026)

## Test the public client types from a separate application

A generated package can compile while its public functions reject the shared client.
The Cloudflare Deployment package exports 40 older clients beyond the three clients that its own code uses directly.
The [consumer check](progress.md#cloudflare-consumer-check-on-21-december-2026) passes the same client and request builder to each group.
All 40 older groups reject those types. Check each public group before releasing the combined package.

## Match the archive to the issue

The [first six public releases](progress.md#first-six-public-archives-on-21-december-2026) include the corrected Workers creation request.
Issue #2586 concerns the package that calls this request.
A passing Workers archive cannot prove that the default Cloudflare Deployment archive builds.
Record the consuming package check separately from the provider tests and the registry receipt.

## Verify each release against its original source

Pull request [#2802](https://github.com/ewe-studios/ewe_platform/pull/2802) includes the first five client batches.
The squash commit combines their changes under a new revision.
Each archive still identifies the original source commit.
Use that revision and the public checksum to verify each download.
Compare later release changes with the last included batch to avoid replaying the earlier changes.

## Feature 17 installation checks

A successful `ewe_sandbox doctor` result means that at least one driver works.
The basic check does not verify the guest image or its matching kernel.
[Issue 2825](https://github.com/ewe-studios/ewe_platform/issues/2825) tracks these gaps.
Windows requires a remote execution host.
[Issue 2826](https://github.com/ewe-studios/ewe_platform/issues/2826) tracks the old operator name in the Windows installation error.
Use `ewe_sandbox` in the guide. Keep preview task recovery separate from the signed 0.0.10 installation steps.

## Default and explicit driver checks

A basic probe checks a runtime. It cannot establish that a named guest starts.
The default check needs the installed catalog, guest disks, preset disks and a matching kernel.
An explicit driver can use a custom disk. Missing release assets do not disable that driver.
Windows needs a remote host. The package check must verify the operator name and the guide link.

The [hosted package checks](../../.workbenches/sandbox-external-verification/tasks/03-hosted-package-checks/task.md) require the repaired binaries.
A manual run skips public release publication but can upload two private Docker images.
This distinguishes package verification from physical Windows and offsite access checks.

## Master audit queue

The default [GitHub queue](https://docs.github.com/en/actions/how-tos/write-workflows/choose-when-workflows-run/control-workflow-concurrency) permits one pending run.
A new push replaces that run even when the active run continues.
Use `max` on master to preserve pending audits within the queue limit.
Use `single` for pull requests because GitHub rejects `max` with active cancellation.
Check both the template and the evaluated event values.
The [GitHub schema](https://github.com/actions/languageservices/blob/8e5973b4c9a14ebd526a44799823ac168dbcd291/workflow-parser/src/workflow-v1.0.json) supports the queue key before the pinned local validator does.

## Root Cargo security update on 21 December 2026

The [root security job](https://github.com/ewe-studios/ewe_platform/actions/runs/50902885784/job/157127604391) reports four errors after the workspace adopts Rust 1.98.
The earlier MiniJinja loader error does not appear in this security job.
Deno dependencies still require Hickory 0.25. The default `libsql` features select the affected parser and certificate library.
A local database check with only the core feature misses these paths.
Use the [workspace dependency evidence](../../.workbenches/sandbox-agent-closure/tasks/06-release-and-safety/dependency-audit.md#root-cargo-security-update-on-21-december-2026) for Feature 15.
The separate operator check covers a different lock file.
