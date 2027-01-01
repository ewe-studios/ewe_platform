# Spec 92 Progress: closing specs 77 and 83

**Current status, 21 December 2026.** Sixteen of 18 features meet their acceptance conditions.
Features 11 and 15 remain open. See the [acceptance review](acceptance.md).

_Historical checkpoint: 29 November 2026._

## Status at a glance

| Feature | State |
|---|---|
| 00 Live proof on the real services | in review: pull request #1144 fixes the Cloudflare create stall; #1055 (moto) merged; T5 (Vault Transit) and T6 (WebCrypto) are in pull request #1225 |
| 01 DST fidelity: the real registry | stages A merged (#1116); stage B #1130 and stage C #1136 in review |
| 02 Sandbox follow-ups | in review: pull request #1111, 12 issues closed, #1104 fixed |
| 03 GCP KMS over gRPC | in review: pull request #1121, conflicts resolved |
| 04 Live cloud resources with the CLI | done: pull request #1103 merged; four live tests passed on 2026-11-28 |
| 08 Agent service names and host separation | The Worker WebAssembly build passes with the user acceptance test (UAT) profile. Native tests and the Worker restart proof are in progress. |
| 05 Remove the auth back edge from connectrpc | in review: new crate `foundation_connectrpc_auth`; fixes #1107 and #756 |

## What is already true

Specs 77 and 83 are merged on `master` (`348620340`, then `39cd005f1` and `c9a913dc0`). The
combined pull request #1009 and the dependency pull request #1040 are merged.

The owner rejected spec 77 feature 16 (Docker Sandboxes, `sbx`) on 2026-11-27; decision D18.

The owner confirms that `CLOUDFLARE_ACCOUNT_ID` and `CLOUDFLARE_WORKERS_AI_API_TOKEN` are in
the shell environment and in `~/.userenv`, which unblocks spec 83 feature 00 task T7.

## Merged on 2026-11-28

#1116 (the `Wait` re-drive), #1055 (moto for AWS KMS), #1049 (the DST workspace isolation),
#1103 (the live AWS and Google Cloud KMS proof), #1102 (the three master failures), #1075
(the wasm `has_root` fix) and #1145 (the Linux `is_ok_and` repair of #1102).

Master red for Linux after #1102: its clippy rewrite called `is_some_and` on a `Result`, and
`control_from_cmdline` compiles only on Linux. #1145 repairs it. macOS clippy cannot see
`cfg(target_os = "linux")` code; the amd64 CI image can.

## Feature 01: the deterministic simulation test (DST) turn hang

- **Stage A** (merged): `Stream::Wait` means "the queue is empty; run the producer and check
  again". The parking adapters treated it as `Pending` and parked on a wake that a
  single-threaded engine never sends. `WakeableStream` gained `drives_its_producer()` and
  `can_make_progress()`; the five adapters re-poll a driving stream with a bounded budget
  (`DEFAULT_WAIT_REDRIVE_BUDGET`, 100 on native, 1 on wasm). It also fixed #1108 and #1109.
- **Stage B** (#1130): the real `LocalInstanceRegistry` and `AgentSession` run under the
  simulator; `ScriptedCatalog` is the only fake. `foundation_ai` splits `testing-mock` from
  `testing`, and `foundation_ai_agentrpc` gains `dst`. Closes #908.
- **Stage C** (#1136): `run_until` no longer counts the executing task (#1128); the adapters
  also re-drive `Init` and `Pending` (#1129). The DST turn now goes through
  `AgentServiceClient::chat_stream` over the in-memory network.

## Feature 02: sandbox follow-ups

Pull request #1111 closes #966, #969, #970, #972, #935, #1013, #1022, #1023, #977, #978,
#1008 and #1106. #1095 (the Firecracker guest network) waits for a Linux host with KVM.

**#1104 root cause:** `tests/slave/support.rs` started a second valtron pool and leaked the
process-wide lifecycle guard with `mem::forget(initialize_pool(1, Some(4)))`. Every later
`pool()` call blocked on the gate, which held `serve::tcp_accepts_the_token` and
`serve::tcp_needs_token` for two hours. The tests now use the one shared test pool.

Linux run in the amd64 CI image: 311 passed, 19 failed. Every failure is an emulation limit
(one syscall qemu does not implement, and the fixed 5 s call deadline); #1137 records it.

## Feature 00 task T2: the Cloudflare create (2026-11-28)

The create timeout has two causes.

1. `ControlService::create` pulled the create progress iterator again in the same poll after
   `Stream::Wait`. The iterator is a driving valtron stream: `Wait` means that the queue is
   empty and that it must run again. On the single-threaded wasm host that loop starved the
   event loop, so the create never finished and the Worker stopped answering. The service
   now parks on the injected timer for `SandboxLimits::create_poll_interval` (4 ms). The
   Worker installs a JavaScript `setTimeout` timer in its `Ctx`: the executor's wasm timer
   drove the engine from inside the poll, re-entered the create task at
   `WorkerContainer::running`, and crashed the wasm instance on the runner (`Critical
   error`, then `Cannot invoke closure from previous WASM instance`). A self-wake instead
   wedged the local Worker, so the timer remains. The test
   `tests/control/service_create.rs` fails on the old code.
   The remote create uses the Worker's container boot deadline
   (`CloudflareConfig::boot_timeout`, 60 s) for the whole stream. The runner's create took
   23.8 s, so the unary defaults (5 s, then 10 s) were too short.
2. The slave did not detect the Cloudflare container runtime: the runtime writes neither
   `/.dockerenv` nor `/run/.containerenv`. The slave ran the virtual-machine boot duties,
   failed, and never listened on the slave port. It now also treats the `CLOUDFLARE_*`
   environment as a container (issue #1133).

Local result on macOS with `wrangler dev --local`: a create returns `Created` and the Worker
stays healthy. The local host runs the amd64 container under emulation, so the timings
depend heavily on the machine load.

The three follow-up defects are fixed on the same branch.

- #1140: the Worker route reads the sandbox identifier from one Connect envelope, so
  `Exec` and `FileRead` reach the Durable Object. A unary call keeps its bare JSON body.
- #1141: the Connect client decodes a gzip unary body that carries no `Content-Encoding`,
  and a body that a proxy compressed twice. The edge that fronts the local Worker
  compresses a chunked body and omits the header.
- #1142: the sandbox Durable Object builds its model configuration from `MODEL_*`, so a
  model spec reaches the model driver.

A second runner run (job `140770667220`) passed 7 tests: creates, `Exec` and the
container `Get` work, and the closure errors are gone. Two failures remained.

- A stop crash: `cleanup` asked `ContainerApi::running` on a container that had stopped.
  The Cloudflare host throws `Critical error` instead of answering false, and the Durable
  Object went down. The substrate handle now remembers that it destroyed the container,
  destroys at most once, and never reads the host state. A fake container that panics on
  `running` proves the old code fails.
- The 5 s call deadline: the runner's first `Exec` stream ended at 5.1 s because the
  transport read timeout was `rpc_timeout`, and `FileWriteBegin` answered 504 at 5.0 s
  because the slave call used `rpc_timeout`. `CloudflareConfig::call_timeout` (default
  30 s) is now the deadline for one call; the Durable Object applies it and the remote
  client uses it for `rpc_timeout`.

A third runner run (job `140784573393`) passed 11 tests: creates, `Exec`, the container
`Get`, the file writes and the model sandbox work. Four failures remained, now addressed.

- The index Durable Object read a `js_sys::Map` with `Object::values`, so `List` was always
  empty on a real Worker. It iterates the Map values now.
- An `Exec` stream error was replaced with `StreamLost`, which hid its cause. The reported
  error reaches the caller now, so the next runner log names the stage.
- The stop test counted the runtime's `proxy-everything` sidecar: its name contains
  `ewe-sandbox` and it stays after a stop. The e2e helper counts only the workload
  container.
- A relative guest path joins the workdir now (#1154), with the rule in `shared/spec`.

The end-to-end suite on this macOS host reports 13 passed and 4 failed on a fresh Worker,
which matches the runner's count. The four local failures are the same four as on the
runner. A container that starts under emulation can still exit during the start, so a run
on this host is not always the same.

A fourth runner run (job `140809210247`) passed 13 tests. Four failures remained, now
addressed. The `List` and the `index_put_delete_list` tests pass.

- `no_internet`: the runner answered `port error: Cannot perform I/O on behalf of a
  different Durable Object (I/O type: TcpPortState)`. A Cloudflare container is an
  input/output object of the Durable Object that made it. The Worker adapter kept one
  `worker::Container` for its whole life. It now holds the Durable Object state and asks
  it for the container at each call, so the container and the TCP port belong to the
  object that uses them. This change does not remove the error. The error comes from the
  local container runtime (issue #1221): in one `wrangler dev` process, the first
  container's port works, and every later container's port fails. This was shown with one
  test at a time on a fresh Worker: `no_internet` passes the first time and fails the
  second time; `two_sandboxes` starts both containers and then fails on the first
  sandbox's `run`.
- `stop`: the stop found a workload container after the destroy. The substrate handle
  marked the container as destroyed even when the destroy call failed, so `cleanup`
  skipped its only second chance. It sets the flag only after a successful destroy. The
  fake container fails one destroy, and `cleanup_retries_a_failed_destroy` fails on the
  old code. The stop test waits up to 10 s for the runtime to remove the container and
  prints the remaining names. On a clean run the stop test passes; in the full suite it
  finds the containers that the two panicking tests above left, so #1221 causes this
  failure too.
- `two_sandboxes`: the relative path `tmp/a` joins the workdir (`/workspace/tmp/a`), and a
  write does not make a missing parent. The test now runs `mkdir -p /workspace/tmp` first.
  The rule is recorded on #1154.
- `large_stream`: the command prints `x` then a newline. A stdout frame can end between
  the two bytes, so the old check `data.len() % 2 == 0` failed on a one-byte frame. The
  stream was correct; the check now follows the pattern across frame boundaries and
  checks the order. The test now fails at the `Exec` call because of #1221, not at its
  byte check.

The `sandbox-cloudflare` job stays red until #1221 is decided. The suite needs more than
one container in one `wrangler dev` process, and the local runtime refuses the port of
every container after the first. The production runtime is not affected.

The typed limit landed on `fix/ws-sandbox` (2026-11-29, #1221). `port_error_from_text`
now names the runtime rule: a Durable Object may only perform input/output on its own
state, and the port is an `TcpPortState`. The text becomes `PortError::PortOwnerMismatch`
and then `SandboxError::LocalContainerPortLimit`, so a create fails fast with the limit
instead of retrying to a boot timeout. The worker adapter reads the port error from
`get_tcp_port` through the same rule. Tests: `port_owner_mismatch_text_match`,
`port_owner_mismatch_maps_to_the_typed_limit` and
`remote_port_owner_mismatch_is_the_typed_limit`. The local e2e tests still skip without
the `dual-container` feature, and the upstream report holds the reproduction.

A native boundary test also caught that `shared/control/service.rs` read `boot_timeout`
directly. `SandboxLimits::create_deadline()` gives the value, and the remote client reads
that accessor.

## Feature 00 tasks T5 and T6: Vault Transit and WebCrypto (2026-11-28)

**T5, Vault Transit in the sandbox job.** The test now reads `VAULT_ADDR` and `VAULT_TOKEN`.
When `VAULT_ADDR` is set, it uses the dev server of
`ci/local-services/docker-compose.yml`. When it is absent, the test starts the same pinned
image in a container. A Vault dev server mounts no secrets engine, so the test now enables
Transit before it creates the derived key. Before this change the key call returned 404 and
the test returned as a skip, so the backend had no live proof.

The `sandbox-e2e` job starts the Vault server with `--wait`, runs `vault-init` as a one-off
with `run --rm`, runs
`cargo test -p foundation_auth --features testing --profile uat kms_vault_transit`, and
stops the services with a trap on every path. The job fails when the output names a skip,
when the output holds no `1 passed` line, and when the output holds no
`vault_transit_seals_and_opens` case. The filter has no `kms::` prefix: the target root is
`tests/kms/mod.rs`, so the test is `kms_vault_transit::vault_transit_seals_and_opens`. A
`kms::` filter selects no case and looks green.

Local result, from a clean state (`down -v` first): `up -d --wait vault`,
`run -T --rm vault-init`, then
`cargo test -p foundation_auth --features testing --profile uat kms_vault_transit` gave
`test kms_vault_transit::vault_transit_seals_and_opens ... ok` and `1 passed; 0 failed`.

**T6, WebCrypto in the browser job.** `foundation_auth/tests/wasm/webcrypto_sealer_tests.rs`
is a `wasm-bindgen-test` target. It seals a payload, opens it back, refuses a different
record and proves that `crypto.subtle.exportKey` rejects the sealer's key. The `wasm-tests`
job runs it in headless Chromium with
`wasm-testbed test bindgen-web backends/foundation_auth --features secret,wasm-kek`.

`WebCryptoSealer::crypto_key()` is new public API, so `foundation_auth` moves to `0.0.17`
and every workspace consumer matches. The native test suites are marked native only, and
their file-system and database dev-dependencies sit behind
`cfg(not(target_arch = "wasm32"))`. Without that, the wasm test build compiled them and
failed in `socket2`.

Local result: headless Chromium ran the case through `wasm-testbed`:
`1 passed; 0 failed`.

## Feature 04 result (2026-11-28)

`foundation-ci live-kms` passed against the real services:

| Item | Value |
|---|---|
| AWS region | `us-east-1` |
| GCP project, location | `ewestudiosnigeria`, `global` |
| Tests | 4 passed, 0 failed |
| Teardown | done: both AWS keys are `PendingDeletion` (7 days) and both aliases are deleted |

The Google Cloud key ring and two key entries stay listed. Google Cloud cannot delete a key
ring, and it keeps a key entry until every version finishes destruction. The run destroys
every version.

- **#1113** (`severity: medium`, fixed): a run after a teardown found a key with every version
  scheduled for destruction, and the destroyed version was still the primary. The task now
  creates a version when none is enabled and makes the newest enabled version the primary.
- **#1114** (`severity: low`, open): the teardown should retry a transient precondition error
  right after the billing link.

## Feature 05 result (2026-11-28)

The auth layer now sits above the RPC crate.

- New crate `backends/foundation_connectrpc_auth` holds the moved
  `foundation_connectrpc/src/shared/auth.rs`: `AuthFunc`, `JwtAuthenticator`,
  `CompositeAuthenticator`, `PerProcedureAuth`, `AuthzInterceptor`,
  `ClientAuthInterceptor`, `authenticate_request`, `bearer_token`,
  `infer_protocol` and `infer_procedure`.
- `foundation_connectrpc` declares no `foundation_auth` on native or wasm, and
  the `auth` feature is gone from the crate and from `rpc`.
  `cargo tree -p foundation_connectrpc -e normal` prints no `foundation_auth`.
  This closes #1107 (the package cycle) and #756 (the wasm glue in `rpc`).
- `foundation_ai_agentrpc` and `foundation_ai_agentrpc_dst` import the interceptor
  and the caller lookup from the new crate.
- The moved `auth_tests` pass 26 tests and `client_auth_interceptor_tests` pass
  4 tests in the new crate. The `foundation_connectrpc` suite passes 275 tests
  across 36 targets, and the `foundation_ai_agentrpc` suite passes 149 tests
  across 32 target results.
- Every nested `Cargo.lock` that takes the two crates by path is regenerated,
  and `cargo run -p foundation_ci -- check-lockfiles` passes. That command also
  found 17 stale lockfiles from the spec 71 merge, now refreshed (#1239).
- The wasm `rpc` check passes with zero warnings. `web-sys` is optional now and
  only `wasm-fetch` enables it: the auth removal had left it unused.
- Clippy passes with `--no-deps` and `-D warnings`, the flags that `ci.py`
  uses. Without `--no-deps`, a pre-existing `unused_async` warning in
  `foundation_db` fails the run; #1226 records it.
- `foundation_gcp_kms` and the `foundation_ai_agentrpc_dst` workspace build, so
  the cycle is gone for both crates that need the RPC client and `foundation_auth`.
- The pull request is #1228.

## Today's findings

- **#1239** (`high`, fixed by feature 05): the spec 71 merge left 17 nested `Cargo.lock`
  files stale, so `ci.py check-lockfiles` failed on master. Each one is regenerated.
- **#1236** (`high`, fixed by feature 05): `foundation_ai_agentrpc/tests/native_shutdown_tests.rs`
  passed a stale `env` argument to `guarded_turn`, so `cargo test -p foundation_ai_agentrpc`
  did not compile on master. The test now matches the six-argument signature.
- **#1226** (`low`, open): `foundation_db` reports `unused_async` on native without
  `turso` or `libsql`. CI does not see it because clippy runs with `--no-deps`.
- **#1125** (`high`, fixed by #1144): `ControlService::create` spun on `Stream::Wait` in a
  synchronous loop on the single-threaded wasm host, so the Durable Object stopped answering.
- **#1133** (`high`, fixed by #1144): the slave did not recognise the Cloudflare container
  runtime, because it checked only `/.dockerenv` and `/run/.containerenv`.
- **#1140**, **#1141**, **#1142** (`high`, in #1144): the next Cloudflare failures: a
  streaming scoped call refused by the route check, a gzip unary body decoded as JSON, and a
  missing model configuration in the Durable Object.
- **#1107** (`high`, feature 05): the optional `foundation_auth` dependency makes a Cargo
  cycle that blocks any crate that needs both.
- **#1105**, **#1110**, **#1117**, **#1118**, **#1119**, **#1122**, **#1137**, **#1138**,
  **#1139**: medium and low items that wait their turn.

## Next

1. Merge the open pull requests in the order the continuous integration (CI) agent holds:
   #1144 → #1121 → #1111 → #1112 → #1130 → #1136 → #1123.
2. One full `packages=all` run on the final master; close #1104 with its `sandbox-e2e` link.
3. Review feature 05: the new `foundation_connectrpc_auth` crate is in review.
4. The Cloudflare demo under `examples/`, after #1144 merges.

## Feature 02 task T11: the Firecracker guest network (2026-11-28)

The guest has a network through a new helper program, `agent-fc-net`, and the shared
smoltcp data plane. The design changed from the issue text, because a TAP device has
one holder in the Linux kernel (see `learnings.md`).

- `agent-fc-net` makes a private user and network namespace, creates the persistent
  TAP device, opens an `AF_PACKET` socket on it, starts Firecracker in the namespace,
  and copies frames between the packet socket and descriptor 3. Descriptor 3 is one
  end of a Unix datagram pair that the control plane passed.
- The control plane runs the smoltcp stack in Ethernet mode over its end of the pair
  and relays the configured TCP and UDP ports to host services. The guest sees only
  the stack: there is no host route, no firewall rule and no NAT rule.
- `FirecrackerDriver::with_network` enables `NetworkMode::Host`. The default driver
  still refuses it, and the probe reports the capability only when it is configured.
- The slave applies `ewe.net=<address>/<prefix>,<gateway>` from the kernel command
  line at boot. `net.ifnames=0` keeps the guest name `eth0`.
- The namespace ends with its last holder. The helper has a parent-death signal from
  the control plane, and Firecracker has one from the helper. A stop signals the saved
  process handle; there is no `pkill`.
- Tests: the Ethernet path with two stacks over an in-memory wire runs on every
  operating system; the slave command-line parser has Linux tests; `e2e_host_network`
  runs only on the KVM runner, because it is the only host with `/dev/kvm`,
  `/dev/net/tun` and unprivileged user namespaces. #1095 stays open until that row is
  green on the runner.

## The create stream burns the Durable Object CPU (2026-11-28)

- `fix/create-cpu` (commits `c47b54ac6`, `21524c835`, `c28dd38ad`): the stream
  bridges no longer wake their own consumer after the re-drive budget, and an
  `Ignore` from a driving stream counts against that budget. Tests:
  `parking_future_stream_does_not_self_wake_a_driving_stream`,
  `ready_future_does_not_self_wake_a_driving_stream`,
  `parking_future_stream_bounds_a_run_of_ignores` and
  `create_readiness_parks_on_the_timer_once_per_attempt`.
- Measurement: a fake container with 40 `NotListening` answers gives 42
  fetches, 41 timer waits, 28 pulls and 4 progress points in 21 ms. The
  readiness wait parks on the injected timer, so it is not a poll loop.
- Live: a preview `sandbox_worker` still resets the Durable Object at
  `cpuTime=62000`. The probes put the stall at the 795-byte `storage.put`
  inside the create task; the storage promise's waker never fires. #1283.
- The demo preview cannot create: its `/api/sandboxes` sends a bare JSON body to
  the streaming `Create` route (#1284).
- Next: move Durable Object storage writes off the valtron engine on wasm, then
  run one create on a preview.

## The create task defers record writes to the host (2026-11-28)

Feature 10 of the spec closes the remaining stall of #1283.

- The shared layer gains the `RecordWriter` seam. `defer` queues a write and
  returns at once. `defer_remove` queues a removal. `flush` writes the queue in
  order on the caller's async task. `StoreRecordWriter` writes through a
  `RecordStore`. A failed operation stays at the front of the queue.
- `CloudflareHost` carries the writer. `CloudflareHost::from_state` builds
  `WorkerRecordWriter` over the Worker storage and the record store. A native
  manager builds `StoreRecordWriter` over its own store. Only the wasm adapter
  names the `worker` crate.
- `SandboxProvider::create_on_host` prepares the record on the host coroutine:
  the image, the driver, the identifier and the first record. `ControlService::create`
  uses it. The create task defers later writes and never awaits the store.
- `DoControlPlane::handle` flushes the queue before each frame of a streaming
  answer. A failed flush removes the record and sends the typed error frame.
- Tests: B1 `the_create_task_never_awaits_the_store`, B2
  `the_record_lands_before_the_host_reports_created`, B3
  `a_failed_flush_leaves_no_record_and_keeps_the_operation` and
  `a_failed_host_flush_returns_the_typed_error`, B4 `the_store_sees_the_queue_order`,
  B6 `a_native_host_creates_and_lists_as_before`. The properties
  `queue_order_is_total` and `flush_failure_keeps_the_rest` use the seed file
  `tests/control/record_writer.proptest-regressions`.
- The full suite found a hung test from the stream-bridge work of #1286:
  `create_stream_wakes_on_each_progress_point` (`service_create.rs`) parks for
  ever, because its fake source returns `WakeResult::Successful` and never
  fires the callback. #1296 records it. The test now fires the callback from a
  wake thread and asserts the adapter's register-then-recheck contract. It is
  `create_stream_wakes_once_for_a_ready_source`.
- Live: the storage stall is fixed. On a deployed preview Worker the host prepare
  writes the record and the Worker index entry, and both complete. The Durable
  Object then exceeds its CPU limit at the next step: the create task awaits the
  slave `Info` fetch from inside valtron, and that JavaScript promise spins
  (#1301). The preview Worker and its container are deleted. B5 stays blocked,
  so #1283 stays open.
- The engine-side slave call needs the same host-boundary seam as the record
  write. Feature 10 is incomplete until B5 passes.

## The create task defers the slave calls to the host (2026-11-29)

This change closes the next stall of #1283 and #1301.

- The shared layer gains the `SlaveProbe` seam, next to `RecordWriter`.
  `HostSlaveProbe` holds one in-process request and answer cell. The create task
  calls `info` or `prepare` and waits on the cell. The host calls `take`, runs
  `probe.run` on the host coroutine, and calls `complete`.
- `ControlService::create` drives the probe next to the create stream. It
  selects the stream read against `requested`, runs each request on the host
  coroutine, and re-drives the stream after the answer. The create task never
  awaits a JavaScript promise. No wake must cross from workerd to valtron.
- The typed client on the host is not enough. The live probe showed `port tcp
  ready 1024` and then 32 s of CPU, because the Hypertext Transfer Protocol
  (HTTP) version 1.1 client starts its exchange with `valtron::send`. The
  `SlaveCaller` trait runs the two unary calls with a direct
  `ContainerApi::fetch` or `ServiceBinding::fetch` on the host coroutine.
  `DirectSlaveCaller` sends the Connect JSON request and reads the generated
  answer type. A fetch error becomes a retryable `unavailable` error, and the
  call deadline runs on the injected host timer.
- The create task carries the slave endpoint in the `AwaitSlave` and `Prepare`
  states, so the direct caller knows whether to use the container port or a
  service binding.
- `DoControlPlane::open` builds and injects the probe. `create_on_host` returns
  `HostCreate`, the stream plus the probe. `create_stream` and `create_ready`
  keep the direct slave call, so a native host keeps the same observable result.
- `create_on_host` resets the cell before each create, and the cell keeps an
  `inflight` flag, so a second poll does not ask again.
- Tests: `slave_info_that_never_settles_does_not_stall_the_create` proves the
  host takes the request and the create path parks, while the slave `Info`
  promise never settles. It fails on the old code, where the create task awaited
  the port promise and the host took no request.
  `the_host_runs_info_and_prepare_before_ready` proves the host delivers both
  answers and the create reports `created` after it has them. Both live in
  `tests/cloudflare/probe.rs`.
- Live proof on 2026-11-28: the preview Worker `ewe-sandbox-info-check` sent one
  enveloped `Create` and answered 200 in 1.65 s with `preparing`,
  `substrate_started`, `slave_connected`, `slave_ready` and `created` for
  `13a8ac3f4b19`. A later `List` returned that sandbox in the `ready` state. The
  Worker log held no `exceededCpu` event; the most sandbox Durable Object CPU in
  the window was 6 ms, against the 32,000 ms limit of the failed run. The
  sandboxes, the Worker and its container were deleted, and `wrangler
  containers list` held no matching entry. B5 passes; #1301 closes.
- Next: the two-sandbox demo of #1283. #1283 stays open until it passes.
- Remaining host awaits in the create task: `SubstrateHandle::exited`
  (`Container::wait_for_exit`), and `log_tail`, `kill` and `cleanup` on the
  failure paths, and the injected boot timer. They are #1308 (the exit wait),
  #1309 (the failure-path cleanup) and #1310 (the Worker timer).
- Two continuous integration (CI) findings of pull request #1302 are fixed in
  the same branch. `serve::rpc_error_variants` used the five-second default
  remote procedure call (RPC) deadline; a loaded runner returned
  `deadline_exceeded` instead of `NotFound`, so the test client now waits 60 s.
  The nested `examples/cf-sandbox-demo/Cargo.lock` was stale on master, and the
  Plan job's `--locked` check failed; the lockfile now pins `foundation_db`
  0.0.13, every nested lockfile passes `cargo metadata --locked`, and #1305 is
  closed.

## The Cloudflare sandbox demo (2026-11-28)

- The Worker re-exports the three Durable Object (DO) classes of
  `infrastructure/sandbox_worker` and adds its own `fetch` entry. The
  `sandbox_worker` crate gained an `entry` feature (on by default) so one
  WebAssembly (wasm) module holds one `fetch` export.
- The page shows the count from the sandbox index `List`, one tab per sandbox,
  a command console, a file write and read, and one agent turn per tab.
- The two model paths are the Workers AI `AI` binding and OpenRouter through the
  agent RPC catalog. The paths alternate by tab. The owner discarded the
  deterministic echo server in the container on 2026-11-28. A third path, an
  agent RPC container host that serves a GGUF file, waits for issue #1276.
- `mise run deploy` builds the static slave and the Worker module, deploys
  `ewe-sandbox-demo` and sets `OPENROUTER_API_KEY`.
  `mise run test` runs the preview proof with teardown. `mise run destroy`
  removes the persistent Worker.

The wasm check passes on 2026-11-28:

```bash
cd examples/cf-sandbox-demo
cargo check --target wasm32-unknown-unknown
```

The `cargo check` compiled the reused `sandbox_worker` with the `entry` feature
off and the demo crate with the agent RPC core, `foundation_http::wasm`, the
sandbox client and the two model paths.

The live run needs a Cloudflare API token with Workers Scripts Edit, Containers
Edit and Workers AI Read. The owner's `CLOUDFLARE_WORKERS_AI_API_TOKEN` in the
shell lists Workers scripts, but `wrangler containers list` answers
`Authentication error`, so it cannot deploy the container.

The `worker-build --release` step and the local `wrangler dev` proof were
stopped on 2026-11-28 because `/Volumes/Outside` had under 10 GiB free while
other agent lanes were building. A release build and a container image need
more space than that.

**#1232** (`severity: medium`, open): the agent RPC remote catalog requires an
API key for every model and builds the Workers AI REST provider. It has no
adapter for the Worker `AI` binding, so the demo's Workers AI tab calls the
binding directly. The OpenRouter tab uses the agent RPC catalog.

The demo URL and the per-tab results are added here after a machine with the
token permissions and enough free disk runs `mise run deploy` and
`mise run test`.

### The user-interface controls (2026-11-28)

Branch `feat/cf-demo-ui` adds these controls to the page:

- Three named create buttons: a Workers AI sandbox, an OpenRouter sandbox and a
  DO and container sandbox. Each adds one sandbox.
- A sandbox strip below the create buttons. One card holds each sandbox, with
  its own message box. The strip reads the index again after every create and
  every destroy.
- A central chat tab. The Worker route `POST /api/chat` resolves
  `@name message` against the index and calls that sandbox. An unknown name
  answers the names that exist. A message without `@name` is refused.
- A Refresh button for the index. The page does not reload.
- An Evidence panel in each sandbox tab. It runs `hostname`, `uname -a`,
  `head -n 3 /etc/os-release`, and `uptime` in the sandbox. It shows the
  sandbox identifier and the Durable Object name from the API.
- A metadata line above each answer: the model path, its service, its address
  and its protocol. The Worker sends the values in the response headers
  `x-ewe-model-path`, `x-ewe-model`, `x-ewe-model-service`,
  `x-ewe-model-address`, `x-ewe-model-protocol`, `x-ewe-sandbox-id` and
  `x-ewe-sandbox-name`. `GET /api/sandboxes` sends the same values as JSON
  fields, with `name`, `do_name` and `do_binding`.

`cargo check --target wasm32-unknown-unknown --release` passes. The release
profile finished in 5 minutes 43 seconds on 2026-11-28.

The preview Worker
`https://ewe-sandbox-demo-ui-k3f9.trinoxf.workers.dev` deployed with the Kiri
Docker runtime on 2026-11-28. The probe answers 200. The page holds the
sandbox strip, the Refresh button, the central chat, the Evidence panel and
the metadata text. `GET /api/sandboxes` answers zero sandboxes with a maximum
of three. `POST /api/chat` with `@sandbox-1 hello` answers 409 and
`there are no sandboxes; create one first`. The create stream answers
`the /ewe.sandbox.control.v1.SandboxService/Create call: Error: Durable Object
exceeded its CPU time limit and was reset.`, so the three-sandbox checks wait
for the create CPU fix. The preview Worker, its container and its managed
image are deleted. The persistent `ewe-sandbox-demo` is untouched.

**#1266** (`severity: medium`, open): `mise run deploy` ignores
`EWE_DEMO_NAME`, so it overwrites the persistent demo. A preview deploy writes
its own `wrangler.preview.toml`, as `test/live.sh` does.

## The nested stop hang (2026-11-28, root cause 2026-11-29, #1281)

`control::nested::stop_parent_stops_children` hung in 7 of 60 native runs. A
`sample` stack showed the test thread parked in `futures_executor` `block_on`
with every `valtron-worker` idle, so the first reading was a lost wake. A trace
of the stop showed the real cause: the two inner sandboxes shared one
`ScriptedSlave`, whose `Shutdown` handler exited the next queued substrate in
call order. The parallel child stops could send `Shutdown` out of launch order,
so one sandbox exited the other one's substrate, the other record failed, and
the first substrate never exited. The grace timer runs on the frozen simulated
clock, so nothing bounded the wait.

The fix gives each per-launch sandbox its own substrate, slave and endpoint
(`SimDriver::with_substrate_per_launch` with `in_memory_routed_connector`), so a
`Shutdown` exits the sandbox that sent it. `NestedHandle::terminate` now polls
the deadline before the inner stop, so the already-due 50 ms grace wins the
`select` in `nested_terminate_kills_after_the_outer_grace`. Both tests are
unignored. Proof: 300 of 300 runs of the single test and 80 of 80 runs of the
nested filter pass. See `learnings.md`.

The Linux reactor check passed in the CI image: 3, 1 and 2 tests passed, with
one doc test ignored, and `REACTOR_EXIT=0`. The connectrpc auth check passed:
26 and 4 tests passed, one ignored, `AUTH_EXIT=0`. The image runs amd64 under
Rosetta, so each build takes a long time.

The sandbox control suite (`--no-default-features --features "control
testing"`) ran on 2026-11-28 in the same image: 166 passed, 3 failed, 2
ignored in 19.6 s. The three failures are environment limits, not this branch:
`control::exec::command_timeout` (the exit signal list is empty, expected
`[9]`), `control::exec::stdin_bytes_mode` (read 0 bytes, expected 2), and
`images::store::snapshot_keeps_holes` (the copy holds 8192 blocks, the source
8). None of those test files changed on this branch, and the same suite passes
on native macOS with 166 passed and 2 ignored, on one thread and on two.

The static musl slave builds on the host with the command of `mise run build`:
`agent-slave` is a 5,647,352 byte x86-64 static-pie executable, stripped, in
12 minutes 41 seconds. The CI image cannot do this build: its rustup lacks the
`x86_64-unknown-linux-musl` target, and the build fails with `can't find crate
for core`.

## The demo redeploy after the create fix (2026-11-29)

The persistent demo `ewe-sandbox-demo` now runs the fixed create path. A create
answers `created` in 1 to 3 seconds, and three sandboxes run at once.

The live run found six gaps. Five are fixed in this change.

1. **The Workers AI model is deprecated.** `@cf/meta/llama-3.1-8b-instruct`
   answered `5028` and named the deprecation on 2026-05-30. The demo now uses
   `@cf/meta/llama-3.3-70b-instruct-fp8-fast` with a chat `messages` request.
   The binding serializes a `serde_json::Value` map as a JavaScript `Map`, so
   the request is a typed struct. #1322 records the model pin.
2. **The OpenRouter free model is rate-limited.** `google/gemma-4-31b-it:free`
   answers 429 from the shared upstream pool. The demo now uses
   `baidu/ernie-5.5-flash-preview:free`. #1322 records the model pin.
3. **The agent RPC streaming catalog burns the Worker CPU.** A turn through the
   catalog hit `exceededCpu` after 66 s and answered an empty 200 (#1327). The
   OpenRouter path now calls the endpoint with a direct Worker `fetch` on the
   host coroutine. #1320 records the empty turn.
4. **The central chat accepts `@[name]` too.** `resolve_target` takes `@name`
   and `@[name]`; the page hint and the live test use both.
5. **Unary calls were framed as streaming calls.** `forward` wrapped every body
   in a Connect envelope, so `Stop` and the file writes failed with
   `json codec: decode failed`. `forward` now frames only the streaming calls.
   A stop of a sandbox that is already gone answers success.
6. **The typed slave client parks on wasm.** `Exec`, `FileRead` and every unary
   slave call park because the container fetch promise does not wake the
   valtron task (#1301). The restore `Info` had the same defect (#1319). The
   Cloudflare host now runs all exec and file calls with a direct fetch on the
   host coroutine. A `CallsFactory` seam wraps the record's calls; a new
   `host_calls` field keeps the nested-child marker separate. A separate
   `SlaveCaller` runs the restore `Info` directly.

The idle timeout is 600 seconds. The DO alarm stops an idle sandbox and removes
its record and index entry. A container can sleep before the alarm fires, so
the next scoped call removes the stale entry and the page count falls (#1321).

Tests: `foundation_sandbox` passes 99 Cloudflare tests, 18 exec tests and the
restore tests with `--no-default-features --features "control cloudflare
testing"`. The new `restore_uses_the_injected_slave_caller` proves the restore
asks the host caller. The demo passes
`cargo check --target wasm32-unknown-unknown`.

### Live proof (2026-11-29)

| Item | Value |
|---|---|
| Page | `https://ewe-sandbox-demo.trinoxf.workers.dev` |
| API | `https://ewe-sandbox-demo.trinoxf.workers.dev/api` |
| Probe | 200, two model paths |
| Creates | 1 to 2 seconds each; the count is 3 / 3 |
| Workers AI chat | `@[sandbox-1]` answered `Ready`, `[sandbox-1]`, `workers-ai`, Workers AI, `binding AI`, HTTPS |
| OpenRouter chat | `@[sandbox-2]` answered `ready`, `[sandbox-2]`, `openrouter`, OpenRouter, `https://openrouter.ai/api/v1`, HTTPS |
| Workers AI chat | `@[sandbox-3]` answered `Ready`, `[sandbox-3]`, `workers-ai`, Workers AI, `binding AI`, HTTPS |
| Evidence | `hostname` `cloudchamber`; `uname -a` `Linux cloudchamber 6.18.64-cloudflare-microvm-2026.11.44 ... x86_64`; `/etc/os-release` `Alpine Linux`, `3.22.8`; `uptime` `up 0 min` |
| Identifiers | sandbox `7b52c9f6b9f6`, Durable Object `7b52c9f6b9f6`, binding `SANDBOX` |
| File write and read | `hello.txt` wrote 11 bytes and read back `hello final` |
| Refresh | count `3 / 3` before and after, status `The sandbox list is current.`, page navigations 1 to 1: no reload |
| Destroy all | 200, the count returns to 0 |

The page proof drove the real page in headless Chrome: it created the three
sandboxes from the page buttons, sent one central chat to each, ran the
Evidence panel in sandbox-1, clicked Refresh, and compared the browser
navigation count before and after.

The sandboxes of the proof are left running for the owner. They stop after the
600-second idle timeout.

## The idle stop, the model path and the third button (2026-11-29)

The follow-up of #1321 and the page model-path work.

- **A slept container no longer deletes a `Ready` record.**
  `CloudflareContainerDriver::attach` starts the container again when the
  record is `Ready` and the container is not running. `restore_ready` retries
  the direct `Info` until the manager's boot deadline, so the slave has time to
  listen. A `Creating` record still removes. A start error still removes, which
  reports a genuine failure.
- **The container sleep is not configurable in this API.** `worker` 0.8.7
  `ContainerStartupOptions` has only `entrypoint`, `enableInternet` and `env`;
  the wrangler 4.144 container schema has no `sleepAfter`. The proof therefore
  cannot set a short container sleep. Restart-on-attach is the choice: it does
  not depend on a sleep value, and it keeps the record and the index. The demo
  idle default is 480 s, below the fixed 10-minute sleep, so the clean stop
  wins when the sandbox is idle.
- **A tab chat keeps its sandbox alive.** `run_chat` calls `sandbox::touch`
  (the `SandboxService/Get` call) before the model turn. A model turn never
  reaches the sandbox Durable Object. A stopped sandbox answers 404 instead of
  a model answer. The page reads the index again after every chat, so a stopped
  tab disappears.
- **The model path is stored with the sandbox.** `SandboxSpec` and `SandboxInfo`
  gain a `labels` map. The create stores `model_path` there; the index returns
  it; `list` reads it. `ModelPath::for_tab` is removed, so a destroy or a
  reordered list never moves a tab to the other path. The create API takes
  `model_path`, and the create state carries it.
- **The third create button is disabled.** The page shows the note "Needs the
  in-container model server (#1276)". The button and its place stay for that
  path.
- Tests: `restore_starts_a_slept_container` and
  `attach_starts_a_slept_container` prove the restart. `test/live.sh` reads the
  index twice and proves the three stored paths do not change. The full
  `foundation_sandbox` suite passes 272 tests, 2 ignored, with
  `--no-default-features --features "control cloudflare testing"`.

### Preview proof (2026-11-29)

The preview is `https://ewe-sandbox-demo-sleep.trinoxf.workers.dev`. The
container sleep is fixed in this stack, so the proof used the idle timeout
against the fixed 10-minute sleep.

- **A tab chat keeps its sandbox alive.** With
  `SANDBOX_IDLE_TIMEOUT_SECONDS = "120"`: the sandbox was created at 06:59:52,
  a tab chat at 07:00:52 answered `Ready.` with 200, and evidence at 07:02:21
  answered `cloudchamber` with 200. That evidence is 149 seconds after the
  create and 89 seconds after the chat. Without the chat's `Get`, the idle
  stop would have removed the sandbox at about 07:01:55.
- **The clean stop removes the index entry; no stale `ready`.** The list at
  07:04:55 answered `count 0`. A later chat answered 404
  `the sandbox is not in the index`, and evidence answered 404
  `not found: sandbox`.
- **A slept container starts again and the tab still works.** The preview with
  `SANDBOX_IDLE_TIMEOUT_SECONDS = "900"` created sandbox `da7969eb31bf` at
  07:07:40, ran evidence (`cloudchamber`) and one chat (`Ready`), and waited
  11 minutes past the fixed container sleep. All four evidence commands then
  answered 200: `cloudchamber`, the Linux 6.18.64 kernel, Alpine 3.22.8, and
  `uptime` 07:19:24. The list still showed sandbox `da7969eb31bf` as `ready`.
  The container start and the reattach succeeded, so the record and the index
  stayed consistent.

### Persistent demo (2026-11-29)

- The page `https://ewe-sandbox-demo.trinoxf.workers.dev` serves the new module.
  The third create button is disabled and shows the #1276 note.
- Two sandboxes: `61a65095ceec` (`workers-ai`) and `831f256897c8`
  (`openrouter`). The create sent each path, and the index returned it.
- Tab chats: `sandbox-1` answered `Ready` with `workers-ai`, Workers AI,
  `binding AI`, HTTPS. `sandbox-2` answered `Ready.` with `openrouter`,
  OpenRouter, `https://openrouter.ai/api/v1`, HTTPS.
- The central `@[sandbox-2]` turn answered `ready` with the same OpenRouter
  headers and the responder `sandbox-2`.
- Evidence in `sandbox-1`: `hostname` `cloudchamber`; `uname -a`
  `Linux cloudchamber 6.18.64-cloudflare-microvm-2026.11.44 ... x86_64`;
  `/etc/os-release` `Alpine Linux`, `3.22.8`; `uptime` up 40 min.
- Two lists in a row returned the same id to path map:
  `61a65095ceec: workers-ai`, `831f256897c8: openrouter`.
- The two sandboxes are left running for the owner.
## The wasm SSE fetch parks on its promise (2026-11-29)

A turn on the OpenRouter model path of the agent RPC catalog burned the Worker
CPU limit and answered an empty HTTP 200 (#1327). The sync wasm `send_sse`
returned `LazySseIterator`, which started the fetch with `spawn_local`. The
JavaScript fetch promise woke that detached task. It did not wake the valtron
task that parked on the iterator. The same shape read the SSE body.

`foundation_netio` gains `InlineHostFuture` in
`src/wasm/client/host_future.rs`. It polls one host future inline in a
synchronous iterator. Its waker stores a settled flag and fires the iterator's
`WakeRegistry`, which holds the `WakeSignal` callback that `park_on` registered.
The promise wake now reaches the parked task.

- `LazySseIterator` polls `fetch_sse` through `InlineHostFuture`.
- `WasmByteStream` and `WasmSseIterator` poll the same body read loop through
  it. The loop is shared, so the code is not copied.
- The async `send_sse_async` path is unchanged.

`JsReadableStreamIterator` has a related latent defect (#1343). The wasm
`--tests` build compiled two native-only test files and never ran the suite;
they are now gated off wasm (#1344).

Tests:

- `foundation_ai`, `--features testing`: `agentic_tests` passes (339 tests).
- `a_provider_429_answers_one_terminal_failed_event` proves a provider 429
  answers one terminal `Failed`, not a hang.
- `an_sse_text_stream_delivers_its_chunks_and_ends_with_done` proves a normal
  SSE text stream forwards each chunk and ends with `Done`.
- `foundation_netio` wasm suite on the Deno host: 11 tests pass. The new
  `lazy_sse_fetch_wakes_the_parked_consumer` proves the fetch promise wakes the
  consumer that parked on the iterator; `body_stream` and `cancel_drops_source`
  prove the shared inline reader.
- `foundation_core` wasm test `driven_stream_reports_wait_instead_of_blocking`
  passes on the Deno host. The old driver blocks on the parked queue; the
  fixed driver reports `Wait`.
- `cargo check -p foundation_netio --target wasm32-unknown-unknown
  --no-default-features --features wasm-fetch` passes.

## The server-sent event coverage in the core crates (2026-11-29)

`foundation_netio` has a native suite in
`tests/event_source/sse_stream_coverage_tests.rs`. It uses a local
`SseTestServer`. It covers one chunk, several chunks, a slow chunk, a `429`, a
clean close, a cancelled consumer, an oversized event and an oversized body.

The native server-sent event (SSE) task now reports a non-200 status and an
exceeded cap as `EventSourceProgress::Failed`. `send_sse` and `send_sse_async`
map it to `SseProgress::Failed`, and `SseStream` maps it to
`EventSourceError::Http`. Before this change, a `429` ended the stream silently
and the reconnect loop hid it.

`ClientConfig::frame_limits` and `ClientConfig::max_body_size` now reach the SSE
task. `SimpleHttpBody` applies `max_body_size` to an SSE body. Only a configured
cap adds the counting reader, so the reset path of #1252 keeps its direct
chain.

`foundation_netio` has a wasm suite in `tests/wasm/sse_provider.rs`. It drives
an `OpenAI`-compatible model stream on the host coroutine, against a mock
`fetch` whose body is a host `ReadableStream` fed by `setTimeout`. The wasm CI
suite runs it in the browser, with the `sse_coverage_host_consumer` filter.

The direct iterator wake test and the valtron-task consumer of the same stream
are held out of the CI run. They fail on this branch: the promise waker fires
`InlineHostFuture`'s private `WakeRegistry`, not the registry that holds the
parked consumer's callback. The read loop advances only when polled, so the
parked consumer never wakes. Issue #1358 has the root cause and both
reproducers. A host consumer that re-polls the stream passes.

`foundation_ai` has `tests/providers/sse_turn_coverage_tests.rs`. It resolves the
`/models` catalog and streams a turn from the local fake server. It asserts a
`429` as one `TurnFailed`. It also asserts that a server that stops mid-stream
ends the turn without a hang.

The tests run:

- `cargo test -p foundation_netio --test foundation_netio_tests
  sse_stream_coverage`: 8 passed.
- `cargo test -p foundation_ai --no-default-features --features testing --test
  sse_provider_tests`: 3 passed. The target needs no local backend, so both
  CI feature runs execute it.
- The wasm suite builds with `cargo check -p foundation_netio --tests --target
  wasm32-unknown-unknown --no-default-features --features wasm-fetch`.
- `wasm-testbed test bindgen-web backends/foundation_netio --features
  wasm-fetch --headless --filter sse_coverage_host_consumer`: 1 passed.

Open gaps:

- #1347 (closed): a non-200 status was a silent end of stream.
- #1348 (closed): the SSE body ignored the client caps.
- #1358 (critical, open): the wasm promise waker fires an empty registry, so a
  parked SSE consumer never wakes.
- #1345: a native SSE consumer drop keeps the socket open.
- #1346: the `foundation_netio` wasm suite mixes a browser-only test and a
  Deno-server test, so it needs separate runners.
- #1349: the `foundation_netio` wasm `bindgen-web` SSE tests run only on
  Linux.
### The burn was the model metadata lookup (#1350)

The iterator fixes above were correct but not the whole defect. A preview
Worker (`agent-sse-probe`) still hit `Exceeded CPU Limit` with a zero-byte body.
Instrumented logs showed the true cause.

`OpenAIProvider::get_model` starts an optional model metadata lookup as its own
valtron task (`model_info::spawn_lookup` -> `spawn_lookup_task`). That task
reads the vendor's model object with `collect_strings_from_send_safe`, a
synchronous collector. On wasm the body is a `WasmByteStream`, which the
JavaScript event loop fills. `DataBytesIterator` loops at once on
`Data::Retry`, so one poll never returns. The executor stuck inside the
lookup's `iter.next()` and burned the CPU budget. The run never reached the
SSE resume path, so no wake logged and no poll after the park appeared. The
logs showed `do_work start` for
`DoNext<FutureTask<model_info::spawn_lookup_task<...>>>` and no
`do_work end`.

Fix: `spawn_lookup` does not start the lookup on wasm, so `get_model` keeps the
placeholder metadata. The metadata is optional. The general synchronous
collector spin remains, and issue #1357 records the proper restoration: attach
the `WasmByteStream` wake source to the response, read the body with
`collect_string_async`, and then remove the wasm no-op.

### Live proof (2026-11-29, passed)

The preview Worker `agent-sse-probe` ran two requests against the real
OpenRouter service, on the paid model `google/gemma-3-27b-it`:

- Direct `Model::stream` drive (`GET /?mode=sse`): HTTP 200, 12 bytes,
  `Hello!Hello!`, 1.57 s.
- Agent RPC catalog turn (`GET /?prompt=`): HTTP 200, 4 bytes, `Hi`, 1.14 s.

The `wrangler tail` showed `poll 2 pending`, `poll 3 wait`, `resume done`,
`handler poll 1`, `RegistryWake fire` and `WakeSignal fire`, with no
`Exceeded CPU Limit`. The preview Worker and its container are deleted after
the proof.

## The wasm SSE wake reproducers pass (2026-11-29)

The coverage work filed #1358 with two held-out reproducers. Both now pass and
run in the `foundation_netio` wasm suite: a direct `WasmSseIterator` wake from
a host timer, a host turn consumer, a valtron turn consumer, and a valtron task
that drives `Model::stream`.

The empty-registry theory did not reproduce. `InlineHostFuture::with_wake`
already gives the body reader the consumer registry, and `LazySseIterator::wake`
registers on the fetch future's registry. Two other defects made the tests
fail:

- The mock `ReadableStream` called `controller.close()` from a timer after the
  consumer dropped the reader. That throws `TypeError: The stream controller
  cannot close or enqueue`, an uncaught JavaScript error that stops the Deno
  host before the summary. The mock now guards `enqueue` and `close`.
- `LazySseIterator`, `WasmSseIterator` and `OpenAIStream` forwarded `wake` but
  not `drives_its_producer`, `can_make_progress` or `announce`. The
  `WakeableStream` contract says a wrapper must forward them. Without the
  flags, the parking adapter hid the inline fetch and read loop and parked
  instead of re-driving it.

`foundation_netio` wasm suite: 15 passed.

## The Cloudflare host uses the typed slave client (2026-11-29)

`DirectSlaveCaller` and `DirectExecFileCalls` are deleted. The Durable Object
builds one `SlaveClient` over `ContainerPortTransport`, which wraps
`H1Transport`. `Info`, `Prepare`, `Exec`, `FileRead`, `FileWrite` and
`Shutdown` all use the generated client. `ContainerPortTransport` declares
`request_streaming = false`, and the generated client's `check_compatible`
refuses a client-streaming call with `Unimplemented` before any fetch.

The direct callers existed because a wasm container fetch promise did not wake
a parked valtron task (#1301). The inline host-future parking fixes that
(#1327). The `foundation_sandbox` Cloudflare tests pass on the typed client.

## The demo runs its OpenRouter turn through the catalog (2026-11-29)

`examples/cf-sandbox-demo/src/agent.rs` holds no OpenRouter request, URL or
header code. The turn builds `RemoteCatalog` from one `ApiModelConfig`, takes
the model handle and runs an `AgentSession` turn. The demo model is
`google/gemma-3-27b-it`: the free `baidu/ernie-5.5-flash-preview:free` model is
rate-limited upstream with HTTP 429. The provider still maps a 429 to one
terminal `Failed` event, and `a_provider_429_answers_one_terminal_failed_event`
proves it.

`foundation_agent_rpc` gains a `model` feature: the core catalog and
`RemoteCatalog` without a host, local backend or thread pool.

The Workers AI tab keeps the `AI` binding adapter, because `foundation_ai` has
no provider for a Worker binding. Issue #1359 records the gap.

### Live proof (2026-11-29, passed)

A preview Worker of the demo ran the full flow against the real services:

- Two sandboxes created in one request through the typed client.
- `exec`: `echo manual-typed-ok` answered exit 0.
- File write and read of `iso.txt` matched; the same path in the second
  sandbox answered `not_found`, so the filesystems are separate.
- OpenRouter tab: HTTP 200, `Ready.`, 2.22 s, with
  `x-ewe-model-path: openrouter`, `x-ewe-model-service: OpenRouter`,
  `x-ewe-model: google/gemma-3-27b-it`, the address and the responder name.
- `wrangler tail`: 15 successful requests, no error and no
  `Exceeded CPU Limit`.

`grep` finds no `DirectSlaveCaller` and no `DirectExecFileCalls` in the Rust
sources.

`test/live.sh` passed 17 of 19 steps in one run and failed a create with
`SubstrateExited { code: None }`, a Cloudflare cold-start flake recorded in
#1361. Issue #1360 replaced the hostname isolation check, because every
Cloudflare microVM reports the hostname `cloudchamber`; the check now proves
that tab 1's file is absent in tab 2.
## Planned: the layering correction and the registrar (2026-11-28, owner-approved)

| Feature | Plan | Reason |
|---|---|---|
| 08 | Rename the crate to `foundation_ai_agentrpc` and the binary to `ai_agentrpc`; delete `ModelSlave` and its provider copy from `foundation_sandbox`; host the model runtime as an agent-rpc service; `ai_agentrpc serve` | The names did not say what the programs do, and model code lived in the sandbox crate |
| 09 | The manifest gains `services` with an `endpoints` list and the three probes, TOML by default and JSON still accepted; the registrar starts, probes, keeps alive, restarts and stops them | Specs 78 and 82 already define probes; start, keep and restart were the recorded open question |

Decision D16 of spec 77 is superseded: a model runtime may be a Durable Object, but it is not
a sandbox, and a turn does not travel on `exec`.

## The Worker AI binding has a foundation_ai provider (2026-11-29, #1359)

`foundation_ai::backends::workers_ai` now has a provider for the Cloudflare
Worker `AI` binding. The REST provider stays unchanged.

- `AiBinding` is the trait seam. It has one async method,
  `run(model, input: AiBindingInput) -> Result<String, String>`. It names no
  `worker` type, so a Worker host implements it over `worker::Ai` and a test
  uses a fake.
- `AiBindingInput` and `AiBindingMessage` are typed structs. The binding
  serializes the input with `serde_wasm_bindgen`. A typed struct becomes a
  JavaScript object. A `serde_json::Value` becomes a `Map`, and the model
  schema refuses it.
- `BindingAiProvider<B: AiBinding>` implements `ModelProvider`.
  `BindingAiModel<B>` implements `Model`.
- `stream` schedules the binding future on valtron
  (`execute(from_future(future))`). The returned stream owns the future and
  the parking adapters await it. It is not a detached task. It yields one text
  chunk.
- `generate_async` awaits the binding. The synchronous `generate` returns a
  typed error, because a synchronous call cannot wait on a host promise.

Tests: `foundation_ai/tests/providers/binding_ai_provider.rs` passes 3 tests
with a fake binding: the request shape, one text chunk, and a binding error.

The demo keeps its own adapter until its branch switches. The adapter
implements `AiBinding` over `worker::Ai`, then builds
`BindingAiProvider::new(Arc::new(adapter), ctx)`, calls
`ModelProvider::create(Some(BindingAiConfig))` and `get_model(model_id)`.

## The cold-start exit retries before it fails (2026-11-29, #1361)

A create now restarts a substrate that exits with no code, no signal and no
forced flag, within `SandboxLimits::boot_timeout`. The retry count and the
first backoff are `start_retry_attempts` (2) and `start_retry_backoff` (250 ms,
doubled on each retry and capped by the boot deadline). The Cloudflare
container handle implements `SubstrateHandle::restart`; other handles keep the
default that reports the exit. A coded, signalled or forced exit is a real
failure and is reported at once.

Three control tests pass: retry then success, never success, and no retry for
a coded exit. The live demo proof is recorded in spec 77.
## The redeploy from master (2026-11-29)

The demo is deployed from `fix/create-storage` at `73b18d02b`, the same tree
as `origin/master`. The build holds the catalog turn, the typed `SlaveClient`
and the SSE wake fix. The direct OpenRouter fetch is gone.

- Page: `https://ewe-sandbox-demo.trinoxf.workers.dev`.
- Two sandboxes: `9f6d077019fb` (`workers-ai`) and `d8aca4d110ae`
  (`openrouter`).
- Workers AI tab chat: 200 in 2 s. Text `Ready`, responder `sandbox-1`, model
  `@cf/meta/llama-3.3-70b-instruct-fp8-fast`, Workers AI, `binding AI`, HTTPS.
- OpenRouter tab chat through the catalog: 200 in 2 s. Text `ready.`,
  responder `sandbox-2`, model `google/gemma-3-27b-it`, OpenRouter,
  `https://openrouter.ai/api/v1`, HTTPS.
- A bounded `wrangler tail` during the catalog chat recorded four `ok` events
  and no `exceededCpu`.
- Exec through the typed client: `hostname` `cloudchamber` on both sandboxes.
- File write and read through the typed client: `hello-1.txt` and
  `hello-2.txt`, 20 bytes each, read back in both sandboxes.
- The two sandboxes are left running, one per path.
- The branch is merged to master's head and pushed. The merge changed no
  source, so the deployed build matches master.

## The no-substrate deployment option (2026-11-29)

This is the first platform piece of the demo matrix. It is not yet wired to the
page or deployed.

- `SandboxSpec` gains `substrate: SubstrateKind` (`Container` default, `None`).
  A `None` spec starts no driver and no slave.
- `SandboxError::NoContainer` ("this sandbox has no container") is the typed
  answer for `exec`, `file` and evidence on a `None` sandbox. The `MissingCalls`
  implementation returns it.
- `DriverId::None` names the record of a sandbox with no substrate.
- `create_none` writes a `Ready` record directly. `create_ready`,
  `create_stream` and `create_on_host` take the `None` branch. The record work
  on a DO runs on the host coroutine.
- `restore_one` rebuilds a `Ready` `None` record without a driver attach and
  removes it when it is expired or not ready.
- Tests in `tests/control/none.rs`: create starts no substrate, `exec` and
  `write_file` answer `NoContainer`, a restore keeps the record, and a stop
  removes it. The full suite passes 278 tests, 2 ignored.

The rest of the matrix is blocked and recorded as issues:

- #1367 (`high`): `WorkerHost` has no same-isolate local dispatch for a
  Worker-only row.
- #1368 (`high`): the sandbox DO does not route the agent-rpc host for a
  DO-only row.
- #1369 (`high`): the demo's Workers AI path calls the `AI` binding directly;
  the `foundation_ai` binding provider is #1359 on `fix/sse-followups`.
- #1370 (`medium`): there is no `foundation_sandbox` deployment option for a
  Worker-local substrate.

The demo matrix and its live proof wait for those issues. The deployed demo
stays on the last working build; this change does not alter it.
## The Worker AI binding has a foundation_ai provider (2026-11-29, #1359)

`foundation_ai::backends::workers_ai` now has a provider for the Cloudflare
Worker `AI` binding. The REST provider stays unchanged.

- `AiBinding` is the trait seam. It has one async method,
  `run(model, input: AiBindingInput) -> Result<String, String>`. It names no
  `worker` type, so a Worker host implements it over `worker::Ai` and a test
  uses a fake.
- `AiBindingInput` and `AiBindingMessage` are typed structs. The binding
  serializes the input with `serde_wasm_bindgen`. A typed struct becomes a
  JavaScript object. A `serde_json::Value` becomes a `Map`, and the model
  schema refuses it.
- `BindingAiProvider<B: AiBinding>` implements `ModelProvider`.
  `BindingAiModel<B>` implements `Model`.
- `stream` schedules the binding future on valtron
  (`execute(from_future(future))`). The returned stream owns the future and
  the parking adapters await it. It is not a detached task. It yields one text
  chunk.
- `generate_async` awaits the binding. The synchronous `generate` returns a
  typed error, because a synchronous call cannot wait on a host promise.

Tests: `foundation_ai/tests/providers/binding_ai_provider.rs` passes 3 tests
with a fake binding: the request shape, one text chunk, and a binding error.

The demo keeps its own adapter until its branch switches. The adapter
implements `AiBinding` over `worker::Ai`, then builds
`BindingAiProvider::new(Arc::new(adapter), ctx)`, calls
`ModelProvider::create(Some(BindingAiConfig))` and `get_model(model_id)`.

## The cold-start exit retries before it fails (2026-11-29, #1361)

A create now restarts a substrate that exits with no code, no signal and no
forced flag, within `SandboxLimits::boot_timeout`. The retry count and the
first backoff are `start_retry_attempts` (2) and `start_retry_backoff` (250 ms,
doubled on each retry and capped by the boot deadline). The Cloudflare
container handle implements `SubstrateHandle::restart`; other handles keep the
default that reports the exit. A coded, signalled or forced exit is a real
failure and is reported at once.

Three control tests pass: retry then success, never success, and no retry for
a coded exit. The live demo proof is recorded in spec 77.

## The agent host and the Worker-local substrate (2026-11-29)

Three issues closed together, because they meet at one seam: a host that runs
the agent runtime and the sandbox control plane with no container.

### #1367: same-isolate local dispatch

- `WorkerHost::dispatch_local(request, Principal)` and
  `Orchestrator::dispatch_local` serve a caller inside the isolate. The caller
  builds the `Principal`; no request header carries an identity.
- `core::local::local_auth_info` builds the checked `AuthInfo` from that
  principal, and the `ClientAuthInterceptor` keeps an `AuthInfo` that the
  request already holds. The HTTP bridge never copies one, so the external
  `SignedSecretAuth` and `CfMtlsAuth` paths stay strict.
- Tests in `backends/foundation_agent_rpc/tests/local_dispatch_tests.rs`:
  a local `GetCapabilities` answers, a local `CreateInstance` and `ChatStream`
  answer, and an external request with a forged forwarded header fails
  `Unauthenticated`. Four tests pass.

### #1368: the sandbox Durable Object routes the agent host

- `SERVICE_PATHS` and `is_agent_path` moved to `core::paths`, so a host that is
  not the Worker can route them. The Worker module re-exports the list.
- `SandboxDo` owns an `AgentInstanceObject` and routes every agent path to it
  before it reads the sandbox identifier or the body. The agent history lives in
  the same Durable Object SQL storage. `AgentInstanceObject::state()` lets the
  sandbox control plane borrow the one `worker::State`, which is not `Clone`.
- `SandboxDo::new` starts the isolate executor. The host vars
  (`AGENT_RPC_PUBLIC_URL`, `AGENT_RPC_MODELS`), the OpenRouter secret and the
  forwarded principal are wired in the demo's `wrangler.toml`.
- Test: `local_dispatch_tests::only_the_agent_paths_route_to_the_agent_host`.

### #1370: the Worker-local substrate

- `WorkerLocalDriver` starts no substrate, attaches to nothing and holds no
  slave. `SandboxManager::worker_local` gives a manager over a
  `MemoryRecordStore` and `DropPolicy::Detach`.
- A `SubstrateKind::None` create writes a `Ready` record. A command or a file
  call answers `SandboxError::NoContainer`. The documentation and the API note
  say that a restart or a new isolate loses the record.
- Tests in `backends/foundation_sandbox/tests/control/worker_local.rs`: create
  and read back, the typed `NoContainer` error, the restart loss, and the probe.
  Four tests pass. The control module passes 103 tests, 2 ignored.

### The live proof

`examples/cf-sandbox-demo/test/agent-proof.sh` deploys
`wrangler.agent-proof.toml` (one `SandboxDo` class, no container binding),
creates and reads back a Worker-local sandbox, calls `GetCapabilities`,
`CreateInstance` and `ChatStream` on the agent runtime inside the sandbox DO,
shows a bounded `wrangler tail`, and deletes the preview Worker. The result is
recorded below.

The live proof ran on 2026-11-29 from `fix/agent-host-dispatch` at `4c35d868d`:

- Preview Worker `https://ewe-agent-host-proof.trinoxf.workers.dev`, one
  `SandboxDo` class, no container binding.
- Worker-local roundtrip, one request: the create wrote `ed39feb370c4`
  (driver `none`, state `ready`), the read back named the same identifier, and
  the command answered `this sandbox has no container`.
- `GetCapabilities`: host `worker-do`, model `openrouter`
  (`MODEL_LOAD_STATE_REMOTE`), auth mode `forwarded-principal`.
- `CreateInstance`: `chat` on `openrouter`, created in the DO SQL storage.
- `ChatStream`: the answer `Hello! 👋`.
- The bounded `wrangler tail` ended with `"status": 200` and held no
  `exceededCpu`.
- The preview Worker is deleted. The one container in the list belongs to the
  persistent demo; the proof Worker started none.

One finding from the first run: two Worker requests can land in two isolates,
and the second does not see the first Worker-local record. That is the
documented isolate limit, not a bug. The proof now creates, reads back and runs
the command in one request.

## The six-row deployment matrix (2026-11-29)

The demo `https://ewe-sandbox-demo.trinoxf.workers.dev` now offers one create
button for each row of the matrix. The count maximum is six.

- **Workers AI + DO**: `SubstrateKind::None`, no container. The turn runs in the
  sandbox Durable Object (DO) through `BindingAiProvider`. The host catalog
  gains the binding model at the name `workers-ai-binding`
  (`AGENT_RPC_BINDING_MODEL`). The small `AiBinding` adapter over `worker::Ai`
  lives in the host; the demo calls no raw binding.
- **OpenRouter + DO**: `SubstrateKind::None`; the turn runs in the sandbox DO
  through the agent catalog.
- **Workers AI + container** and **OpenRouter + container**: the container rows
  keep `agent-slave` for `exec` and files. Their model turn runs in the Worker
  through `foundation_ai`.
- **Worker only**: the `SandboxManager::worker_local` record of this isolate.
  The shared index keeps the entry, so a later request in another isolate still
  lists the row; there is no per-sandbox DO. The turn runs in the Worker through
  `BindingAiProvider`.
- **Local model + container**: disabled until #1276.

The DO host (`AgentInstanceObject`) built its own `RemoteCatalog`; it now calls
the same `build_catalog` as the Worker host, so the binding model is in both
catalogs. The index entry of a Worker-local sandbox has the deployment and
model-path labels, so the page reads them back.

### Live proof

| Row | Chat | Responder | Model headers | Exec/evidence |
|---|---|---|---|---|
| Workers AI + DO (`7510728b4a3c`) | 200, 2 s, `Ready` | `sandbox-1` | `workers-ai`, `@cf/meta/llama-3.3-70b-instruct-fp8-fast`, Workers AI, `binding AI`, HTTPS | `[error: this sandbox has no container]` (200) |
| OpenRouter + DO (`df1bd736e0f4`) | 200, 3 s, `ready.` | `sandbox-2` | `openrouter`, `google/gemma-3-27b-it`, OpenRouter, `https://openrouter.ai/api/v1`, HTTPS | `[error: this sandbox has no container]` (200) |
| OpenRouter + container (`4a857bd5fbfb`) | 200, 1 s, `Ready.` | `sandbox-3` | `openrouter`, `google/gemma-3-27b-it`, OpenRouter, `https://openrouter.ai/api/v1`, HTTPS | `hostname` `cloudchamber`; `uname -a` Linux 6.18.64-cloudflare-microvm-2026.11.44; Alpine 3.22.8; `uptime`; file `row-3.txt` wrote and read 12 bytes |
| Worker only (`d0b90507ede6`) | 200, 1 s, `Ready.` | `sandbox-4` | `workers-ai`, `@cf/meta/llama-3.3-70b-instruct-fp8-fast`, Workers AI, `binding AI`, HTTPS | 503 `this sandbox has no container` |
| Workers AI + container (`2061f1484000`) | 200, 2 s, `Ready.` | `sandbox-5` | `workers-ai`, `@cf/meta/llama-3.3-70b-instruct-fp8-fast`, Workers AI, `binding AI`, HTTPS | `hostname` `cloudchamber`; Linux evidence; file `row-5.txt` wrote and read 12 bytes |

A bounded `wrangler tail` during the Workers AI DO chat recorded six `ok`
events and no `exceededCpu`. The DO file write answered
`failed_precondition: this sandbox has no container` with the typed detail.

One transient defect: the first Workers AI container create answered
`the substrate exited during the start (code None)`. A second create answered
`created` in 2 s. The live script now retries a row once on that text.

The five rows are left running.

The Workers AI rows already reach the model through `foundation_ai`: the DO host
builds the binding provider in `entry.rs`, and the Worker path runs an
`AgentSession` over `BindingAiProvider`. The live table above is the proof, and
#1369 closes with it. On `fix/ws-sandbox` the last direct binding call moved
into the `WorkerAiBinding` adapter, so `grep` finds `env.ai(` and `worker::Ai`
only in that adapter. The demo passes `cargo check` for
`wasm32-unknown-unknown`.

## The text delivery of a row (2026-11-29)

The OpenRouter + DO row showed cumulative text ("HHi ther...") because the
wire forwarded the model snapshots and the page appended each event.

- `foundation_ai`: `TextDelivery::{Delta, Complete, Final}` and
  `TurnStream::into_text_messages(delivery)`. `into_text_stream` is the Delta
  shortcut. `TurnDeliveryStream` applies the same rule to the raw event stream,
  so tool calls and retracts stay visible.
- `foundation_agent_rpc`: `CreateInstanceRequest.text_delivery`; the instance
  stores it; `ChatStream` uses it. The unary `Chat` always reads deltas. The
  Durable Object stores the shape in its SQL table and adds the column to an
  older table with a default.
- The demo: the OpenRouter + DO row requests Complete and its page tab
  replaces. The other rows request Delta and append. The shape reaches the page
  in `x-ewe-text-delivery`; a Complete row sends one JSON line per event, so the
  page sees the event boundary. The instance name carries the shape, so a mode
  change starts a new instance.
- Tests: `turn_text_delta_tests` 5 pass (Delta, Complete, Final, delta chunks,
  retract); the `foundation_ai` `text_*` suite passes 34; the agent-rpc
  regressions pass (connect_stream 4, connect_unary 4, handler 11,
  native_shutdown 2).
- Live (2026-11-29, `https://ewe-sandbox-demo.trinoxf.workers.dev`):
  - OpenRouter + DO (`9b319b8ab07b`): 200, responder `sandbox-2`, model
    `google/gemma-3-27b-it`, OpenRouter, `https://openrouter.ai/api/v1`,
    HTTPS, delivery `complete`, framing `json-lines`, 4 events. The answer
    reads once: `one two three four five`.
  - Workers AI + DO (`90b4295059ca`): 200, responder `sandbox-3`, model
    `@cf/meta/llama-3.3-70b-instruct-fp8-fast`, Workers AI, `binding AI`,
    HTTPS, delivery `delta`, framing `json-lines`, 1 event. The answer:
    `One two three four five`.
  - The bounded `wrangler tail` ended with status 200 and held no
    `exceededCpu`.

### #1383: the dst build of the Worker AI binding provider

- The `foundation_ai` Worker `AI` binding provider (`AiBinding`,
  `BindingAiConfig`, `BindingAiProvider`, `BindingAiModel`,
  `BindingAnswerStream`) and the imports only it uses are gated with
  `#[cfg(any(feature = "multi", target_family = "wasm"))]`. The wasm host and
  the native `multi` tests keep the provider; the native no-`multi` dst build
  drops it.
- `ci/packages.toml` records that the dst `""` run builds `foundation_ai` with
  `testing-mock` and no `multi`, so the gate is checked.
- `cargo check --manifest-path backends/foundation_agent_rpc_dst/Cargo.toml`
  passes. `cargo check --manifest-path infrastructure/sandbox_worker/Cargo.toml
  --target wasm32-unknown-unknown` passes, so the wasm host still has the
  provider.

## The master sweep (2026-11-30)

The branch `fix/master-greens` runs the spec 92 crate test sets on macOS and fixes the red
tests. It pulls `origin/master` at `8104e9028` and keeps the central target
`/Volumes/Outside/cargo-target`. It runs the macOS `runs` or `macos-runs` sets with
`--profile uat`, the wasm checks, and the wasm32 builds of the two examples.

### Fixes landed

- #1413 (medium, closed): the SSE whole-body cap no longer adds a buffered layer, so a peer
  reset after a parsed event stays an error. The test
  `sse_reset_after_data_is_an_error_not_end_of_stream` is red on master and green now. The
  full `foundation_netio_tests` target passes 1289 tests.
- #1414 (medium, closed): the URL trace test uses a scoped subscriber, so a parallel test
  cannot make the global install abort. The test and its three redaction assertions pass.
- #1426 (high, closed): the images test harness built a driver with
  `with_fresh_substrate`. The driver reuses one simulated substrate and resets it at each
  launch, but the scripted slave had one shutdown exit. The first stop used it; the second
  stop waited for the shutdown grace on the frozen simulated clock, so an image test with
  two imports hung. `ScriptedSlave::with_repeating_shutdown_exit` exits the reused
  substrate at every stop. The new test
  `control::stop::stop_two_sandboxes_on_a_reused_substrate` is red before the change and
  green after it. The two-import image tests pass in 0.11 seconds. The `testing` (231) and
  `cli,testing` (237) sets also pass after the change, because they compile the changed
  test helper.

### Pre-existing and recorded

- #1394 (low, open): every `cargo test` on this macOS host ends its doc-test phase with
  E0463, while the integration tests pass. The cause is the pinned toolchain's split
  metadata, not the crates of spec 92. The sweep records the exact gap and does not change
  the code.
- #530 (medium, open): the `foundation_netio` quic run parks after datagrams on macOS. The
  `macos-tests = "none"` opt-out names it.

### Results

The integration tests pass unless the row says otherwise. The doc-test phase of each native
`cargo test` fails with #1394, so a native command exits 101 while its tests pass.

| Crate | Set | Result |
|---|---|---|
| foundation_tasks | `""` | 22 pass |
| foundation_tasks | `install,scripts` | 27 pass |
| foundation_netio | `""` | 1380 pass (doc-tests also passed) |
| foundation_netio | `quic` | 1540 pass (doc-tests also passed; #530 did not reproduce) |
| foundation_nativeapis | `""` | 55 pass |
| foundation_nativeapis | `fd` | 55 pass |
| foundation_nativeapis | `watcher-macos` | 55 pass |
| foundation_nativeapis | `netstack` | 62 pass |
| foundation_nativeapis | `netstack,tap` | 63 pass |
| foundation_nativeapis | `vfs-native,vfs-ipc` | 301 pass (includes `durable_file_vfs`) |
| foundation_nativeapis | `vfs-object-http` | 244 pass |
| foundation_sandbox | `""` | 85 pass (43 ignored) |
| foundation_sandbox | `testing` | 231 pass (43 ignored) |
| foundation_sandbox | `cli,testing` | 237 pass (43 ignored) |
| foundation_sandbox | `cloudflare,testing` | 347 pass (43 ignored) |
| foundation_sandbox | `libkrun,libkrun-runner,testing` | 254 pass (43 ignored) |
| foundation_sandbox | `images,docker,testing,slave` | 325 pass (43 ignored) |
| foundation_sandbox | `images,docker,testing,slave,cli` | 337 pass (43 ignored) |
| foundation_ci | `""` | 42 pass |
| foundation_ci | `cloudflare-objects` | 43 pass |
| foundation_agent_rpc_dst | `""` (own workspace) | 4 pass |
| foundation_agent_rpc | `""` | 168 pass |
| foundation_agent_rpc | `gguf` | 173 pass (doc-tests also passed) |
| foundation_ui_native | `""` | 11 pass |
| foundation_ui_native | `app` | 13 pass |
| foundation_ui_native | `tasks` | 42 pass (the doc-test phase also passed) |
| foundation_ai | `--no-default-features --features testing` | 729 pass |
| foundation_ai | `testing` | 2182 pass (doc-tests also passed) |
| foundation_http | `""` | 251 pass (doc-tests also passed) |
| foundation_http | `multi,quic` | 254 pass (doc-tests also passed) |

| Wasm check | Result |
|---|---|
| foundation_sandbox `""` | pass |
| foundation_sandbox `--no-default-features` | pass |
| foundation_sandbox `--no-default-features --features control,cloudflare` | pass |
| foundation_ai `--no-default-features` | pass |
| foundation_http `--no-default-features --features wasm` | pass |
| foundation_nativeapis `""` | pass |
| foundation_nativeapis `--no-default-features --features vfs,vfs-search` | pass |
| foundation_nativeapis `--no-default-features --features vfs-object-wasm` | pass |
| foundation_netio `""` | pass |

| Example build for wasm32 | Result |
|---|---|
| cf-sandbox-demo | pass |
| cf-agent-rpc | pass |

The two example builds ran with `CARGO_PROFILE_DEV_CODEGEN_BACKEND=llvm`. The mise shell
sets the dev profile to Cranelift, which has no wasm32 backend, so the plain command fails
with "Support for this target has not been implemented yet". `cargo check` is unaffected
because it emits metadata only. This is a local environment gap, not an example defect.

### The nested lockfile check

`cargo run --locked --profile uat -p foundation_ci -- check-lockfiles` exits 0. It checks
the 39 nested workspaces that carry a tracked `Cargo.lock`. Nine tracked nested manifests
carry no lockfile, so `cargo metadata --locked` refuses to create one:
`crates/channels`, `crates/domain`, `crates/watch_utils`, `crates/watchers`,
`backends/foundation_jsonschema/fuzz`, and four Tauri or platform examples. The CI check
starts from tracked `Cargo.lock` files, so it skips them. This is the intended shape for a
library or example workspace with no lockfile, not a failure.

The Linux master run that filed #1413 to #1416 shows the same crates green apart from
those themes. Earlier in this sweep these sets waited on the shared `uat` lock:
`foundation_ui_native` (`tasks`), `foundation_http` (`""`, `multi,quic`),
`foundation_netio` (`quic`), the seven macOS sets of `foundation_nativeapis` and
`foundation_sandbox`, `foundation_ai` (`testing`), and `foundation_agent_rpc` (`gguf`).
Another agent's `cargo test -p ui_todo` (spec 69) held that lock for more than 25 minutes.
The queue cleared and every set in the table above now runs on this host. The shared target
stayed at 96 per cent with about 40 GiB free.

## Status sweep (2026-11-30)

Features 00 to 06 and 10 are complete. The evidence is in the closed issues, the workstream
documents and the live demo at `https://ewe-sandbox-demo.trinoxf.workers.dev`.

| Feature | Evidence |
|---|---|
| 00 live proof | Five demo rows answer; exec and evidence work on the container rows |
| 01 DST fidelity | #908 closed; the DST suites pass |
| 02 sandbox follow-ups | All ten issues closed |
| 03 GCP KMS over gRPC | The live AWS and GCP KMS proof passed 4 of 4 |
| 04 live cloud resources | The same proof created and destroyed the resources |
| 05 connectrpc auth layering | #1107 and #756 closed |
| 06 Cloudflare demo | The six-row matrix is live; #1409 and #1221 record local-runtime limits |
| 10 host-boundary record writes | The `RecordWriter` and `HostSpawn` seams are on master |

At this checkpoint, features 07, 08, and 09 were open.
See the later records for implementation and verification.

## Feature 13: a repeatable proof for the AWS and GCP KMS backends (2026-12-01)

The emulator and live layers now use a `foundation_deployment` provider. A test
never starts a service and never makes a key itself.

- `foundation_infracore::signer::SigV4` signs an AWS request. The module is
  pure: the caller passes the request and the timestamp, and receives the
  `Authorization` header and the signed date. One AWS documentation vector and
  one KMS-shaped vector prove it.
- `foundation_deployment_aws::kms::AwsKmsDeployment` starts moto in a Docker
  container, makes two keys with the shared signer, and returns
  `AwsKmsTestResource`. `destroy` removes the container in the emulator layer,
  and schedules both keys for deletion in the live layer.
- `foundation_deployment_gcp::kms::GcpKmsDeployment` downloads the pinned
  localgcp release, checks its sha256, starts it, and makes the key ring and two
  keys over gRPC. The live layer uses the Cloud KMS REST API.
- `foundation_deployment` stays the central crate: the `Deployable` trait, the
  state store, and the shared `KmsLayer` and `test_client`. It names no cloud.
- The `foundation_auth` KMS tests consume the typed deployment. The live tests
  are behind the `kms-aws` and `kms-gcp` features. Without the feature a test
  prints its reason and returns.
- The `foundation_gcp_kms` gRPC test consumes the typed deployment.
- The KMS workflows start no service themselves. The live workflow installs the
  AWS and Google Cloud command-line interfaces and injects the credentials.

The red step is the three new crates before their signer and provider modules
existed. The green step is those crates with moto and localgcp, then the two
consumers.

Pull request #1489 carries the change. It also closes #1486: the localgcp
provider now reaps the child that it started. It closes #1490: the SigV4 signer
is shared from `foundation_infracore`.

The red output of the new crates was `E0432: unresolved import
foundation_infracore::signer`, `foundation_deployment_aws::kms` and
`foundation_deployment_gcp::kms`. The green run passed the AWS `get-vanilla`
vector, the KMS-shaped vector, `aws_emulator_deployment_makes_and_removes_the_keys`,
`gcp_emulator_deployment_makes_and_removes_the_keys`, `kms::aws_local`, the two
live skip paths, and the `foundation_gcp_kms` gRPC test.

The KMS workflows now install the pinned protoc, as the Durable conformance job
does. The nine nested lockfiles that depend on `foundation_auth` are regenerated.

## Issue #1475: an adapter park without a live wake (2026-12-01)

- `DrivenStreamIterator::wake_send` reports `NotSupported` when single-thread
  runnable work remains, not a `Successful` wake that no event fires.
- The six adapters keep the `NotSupported` self-wake, so every `Pending` now has
  a live wake.
- Tests: `tests/valtron/park_wake.rs` proves the dead wake for
  `into_future_stream` and `into_next_stream` over a re-drive budget of 0, 1, 8
  and 100, and checks timer expiry and shutdown. `wait_redrive` and the DST seeds
  stay green.

The branch now carries master's fixes. The SigV4 test vectors are in
`backends/foundation_infracore/tests/fixtures/sigv4_vectors.txt`, so the
hard-coded-secret scan stays quiet.

The `sandbox-e2e` workflow also installs the pinned protoc, because its Vault
Transit test builds `foundation_auth` with the new KMS test dependencies.

## Feature 15: the UI and dependency group (2026-12-01)

The UI and dependency group of feature 15 is done. The microVM and host group stays with
the other workers.

| Issue | State | Evidence |
|---|---|---|
| #1270 | Fixed on master by `c7ab4d38f`; verified | The `ui_todo` job in run 46581790406 is green; strict Clippy exits 0 |
| #1304 | Fixed; the Linux job installs the pinned CLI | A 0.2.126 CLI rejects a 0.2.130 module; a 0.2.130 CLI accepts it |
| #622 | Fixed; the workaround is gone | `bindgen` 0.73.2 compiles with `prettyplease` 0.3 and `syn` 3 |
| #447 | Open; the cause is fixed, the alerts need upstream releases | `cargo update --dry-run` uses Rust 1.98; `deno_tls` 0.247 pins `rustls` 0.23.40 |

#447 stays open. Its last comment lists the pinned crates and the releases they need.

## Planned follow-ups (2026-12-01)

Four features cover the known remaining work:

| Feature | Priority | Closes |
|---|---|---|
| 11 Green the combined landing check set | high | #1473, #1474, #1475 (the first lint fix is `18e2b8b3b`) |
| 12 Test and runner hygiene | medium | #1409, #1463, #1478 |
| 13 Live AWS and GCP KMS tests | medium | #984 |
| 14 A TLS HTTP/2 client for the agent RPC | medium | #1223; it unblocks feature 07 |

Features 08 and 09 are unchanged and still unimplemented.

Feature 15 groups every open high-severity issue outside the authentication lane: the microVM
and sandbox host issues (#1432, #1433, #1439, #1443, #1445, #1446, #1455, #1457), the stream and
UI issues (#1279, #1304, #1270), and the platform issues (#1254, #708, #622, #447). #1473 and
#1475 are already fixed on the landing. #1468 and #1469 belong to the authentication lane.

## The persistent demo restored (2026-12-01)

The demo URL returned 404 with `error code: 1042`. The account had disabled the workers.dev
route of `ewe-sandbox-demo`. A redeploy from the fix branch restored the route and built the
fixed slave into the container image.

The live proof passed at version `d45ee5d8`:

- The page and `/api/probe` return 200.
- A container sandbox answered `uname -a` with `6.18.64-cloudflare-microvm`.
- A file write and read returned the same bytes.
- One Workers AI turn answered "Ready.".
- One OpenRouter DO-only row answered "Ready!".
- The sandbox is deleted, and the list is empty.

Open from this work: #1481 (one wrangler version for the workspace and the live proof) and
#1482 (a scheduled probe of the persistent demo).

## Feature 15: the core group (2026-12-01)

The core, HTTP and CI group is done in PR #1494:

| Issue | Fix |
|---|---|
| #1455 | Each accepted connection takes `set_nonblocking(true)`; an idle keep-alive no longer holds a worker |
| #1279 | The slow event-stream fixture uses one `SimulatedClock`; the clock lint passes |
| #1254 | `rand_chacha` moves to the dev dependencies of `foundation_http`; a guard test scans the four owned crates |
| #1463 | The rustdoc wrapper watches its child and fails at once with a typed message when a doc test starts a nested build |
| #1478 | A dropped append removes its ticket, outcome and waker |
| #708 | The resume test requires one product verification of the signed candidate |

#1491 is a new low issue: a filtered run of the publication tests fails one test under
parallel execution. It passes with one thread and in the full suite. The other #1254 paths
stay with #453.

## Work queue after the current set (2026-12-01)

The owner asked to schedule the remaining work after the current set. The order is:

1. Land the open changes: PR #1436 (the demo and the sandbox end-to-end fixes), feature 15
   (#1488, #1492, #1494), feature 13 (#1489, now with #1490) and the Cloudflare crate
   grouping. The owner merges.
2. Close the fixed issues when their pull requests merge: #984, #622, #1270, #1304, #1409,
   #1432, #1433, #1439, #1443, #1445, #1446, #1455, #1457, #1463, #1478, #708, #1490 and
   #1486.
3. The rest of the high set: the #1254 paths in the authentication, boringtun, proxy,
   wireguard, keychain, ui_gpu, sandbox_worker and cf-login-app crates. They stay tracked by
   #453.
4. Feature 14: #1223, the TLS HTTP/2 client for the agent RPC. It unblocks feature 07.
5. Operations: #1481 (one wrangler version) and #1482 (a scheduled demo probe).
6. The Key Management Service follow-ups: #1483, #1484, #1485 and #1487.
7. Test hygiene: #1491 and #1493.
8. #447 waits for an upstream release. Check it when deno or libsql updates.

Features 07, 08 and 09 need the owner's explicit approval before implementation.

## Windows checks on master (2026-12-04)

Pull request #1546 fixes the three Windows failures of `foundation_sandbox`:

| Issue | Fix |
|---|---|
| #1539 | `Download::finish` consumes the download, flushes the writer, and lets the drop close the file handle before the atomic rename |
| #1540 | `resolve_guest_path` splits guest paths on `/` and never uses the host path separator |
| #1541 | `SandboxHost::native` has a non-Unix constructor, so `agent-sandbox` builds on Windows |

The rename failure was real. Windows refuses a directory rename while a file
inside it is open. The open handle came from the download writer.

All three fixes pass the local macOS checks. Windows CI is the proof for #1539,
#1540 and #1541. The `create_retry` test is now rustfmt-clean for the package
fmt step (#455).


## Firecracker internet access and guest services

The server can configure the Firecracker link when it finds the network helper.
The link supports public Internet Protocol version 4 (IPv4) connections and forwards name queries.
The command line can publish distinct host loopback ports for guest services.
Local run selects the local manager. Remote run selects the client.

The Linux Kernel-based Virtual Machine (KVM) example must verify both guests.

## Firecracker command-line demo

The [runnable demo](../../examples/firecracker-sandbox-demo/README.md) builds a guest image from an empty directory.
It installs Python and compiles a pinned Linux kernel. The build job uploads both files with their digests.
A separate Kernel-based Virtual Machine (KVM) job downloads and verifies the artifact before it boots two guests.
Both guests report Linux 6.1.155 and Python 3.12.3. Both run a file round-trip and reach a public secure endpoint.
The host receives both Python service replies while both services run.
The second service still responds after the first guest stops. Both listeners and run directories are removed.
The diagnostic job reuses the verified kernel and guest image and compiles the current sandbox programs.
[Hosted runtime proof](https://github.com/ewe-studios/ewe_platform/actions/runs/47819503002/job/146633983907)
[Verified artifact](https://github.com/ewe-studios/ewe_platform/actions/runs/47819503002/artifacts/16060162372)
The clean run builds the image and kernel from the example source on a Linux runner.
A second Linux runner downloads artifact `16061956828`, verifies its manifest, and passes all runtime checks.
The build verifies the pinned kernel source, guest Python 3.12.3, and the 536870912-byte image.
[Clean build job](https://github.com/ewe-studios/ewe_platform/actions/runs/47819812113/job/146634972462)
[Clean runtime job](https://github.com/ewe-studios/ewe_platform/actions/runs/47819812113/job/146644561054)
[Download the verified artifact](https://github.com/ewe-studios/ewe_platform/actions/runs/47819812113/artifacts/16061956828)

## Dependency updates for feature 15 (2026-12-07)

Issue 447 remains open. Dependabot reports 21 open Rust alerts on the default branch.
Several alerts can affect the same crate. [Dependency alerts](https://github.com/ewe-studios/ewe_platform/security/dependabot) · [Issue 447](https://github.com/ewe-studios/ewe_platform/issues/447)

| Dependency | Current evidence |
| --- | --- |
| `rustls` | Deno TLS 0.247.0 and Deno Fetch 0.284.0 both require exactly 0.23.40. The reported fixes require newer versions. |
| `hickory-resolver` | Deno Fetch 0.284.0 and Deno Net 0.252.0 both require the 0.25 series. The reported fix requires 0.26.2. |
| `rustls-webpki` | libSQL 0.10.0 requires `hyper-rustls` 0.25. This dependency path still selects `rustls-webpki` 0.102. |
| `glib` | The lock file selects Tauri 2.11.6 and `glib` 0.18.5. Tauri 2.13.0 permits `gtk` 0.19.0, which requires `glib` 0.22. |

The Tauri update check must verify the complete dependency graph and the platform builds.
The result must identify each remaining consumer of the affected version.

## Feature 12 producer outcome conservation

The generated test checks that each producer ticket is consumed or cancelled.
It covers both a restored batch and a detached batch.
The old producer fails when a cancelled caller leaves a stored result.
The fixed producer passes the focused Linux test.
[Linux regression and baseline](https://github.com/ewe-studios/ewe_platform/actions/runs/47840213202)
[Issue 1587](https://github.com/ewe-studios/ewe_platform/issues/1587)

## Feature 08 verification

The standalone Worker build and its strict lint check pass with the user
acceptance test (UAT) profile. The native manifest tests pass their parse and
catalog checks. The HTTP test found a plaintext listener URL defect (#1576).
The fix uses the listener security mode for the default URL.

The local Durable Object test passes with the pinned Wrangler runtime.
It migrates an old instance and its memory and document rows.
It verifies the owner scope, the interrupted copy, the restart, and the model call.

The native binary starts with the manifest flag and the manifest environment variable.
The API model appears in the capabilities response, and the host stops on SIGTERM.
A second native build loads the checked-in GGUF fixture through the same command.
The capabilities response reports a loaded model on the central processing unit (CPU).

## Native restart after key migration

The native service and the migration command can use the same manifest.
An explicit migration flag overrides the corresponding manifest path.
The process test uses a second working directory and existing native state.
It checks both a new sealed record and one with an old relative key identifier.
The Linux process test passes. The old client still works after restart.
The service accepts the old unused token and refuses the spent token.
A wrong key stops startup. The sealed signing record keeps its original bytes.
The same Linux tree passes the producer regression. Both producer tests pass on macOS.
[Integration runtime check](https://github.com/ewe-studios/ewe_platform/actions/runs/47844456122/job/146720745440)
[Native restart issue](https://github.com/ewe-studios/ewe_platform/issues/1585)

## Closure evidence for pull request #1567

| Features | Evidence and remaining checks |
| --- | --- |
| 00 and 06 | The previous Cloudflare deployment ran the demo. The current Worker build failed in the clean sandbox run. Repeat the live path on the revised Worker. |
| 01, 02, 05 and 10 | The deterministic simulation test uses the real registry. The sandbox follow-up issues are closed. The authentication dependency and record flush issues are closed. |
| 03, 04 and 13 | The previous live key management service tests passed. Both providers have pull request emulator workflows. A nightly workflow runs live tests when credentials are present. |
| 07 | The two-service Cloud Run example still needs the live proof. |
| 08 | The native model startup and local Worker migration run passed. Confirm the renamed Worker on the deployed path. |
| 09 | Prove the registrar can start, probe, restart and stop services from a version 2 manifest. |
| 11 and 12 | The three tracked hygiene issues are closed. The combined pull request and full master check still need green results. |
| 14 | Issue 1223 is closed. The live Cloud Run example is a separate check. |
| 15 | Issue 447 remains open for dependency updates. Issue 453 tracks the remaining workspace entropy audit. |

[Cloudflare job](https://github.com/ewe-studios/ewe_platform/actions/runs/47850298465/job/146737127843)
[Pull request checks](https://github.com/ewe-studios/ewe_platform/pull/1567/checks)

## 2026-12-07 macOS migration and restart

The macOS regression for [#1604](https://github.com/ewe-studios/ewe_platform/issues/1604) runs both service instances as child processes.
The test waits for each process to exit before it starts the next stage.
One [hosted macOS test](https://github.com/ewe-studios/ewe_platform/actions/runs/47855482614) passed both the current and legacy key identifier cases.
It checks the original certificate, existing client trust, wrong key rejection, and rejection of a spent enrollment token.

## Closure inventory for pull request #1617

The earlier #1567 evidence records the checks that ran at that revision.
Use this inventory for the successor pull request.

### Verified evidence

| Scope | Evidence |
| --- | --- |
| Spec 77 installer | The v0.0.8 archives pass on Linux AMD64, Linux Arm64, Apple Silicon, and Windows AMD64. The released executable boots the Linux sample. [Public installer and sample](https://github.com/ewe-studios/ewe_platform/actions/runs/47966438943) |
| Spec 77 kernels | The AMD64 named Firecracker kernel boots two guests. The portable export builds both architectures and verifies the Docker copy. The libkrun checks verify its two export targets. [Named boot](https://github.com/ewe-studios/ewe_platform/actions/runs/47965744366) · [Portable export](https://github.com/ewe-studios/ewe_platform/actions/runs/47978377436) · [libkrun export](https://github.com/ewe-studios/ewe_platform/actions/runs/47978579776) |
| Spec 83 keys | The native restart passes on Linux and macOS. The Linux rotation regression accepts the previous and active credentials after restart. [macOS restart](https://github.com/ewe-studios/ewe_platform/actions/runs/47855482614) · [Linux rotation](https://github.com/ewe-studios/ewe_platform/actions/runs/47856684006) |
| Specs 77 and 92 Cloudflare | The isolated Rust preview passes authorization, create, exec, stop, repeat deployment, and cleanup. This is evidence for the control path. The preview uses a separate Worker and container application. [Deploy checks](https://github.com/ewe-studios/ewe_platform/actions/runs/47974556376) · [Live record](../completed/77-foundation-platform-sandbox/progress.md#december-8-2026-cloudflare-control-plane-deployment) |
| Spec 92 key provider checks | The local Google Cloud and Amazon key management workflows pass at `a47d9c81`. [Google](https://github.com/ewe-studios/ewe_platform/actions/runs/47977168586) · [Amazon](https://github.com/ewe-studios/ewe_platform/actions/runs/47977168678) |

### Open implementation and acceptance gates

| Scope | Remaining check |
| --- | --- |
| Spec 77 named kernel and image | Closed. The Arm64 Firecracker export booted two agents on Debian 13. The libkrun image probe (#1624) and the Arm64 built-kernel runner (#1636) are closed. |
| Specs 77 and 92 Cloudflare runtime | Closed. The framing failure (#1634) is closed. The deployed container exposes a device node and reports `can_control=false`. Nested Firecracker leaves the scope with the nested drop. |
| Spec 92 Feature 06 | Closed. The local model issue (#1276) is closed. The container model stream and the personal Worker grants are verified. The named preset activation remains #1939. |
| Specs 83 and 92 operational proofs | Keep the deployed agent model path, two-service Cloud Run smoke, and version 2 registrar lifecycle separate from the local key and migration proofs. |
| Spec 92 Feature 16 | Verified. The feature file records the Linux AMD64, Apple Silicon and nested Arm64 runs. Each boots two agents from one portable disk. |
| Spec 92 Feature 15 | The dependency resolver (#447) and workspace entropy (#453) audits remain open. |

The successor sandbox run at `a47d9c81` passes its Cloudflare harness and downloaded Firecracker example.
Its native suite passes 408 tests and fails the command boundary check on the deployment boot deadline.
The exact native fix passes the boundary and deployment tests.
The current pull request checks remain the delivery gate.
[Hosted boundary check](https://github.com/ewe-studios/ewe_platform/actions/runs/47984530301)
[Sandbox run](https://github.com/ewe-studios/ewe_platform/actions/runs/47977168619) · [Command boundary issue](https://github.com/ewe-studios/ewe_platform/issues/1638) · [Current checks](https://github.com/ewe-studios/ewe_platform/pull/1617/checks)

The vendored Firecracker proposal remains under review.
[Proposal issue](https://github.com/ewe-studios/ewe_platform/issues/1598)


## Feature 17 public release guide

The [Agent Sandbox guide](https://ewe-studios.github.io/agent-sandbox/) is public.
GitHub Pages builds commit `c86bb90f6127f55035afbe70cb428cf0ab67339e`.
The public page and stylesheet match the checked files.
The release, installer, pinned sample script, and linked guide return HTTP 200.
A fresh Apple Silicon install verifies the published archive checksum and executable signature.
The installed binary reports the released command help.
The [four-host run](https://github.com/ewe-studios/ewe_platform/actions/runs/47966438943) passes every installer check.
Its Linux job boots a guest and prints `Hello from a Firecracker guest.`.
The site lists the developer preview commands separately.

## 2026-12-08 Container model preview preparation

The demo Worker builds for WebAssembly (wasm).
The guest service checks compile for the Linux AMD64 static slave.
The Docker build checks the pinned model bytes with Secure Hash Algorithm 256 (SHA-256).
Two manifest tests pass on macOS and Linux.
The first Linux run builds the two guest programs and the image.
Its help check exits with status 2.
[First Linux package run](https://github.com/ewe-studios/ewe_platform/actions/runs/47990311627).

The Linux guest streams a real model reply in a container with a 256 MiB memory limit.
The guest rejects a wrong credential and a call outside the manifest.
[Linux guest runtime run](https://github.com/ewe-studios/ewe_platform/actions/runs/47992915759/job/147229210854).

The first Cloudflare preview serves the page. Its first model container exits during startup.
The test removes that Worker and its container application.
The next preview uses a plain record for the startup environment.
Two containers start. The global Worker task stalls before it calls the selected container.
The request-scoped call reaches the guest, which returns Hypertext Transfer Protocol (HTTP) 503.
A protected diagnostic confirms that the agent exits when the container reports one processor.
The diagnostic stops its sandbox and removes the preview Worker and container application.
[Startup issue](https://github.com/ewe-studios/ewe_platform/issues/1644) · [Worker request issue](https://github.com/ewe-studios/ewe_platform/issues/1646) · [Processor issue](https://github.com/ewe-studios/ewe_platform/issues/1650) · [Linux package check](https://github.com/ewe-studios/ewe_platform/actions/runs/48003136481).

The default executor starts with one available processor.
The initial fractional-processor Linux run loads the model but loses the first chat response.
The diagnostic shows that the agent stays active. The kernel records no memory-limit failures.
The revised relay waits for the response headers according to the guest manifest.
The Linux test streams the expected answer at one sixteenth of a processor and 256 MiB.
It also checks the private credential, the allowed routes, and stream completion.
The integrated Worker builds.
[Constrained Linux proof](https://github.com/ewe-studios/ewe_platform/actions/runs/48005845973) · [Worker build](https://github.com/ewe-studios/ewe_platform/actions/runs/48005943257).

Cloudflare preview Worker version `b60c696f-474f-4003-8b54-24f84b3dce71` passes the full container model check.
Sandbox `bdfed5577707` streams "The capital city of France is Paris." across eight text events.
The named tab selects sandbox `be8f5dac2c5b` and returns a streamed reply from that sandbox.
The model routes reject public command and file requests.
The stopped sandbox returns HTTP 404. The other sandbox still streams a reply.
The test removes the preview Worker and its container application. The preview URL returns HTTP 404.
The deployed image has SHA-256 `4e152b1c3df5632645e0d1954c994dcbbf1973f53b3df546ef1856373f97f0ee`.
The verified product is commit `a22bab6ff60f9e71c5d3d8540b97d39e2d3a4305`.

The shared demo runs Worker version `4901d682-185e-45a4-babf-1a4236a29b4a` with the same image digest.
Sandbox `0fd8ce196e3c` streams the Paris reply in eight events through the shared demo.
The check stops that sandbox and confirms its identifier is absent from the shared list.
The existing OpenRouter secret remains present. The shared Worker remains deployed.
[Shared demo](https://ewe-sandbox-demo.trinoxf.workers.dev) · [Integration pull request](https://github.com/ewe-studios/ewe_platform/pull/1617).

## Feature 09 registrar supervision

The installer and registrar read manifest version 2 in JavaScript Object Notation (JSON) and Tom's Obvious Minimal Language (TOML).
Both preserve version 1 JSON support.
The registrar starts and checks declared services and restarts them when liveness fails.
It stops services in reverse order and reaps their children.
The original Linux package check passes all ten supervisor tests.
It includes a real child that ignores the initial stop signal.
[Original registrar proof](https://github.com/ewe-studios/ewe_platform/actions/runs/47835684906/job/146693932352).

The combined branch passes the Linux registrar and installer suites with and without Docker support.
It also passes the shared manifest tests, formatting, and Clippy with warnings treated as errors.
The supervisor tests cover startup, readiness, liveness restart, and reverse-order shutdown.
The Linux host test checks the bounded log and reaps a real process that ignores termination.
[Integration package proof](https://github.com/ewe-studios/ewe_platform/actions/runs/48018919266/job/147314807793).

## Feature 07 two agent services on Google Cloud Run

The Cloud Run example deploys two private services from one native application image.
Each service has its own model name, application token, agent instance, and stream.
The manifest enables HTTP/2 behind the authenticated ingress.
The application uses the shared authentication interceptor.
The mise deploy, test, and destroy tasks resolve to the scripts used in the proof.
The default native listener and its mutual Transport Layer Security mode remain available.

The Linux check compiles all Agent Remote Procedure Call targets in the model-only feature set.
Four manifest tests pass, including loopback startup and the ingress authentication cases.
The two-container fixture rejects unauthenticated ingress and missing or incorrect service credentials.
Amber and indigo return distinct streamed responses, and the fixture removes its temporary resources.
[Linux manifest and container checks](https://github.com/ewe-studios/ewe_platform/actions/runs/48114791028).

The live proof uses the billed Key Management Service project `ewestudiosnigeria` in `us-central1`.
The owner approved enabling the Cloud Run API, which stays enabled.
The first deployment confirmed private ingress and authenticated agent creation.
OpenRouter rejected the native client's duplicate HTTP Host value.
The two services, three secrets, image repository, and two proof service accounts are absent.
The correction preserves a single authority on initial and replayed requests.
The Linux check verifies both native wire cases and builds the static AMD64 package.
Package SHA-256 is `3793c81dc7e6d40818bd6420fe31e07ca021ec19f787900bc7edcb2adc7ed59e`.
[Authority regression and package](https://github.com/ewe-studios/ewe_platform/actions/runs/48119530093).

The corrected package streams `OpenRouter serves amber.` and `OpenRouter serves indigo.` with Mistral Small 3.2.
Cloud Run rejects unauthenticated ingress, and each service rejects missing or incorrect application credentials.
The client creates and destroys its agent instance on each service.

| Service | Historical address |
| --- | --- |
| Amber | `https://ewe-demo-proof-848cae9720-amber-yvorswp5da-uc.a.run.app` |
| Indigo | `https://ewe-demo-proof-848cae9720-indigo-yvorswp5da-uc.a.run.app` |

Both addresses return HTTP 404 after teardown.
The Google Cloud inventory confirms removal of the two services, three secrets, and the dedicated image repository.
The two temporary service accounts are also absent.
The integration candidate is `0cc37f8cd43371b913511d67dc0ed3fcbbd78669`.
[Integrated candidate check](https://github.com/ewe-studios/ewe_platform/actions/runs/48123372014).

On macOS, both packages pass their all-target checks and the four manifest tests pass.
The wire fixtures pass their serial rerun and two default reruns.
One default run can stall after the reconnect test fails.
[macOS fixture follow-up](https://github.com/ewe-studios/ewe_platform/issues/1684).
## Sandbox package lint checks

The patch addresses the five source lint diagnostics from pull request #1617 at `df0b7ff05`.
Verification remains pending for the seven named Linux lint profiles and the related kernel, installer, network, and libkrun tests.
The testing feature now enables control. The test run with default features off remains pending.
[Testing feature fix](https://github.com/ewe-studios/ewe_platform/issues/1696).
The separate feature combination check remains open after the Linux runner ends it with signal 9.
[Linux package job](https://github.com/ewe-studios/ewe_platform/actions/runs/48191907250/job/147923662830) · [Source lint findings](https://github.com/ewe-studios/ewe_platform/issues/1699) · [Feature combination follow-up](https://github.com/ewe-studios/ewe_platform/issues/1561).

## Start Firefox in the Linux browser container

Apply the Firefox launch change from main branch commit `a7480b82a`.
That revision passes all 17 smoke tests with the same Firefox test image.
A local check with Firefox 161.0.1 reproduces the launch refusal when the root process inherits a home owned by user 1001.
The same command opens its WebDriver Bidirectional Protocol (BiDi) port when its home is the private profile directory.
The browser package passes the formatting check.
[Browser issue](https://github.com/ewe-studios/ewe_platform/issues/1894) · [Hosted failure](https://github.com/ewe-studios/ewe_platform/actions/runs/48615709404/job/149429314757)

## Check the turn shutdown wake test

The branch uses the wake counter name from main branch commit `3fc8f2444`.
The source matches the main branch fix. That fix passes the focused Loom test and strict Clippy for the failing feature combination.
[Shutdown wake issue](https://github.com/ewe-studios/ewe_platform/issues/1893) · [Hosted failure](https://github.com/ewe-studios/ewe_platform/actions/runs/48615709404/job/149429314831)

## Native event stream reconnect fixture

The native fixture waits for the first server-sent event before it resets the connection.
It reads the stream through the asynchronous executor with a deadline.
Both requests keep the method, body, authority, and authentication header.
The test checks that one reconnect marker separates the first event from the replay.

A forced assertion mismatch reproduces the reporting deadlock on Linux before the repair.
The old fixture takes the same lock while it formats the failed assertion.
The corrected fixture exits with the assertion error.
The unmodified Linux baseline passes repeated runs. The original macOS scheduling trigger remains unproven.

An Apple Silicon retest passed ten default-thread process runs and one serial run.
All 108 native server-sent event tests passed together with the default thread count.
Each focused run checks two tests and has an external timeout.
[macOS reconnect fixture](https://github.com/ewe-studios/ewe_platform/issues/1684) · [Closure checklist](../../.workbenches/sandbox-agent-closure/closure-checklist.md)

## Google Cloud key teardown with empty request framing

The exact billed fixture creates two fresh key versions, seals and opens data, and rejects the wrong key.
Before the framing repair, Google Cloud answers both teardown requests with HTTP 411.
An independent query confirms both versions are scheduled for destruction after targeted cleanup.
Four preexisting keys are excluded by the inventory.

The repaired client sends a zero content length with the empty teardown request.
The billed replay passes and schedules both newly created versions itself.
It also confirms that both versions reject later encryption.
An independent provider query confirms both scheduled states.
The Linux client runs inside an isolated container on the Mac.
The wire regression returns HTTP 411 before the repair and HTTP 200 after it.
Eleven redirect tests and nine streamed-body framing tests pass.
[Create path issue](https://github.com/ewe-studios/ewe_platform/issues/1582)
[Empty POST framing issue](https://github.com/ewe-studios/ewe_platform/issues/1775)


## Feature 15 landing record reconciliation

All original issue rows except #447 have a closed issue and a landed fix.
The dependency check confirmed Rust 1.98. The upstream requirements in the lock file leave the Dependabot result open.
The sandbox runner executes its named profiles on the pending pull request. Issue #1561 remains open.
The wide entropy audit remains open under #453. This change records evidence for the existing scope.


## Arm64 Firecracker acceptance

The Linux host on Apple M5 passed the Kernel-based Virtual Machine (KVM) device calls.
The unchanged two-agent test passed with Firecracker 1.15.0 and an exported Linux 6.1.155 kernel.
The test checked writable isolation, both streams, the second stream after stop, and cleanup.
The test disk kept SHA-256 `4a75ae5b72687ff70e8896169b1b2a8de9fedd53368abd53a73ec5e259cdd66e`.
The Linux host powered off, and its temporary disks and Docker fixture were removed.
[Repeat the test](../../ci/sandbox-agent-demo/nested-arm64.md) · [Issue #1636](https://github.com/ewe-studios/ewe_platform/issues/1636)

## Restore strict package checks

Linux strict checks pass for the authentication and Agent RPC package profiles.
Agent RPC passed four native tests, including signing rotation and stored key migration.
Authentication passed five credential store tests and 35 key store tests.

The platform check passes with Docker and BuildKit enabled. The Cloudflare native check also passes.
The action-browser and Android native user interface profiles pass with warnings treated as errors.
Hosted checks remain pending.
[Issue #1782](https://github.com/ewe-studios/ewe_platform/issues/1782)

## Keep named package profiles within runner limits

The plan selects explicit profiles for NetIO, Docker, and Cloudflare deployment.
Docker keeps separate strict checks for its API, BuildKit, and all generated endpoints.
NetIO keeps native and QUIC checks. The WebAssembly profiles and Docker integration build stay scheduled.
The planner selected the three named packages. All selected strict profiles pass on Linux.
Hosted execution remains pending.
[Issue #1781](https://github.com/ewe-studios/ewe_platform/issues/1781)

## Strict lint across the Linux crate jobs

The same Linux strict lint commands pass for boringtun, buildtools, browser, errstacks, logging, nostd, toolings, wasm, and vectors.
The check includes the feature combinations from the failed run.
The HTTP, reactor, testbed, code generation, and Todo example run in a separate change.
[Failed pull request run](https://github.com/ewe-studios/ewe_platform/actions/runs/48375428927) · [Repair issue](https://github.com/ewe-studios/ewe_platform/issues/1785)

## Strict lint after the first Linux crate fixes

The exact Linux Codegentools, Reactor, and Testbed lint commands pass.
The Reactor suite passes 25 tests. Its existing ignored example stays ignored.
The HTTP no-default, all-feature, and failed-run configurations pass strict lint.
The 40 focused HTTP response, stream, and server tests pass.
The Linux HTTP powerset has 8,960 rows. The local check does not finish that powerset.
[Repair issue](https://github.com/ewe-studios/ewe_platform/issues/1787)

## Verify minimal network and Cloudflare profiles

The Linux audit adds minimal QUIC and native Cloudflare profiles.
The minimal QUIC, HTTP/3, and WebTransport suites pass 85 tests.
The native `zones` profile passes 58 tests. It enables the DNS, zones, and Worker groups.
The OpenAPI manifest tests pass four tests. The generator reproduces the updated manifest.
The WebAssembly plan checks the two NetIO event loop backends separately.
The default and minimal Cloudflare WebAssembly checks pass.
[Issue #1781](https://github.com/ewe-studios/ewe_platform/issues/1781) · [Issue #1783](https://github.com/ewe-studios/ewe_platform/issues/1783)

## Verify the public sandbox guide links

The Feature 17 crawl passes 37 local page or anchor destinations and 15 external links or assets.
The release remains `agent_sandbox-v0.0.8`.
[Feature 17 evidence](features/17-release-and-pages/feature.md#published-guide-link-verification)

## Verify the hosted sandbox and downloaded Firecracker demo

The hosted run passes four jobs at `0bdc7d3d8e0dfef76994b9b087b9302b38fe6c6d`.
The jobs cover Cloudflare, native Linux with explicit libkrun, artifact creation, and the downloaded demo.
The demo starts two Firecracker guests. Both guests validate the public certificate of the test site.
The host receives `firecracker-first` and `firecracker-second` from their Python services.
The second service remains available after the first guest stops.
The separate two-agent AMD64 variant is skipped in this run.
[Hosted run](https://github.com/ewe-studios/ewe_platform/actions/runs/48431071697) · [Downloaded demo job](https://github.com/ewe-studios/ewe_platform/actions/runs/48431071697/job/148766890590)

## Linux sandbox create test stall

The Linux package audit reached its 60-minute deadline in the `cli,provider,testing` row.
All nine reported strict lint groups pass. The previous two feature rows also finish.
The corresponding macOS job passes the create cases at the same source revision.

On Tower Linux, the unchanged test executable stalls with one processor and four test threads.
The retry-success test also stalls when it runs alone, so the other three cases wait for its shared lock.
The fixture now makes the slave ready after two substrate restarts.
The test still checks two restarts and backoff periods of 250 and 500 milliseconds.

[Linux audit](https://github.com/ewe-studios/ewe_platform/actions/runs/48426042700/job/148742616105) · [macOS audit](https://github.com/ewe-studios/ewe_platform/actions/runs/48426042700/job/148742615534) · [Linux issue #1550](https://github.com/ewe-studios/ewe_platform/issues/1550) · [Intermittent macOS issue #1736](https://github.com/ewe-studios/ewe_platform/issues/1736)

The repaired fixture passes all 80 parallel repetitions on one processor.
It also passes 60 repetitions of the isolated retry-success case on one processor.
The Linux integration row passes 344 tests. The separate boundary test also passes.
The hosted package audit repeats this check after the change reaches the branch.

### Hosted verification of the corrected readiness fixture

The scoped audit passes on Linux, macOS, and Windows at `691101829f3dca347ff2cf901d1abf2a32df09c5`.
The Linux `cli,provider,testing` row passes 344 integration tests in 29.84 seconds.
The four cases that previously blocked the shared test executor all pass.

```text
test control::create::substrate_early_exit_retries_then_succeeds ... ok
test control::create::substrate_exit_during_start ... ok
test control::create::validate_before_launch ... ok
test control::drop::drop_create_future_cancels ... ok
```

Linux strict lint and the WebAssembly check also pass.
The intermittent macOS report remains open for independent repeat evidence.
[Hosted Linux job](https://github.com/ewe-studios/ewe_platform/actions/runs/48439464237/job/148797724371) · [Issue #1550](https://github.com/ewe-studios/ewe_platform/issues/1550) · [Issue #1736](https://github.com/ewe-studios/ewe_platform/issues/1736)

## Update the Rivest-Shamir-Adleman (RSA) dependency in Feature 15

The authentication crate uses RSA 0.10.0 with Secure Hash Algorithm 256 (SHA-256).
The stored Private Key Cryptography Standards number 8 (PKCS#8) fixtures remain readable.
The keychain creates the same Ed25519 and 4096-bit RSA key types.
All 42 locked metadata checks pass, including the 41 nested workspaces.
The three affected Cloudflare examples build for WebAssembly (Wasm).
The authentication and keychain suites pass 414 and 79 runtime tests.
Strict lint and the authentication documentation step also pass.
Issue 447 remains open until the dependency updater succeeds.
[RSA build defect](https://github.com/ewe-studios/ewe_platform/issues/1805) · [Dependency updates](https://github.com/ewe-studios/ewe_platform/issues/447)

## Update embedded Deno in Feature 15

The Deno extension update selects Rustls 0.23.48 and Tokio 1.54.1.
The embedded runtime passes nine tests without an external JavaScript runtime.
The loopback Hypertext Transfer Protocol (HTTP) fixture receives no tracing or baggage headers.
All 31 testbed cases that run pass. Strict lint and 42 locked metadata checks pass.
The same 16 virtual machine cases stay ignored. They require images and Kernel-based Virtual Machine (KVM) support.
Three generated Deno extension documentation samples remain ignored. All embedded runtime cases execute.
Issue 447 stays open for the dependency updater and remaining constraints.
[Dependency updates](https://github.com/ewe-studios/ewe_platform/issues/447)

## Select host entropy for the minimum WebAssembly graph

Authentication declares the host Web Crypto backend on WebAssembly (Wasm).
The minimum authentication and sandbox WebAssembly builds pass.
The same host entropy works for the Worker graph.
All 42 locked metadata checks pass without lock changes.
[WebAssembly entropy defect](https://github.com/ewe-studios/ewe_platform/issues/1810)

### Verify wakeup after stop on Linux

The [Linux job](https://github.com/ewe-studios/ewe_platform/actions/runs/48456559027/job/148857013691) failed the stop-signal test at 199 milliseconds.
[Issue #1811](https://github.com/ewe-studios/ewe_platform/issues/1811) tracks the fixture.
The corrected test waits for the executor to register its wake callback.
It then signals stop and verifies the task wakes after the signal.
All three file descriptor tests pass in the original Linux feature profile.
The stop test also passes 25 consecutive runs of the same test executable.
Strict lint passes for the configured native virtual file system feature profile.

The [hosted Linux native API job](https://github.com/ewe-studios/ewe_platform/actions/runs/48464336207/job/148882957869) passed at `c3122e7dc`.
The stop-signal test passed in the original feature profile and in all 12 configured Linux profiles.
Issue #1811 is closed.
Those 25 runs each perform four readiness checks and wake in 32 to 111 microseconds.

## Verify the sandbox packaging follow-ups

Feature 15 records passing hosted jobs for doctor selection, Windows archive layout, Linux boot cleanup, and Cargo packaging.
The jobs run on the consolidated branch. The older failures have exact fixes and passing checks.
[Feature 15 packaging evidence](features/15-open-high-issues/feature.md#later-sandbox-packaging-follow-ups)

### Verify the binding formatter dependency on macOS

The [macOS workspace build](https://github.com/ewe-studios/ewe_platform/actions/runs/48464336207/job/148874675408) failed in bindgen.
[Issue #1821](https://github.com/ewe-studios/ewe_platform/issues/1821) tracks the bad lock edge.
The workspace resolves bindgen 0.73.2 and prettyplease 0.3.0 to the same syn 3.0.10 package.
The original lock reproduces the compiler error. The repaired lock compiles the formatter.
Locked dependency metadata for Apple Silicon also passes.
The pinned llama package also completes its locked check on Linux.

### Foundation CI host fixtures

The Windows shard fixture enables tests for both member packages.
The Windows junction call uses regular local drive paths.
The macOS suite omits the fixture for the Linux-only Clippy recipe.
Issues #1824, #1825, and #1826 record the separate hosted failures.
The scoped Linux and Windows compile checks pass.
The native Windows and macOS replays remain scheduled.

### Rustdoc process snapshot

Issue #1827 reproduces a false nested-build error with an expired process
identifier. The fixed guard passes all 13 focused Linux tests.
The full Linux Foundation CI integration suite passes 61 tests with default
features and 62 tests with Cloudflare object support. The hosted Linux,
macOS, and Windows replay still needs to complete.

## Verify the Windows junction repair

The earlier [CI run](https://github.com/ewe-studios/ewe_platform/actions/runs/48476394058) completes the native macOS and Linux package jobs.
The [Windows job](https://github.com/ewe-studios/ewe_platform/actions/runs/48476394058/job/148917361009) fails the baked submodule fixture in both profiles.
The shard fixture does not fail in this replay.
The junction task now uses the native Windows library and reports operating system errors with both paths.

Locked package metadata passes.
Both Windows GNU cross-target profiles compile all targets.
The expanded preservation fixture passes on Linux.
Native Windows execution remains the acceptance gate for [#1824](https://github.com/ewe-studios/ewe_platform/issues/1824).

## Update the compatible cookie dependency for F15

The workspace and the iOS and Todo Tauri examples now lock `cookie` 0.18.3.
The Android Tauri example already uses this version.
Each changed lock differs in one package's version and digest.
Locked metadata passes for the workspace and all three examples.

The native UI app profile passes 13 tests. Four existing documentation examples stay ignored.
The nested Todo application builds on Linux with `cookie` 0.18.3.
This completes one compatible dependency update for [#447](https://github.com/ewe-studios/ewe_platform/issues/447).
Keep the issue open until the Dependabot updater passes.

### Windows test guest boot diagnostics (#444)

Hosted run 48451072998 reached Windows Boot Manager and exhausted its Secure Shell (SSH) wait.
The same pinned image reached SSH 92 seconds after the first observed boot-manager entry on Dark Tower.
The test guest started provisioning and verified PowerShell and Git before an intentional shutdown.
The ephemeral container, disk, and key were removed after the receipts were saved.
The hosted failure remains open.

The manual Windows test now offers an optional boot screenshot for a fresh hosted guest.
The collector preserves SSH exit code 255 and bounds monitor wait time and image size.
The collector fixture, Linux strict lint, workflow lint, and Nushell syntax check pass.

### Windows baked Git checkout (#1824)

The native Windows junction succeeded in job 148941959400.
Both profiles then failed because Git interpreted the verbatim baked path as a hostname.
The baked checkout passes a normal local drive path to Git.
The focused Linux test and the Windows cross checks pass.
The fixture permits Git's file protocol only.

The [native Windows replay for #1824](https://github.com/ewe-studios/ewe_platform/actions/runs/48498773478/job/148989349927)
passes both Foundation CI profiles at `4a858d35d`.
The baked local Git fixture passes in both profiles.
The suites report 30 and 31 passed tests.

### Feature 15 scope check

The exact Linux sandbox audit passed all eight strict lint profiles and
the runtime rows at `691101829`. The sandbox package policy equals the
policy at `503082102`. This checks the original runner failure scope.
Default branch verification follows merge.
[#1561](https://github.com/ewe-studios/ewe_platform/issues/1561)

The dependency updater acceptance remains open. The consolidated branch
updates Deno, Rustls, Cookie, and RSA. The default branch still contains
the older resolution. The wider direct entropy audit remains open.
[#447](https://github.com/ewe-studios/ewe_platform/issues/447)
[#453](https://github.com/ewe-studios/ewe_platform/issues/453)

### Cleartext HTTP/2 URI guard

The HTTP version 2 over cleartext (h2c) transport now rejects encrypted Uniform Resource Identifier (URI) schemes before a dial.
The new regression failed before the guard. It now passes with the other 15 dial and stream cases on Linux.
Strict Clippy passes for the ConnectRPC library and the stream test.
Feature 14 still requires Transport Layer Security (TLS) with a verified certificate and negotiated HTTP/2.
[Issue #1883](https://github.com/ewe-studios/ewe_platform/issues/1883)

## Feature 14 direct secure client

The native HTTP/2 client completes an encrypted call against a local server.
Five Transport Layer Security (TLS) cases check trust, identity, negotiation, and authority.
The full Linux ConnectRPC fixture suite passes. The cleartext dial tests pass (4).
The streaming suite passes (17), including all five new cases.
Targeted strict Clippy and the native no-default transport profile pass.
The Linux x86-64 musl slave profile checks successfully. Its normal graph has no Rustls.
The Windows GNU target checks the TLS library with the NetIO default feature set.
The full Windows cross check stops in the Zstandard C build.
Feature 07 owns the separate hosted Cloud Run proof.

### CI failure inventory for master and pull request 1710

This inventory records the first failed step and the exact tested revision.
A runner queue and a skipped gate do not provide test results.

| Scope and failed step | First cause and severity | Disposition and verification owner |
| --- | --- | --- |
| Master `00820afb8`, audit Plan, Check the nested lockfiles | The standalone Agent RPC simulation workspace cannot inherit `foundation_connectrpc_auth`. [Job](https://github.com/ewe-studios/ewe_platform/actions/runs/48328552234/job/148494248929) · [High #1717](https://github.com/ewe-studios/ewe_platform/issues/1717) | Integration contains `717bdfd41`. The newer Plan succeeds. Closure inventory retains the master merge check. [Plan](https://github.com/ewe-studios/ewe_platform/actions/runs/48575968126/job/149260980083) |
| Master, macOS Build | `examples/ui_todo/src/server.rs:90` passes `SharedRouter` to a function that expects `Router`. Cargo stops with E0308. [Job](https://github.com/ewe-studios/ewe_platform/actions/runs/48328552234/job/148494249612) · [High #1718](https://github.com/ewe-studios/ewe_platform/issues/1718) | Integration contains `751c8311c`. The issue is closed. The later scoped macOS workspace Build passes. Closure inventory retains the master merge check. [Build](https://github.com/ewe-studios/ewe_platform/actions/runs/48562511184/job/149220038755) |
| Master, Sandbox E2E, Run the sandbox tests | `boundary::boundaries_have_no_logic` finds `Duration::from_` in `cli/sandbox.rs`. Totals are 431 pass and one fail. [Scheduled job](https://github.com/ewe-studios/ewe_platform/actions/runs/48332126204/job/148403179018) · [Push job](https://github.com/ewe-studios/ewe_platform/actions/runs/48271510525/job/148200285939) · [High #1765](https://github.com/ewe-studios/ewe_platform/issues/1765) | The issue is closed. The current integration sandbox test and complete Sandbox E2E run pass at `adf09b85e`. Closure inventory retains the master merge check. [E2E](https://github.com/ewe-studios/ewe_platform/actions/runs/48575968217) |
| Master, Platform Docker Tests, Run foundation_macros tests | The offline migration-gap fixture resolves the yanked Serde 1.0.229 before it can compile the intended test case. Totals are 55 pass and one fail. [Job](https://github.com/ewe-studios/ewe_platform/actions/runs/48359204104/job/148500756581) · [Medium #1544](https://github.com/ewe-studios/ewe_platform/issues/1544) | `dc7df8fca` uses the workspace lock. Closure checks delivered the repair and the exact hosted macro row passed. The issue is closed. [Macro job](https://github.com/ewe-studios/ewe_platform/actions/runs/48456559027/job/148857013634) |
| Master, Windows SSH virtual machine, Boot the VM | The guest stops during provisioning after SSH banner exchange timeouts. The later targeted boot and log collection also fail. [Master boot](https://github.com/ewe-studios/ewe_platform/actions/runs/48361241973/job/148516331361) · [Targeted boot](https://github.com/ewe-studios/ewe_platform/actions/runs/48451072998/job/148833915082) · [Medium #444](https://github.com/ewe-studios/ewe_platform/issues/444) | Open. Closure checks owns the isolated guest run and must verify hosted boot and successful SSH. The native Windows crate audit exercises a different path. |
| Scoped rerun `cddc2f68f`, Linux `foundation_sandbox`, test | `implicit_network_discovery_rejects_a_tampered_record_without_socket_fallback` panics at `tests/cli/entry.rs:638` because serve exits before discovery. The `operator-cli,testing` profile has 660 pass and one fail. The exact hosted-image replay reproduces a missing Unix socket parent. Bind fails with `ENOENT`. [High #1888](https://github.com/ewe-studios/ewe_platform/issues/1888) · [Linux job](https://github.com/ewe-studios/ewe_platform/actions/runs/48562511184/job/149229405068) | Release audit owns the repair. The exact red case reproduces on Tower. The repaired named test passes in the same image at `f7e0d06d`. The repair creates the implicit socket parent through the injected file system. The hosted cross-platform scope remains to verify. macOS and Windows passed on this rerun. [macOS](https://github.com/ewe-studios/ewe_platform/actions/runs/48562511184/job/149227150045) · [Windows](https://github.com/ewe-studios/ewe_platform/actions/runs/48562511184/job/149227150132) |

The master `Checks passed` job reports upstream results. The scoped rerun has the same secondary failure.
The scoped formatter warning is report-only. The Linux build and Clippy steps pass.
Master's KMS Local, local Google Cloud KMS, Live KMS, platform image publication, and CodeQL runs succeed. Its crate publish audit is skipped.
The previous release rehearsal is separately green at `43cdf5535`. [Package run](https://github.com/ewe-studios/ewe_platform/actions/runs/48548562287)

At the 15:44 UTC snapshot on December 10, 2026, PR head `adf09b85e` has 28 passes.
One check is neutral, eight skip, and 142 wait or run.
The snapshot shows zero failed checks at that head. The broad Linux audit is still active.
The branch skips native macOS and Windows matrix shards on the normal pull request event.
The independent scoped rerun supplies those native results.
Keep the broad audit available for new failures. Use one exact scoped rerun for the discovery repair when it lands.
Audit run `48581184810` belongs to the unrelated `feature/gpui-renderer` branch.
[PR checks](https://github.com/ewe-studios/ewe_platform/pull/1710/checks) · [Current broad audit](https://github.com/ewe-studios/ewe_platform/actions/runs/48575968126)

The exact unfiltered Linux operator row passed 661 tests after the discovery fix.
The full local matrix stopped at its 60-minute limit during a pinned Firecracker download in the installer row.
The operator receipt and the installer interruption are separate outcomes.

### AgentRPC turn shutdown lint

The Linux AgentRPC powerset rejected the wake counter name in the Loom test.
The rename preserves the wake assertion. The focused Loom test passed on Dark Tower.
The exact failing feature combination also passed strict Clippy. [#1893](https://github.com/ewe-studios/ewe_platform/issues/1893)

### Firefox starts in the Linux CI container

The Linux browser smoke harness gives Firefox the temporary profile directory as its home.
The exact runner image reproduced all four failures with a root process and an inherited home owned by another account.
The same setup passed all 17 smoke tests in 4.16 seconds after the fix.
Strict Clippy passed for all targets in the browser test profile.
See [issue #1894](https://github.com/ewe-studios/ewe_platform/issues/1894).

### Run AI checks on CPU runners

The default Linux audit ran all feature combinations for `foundation_ai`.
The CUDA dependency failed at its build script because the image has no CUDA compiler.
The Linux CI image now passes lint for the normal and minimal CPU profiles.
The existing warning policy and CUDA-specific builds stay in effect.
[#1674](https://github.com/ewe-studios/ewe_platform/issues/1674)

### Keep browser credential storage on its supported target

The Linux feature audit enabled browser session storage and compiled its D1 imports on Linux.
The repair gates browser modules to WebAssembly and calls the key-value storage trait explicitly.
Two optional test fixtures also compile with the current hashing and lint interfaces.
The focused native combination passes strict lint. The browser OAuth and session combination compiles for WebAssembly.
The explicit Transport Layer Security (TLS) provider update has a separate issue.
[#1895](https://github.com/ewe-studios/ewe_platform/issues/1895) · [#1896](https://github.com/ewe-studios/ewe_platform/issues/1896)

### Native Windows sandbox trial on Dark Tower

The pinned Windows platform image booted a temporary Windows Server 2022 guest.
The guest built the exact `adf09b85ea0446bcce6ae5f9b4f6d18c9309dc78` operator with the `x86_64-pc-windows-msvc` Rust toolchain.
Four representative tests from the hosted Windows profile passed inside the guest.
The full Windows provisioning gate remains open in [issue #444](https://github.com/ewe-studios/ewe_platform/issues/444).
The [trial guide](../../ci/platform-images/tower-windows-native.md) records the image digest, flags, cases, and cleanup.

### Reuse verified Firecracker fixture bytes across Linux profiles

The first Dark Tower Linux trial completed the operator profile.
A later installer profile reached the package runner time limit during a repeated guest download.
The optional private test cache keeps one verified copy of the 108 MB root file system.
A second process reused the same file in 1.20 seconds and checked its full digest.
The loopback test also detects a changed cache entry with the same size.
The required network test still uses a fresh temporary directory.
[#1897](https://github.com/ewe-studios/ewe_platform/issues/1897)

### Select the native TLS providers explicitly

The updated Rustls library deprecates the ring factory used by the Auth package.
Auth now supplies the AWS LC provider through its native mutual TLS builder.
The network HTTPS and QUIC constructors also select their provider explicitly.
A caller can still supply its process provider before creating a connection.
The existing ring-only profile stays available.

Both native HTTPS and QUIC tests reproduced Rustls provider ambiguity with two providers.
The corrected HTTPS connection and both ten-test QUIC profiles pass.
The 23 mutual TLS cases pass with AWS LC.
Locked metadata passes for all 15 affected Rustls graphs.
The trusted build tools link the AMD64 Firecracker operator against musl.
The static executable reports the operator and doctor command interfaces.
[#1896](https://github.com/ewe-studios/ewe_platform/issues/1896)

The static Linux operator also accepts a signed invitation through its ordinary host command.
Two separate invocations reconnect to the saved host and list its sandboxes.
The control plane stops and removes its private listener record.

### Windows Worker cleanup replay

All seven sandbox profiles passed on the native Windows Server 2022 guest at `dc2425b8b`.
A later run of only the Worker publication route test reproduced the hosted cleanup timeout.
See [issue #1902](https://github.com/ewe-studios/ewe_platform/issues/1902).

### Full Linux sandbox package replay

The official Linux test image ran the repository package runner on Dark Tower.
The source at `e9197137c` matches master merge `31f1bb5c6` with zero file differences.
The build, eight strict lint profiles and four WebAssembly profiles passed.
All 13 Linux runtime profiles passed, with 4,661 tests and 13 source guard checks.
The operator profile passed 666 tests, including the tampered discovery test.
The installer profile passed 172 tests in the configured matrix.

### Private HTTP parser traces

The Windows parser test reads a request and response with a synthetic credential.
Its captured trace contains parser activity and zero matches for the credential.
The native publication test also emits 241 network trace events without the synthetic credential.
See [issue 1923](https://github.com/ewe-studios/ewe_platform/issues/1923).

### Windows publication cleanup

A native Windows guest passed the permission rejection and the next authorized cleanup on the same service.
Twelve repeated runs passed with the original five-second call deadline.
The consolidated source also passed the lifecycle check and 82 chunked transfer tests.
See [issue 1902](https://github.com/ewe-studios/ewe_platform/issues/1902).

A separate test of delayed module uploads remains open in [issue 1926](https://github.com/ewe-studios/ewe_platform/issues/1926).

The Windows base image uses the disk check from its pinned QEMU image.
The published repair has digest `sha256:083fb8867a78bed2663940d6f9f69b7975326a6be3a734b1e6157a645119f9e0`.
Dark Tower kept its provisioned guest and Secure Shell identity across two restarts with the repaired launcher.

### Entropy source audit for issue 453

Dark Tower passed the existing entropy source check against four crates.
The check scans `foundation_core`, `foundation_http`, `foundation_ci`, and `foundation_event_stream`.
Only the first is among the eight crates in issue 453.
Its retry code still creates a random generator directly through `fastrand`.

| Crate | Current operation outside the guard |
|---|---|
| `foundation_netio` | WebSocket masks read four bytes from `fastrand`. |
| `foundation_auth` | Services generate version 4 identifiers and password salts from global sources. |
| `foundation_wireguard` | Key generation calls `getrandom` directly. |
| `foundation_proxy` | Certificate account key generation uses the operating system random generator directly. |
| `foundation_keychain` | Secure Shell key generation uses `ssh_key::getrandom::SysRng` directly. |
| `foundation_nativeapis` | Two interprocess communication paths generate version 4 identifiers directly. |
| `foundation_compact` | Nonce generation still panics when platform entropy fails. |

The production paths for security keys, password salts, and reset codes require cryptographically secure entropy.
Issue 453 remains open. The existing guard does not cover all these operations.

Windows Git installs two executable paths. The old version probe failed at Git after provisioning.
Dark Tower reproduced that failure with the production helper.
Selecting the first application on the search path lets Windows PowerShell 5.1 report all eight tool versions.
The duplicate-path and error-stream tests also pass on Windows Server 2022.
Issue 444 still requires a fresh hosted boot.

### Hosted Windows guest boot on December 11

The hosted guest finished provisioning and answered through Secure Shell [SSH].
The guest passed its Windows PowerShell 5.1 version checks.
The following build command could not find Cargo in its process environment.
Issue 444 is closed. Issue 1941 tracks the SSH build environment.
[Hosted run](https://github.com/ewe-studios/ewe_platform/actions/runs/48700743259/job/149704370684)

Dark Tower built all Windows Vulkan examples with Ninja and a short Cargo target.
The GitHub Windows job uses the same build settings.
Issue 1943 tracks the fresh hosted result.

### Dependency update checkout

The December 11 Cargo updater tolerated an unavailable nested Dawn test repository.
Its later status check found modified content inside Dawn. Git could stage no dependency change for the resulting commit.
The Dawn status setting excludes uncommitted nested files from the parent status check.
A local test verified that a new Dawn commit still appears and can be staged.
A hosted Cargo updater run after merge remains required.

## Hosted Windows build and Linux operator image checks

The hosted Windows guest boots from its published image. It runs the native Rust tests and builds the Vulkan examples.
The job collects its logs and shuts down. [Hosted Windows run](https://github.com/ewe-studios/ewe_platform/actions/runs/48711484001/job/149741022286).

The Linux operator image tests compile with the operator feature alone. Their temporary directory needs no simulated control plane.

## Verify the signing rotation fixture

The test separates enrollment before rotation from the checks after server restart.
The test still checks the archived credentials, the operator override, the new credentials, and expiry.
Use a 15-minute issuer limit. The compiler confirms that this limit equals the previous 900-second value.
The changed test files pass formatting and whitespace checks.
The earlier strict check stops while the operating system creates a directory.
The strict check is now green on Linux. Dark Tower reproduced the two errors at revision `509bdcb9`.
The first error is `duration_suboptimal_units` at line 144. The second error is `too_many_lines` at line 195, for a 153-line function.
The fixed revision passes the default and no-default strict profiles.
The GGUF profile stops at a separate dependency error, issue #1986. Pull request #1975 fixes it.
The fix merged in pull request #1956. Issue #1919 is closed.
[Signing rotation lint issue](https://github.com/ewe-studios/ewe_platform/issues/1919) · [GGUF dependency issue](https://github.com/ewe-studios/ewe_platform/issues/1986)

## Gate closure (2026-12-12)

Pull request #1975 fixes the bindgen and syn mismatch (#1986), removes the duplicate learnings record (#1891), and drains the toolchain JSON stream (#1977). It is merged on master.
Pull request #1981 bounds the sandbox feature powerset (#1561 closed).
Pull request #1982 restores the shared audit gate (#1954 closed).
Pull request #1985 serializes the personal Worker grants (#1935 closed).
Pull request #1987 verifies the signing rotation strict lint (#1919 closed).
Pull request #1989 clears the strict Clippy warnings for the two sandbox profiles (#1933 and #1953 closed).
Pull request #1988 drops the nested sandboxes and records the spec 77 acceptance.
The dependency resolver (#447) and the workspace entropy audit (#453) remain open.

## Strict Clippy closure for issues 1933 and 1953 (2026-12-12)

The change is on branch `fix/sandbox-strict-lint`.

The operator profile passes strict Clippy on Dark Tower with warnings denied. It passes with
`--no-deps` and with dependencies:

```bash
cargo clippy -p foundation_sandbox --features operator-cli,testing --all-targets --no-deps -- -D warnings
cargo clippy -p foundation_sandbox --features operator-cli,testing --all-targets -- -D warnings
```

The narrow profile passes the same two checks:

```bash
cargo clippy -p foundation_sandbox --no-default-features --features deployment-project-task,workload-client --all-targets --no-deps -- -D warnings
cargo clippy -p foundation_sandbox --no-default-features --features deployment-project-task,workload-client --all-targets -- -D warnings
```

The change does these repairs:

- It groups the WireGuard enrollment target into `NativeWireGuardEnrollment`.
- It gates `release_root` on the features that read it.
- It fixes the doc, cast and item-order lints in `foundation_nativeapis` and `foundation_iogate`.
- It splits the host contract test into four helpers.
- It rewrites one match in `foundation_macros` as an if-let.

The items named in the issues were already fixed on `master`. The runs above report no warning
for `manager.rs`, `kernelfile.rs`, `cli/sandbox.rs`, `create.rs`, `host_client/files.rs`,
`personal.rs` or `preset.rs`.

The Linux tests pass for the `testing` profile and the narrow profile. The operator profile
passes 678 tests and fails 4 tests on environment conditions. Issue #1992 records those four
failures. The `foundation_macros`, `foundation_nativeapis` completion-seam and `foundation_iogate`
tests pass.

The macOS suite did not run on this Mac. The pull request CI runs the macOS jobs.

## Entropy guard and the first random-read migrations (#453, 2026-12-12)

Branch `chore/entropy-injection-453` advances issue #453 in stages.

- `foundation-ci` gains the `check-entropy-sources` task. It scans the first-party `src`
  trees, ignores comment lines, and fails on a new direct random read. The task is part of
  the `foundation_core` build recipe, so no workflow file changes.
  `scripts/ci/entropy_sources_allowlist.txt` names the real backends and the 14 files
  that still read a global source. It covers 24 read lines. A stale entry fails the task.
- The entropy and ID traits are already in `foundation_context::env` from spec 84:
  `EntropySource` with `OsEntropy` and `SeededEntropy`, and `IdSource` with `Scru128Source`
  and `CounterSource`. `Ctx::env()` and `Ctx::require_env()` expose them. The tests in
  `foundation_context/tests/env_effects.rs` cover them.
- `foundation_core/src/retries/exponential.rs` draws jitter from a `ChaCha8Rng`. The single
  and multi executors pass the run seed through `with_seed`. The default seed is fixed.
- `foundation_netio/src/websocket/shared/frame.rs` draws the mask from `ctx.rng()`.

The remaining reads are in the allowlist. The order is: crypto key error return, native API
IPC identifiers, authentication identifiers, WireGuard keys, SSH key, ACME key and the agent
RPC secret. Issue #453 stays open until the allowlist holds only the permanent backends.

## Feature 15: dependency migration (2026-12-12)

The major dependency targets are met on the default branch:

| Dependency | Version | Commit |
|---|---|---|
| wasmtime and wasmtime-wasi | 36.0.23 | `1b3f2761e` |
| zip | 9.4.1 | `1b3f2761e` |
| fuser | 0.16.0 | `a635b63ac` |
| tauri | 2.13.0 | this branch |
| glib (through tauri) | 0.22.11 | this branch |

The tauri 2.13.0 bump moves gtk from 0.18 to 0.19 and glib from 0.18.5 to 0.22.11.
It clears RUSTSEC-2024-0429 in the root lock and the three nested example locks.
The `platform_demo` tests pass. `platform_demo`, `platform_android` and `ui-todo-desktop` compile on Linux.
`platform_ios` compiles with a temporary copy of the Android icon. The repository does not track its icon file.

Three upstream pins stay in the lock:

| Crate | Pinned by | Upstream state |
|---|---|---|
| `rustls` 0.23.48 | `deno_tls` 0.248.0 | Deno pins the exact release. |
| Hickory 0.25.2 | `deno_fetch` 0.285.0 and `deno_net` 0.253.0 | The latest crates still need 0.25. |
| `rustls` 0.22.4, `rustls-webpki` 0.102.8 and `libsql-sqlite3-parser` 0.13.0 | `libsql` 0.10.0 | The latest libSQL keeps `hyper-rustls` 0.25. |

The Deno pins clear with the Deno cutover in issue #139.
Issue #447 stays open for the three upstream pins.

## Entropy reads moved to the injected sources (#453, 2026-12-12)

The entropy allowlist holds only the real backends now.
The 24 direct reads in the 14 remaining files use the context effects.

| Area | File | Injected source |
|---|---|---|
| Crypto key | `foundation_compact/src/crypto/key.rs` | caller `fill` closure; no panic |
| Native IPC identifiers | `foundation_nativeapis/src/shared/ipc/util.rs` | `EntropySource` |
| Native IPC reply pipe | `foundation_nativeapis/src/ipc/platform/windows.rs` | `EntropySource` |
| Authentication identifiers | `foundation_auth` handler and services | `IdSource` |
| Password salt | `foundation_auth/src/server/services/user_service.rs` | `EntropySource` |
| WebAuthn handles | `foundation_auth/src/server/services/webauthn_service.rs` | `IdSource`; stable hash for the user handle |
| WireGuard keys | `foundation_wireguard/src/shared/keys/mod.rs` | `EntropySource` from `Ctx` |
| SSH key | `foundation_keychain/src/core/provisioning/keygen.rs` | `EntropySource` seeds `ChaCha12Rng` |
| ACME account key | `foundation_proxy/src/tls.rs` | `EntropySource` gives the P-256 scalar |
| Agent RPC secret | `foundation_ai_agentrpc/src/secret.rs` | `EntropySource` |
| Database nonce | `foundation_db/src/core/crypto/encryption.rs` | `EntropySource` from `Ctx` |

`foundation_compact` sits below `foundation_context`. Its key helper takes a
`fill` closure, so it names no context type.
The IPC endpoint identifier and the ACME account key return the typed error
when the entropy source or the effect environment is missing.

## Indirect entropy APIs are guarded (#2055, 2026-12-12)

The entropy guard now matches `rng::rng`, `uuid::new_v4`,
`entropy::fill` as a value, `entropy::fill_uninit` and `KeyPair::generate`.
The new fixtures fail on the old guard (red) and pass on the new guard (green).

The remaining reads moved to the injected effects:

- The authentication services use `EntropySource` for the session key, PKCE,
  state, nonce, TOTP secret, backup codes, device codes and ToS codes.
- `IdpConfig::new`, `TOTPSecret::generate`, `BackupCodeSet::generate` and the
  OAuth client take a `Ctx` or an `EntropySource`.
- The keychain crypto helpers take a `Ctx` for UUIDs, salts and keys.
- The HTTP request ID and the WebSocket handshake key use `EntropySource`.
- `foundation_compact::uuid::new_v4` is removed; callers use
  `UuidV4::from_entropy`.
- The ACME certificate key is a P-256 key from `EntropySource`, loaded into
  `rcgen` as PKCS#8 PEM.

## Every host installs the effect bundle (#2061, 2026-12-12)

`Ctx::host`, `Ctx::try_host`, `Ctx::fixed`, `Ctx::with_seed`,
`Ctx::with_empty_map`, `Ctx::rebase` and `Ctx::with_clock` install an `Env`
with the entropy and ID sources. `Env::timer` is optional, so the bare bundle
has no timer. `foundation_context::env` owns the builders and the ready-made
constructors. `foundation_core::env::host` passes the real timer and selects
the backend for the target: the operating system on native, and `WebCrypto` on
wasm. The native and wasm host entry points in the keychain, agent RPC, HTTP,
native API, connect RPC, installer and deployment tools call that constructor.
A bare `Ctx::fixed` now makes the wasm session manager create a session with no
host setup.

### One host constructor (#2073 review, 2026-12-12)

The owner asked for one central module that owns the effect environment. The
builders and the installation logic now live in `foundation_context::env`.
`foundation_core::env` supplies `ValtronTimer` and keeps the simple API:
`host`, `try_host`, `simulated_ctx`, `system`, `wasm`, `simulated` and
`install`. Every host entry point calls `foundation_core::env::host()` or
`foundation_core::env::try_host()`. A caller that builds a custom bundle keeps
the two-step form with `install`. The `foundation_tasks` runner test, the
`foundation_ui_native` task sleep and the `ui_todo` countdown service now
unwrap the optional Env timer. The host builders install through one helper.

## Backlog fixes landed (#2082, #2071, #2066, 2026-12-12)

- `foundation_ai`: the Workers AI binding input helper is an associated
  function. Strict Clippy with `-D clippy::unused_self` passes.
- `foundation_auth`: the Turso gates require a native target. The
  `wasm-bindgen-session` feature builds for `wasm32-unknown-unknown`, and
  `ci/packages.toml` adds a wasm run for it.
- `foundation_netio`: the chunked trailer parser keeps later trailer fields
  after a stray blank line. It does not consume the next response. A regression
  test covers the case. The full `foundation_netio_tests` target passes.


## December 12 Cloud KMS method names

Feature 03 now names the Cloud KMS methods that the gRPC adapter calls.
The implemented method names match the vendored protocol.
[Issue #1119](https://github.com/ewe-studios/ewe_platform/issues/1119).


## Temporary restoration of the deliberately removed demo

The owner confirms the prior removal was deliberate and authorizes a temporary restore for testing.
The WebAssembly build passes after the demo uses the context's fallible timer accessor.
The temporary app binds the surviving image digest to the new Durable Object namespace.
Deployment `0db1b355-342e-49da-8455-0065240303b5` serves Worker version `58cfac7b-98e8-442f-8f4e-2d6fb35a6814`.
The homepage and probe answer 200. The sandbox command, file round-trip, and Workers AI turn pass.
The sandbox stops and leaves an empty list.
The Worker and temporary app are removed. Provider readback confirms both are absent.
The old container application stays separate. The public probe then returns the expected status 404.
[Demo build issue](https://github.com/ewe-studios/ewe_platform/issues/2125)


## Bound Cloudflare demo control replies

The demo reads only the configured diagnostic prefix from an error response.
Local Workerd reproduces the old wait and verifies that the fixed request completes.
A small successful JSON response still decodes. A successful response over the limit gives an error.
[Control response issue](https://github.com/ewe-studios/ewe_platform/issues/1647)


## Use the selected demo name for Wrangler deployment

The deploy task uses the selected name for the Worker, container, and public agent address.
The default, named, and failed-deploy checks pass with a Wrangler stub.
The deploy and the secret setup use the same configuration. The temporary file is removed afterward.
[Demo name issue](https://github.com/ewe-studios/ewe_platform/issues/1266)

### Manual key service command review

The live GitHub workflow enables both Key Management Service (KMS) provider features.
The manual command has a different resource lifecycle and test count.
Issue #2133 records the difference. Choose one provisioning owner before changing teardown in #1114 or #1483.
This check used source review and made no live provider calls.

[#2133](https://github.com/ewe-studios/ewe_platform/issues/2133)

### Two local key service instances

The Google Cloud Key Management Service (KMS) test provider gives unused localgcp listeners ephemeral ports.
On Apple Silicon, the localgcp 0.6.0 provider test created keys in two running emulators.
It stopped the first instance and confirmed the second still answered. Then it stopped the second instance.
No live provider was used.

[#1487](https://github.com/ewe-studios/ewe_platform/issues/1487)

### Upstream emulator limitation

The localgcp 0.6.0 release and upstream main still have the behavior reported in #1117.
The existing wrong-key regression remains in the Google Cloud Key Management Service (KMS) backend tests.
The test verifies the application's envelope integrity check. Cloud service refusal is a separate requirement.
No matching upstream issue was found. This repository's issue remains open.

[#1117](https://github.com/ewe-studios/ewe_platform/issues/1117) · [Upstream release](https://github.com/slokam-ai/localgcp/releases/tag/v0.6.0)

The existing Google Cloud Key Management Service backend regression passes on Apple Silicon with localgcp 0.6.0.
The output identifies the application's authenticated encryption check as the rejection point.
The emulator stops at test completion.

[#1117](https://github.com/ewe-studios/ewe_platform/issues/1117)

A direct remote procedure call on Apple Silicon confirms the localgcp 0.6.0 limitation.
The right key returns the original message when the caller changes the authenticated data.
The wrong key returns different bytes with a successful status.
The existing envelope test still rejects the wrong-key result. The test stops the emulator.

### AgentRPC standalone lockfiles

The Plan check stops on the browser workspace lockfile after the QR code dependency becomes conditional.
Cargo removes the same unused package from the browser and simulation lockfiles.
Locked metadata passes for both standalone manifests.
The full Plan check reaches a separate stale lockfile in the native file adapter integration.

[#2155](https://github.com/ewe-studios/ewe_platform/issues/2155)

### Unary call cancellation

The unary client polls its linked caller cancellation signal during both HTTP methods.
Apple Silicon passes 37 client, deadline, and server cancellation tests.
The focused test also checks that cancellation closes the response pipe.

[#1564](https://github.com/ewe-studios/ewe_platform/issues/1564)

### Shared live key service test lifecycle

The manual command and hosted workflow use the same Key Management Service (KMS) test selector.
The selector lists each exact test before it permits any live test to start.
It rejects missing credentials, a missing test, and a skipped test with distinct results.
The five Apple Silicon selector tests pass with a fake Cargo executable.
Five checks of the hosted credential gate pass with fake values.
The three no-op lifecycle tests pass with both provider features.
Both provider test names are listed. Both test bodies skip with an empty environment.
No live provider verification runs in this check.

[#1483](https://github.com/ewe-studios/ewe_platform/issues/1483) · [#2133](https://github.com/ewe-studios/ewe_platform/issues/2133)

### Local emulator key service compatibility

The Apple Silicon envelope regression passes against the pinned localgcp 0.6.0 emulator.
The envelope rejects the wrong key, and cleanup closes the emulator listener.
The upstream release and main revision still have the reported behavior.
The draft report stays in the workbench. The issue stays open.

[Issue 1117](https://github.com/ewe-studios/ewe_platform/issues/1117) · [Draft report](../../.workbenches/sandbox-agent-closure/tasks/06-release-and-safety/localgcp-kms-compatibility.md)

### Google Cloud test teardown

The shared selector removes the old cloud command that lists versions during teardown.
The typed provider checks only the key versions that the test owns.
Three locked Apple Silicon tests pass with fake provider responses.
The legacy issue stays open until master contains the shared selector.
The two recovery issues track separate verified gaps.

[#1114](https://github.com/ewe-studios/ewe_platform/issues/1114) · [#2278](https://github.com/ewe-studios/ewe_platform/issues/2278) · [#2279](https://github.com/ewe-studios/ewe_platform/issues/2279)

### Amazon Web Services key cleanup

Cleanup attempts both recorded Amazon Web Services (AWS) keys.
A later cleanup skips each confirmed deletion and keeps each unfinished record.
Five locked Apple Silicon tests pass against a fake provider.
The checks cover replay, exact invalid-state errors, malformed errors, and rejected ownership records.
The generated messages match the pinned model. The generator rejects a changed source file.

[#2279](https://github.com/ewe-studios/ewe_platform/issues/2279) · [#2281](https://github.com/ewe-studios/ewe_platform/issues/2281)

### Retain live key cleanup state

Live tests create provider state files with owner-only access before provisioning.
On Unix, the state directory also uses mode 0700.
Cleanup still runs once. Failure keeps the original state file and the original error.
Six locked Apple Silicon tests pass with fake resources.
The tests cover a dropped future and a failed write.
The retained record reopens through the owner-only file helper.
The 35 file store tests and the WebAssembly compile check also pass.

[#2278](https://github.com/ewe-studios/ewe_platform/issues/2278) · [#2281](https://github.com/ewe-studios/ewe_platform/issues/2281)

### AWS partial test deployment rollback

The Amazon Web Services (AWS) provider reserves state before provisioning.
It saves each known key before it starts another request.
Rollback reports the provisioning error and any cleanup failure.
Eleven locked Apple Silicon fake tests pass. They include existing records, invalid partial state, and failed writes.
The test does not contact AWS or start the emulator.

[Issue 2281](https://github.com/ewe-studios/ewe_platform/issues/2281)

### Native key service credential selection

The native host resolves the AWS and Google Cloud credential sources.
It also resolves the AWS endpoint override after the explicit endpoint choice.
The backend requires supplied credentials or an explicit metadata source.
Four locked transport fakes and 12 native key-selection tests pass on Apple Silicon.
The tests use fake credentials and send no requests to a live service.

[Issue 1484](https://github.com/ewe-studios/ewe_platform/issues/1484)

### Secure Google Cloud key service transport

The native client takes its secure origin from the injected HTTP/2 endpoint.
The client requires a host-resolved token. It restricts cleartext to loopback.
On Apple Silicon, all six focused transport tests pass with the locked build.
Five local key service tests pass with the same locked build.
The secure tests use a dummy token and a local certificate.
The pinned emulator regression also passes and stops the service.
The gated live provider proof remains separate.

[Issue 1122](https://github.com/ewe-studios/ewe_platform/issues/1122)

### Feature 15, dependency audit, 14 December 2026

[Task 06](../../.workbenches/sandbox-agent-closure/tasks/06-release-and-safety/dependency-audit.md) verifies both product locks on the audit branch.
Locked metadata passes. The workspace retains 27 vulnerability reports. The linked operator retains two.
Keep #447 open pending compatible fixes and a successful Dependabot run.

The follow-up for feature 15 confirms the #2317 dependency paths on both Linux operator targets.
The dependency upgrade needs review because the public signing-key variants expose dependency types.

The direct P-256 update passes the macOS build check and both Linux operator tree checks.
The JSON Web Token (JWT) signing-key dependency remains on 0.12.

The keychain dependency update passes the four macOS provisioning tests.
The older curve family remains only through the JWT signing-key dependency in both audited graphs.

On Apple Silicon with macOS 27.2.1, all six focused lifecycle tests pass.
The locked, offline run uses unmodified [master ff0e58a2](https://github.com/ewe-studios/ewe_platform/commit/ff0e58a2bf2517a25d55b1ba5ebed52f6e0ee868).
The tests use fake resources and check retained state after failure or cancellation.
They also check that cleanup runs once and preserves the original failure.
[#2278](https://github.com/ewe-studios/ewe_platform/issues/2278) stays open for the recovery command.

## Master proof for Amazon Web Services key cleanup

All eleven fake Key Management Service tests pass on Apple Silicon with macOS 27.2.1.
The locked, offline run uses unmodified [master ff0e58a2](https://github.com/ewe-studios/ewe_platform/commit/ff0e58a2bf2517a25d55b1ba5ebed52f6e0ee868).
The tests check both owned keys, replay after partial cleanup, and rejection of invalid ownership.
They also check failed record writes, uncertain creation, and rollback that keeps known keys.
The pinned provider model check passes. No live requests or emulator startup occur.
GitHub closes [#2279](https://github.com/ewe-studios/ewe_platform/issues/2279) and [#2281](https://github.com/ewe-studios/ewe_platform/issues/2281).

## Master proof for live key test selection

The manual and hosted commands use the same provider test selection.
The obsolete shell runner and mise task are absent.
Five selector tests and six fake lifecycle tests pass on Apple Silicon with macOS 27.2.1.
The locked, offline runs use unmodified [master ff0e58a2](https://github.com/ewe-studios/ewe_platform/commit/ff0e58a2bf2517a25d55b1ba5ebed52f6e0ee868).
The checks cover independent selection, preflight before provisioning, skipped proof, and one cleanup per test.
They use fake credentials and resources.
GitHub closes [#1483](https://github.com/ewe-studios/ewe_platform/issues/1483) and [#2133](https://github.com/ewe-studios/ewe_platform/issues/2133).

### Nested sandbox lock verification, 15 December 2026

The #2317 P-256 update changes six nested sandbox and agent lockfiles.
The refreshed graphs pass locked, offline Cargo metadata checks.
The checks cover the workspace, linked Firecracker host, sandbox Worker, sandbox demo, AgentRPC loop, wasm integration, AgentRPC example, AgentRPC DST, login example, and tooling example.
The sandbox Worker now resolves P-256 0.14.0 from the workspace source.
The JWT dependency still retains the older curve family. Keep #2317 open.

The Cloud Provider and AgentRPC web example locks also needed the P-256 update.
Their locked offline metadata checks now pass with the other non-UI nested locks.
The full repository gate still stops at the stale UI Component Explorer lock.
The owner excluded UI paths, so that lock remains unchanged and blocks the full gate.

## Feature acceptance on 15 December 2026

The implementation baseline is [master ff0e58a2](https://github.com/ewe-studios/ewe_platform/commit/ff0e58a2bf2517a25d55b1ba5ebed52f6e0ee868).
Each row identifies its proof or remaining acceptance.

| Feature | Evidence and remaining work |
| --- | --- |
| [00 Live proof](features/00-live-proof/feature.md) | Historical hosted proof covers the sandbox and model rows. The local Amazon Web Services (AWS) and Google Cloud key service runs pass on current master. The hosted two-owner test remains under Spec 83. |
| [01 Deterministic simulation fidelity](features/01-dst-fidelity/feature.md) | Complete. The real registry runs in the deterministic test. [#908](https://github.com/ewe-studios/ewe_platform/issues/908) and the wake follow-up [#1475](https://github.com/ewe-studios/ewe_platform/issues/1475) close. |
| [02 Sandbox follow-ups](features/02-sandbox-follow-ups/feature.md) | Complete for the original set. Firecracker guest networking [#1095](https://github.com/ewe-studios/ewe_platform/issues/1095) closes. Current master passes the native sandbox, local Cloudflare and downloaded Firecracker demo jobs. |
| [03 Google Cloud key service over gRPC](features/03-gcp-kms-grpc/feature.md) | The exact-master local emulator and five secure fixtures pass. Native HTTP/2 uses a verified TLS endpoint. [#1122](https://github.com/ewe-studios/ewe_platform/issues/1122) closes for the transport fix. The historical live proof uses REST. The live Google Cloud gRPC test remains [#2362](https://github.com/ewe-studios/ewe_platform/issues/2362). |
| [04 Live cloud resources](features/04-live-cloud-resources/feature.md) | Historical proof creates and destroys the cloud keys. It passes all four live checks in [#1103](https://github.com/ewe-studios/ewe_platform/pull/1103). |
| [05 ConnectRPC authentication layering](features/05-connectrpc-auth-layering/feature.md) | Complete. The adapter breaks the dependency cycle and preserves minimal WebAssembly transport. [#1107](https://github.com/ewe-studios/ewe_platform/issues/1107) and [#756](https://github.com/ewe-studios/ewe_platform/issues/756) close. |
| [06 Cloudflare demo](features/06-cloudflare-demo/feature.md) | Original scope and the container model extension pass. The temporary restore passes command, file and Workers AI checks. The temporary deployment is removed. The permanent demo and monitor are retired under [#1482](https://github.com/ewe-studios/ewe_platform/issues/1482). |
| [07 Google Cloud Run demo](features/07-gcp-cloudrun-demo/feature.md) | Local and historical hosted proof pass. Two private services return distinct authenticated streams. Both services and temporary resources are removed. [Integrated proof](https://github.com/ewe-studios/ewe_platform/actions/runs/48123372014). |
| [08 AgentRPC rename and layering](features/08-ai-agentrpc-rename-and-layering/feature.md) | The renamed native binary serves its manifest, and the Worker hosts the model layer. The sandbox manifest contains no AgentRPC model dependency. The model stream and migration receipts are above. |
| [09 Registrar supervision](features/09-registrar-supervision/feature.md) | Integration verifies manifest version 2, liveness restart, and reverse-order stop. The Linux test reaps a process that ignores the first stop signal. [Package proof](https://github.com/ewe-studios/ewe_platform/actions/runs/48018919266/job/147314807793). |
| [10 Host boundary record writes](features/10-host-boundary-record-writes/feature.md) | Complete. The host owns record writes and task spawning. The Worker local dispatch and restart receipts verify the exercised paths. |
| [11 Landing checks](features/11-green-the-landing/feature.md) | Strict sandbox and native deployment lint issues [#1933](https://github.com/ewe-studios/ewe_platform/issues/1933) and [#1953](https://github.com/ewe-studios/ewe_platform/issues/1953) close. The current shared Plan needs external issue [#2318](https://github.com/ewe-studios/ewe_platform/issues/2318). Host Specs owns aggregate verification. |
| [12 Test and runner hygiene](features/12-test-and-runner-hygiene/feature.md) | [#1981](https://github.com/ewe-studios/ewe_platform/pull/1981) bounds the matrix. [#1919](https://github.com/ewe-studios/ewe_platform/issues/1919) and [#1980](https://github.com/ewe-studios/ewe_platform/issues/1980) close. The current aggregate Plan remains the delivery gate. |
| [13 Live key service tests](features/13-live-kms-tests/feature.md) | Master passes local hosted and fake lifecycle tests. [#1483](https://github.com/ewe-studios/ewe_platform/issues/1483), [#2133](https://github.com/ewe-studios/ewe_platform/issues/2133), [#2279](https://github.com/ewe-studios/ewe_platform/issues/2279), and [#2281](https://github.com/ewe-studios/ewe_platform/issues/2281) close. [#2278](https://github.com/ewe-studios/ewe_platform/issues/2278) needs the recovery command. The emulator defect [#1117](https://github.com/ewe-studios/ewe_platform/issues/1117) stays open. |
| [14 Secure native HTTP/2 client](features/14-tls-h2-client/feature.md) | Implemented. Certificate, name, authority and negotiation checks cover the direct secure client. All 20 native streaming tests pass on master. The numeric IPv4 and IPv6 authority cases close [#1577](https://github.com/ewe-studios/ewe_platform/issues/1577). |
| [15 High issues](features/15-open-high-issues/feature.md) | The entropy audit [#453](https://github.com/ewe-studios/ewe_platform/issues/453) closes. The dependency resolver constraint [#447](https://github.com/ewe-studios/ewe_platform/issues/447) remains open. |
| [16 Two-agent kernel demo](features/16-two-agent-kernel-demo/feature.md) | Verified for the four driver and processor combinations recorded in the feature. The master Firecracker demo job passes. [Current master run](https://github.com/ewe-studios/ewe_platform/actions/runs/49325908318). |
| [17 Release and public guide](features/17-release-and-pages/feature.md) | The recorded public version 0.0.8 guide passes the link crawl and its installer sample has a separate boot receipt. Version 0.0.9 is public. Draft version 0.0.10 signing and full version 6 catalog acceptance remain [#2076](https://github.com/ewe-studios/ewe_platform/issues/2076) and [#2102](https://github.com/ewe-studios/ewe_platform/issues/2102). |

[Current master Google Cloud key service tests](https://github.com/ewe-studios/ewe_platform/actions/runs/49325908069) · [Current master Amazon key service tests](https://github.com/ewe-studios/ewe_platform/actions/runs/49325907907) · [Current master Plan job](https://github.com/ewe-studios/ewe_platform/actions/runs/49325907976/job/151781532334)

### Google Cloud test ownership

[#2363](https://github.com/ewe-studios/ewe_platform/issues/2363) tracks a failed first ownership save followed by failed cleanup.
The original provider returned both failures. The [repair](#google-cloud-ownership-recovery-on-16-december-2026) retains confirmed versions without a search.

### Exact-master model and sandbox boundary

The locked native tests start one agent from the manifest and report its configured model.
The normal sandbox operator dependency graph contains no AgentRPC or model crate.
This verifies the local layering boundary on [master ff0e58a2](https://github.com/ewe-studios/ewe_platform/commit/ff0e58a2bf2517a25d55b1ba5ebed52f6e0ee868).

### Master credential selection and Google Cloud teardown

On Apple Silicon with macOS 27.2.1, four backend credential tests and 12 native key selection tests pass.
The locked, offline runs use [master ff0e58a2](https://github.com/ewe-studios/ewe_platform/commit/ff0e58a2bf2517a25d55b1ba5ebed52f6e0ee868).
They distinguish configured host input, absent input and explicit metadata authorization.
[#1484](https://github.com/ewe-studios/ewe_platform/issues/1484) closes.

Master passes three fake Google Cloud teardown tests.
They check both versions, interrupted creation and safe replay.
[Pull request #2268](https://github.com/ewe-studios/ewe_platform/pull/2268) removes the former command-line teardown path.
Task 06 decision 31 applies, and [#1114](https://github.com/ewe-studios/ewe_platform/issues/1114) closes as obsolete.
The [first-save repair](#google-cloud-ownership-recovery-on-16-december-2026) covers #2363 separately.

## Feature 11 Linux strict checks on 15 December 2026

[Feature 11](features/11-green-the-landing/feature.md#strict-linux-package-checks-on-15-december-2026) records the exact profiles.
Dark Tower Linux AMD64 passes the installer profile with Docker tests at master `ff0e58a2b`.
GitHub closes [#1588](https://github.com/ewe-studios/ewe_platform/issues/1588) as completed.

The #1581 topic passes all seven affected sandbox profiles at integration base `295b5806f`.
The repairs preserve the process checks, snapshot stream, image fixtures, and accepted creation tests.
Keep [#1581](https://github.com/ewe-studios/ewe_platform/issues/1581) open until exact master verification.
The repository Plan still has a separate component explorer lockfile failure under #2318.

The focused Dark Tower test run passes 16 tests. It covers accepted creation and owner isolation,
snapshot file ownership and contents, process recovery, and image commands.
The log has SHA-256 digest `79c2120147b138b921e296495affb1a30054f85f8e038c1ee7b58b51e0660328`.

## Feature 11 Apple Silicon strict profiles on 15 December 2026

The exact-master CLI profile passes with `--no-deps` at `ff0e58a2bf2517a25d55b1ba5ebed52f6e0ee868`.
The exact-master installer profile reports eight sandbox lints with `--no-deps`.
The topic based on `a70b45355` fixes those lints and passes both full Apple Silicon profiles.
The private libkrun dependency smoke test passes 1/1 on macOS.

Dark Tower x86_64 also passes the private libkrun dependency regression 1/1.
Its seven-file source patch has SHA-256 digest
`b8b97775211b00735f2dbb13a2c8cdc8a2ee0f36305e2da31a3a8f19ea44f5db`.
The Linux run uses the locked `libkrun-runner` feature.
Keep #2132 open until the topic reaches master and exact-master profiles pass.

## Feature 17 release preset verification on 15 December 2026

The Docker index check compares each release architecture with its producer image digest.
The regression test rejects an index with a valid Arm64 label and the wrong digest.
On Apple Silicon with macOS 27.2.1, all 13 focused Python tests pass with simulated release inputs.
The hosted installation and publication checks for [#2076](https://github.com/ewe-studios/ewe_platform/issues/2076) remain open.

### Installed agent request for feature 17

[Commit a66038d4b](https://github.com/ewe-studios/ewe_platform/commit/a66038d4b) fixes the Docker digest mismatch on the integration branch.
All 15 release checks pass on Apple Silicon at master revision `c62768359`.
The [index tests](https://github.com/ewe-studios/ewe_platform/blob/c62768359/ci/test_sandbox_preset_handoff.py#L70-L126) check both producer digests.
These results close [#2500](https://github.com/ewe-studios/ewe_platform/issues/2500).

The release proof now requires a capabilities reply from the installed AMD64 Firecracker agent preset.
Both native producers use the same request to check their source containers before they export the disks.
On Apple Silicon with macOS 27.2.1, the request passes against the native Agent Remote Procedure Call (RPC) executable.
All 15 focused Python tests pass, including rejection of a wrong model and an unsuccessful reply.
Workflow and shell syntax checks pass. The same-revision version 6 catalog and preset disk are absent locally.
Keep [#2076](https://github.com/ewe-studios/ewe_platform/issues/2076) open until the Linux release candidate passes the full installation and guest check.

## Candidate check on 16 December 2026

All 36 draft files match [build 49214751101](https://github.com/ewe-studios/ewe_platform/actions/runs/49214751101) at revision `a69e6e61e`.
The two additional files contain the version 3 catalog and its checksum.
The staging command rejects the set before signing because it requires version 6.
[Build 49610334179](https://github.com/ewe-studios/ewe_platform/actions/runs/49610334179) requests new packages at revision `4ccd0f2fd`.
This manual check leaves the draft unchanged. [Issue 2076](https://github.com/ewe-studios/ewe_platform/issues/2076) stays open.

## Dependency and build checks on 16 December 2026

Both the workspace and the linked Firecracker lock use only `crypto-bigint` 0.7.12.
The Mac verifies tokens from earlier signing keys and current tokens from the same keys.
All nine release signing tests pass. These results close [issue 2317](https://github.com/ewe-studios/ewe_platform/issues/2317).
[Issue 447](https://github.com/ewe-studios/ewe_platform/issues/447) remains open for the wider dependency review.

The local plan selects 162 Linux packages, 161 macOS packages and 134 Windows packages.
These counts describe planned jobs. They do not report test results.
The owner approves a separate private Docker Hub repository.
The [replacement build](https://github.com/ewe-studios/ewe_platform/actions/runs/49611141049) supersedes the cancelled build at the same revision.
It selects `docker.io/ewestudios/agent-rpc-preset` after a private repository check.

## Private Linux image on 16 December 2026

The Dark Tower build uses revision `4ccd0f2fd640090bdf74ce93046aa4f9230b53d5` and Ubuntu 24.04.
The startup check returns the expected model. Docker Hub confirms the Linux x86-64 manifest.
The tag is `docker.io/ewestudios/agent-rpc-preset:preset-4ccd0f2fd640-local-og2cncgo-x86_64`.
The digest is `sha256:0439355a246884e71a9927223551d4252657c2f52310457152bfcc63c10f6de2`.
The private image does not replace the release catalog.

The Mac passes the strict Clippy test check for [issue 2530](https://github.com/ewe-studios/ewe_platform/issues/2530).
The test expects zero database calls when the client cannot start.

## Provider test compilation on 16 December 2026

The Mac checks the provider test with the `external-service-tests` feature. Clippy finishes with warnings.
The test imports the model trait that supplies the generation method.
This check covers [issue 2531](https://github.com/ewe-studios/ewe_platform/issues/2531) without a live model request.
The aggregate lock check passes all 46 declared manifests. No lock changes result from the check.

## Windows image check on 16 December 2026

Git preserves the original line endings for two image manifests.
The pinned class test passes on Windows with automatic line conversion enabled.
Both digest checks remain unchanged. [Issue 2533](https://github.com/ewe-studios/ewe_platform/issues/2533) records the failure.

## Private multi-platform image on 16 December 2026

The Linux x86-64 and Arm64 builds use the same master revision `4ccd0f2fd640090bdf74ce93046aa4f9230b53d5`.
Both images pass the Ubuntu 24.04 startup and model checks.
Docker Hub confirms exactly two platforms for `docker.io/ewestudios/agent-rpc-preset:preset-4ccd0f2fd640-local-og2cncgo`.

| Image | Digest |
| --- | --- |
| Index | `sha256:43589ac650cb7ea4b4e915e141228a36cb57595a874dad3a4ac4bef655cbb463` |
| Linux x86-64 | `sha256:0439355a246884e71a9927223551d4252657c2f52310457152bfcc63c10f6de2` |
| Linux Arm64 | `sha256:b0ed3df5d32aa33d1febc19eaeefd3f944635a72726ba970c4a978d987df6869` |

The private image remains separate from the draft at `a69e6e61e`.
The release still needs the version 6 catalog and the protected Cloudflare upload from one release run.

## Durable storage check on 16 December 2026

[Issue 2543](https://github.com/ewe-studios/ewe_platform/issues/2543) tracks the obsolete object body call.
The block reader now streams the selected range through the database adapter.
The locked WebAssembly check passes. No lock file changes.
The first local Worker build exceeds the readiness deadline. The completed build passes the Wrangler check in 13.12 seconds.
The check covers conditional writes, repeated writes, exact ranges, missing objects, short ranges and database readback.

## Worker readiness on 16 December 2026

The durable storage check builds the locked Worker before measuring readiness.
The local Worker test passes in 24.46 seconds after this step. The shell syntax check passes.
[Issue 2548](https://github.com/ewe-studios/ewe_platform/issues/2548) records the initial timeout.

## Native Google Cloud test selection on 16 December 2026

The [native provider test](features/03-gcp-kms-grpc/feature.md#native-live-provider-check) builds on Apple Silicon.
One offline test passes. The default run ignores the live test.
Running the ignored test without the explicit selector reports a skip before it reads credentials.
[Issue 2362](https://github.com/ewe-studios/ewe_platform/issues/2362) needs a billed run and verification of both key versions.

## Dependency audit on 16 December 2026

The five audited lock files in the pull request match master.
The [workspace update](https://github.com/ewe-studios/ewe_platform/actions/runs/48774793265) and [operator update](https://github.com/ewe-studios/ewe_platform/actions/runs/48774793081) still lack a successful replacement run.
The successful update for a separate package does not cover these changes. [Issue 447](https://github.com/ewe-studios/ewe_platform/issues/447) stays open.

## Key service cleanup recovery on 16 December 2026

The [recovery command](features/13-live-kms-tests/feature.md#retry-cleanup-after-the-test-exits) reopens the original private state for one provider.
Seven selector checks pass on macOS and Dark Tower Linux. All seven lifecycle tests pass on macOS.
The test reopens a retained record and keeps it after a simulated failure. The successful retry removes the state.
The five native transport tests pass on macOS. These tests use no billed resources.

### Separate provider builds

On macOS and Dark Tower Linux, each provider builds separately at `757baa338`.
Each build lists its own recovery test and passes the offline replay test.
The Linux compiler cache reports 459 hits, 402 misses and no errors.
The tests contact no live provider. The worker removes the disposable Linux source after checking for active users.

## Feature 08 name verification on 16 December 2026

[Issue 2571](https://github.com/ewe-studios/ewe_platform/issues/2571) restores scenario B6 from [the original plan](https://github.com/ewe-studios/ewe_platform/commit/3c06ed0fe).
The workspace uses `foundation_ai_agentrpc` and `foundation_ai_agentrpc_dst`.
The only agent server binary is `ai_agentrpc`. Seven lock files contain the current names.
The scan at `49f34f49b` finds no obsolete crate path, package entry or binary source.
No executable test changes for this correction.

## Build checks on 16 December 2026

The pinned Rust formatter passes both package checks for [#2273](https://github.com/ewe-studios/ewe_platform/issues/2273) and [#2283](https://github.com/ewe-studios/ewe_platform/issues/2283).
The change wraps one method chain and sorts imports. The original eight reported files already pass.
The [Windows diagnosis](https://github.com/ewe-studios/ewe_platform/actions/runs/49186095056/job/151314268462) matches 11 tests and passes the attempt for #2274.
The [merged pool fix](https://github.com/ewe-studios/ewe_platform/commit/1b5ba1e85) passes strict Clippy with `address-reporter-service` on macOS for #2443.
[Issue 1598](https://github.com/ewe-studios/ewe_platform/issues/1598) closes after the linked Firecracker release.
The [host checks](../completed/99-vendored-firecracker-host/progress.md) include both processor types, process cleanup, guest isolation and measured package sizes.

## Published preset closure on 16 December 2026

[Issue 2076](https://github.com/ewe-studios/ewe_platform/issues/2076) closes after [public installation and signature verification](../completed/77-foundation-platform-sandbox/progress.md#published-version-0010-on-16-december-2026).
The public catalog uses version 6. Both the installed Firecracker and libkrun guests answer the local capabilities request.

[Issue 2138](https://github.com/ewe-studios/ewe_platform/issues/2138) closes on master `8c1d9cbe6`.
The isolated Windows GNU build excludes the reactor. Native Windows passes all 31 filesystem tests.
Dark Tower Linux passes 12 polling tests. The polling profile restores the reactor and the ring input and output feature remains available.

## Dependency updater on 16 December 2026

The [workspace job](https://github.com/ewe-studios/ewe_platform/actions/runs/48774793265/job/149947789434) and the [operator job](https://github.com/ewe-studios/ewe_platform/actions/runs/48774793081/job/149947789209) have separate failures.
The current workspace still has the Deno and libSQL constraints in [feature 15](features/15-open-high-issues/feature.md#remaining-dependency-verification).
The operator job cannot fetch the generated Firecracker manifest. [Issue 2577](https://github.com/ewe-studios/ewe_platform/issues/2577) tracks this failure.
Both release builds use the verified prepared sources. The dependency updater needs those sources before resolution.

## Reactor formatting on 16 December 2026

The macOS check for #2286 passes with `cargo +nightly-2026-09-20 fmt --check -p foundation_reactor`.
The change removes one comma and orders two imports. All test expectations stay the same.

## Provider fixture on 16 December 2026

Issue #2294 closes. The fixture in `673cf2719` matches master.
On macOS, Rust 1.98.0 passes `provider_error_is_typed` alone and all six tests in `sandbox_provider_tests`.
The original assertion still requires `UnsupportedRootFs`.

## Signed installation guide on 16 December 2026

The [operator guide](../../docs/sandbox.md) specifies the release tag and separate guest executable for #2580.
Both command names report `agent_sandbox 0.0.10` after a clean download on macOS with OpenSSL 3.5.9.
All six replacement links resolve on the public site and the candidate. The four section targets exist.
The [website candidate](features/17-release-and-pages/feature.md#version-0010-candidate-on-16-december-2026) still needs publication and a hosted guest check.

## Registry package verification on 16 December 2026

The workspace, linked operator and Worker release locks use Serde 1.0.230 on master, the release tag and `c0d9b7abc`.
On macOS, Cargo 1.98.1 verifies the registry package without a withdrawn Serde warning.

```sh
cargo +stable publish --dry-run --locked -p foundation_deployment_aws
```

The dry run stops before upload. The published `foundation_db` 0.0.15 package contains `store_typed_if_absent`.
All 12 key management tests pass, including reservation and rollback.
Issues #2292 and #2293 close. [Issue 2581](https://github.com/ewe-studios/ewe_platform/issues/2581) tracks 28 separate nested lockfiles.

## Public website on 16 December 2026

The [published site](features/17-release-and-pages/feature.md#public-site-on-16-december-2026) passes the live installation on macOS.
The first Linux check stops before Firecracker startup. The [second run](https://github.com/ewe-studios/ewe-sandbox/actions/runs/49704645862) checks the corrected paths for #2583.

## Registry consumers on 16 December 2026

The [package records](../../.workbenches/sandbox-agent-closure/workers/agent_specs/progress.md) and registry archive checks confirm the Context, Tasks and filesystem releases.
Issues #2296, #2297 and #2299 close. The discovery check keeps both dependency roles.
The generator and client use Prost 0.14. Issue #2300 closes.
Stable Cargo verifies the authentication adapter 0.0.3 against registry dependencies on macOS.
The build uses `foundation_connectrpc` 0.0.20, `foundation_http` 0.0.20, `foundation_auth` 0.0.20 and `foundation_db` 0.0.15.
Issues #2302, #2303, #2306 and #2308 close.
The earlier release test records cover readiness, authentication and storage. This check builds the archive without uploading it.

## Cloudflare deployment archive on 16 December 2026

[Issue 2584](https://github.com/ewe-studios/ewe_platform/issues/2584) tracks six missing imports when Cargo disables default features.
The native helpers now require the generated zones or Workers features that they use.
All 63 zones tests pass on macOS. Stable Cargo verifies the 38 archive files with default features off and local changes allowed.
No generated source or test expectations change.

The default build resolves all 44 client packages. The published Workers client still requires server fields during creation.
[Issue 2586](https://github.com/ewe-studios/ewe_platform/issues/2586) blocks the default registry check for #2301.

## Transport archive checks on 16 December 2026

Stable Cargo verifies the WireGuard 0.0.12 archive against Reactor 0.0.8 and Native APIs 0.0.19 on macOS.
The dry run uploads nothing. Issue #2298 closes.
All 44 Cloudflare clients compile against the published transport dependencies.
The [earlier body stream and client checks](../../.workbenches/sandbox-agent-closure/workers/agent_specs/progress.md) cover the common helper and generated clients.
Issues #2304 and #2307 close. The Worker creation request mismatch in #2586 still blocks the deployment archive.

## Public Linux sample on 16 December 2026

[Run 49704645862](https://github.com/ewe-studios/ewe-sandbox/actions/runs/49704645862) verifies the released guest and kernel.
Firecracker returns `Hello from the sandbox.`
The signed version 0.0.10 installation passes on Linux. Website change 2 still awaits merge.

## Two-agent Firecracker check on 16 December 2026

Dark Tower builds the linked operator and separate guest program from the preview source.
The jailed build adds all five files and exports a 384 mebibyte disk.
The check reuses a verified Linux 6.1.155 kernel.
Both Firecracker agents stream two text events each. The second agent answers again after the first stops.
Both run directories disappear. The disk checksum stays the same.
The hosted two-agent check for #1686 remains open.

[Agent guest guide](../../backends/foundation_sandbox/docs/guides/local/how-to-run-guests-with-a-selected-kernel.md#start-an-agent-guest) · [Issue 2585](https://github.com/ewe-studios/ewe_platform/issues/2585)

## Linux libkrun and stable Cargo on 16 December 2026

Dark Tower verifies the same guest disk on Fedora 44 with libkrun 1.19.8 and Linux 6.12.62.
Both agents stream their own replies. The second responds after the first stops.
Both run directories disappear. The original disk checksum stays unchanged.
The hosted job now installs the pinned protocol compiler without the nightly Cargo environment.
The hosted kernel builds still need verification.

[Agent guest guide](../../backends/foundation_sandbox/docs/guides/local/how-to-run-guests-with-a-selected-kernel.md#start-an-agent-guest) · [Issue 2587](https://github.com/ewe-studios/ewe_platform/issues/2587)

## Catalog registry on 16 December 2026

[Issue 2311](https://github.com/ewe-studios/ewe_platform/issues/2311) closes.
Each downloaded catalog archive matches the checksum in the public registry index.
All five tracked lockfiles select 0.2.0.

| Version | Registry state | Version 4 flat presets |
| --- | --- | --- |
| 0.1.0 | Available | The original fixture requires migration to version 6. |
| 0.1.1 | Withdrawn from new selections | The reader rejects the old shape. |
| 0.2.0 | Available | The strict reader rejects both old shapes. |

An existing lockfile can retain 0.1.1. Clients that need migration can select 0.1.0 explicitly.
The [earlier fixture checks](../../.workbenches/sandbox-agent-closure/workers/agent_specs/progress.md#catalog-registry-compatibility-version) cover both behaviors.

## Cloudflare registry simulation on 16 December 2026

A private test registry supplies a candidate Workers 0.3.0 package.
Stable Cargo checks the extracted default deployment package with all 44 Cloudflare packages.
The test uses one published Types 0.1.5 package.
The creation request serializes only the name. Edit requests and responses retain the published type.
The fixture also checks the shared Access type.
No package is published. [Issue 2586](https://github.com/ewe-studios/ewe_platform/issues/2586) remains open.

## Linked operator prerequisites on 16 December 2026

The [hosted build](https://github.com/ewe-studios/ewe_platform/actions/runs/49707957120) reaches Firecracker and fails to link the system call filter library.
The two-agent job now installs the release prerequisites and checks both library forms for [issue 2591](https://github.com/ewe-studios/ewe_platform/issues/2591).
Workflow and shell checks pass. The [operator guide](../../backends/foundation_sandbox/docs/guides/local/how-to-run-guests-with-a-selected-kernel.md#start-an-agent-guest) lists the Ubuntu package. Hosted verification remains open.

## Cloudflare deployment feature checks on 16 December 2026

For [issue 2584](https://github.com/ewe-studios/ewe_platform/issues/2584), stable Cargo verifies all 38 files from clean commit `cb240e4c7` with default features disabled.
The dry run uploads nothing. Both the default and Worker-only WebAssembly builds pass.
The default native workspace tests pass all 70 cases on macOS.
These include 26 container cases, 15 plans, four product cases, 17 type checks, six Wrangler checks, one clock and one multipart test.

The negative registry fixture for [issue 2586](https://github.com/ewe-studios/ewe_platform/issues/2586) fails with the expected Rust type mismatch.
Access uses Types 0.1.5. The proposed separate Types 0.2.0 package gives its group object a different type identity.
The fixture with one Types 0.1.5 package passes. The full default archive still needs a compatible published Workers dependency.

## Published catalog consumer checks on 16 December 2026

A fresh consumer on macOS requests `^0.1.0`. Cargo selects the published 0.1.0 archive.
The original `version_four_flat_presets_migrate_to_version_six` test passes unchanged.
A second consumer pins 0.2.0. The same test fails at its migration assertion as expected.
The decoded version stays at 4 instead of changing to 6. Both archive checksums match the public index.

## Google Cloud ownership recovery on 16 December 2026

The [offline provider tests](../../backends/foundation_deployment_gcp/tests/kms/live.rs) reproduce [#2363](https://github.com/ewe-studios/ewe_platform/issues/2363) before the repair.
All seven tests pass on macOS after the repair. A failed reservation sends no request.
A failed first checkpoint and failed cleanup retain the exact version for a new client.
After a lost second reply, the provider refuses another deployment and checks only the first version.
An older record without a pending request still permits cleanup.
These tests use simulated responses. The live Google Cloud test in #2362 remains separate.

The complete suite passes on Apple Silicon macOS at [640170dce](https://github.com/ewe-studios/ewe_platform/commit/640170dce).
All eight tests run. The emulator test starts two instances on separate ports.
Stopping the first leaves the second available. Both processes exit after cleanup.
The strict package lint check passes.

```sh
cargo +stable test --locked --offline -p foundation_deployment_gcp --test kms_tests
cargo +stable clippy --locked --offline -p foundation_deployment_gcp --all-targets --no-deps -- -D warnings
```

The [hosted Google Cloud emulator job](https://github.com/ewe-studios/ewe_platform/actions/runs/49714542091/job/153142990338) passes at the same revision.
It verifies the client against the local service. It does not contact a billed project.

## Operator dependency resolution on 16 December 2026

The [clean archive check](../../.workbenches/sandbox-agent-closure/tasks/06-release-and-safety/dependency-audit.md#clean-operator-resolution-on-16-december-2026) reproduces #2577.
Both prepared Linux dependency trees resolve on macOS. The managed dependency update still needs the two source manifests.

## Package compatibility on 16 December 2026

The candidate Workers 0.3.0 and deployment 0.4.0 archives build together with published Types 0.1.5.
Twelve provider tests pass on macOS and Linux. Six generator tests pass. Release Workers before deployment for #2586.
The Worker and demo WebAssembly checks pass after replacement of two withdrawn versions.
The root audit still reports 25 vulnerabilities under #447. The linked Firecracker graph resolves on both prepared Linux targets.
A clean checkout still lacks the generated source for #2577.

## Authentication checks on 16 December 2026

The strict Linux authentication check passes for #2620. The server-test profile passes all three route tests.
The optional native profile passes two of three. The same startup failure occurs on the unmodified baseline under #2622.

## Sandbox package review on 19 December 2026

[Feature 11](features/11-green-the-landing/feature.md#package-repair-plan-for-19-december-2026) covers #2632 and #2633.
The master jobs confirm both failures. The owner approves implementation of both repairs on 19 December 2026.

## Worker feature checks on 19 December 2026

The #2632 repair applies the entry feature condition to the personal host helper.
On Apple silicon, the format check and five strict Clippy runs pass.
The runs cover default features, no features, each feature alone and both together.
The offline Worker fixture passes five cases with Wrangler 4.156.2, including separate owners in one account.
The fixture includes a local test change outside this commit. The hosted check remains open.

## Sandbox checks on 19 December 2026

The Worker passes all five automated WebAssembly build combinations and all five strict Clippy combinations for #2632.
The sandbox package passes formatting and 71 focused tests on Apple silicon for #2633.
The tests cover 35 contract cases, four creation cases, one recovery case, nine storage cases, four host storage cases and 18 workload cases.
The host storage test injects both identifier read and write failures.
The default, installer, guest with testing, and Cloudflare testing profiles pass strict Clippy.
The remaining package checks continue. Issue #2641 tracks the network clock type that blocks the default WebAssembly check.
Issue #2642 records the extra guest profile without default features on macOS.

## Network clock repair for #2641

The network stack now uses the injected clock type for polling and deadlines.
The direct WebAssembly network check passes. Ten data plane tests pass on Apple silicon.
The existing device test requires privileges and remains outside the run.

## Artifact checks for #2645

Only the control feature uses the verified cache lookup. Other builds use native files directly.
The Firecracker-only strict check and nine artifact store tests pass on macOS.
Linux runs the named kernel tests. All five sandbox WebAssembly profiles pass after the clock repair.

## Independent deployment tests for #2646

The direct provisioning tests now use a registry fixture that rejects process starts and sandbox connections.
Both tests pass with only `deployment-project-task` enabled.
The strict checks for that profile and `deploy-cloudflare-cli` pass. All 15 named profiles pass on the Mac.

## Final Mac package checks on 19 December 2026

The #2647 repair gives the image corruption test a private temporary directory without the optional image test module.
The test rejects corrupt data with only the operator feature enabled.
All 38 single-feature selections, 15 named profiles and five WebAssembly checks pass for the sandbox.
The final focused total is 83 sandbox tests. The ten native network tests run separately.
[Pull request #2644](https://github.com/ewe-studios/ewe_platform/pull/2644) carries the changes. Hosted verification remains open.

## Linux guest lint check for #2668

The [Linux package check](https://github.com/ewe-studios/ewe_platform/actions/runs/50495426874/job/155812216916) reports an unused receiver with only `guest-services`.
Both request handlers check credentials before dispatch. Only builds with `control` attach caller metadata.
The Mac passes 13 server tests, strict package Clippy and formatting. Linux verification continues.

## Cloudflare lint check for #2669

Kiri passes the Linux guest check for #2668 with the pinned compiler.
The [hosted check](https://github.com/ewe-studios/ewe_platform/actions/runs/50505886262/job/155859707489) and Kiri report two similar names in personal provisioning.
The local variable now identifies the Worker publisher. All 22 preset tests and strict Cloudflare Clippy pass on the Mac.

## Provisioning fixture for #2670

The Mac passes all 22 preset tests and strict Clippy for `deploy-cloudflare-cli` after the fixture change.
The Linux checks continue with the same provider steps and assertions.

## Final Linux package checks for #2668, #2669 and #2670

Dark Tower does not resolve from the Mac. Kiri runs the Linux x86_64 project image with the pinned Rust compiler.
The final run at `5678b4761` passes all 38 feature selections in one command.
The second run passes 13 configured profiles, two additional deployment profiles and the separate guest check.
The worker removes the temporary containers. [Pull request #2667](https://github.com/ewe-studios/ewe_platform/pull/2667) merges at `644b6e844`.

## Hosted matrix checks on 20 December 2026

The Linux sandbox audit at `644b6e844` fails `import_disconnect_keeps_complete_docker_input`.
The test looks up the `python` tag before the importer publishes it.
Pull request #2673 merges an explicit wait for that tag at `0297a5a86`.
The hosted sandbox audit at that revision is still queued.
[Failed sandbox job](https://github.com/ewe-studios/ewe_platform/actions/runs/50591506715/job/156116522326) · [Tag wait](https://github.com/ewe-studios/ewe_platform/pull/2673) · [Superseding audit](https://github.com/ewe-studios/ewe_platform/actions/runs/50637422376)

The AgentRPC package passes at `0297a5a86`. Its deterministic simulation testing package fails to compile.
The nested lock pairs `fff-notify-debouncer-full` 0.9.4 with the incompatible `notify` 9.0.0 interface.
Pull request #2712 merges `notify` 9.0.1 and removes the old helper from both locks at `89910e217`.
That revision's audit is canceled. The master audit at `cd2dbb73c` remains pending.
[AgentRPC job](https://github.com/ewe-studios/ewe_platform/actions/runs/50637422376/job/156256129193) · [Simulation job](https://github.com/ewe-studios/ewe_platform/actions/runs/50637422376/job/156256129693) · [Lock repair](https://github.com/ewe-studios/ewe_platform/pull/2712) · [Canceled audit](https://github.com/ewe-studios/ewe_platform/actions/runs/50659533755) · [Master audit](https://github.com/ewe-studios/ewe_platform/actions/runs/50663407671)

The Platform Docker run at `644b6e844` passes its container host smoke checks.
The Windows guest workflow reaches Secure Shell (SSH). Its readiness command fails when the shell rejects `$ErrorActionPreference`.
The guest run stops before package checks. Issue #2747 tracks the early shell check.
[Platform Docker run](https://github.com/ewe-studios/ewe_platform/actions/runs/50608850910) · [Windows guest job](https://github.com/ewe-studios/ewe_platform/actions/runs/50609281717/job/156164866630) · [Windows shell issue](https://github.com/ewe-studios/ewe_platform/issues/2747)

The later Sandbox E2E run at `7120a013e` passes the Firecracker and Cloudflare jobs.
The two-agent Linux AMD64 job is skipped.
[Sandbox E2E run](https://github.com/ewe-studios/ewe_platform/actions/runs/50656167262) · [Two-agent job](https://github.com/ewe-studios/ewe_platform/actions/runs/50656167262/job/156308456342)

## Shared Cloudflare acceptance on 20 December 2026

Both personal projects pass Python, JavaScript, split WebAssembly and Rust on macOS.
They use the same workload name per format and return distinct responses.
Stopping the first workload leaves the second available. Both lists and staging checks end empty.
Provider readback confirms removal of the exact test candidate scripts.

The local personal agent migration check passes on the current Worker.
The paired agent check also passes locally on Apple Silicon. It uses the generated agent client and the AgentService route.
Both owners create the same name. Their model routes return distinct text, and each stream has one successful completion.
The repeated turn includes only the first owner's earlier prompt and reply. Both owner lists are empty after teardown.
Keep existing personal project bindings intact. [Issue #2737](https://github.com/ewe-studios/ewe_platform/issues/2737) tracks agent owner authorization.

[Named workload verification](../completed/100-sandbox-hosts-and-deployment/progress.md#hosted-publication-check-on-20-december-2026) · [Paired agent verification](../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-verify-paired-personal-agent-workers.md)

### Hosted agent sign-in attempt on 20 December 2026

The hosted model fixtures return their separate replies. The first owner sign-in times out before registration.
The second agent Worker stays unprovisioned. The hosted paired client test waits for two verified owner registrations.
The operator removes the first-run resources and confirms their absence in the provider inventory.
[Hosted sign-in evidence](../completed/83-agent-rpc-serving-system/progress.md#hosted-owner-sign-in-attempt-on-20-december-2026)

### Hosted positive agent check on retry

Both owners register separate disposable Workers and reach the agent service from the Mac client.
The same agent name yields distinct replies. All three turns complete and the repeated turn verifies the first owner's history.
The runner destroys both agents and reads back two empty lists.
Each public origin returns its Access challenge on an unauthenticated HEAD request.
The owner excludes cross-owner sign-ins from the hosted check. Local synthetic authorization checks caller rejection before dispatch.
Provider readback confirms removal of the disposable Workers, Access applications, containers, namespaces, and image tags.
The operator removes both temporary client registries and both model secret files.
[Hosted positive proof](../completed/83-agent-rpc-serving-system/progress.md#hosted-positive-agent-check-on-20-december-2026)

## Linked operator dependency check on 20 December 2026

The prepared operator lock at master `f1a744278` lacks the direct SHA-2 dependency of `foundation_deployment_cloudflare`.
Cargo stops with status 101 when it checks that lock with `--locked`.
Regenerate the linked operator lock in a separate source copy.
The changed lock adds the dependency edge and keeps all package versions.
Both Linux target checks pass with the prepared source and the corrected lock.

```sh
cargo run --locked --profile uat -p foundation_ci -- sandbox-prepare-firecracker
cargo tree --locked --offline --manifest-path infrastructure/sandbox_firecracker_host/Cargo.toml --target x86_64-unknown-linux-gnu
cargo tree --locked --offline --manifest-path infrastructure/sandbox_firecracker_host/Cargo.toml --target aarch64-unknown-linux-gnu
```

The clean checkout still lacks the generated Firecracker sources.
[Prepared lock issue #2759](https://github.com/ewe-studios/ewe_platform/issues/2759) · [Clean checkout issue #2577](https://github.com/ewe-studios/ewe_platform/issues/2577)

## Spec 92 acceptance review on 20 December 2026

The [acceptance ledger](acceptance.md) covers all original requirements and features 00 to 17.
The approved full master audit uses `packages=all`. It is canceled on 21 December before any job starts.
The recent Sandbox E2E workflow passes the sandbox and Cloudflare jobs. It skips the two-agent Linux job.
The recent key service workflow skips credential setup and live execution when credentials are absent.
[Full audit](https://github.com/ewe-studios/ewe_platform/actions/runs/50673423818) · [Sandbox E2E](https://github.com/ewe-studios/ewe_platform/actions/runs/50656167262) · [Nightly KMS](https://github.com/ewe-studios/ewe_platform/actions/runs/50607782218)

On Apple Silicon, all 20 ConnectRPC HTTP/2 streaming tests pass.
The locked ConnectRPC transport tree has no authentication dependency.
The locked sandbox operator tree has no model service dependency.
The isolated AgentRPC simulation lock selects Notify 9.0.1 and resolves offline.

### Wasmtime lock repair

The workspace lock moves 31 related packages to Wasmtime 36.0.25 and its compatible compiler family.
The workspace audit drops from 28 reports to 26. The two Wasmtime reports clear.
The locked package test passes 18 tests on Apple Silicon. It skips one existing documentation example.
Keep the workspace audit and the Cargo updater open under #447.
[Wasmtime issue #2760](https://github.com/ewe-studios/ewe_platform/issues/2760) · [Workspace dependency issue #447](https://github.com/ewe-studios/ewe_platform/issues/447)

### First check of prepared dependency automation

The existing preparation command recreates the Firecracker monitor and event library in a clean source archive with the pinned submodule initialized.
Both Linux targets resolve the repaired lock.
An automated job can run this same setup before it checks or updates the operator lock.
Use the product lock for the check. Keep the managed Cargo updater and the prepared job results separate.
[Clean graph issue #2577](https://github.com/ewe-studios/ewe_platform/issues/2577) · [Dependabot options](https://docs.github.com/en/code-security/reference/supply-chain-security/dependabot-options-reference)

### Windows guest readiness repair

The first readiness command fails in the early Windows command shell with exit status 1.
The new probe runs Windows PowerShell explicitly and returns one status byte.
The host checks that byte before it accepts a provisioning result.
The focused integration test passes on Apple Silicon. It checks both shell modes and the connection error.
Strict lint also passes for the integration fixture.
Read-only manifest checks verify that both Windows image layers exist.
The repair run on commit `018ff716b` passes on 20 December 2026.
The guest reaches readiness and accepts the source checkout.
The configured native version check, JSON Schema package checks, and Vulkan example build pass.
Across 48 result groups, the tests report 1,672 passes, zero failures and eight ignored tests.
The workflow collects logs and shuts down the guest.
The full Windows sandbox matrix remains a separate gate.
[Passing guest job](https://github.com/ewe-studios/ewe_platform/actions/runs/50675851496/job/156387638608)
[Windows repair run](https://github.com/ewe-studios/ewe_platform/actions/runs/50675851496) · [Issue #2747](https://github.com/ewe-studios/ewe_platform/issues/2747) · [Windows guest workflow](../../.github/workflows/platform-vms.yaml)

### MiniJinja update compatibility

The failed Cargo updater requests the removed MiniJinja 3.1 loader flag.
The package generator owns the template names and bodies that it returns.
MiniJinja 2.21 supports this operation with its default features.
The workspace now declares one version for the agent library, installer and packager.
The workspace lock stays unchanged. The isolated login example keeps its own declaration.

The locked workspace check passes 12 packager tests and 50 installer tests on Apple Silicon.
The offline Candle chat template smoke test passes a two-turn request with the local model fixture.
The AgentRPC simulation and sandbox Worker lock files also resolve with the shared version.
The 3.1 candidate fails to compile the packager's generic render call.
The wider Cargo updater and audit remain open under #447.
[MiniJinja issue #2764](https://github.com/ewe-studios/ewe_platform/issues/2764) · [Workspace issue #447](https://github.com/ewe-studios/ewe_platform/issues/447)

## Complete nested lock check on 21 December 2026

The Plan job on pull request #2761 passes package selection and Firecracker source preparation.
The nested lock gate fails on the Cloudflare sandbox demo with Cargo status 101.
Commit `2eae6e0ed` adds a direct SHA-2 dependency to `foundation_deployment_cloudflare`.
The demo lock lacks this dependency edge.

The corrected lock adds `sha2 0.11.3` to the package's dependency list. All package versions stay the same.
On Apple Silicon, all 46 tracked nested Cargo metadata checks pass with `--locked` and offline resolution.
The existing `foundation-ci sandbox-prepare-firecracker` and `foundation-ci check-lockfiles` tasks pass with the shared Cargo cache.
The root workspace lock stays unchanged.
The full master audit is canceled before any job starts.
[Failed Plan](https://github.com/ewe-studios/ewe_platform/actions/runs/50678769709/job/156394466991) · [Issue #2788](https://github.com/ewe-studios/ewe_platform/issues/2788) · [Full master audit](https://github.com/ewe-studios/ewe_platform/actions/runs/50673423818)

### Hosted Plan after the lock repair

The next Plan job at `dacd8047d` passes every step.
It checks the toolchain, selects packages, prepares Firecracker, and resolves the nested locks.
The full package matrix remains separate.
[Passing Plan](https://github.com/ewe-studios/ewe_platform/actions/runs/50716375098/job/156498371042) · [Issue #2788](https://github.com/ewe-studios/ewe_platform/issues/2788)

## Cloudflare package compatibility on 21 December 2026

The public registry still offers Workers 0.2.0 as its latest release.
The published Deployment 0.4.0 archive requests Workers 0.2.0.
The current source requires Workers 0.3.0 for the corrected creation request.

Stable Cargo 1.98.1 verifies the candidate Workers 0.3.0 archive.
The candidate Deployment then fails to compile against published NetIO 0.0.21.
That release lacks the redirect control added in `b07da7d50`.
[Issue #2792](https://github.com/ewe-studios/ewe_platform/issues/2792) tracks the missing published dependency.

The three-package check passes on Apple Silicon with Cargo's private temporary registry.
Use the repository Cargo cache. Remove the nightly compiler backend setting from this command.

```sh
env -u CARGO_PROFILE_DEV_CODEGEN_BACKEND CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 \
  cargo +stable package --locked -p foundation_netio \
    -p foundation_cloudflare_workers -p foundation_deployment_cloudflare
```

| Candidate archive | File count |
| --- | ---: |
| NetIO 0.0.21 | 362 |
| Workers 0.3.0 | 7 |
| Deployment 0.4.0 | 41 |

The normalized Deployment manifest names all 44 Cloudflare dependencies.
Its lock selects Types 0.1.5 and the private Workers and NetIO candidates.
Its locked candidate checksums match the verified archives.
The normalized dependency entries contain no path, Git, or alternate registry declarations.
The root lock stays unchanged.

The public release gate remains open. Publish compatible NetIO and Workers releases before the next Deployment release.
The local candidate checks do not change published versions.
[Workers issue #2586](https://github.com/ewe-studios/ewe_platform/issues/2586) · [Deployment issue #2301](https://github.com/ewe-studios/ewe_platform/issues/2301) · [NetIO issue #2792](https://github.com/ewe-studios/ewe_platform/issues/2792)

## Merged acceptance review on 21 December 2026

The review uses merged master `e13b25c6f` and the linked execution records.
At this review, 15 of 18 feature rows have evidence for the original acceptance conditions.
Feature 00 still requires a manual hosted receipt at this point. See the subsequent owner decision below.
Features 11 and 15 keep their original gates open.
The native Google Cloud gRPC check and hosted two-agent repeat stay open as later verification work.

The manual full master audit is canceled before any job starts.
The repaired pull request audit passes Plan and the image job.
The run cancels 170 jobs and skips six. The aggregate fails because its prerequisites cancel.
This does not provide the required complete result.
The master push at the merged revision remains pending.
[Canceled master audit](https://github.com/ewe-studios/ewe_platform/actions/runs/50673423818) · [Passing Plan and canceled pull request audit](https://github.com/ewe-studios/ewe_platform/actions/runs/50716375098) · [Master push](https://github.com/ewe-studios/ewe_platform/actions/runs/50721899231)

The latest completed Sandbox E2E run passes Firecracker, Cloudflare, and Vault Transit.
The two-agent job skips on that run. The earlier hosted two-agent job succeeds, and all four original host combinations have execution proof.
The later hosted repeat remains [#1686](https://github.com/ewe-studios/ewe_platform/issues/1686).
[Sandbox E2E](https://github.com/ewe-studios/ewe_platform/actions/runs/50673103867) · [Historical two-agent job](https://github.com/ewe-studios/ewe_platform/actions/runs/48001183766/job/147256418815)

Both key service emulator workflows pass on recent master.
The latest completed Google Cloud run passes eight tests and ignores one native live test.
The localgcp envelope test rejects a record encrypted with the wrong key. The emulator itself does not reject the wrong key.
The latest nightly skips both credentialed tests. There are no manual dispatch records for this workflow.
The four real service checks on 28 November pass with cleanup. They run locally.
[Amazon emulator](https://github.com/ewe-studios/ewe_platform/actions/runs/50669767219/job/156350946628) · [Google emulator](https://github.com/ewe-studios/ewe_platform/actions/runs/50719345299/job/156507724518) · [Nightly skip](https://github.com/ewe-studios/ewe_platform/actions/runs/50607782218/job/156156998524) · [Emulator limitation #1117](https://github.com/ewe-studios/ewe_platform/issues/1117) · [Native live follow-up #2362](https://github.com/ewe-studios/ewe_platform/issues/2362)

GitHub closes all 11 named Feature 02 issues and 16 of the 17 original Feature 15 issues.
The dependency resolver issue #447 remains open.
The repository has 58 open high-severity issues across all lanes, including authentication.
The original Feature 15 count and the repository-wide requirement have different scopes.
Issues #2747, #2759, #2760 and #2788 close. Issues #2577, #2586, #2301, #2792 and #2764 stay open.

The public registry still selects NetIO 0.0.21, Workers 0.2.0 and Deployment 0.4.0.
The public Deployment archive selects Workers 0.2.0.
The merged source keeps the tested private three-package graph.
The newly merged read-only operator dependency workflow has its first manual dispatch on master.
[Prepared dependency check](https://github.com/ewe-studios/ewe_platform/actions/runs/50722186837) · [#2577](https://github.com/ewe-studios/ewe_platform/issues/2577)

## Hosted operator dependency result on 21 December 2026

The [Hosted operator check](https://github.com/ewe-studios/ewe_platform/actions/runs/50722186837) passes on master at `e13b25c6fcf0d00a2e4a280b6f542cf83d746a07`.
The clean checkout prepares the pinned Firecracker source.
Both locked Linux graphs (x86-64 and Arm64) resolve before and after the registry update.
The check keeps the Git source revisions and limits the update to the operator lock.
The [Operator lock patch](https://github.com/ewe-studios/ewe_platform/actions/runs/50722186837/artifacts/17405344151) contains the review patch.
[Issue #2577](https://github.com/ewe-studios/ewe_platform/issues/2577) meets the approved hosted check condition.
[Issue #447](https://github.com/ewe-studios/ewe_platform/issues/447) still requires a successful workspace Dependabot run.
Feature 15 still needs the workspace dependency check and all remaining high-severity issue fixes.

## Accept the live key service receipt on 21 December 2026

The owner accepts the four live tests from 28 November 2026 for Feature 00.
The two Amazon Web Services (AWS) tests and two Google Cloud Platform (GCP) tests pass with teardown.
The AWS keys enter PendingDeletion and their aliases are absent.
The Google Cloud key versions are destroyed. The ring and key entries remain.
[Execution receipt](#feature-04-result-2026-11-28)

The manual hosted repeat becomes optional automation. The [follow-up record](../../.workbenches/sandbox-agent-closure/tasks/06-release-and-safety/task.md#optional-hosted-key-service-check) keeps the credential prerequisites.
The latest nightly run skips both live tests. No manual hosted run has occurred.
[Nightly result](https://github.com/ewe-studios/ewe_platform/actions/runs/50607782218/job/156156998524)

Sixteen of the 18 features meet the approved acceptance conditions.
Features 11 and 15 remain open for the full hosted audit and high-severity issues, including #447.
The later native Google Cloud live test [#2362](https://github.com/ewe-studios/ewe_platform/issues/2362) and two-agent hosted repeat [#1686](https://github.com/ewe-studios/ewe_platform/issues/1686) remain separate.

## Feature 15 acceptance scope on 21 December 2026

The owner confirms that Feature 15 retains all 17 original issues, including #447.
It also covers additional high-severity issues that directly affect sandbox or agent serving.
This includes defects in the shared dependencies that these services use.
Unrelated user interface (UI) and other lane issues have separate acceptance conditions.
The earlier repository-wide counts remain historical records.

Sixteen of the 17 original issues close. #447 still needs the successful workspace Dependabot run.
Feature 15 stays open for #447 and the remaining high-severity issues within the confirmed scope.
The local repairs for #2641 and #2456 pass. The owner accepts both proofs on 21 December 2026. GitHub marks both issues completed.
The local release reviews for #2586 and #2792 stay open after the successful private archive check.
[Current sandbox verification records](features/15-open-high-issues/feature.md#current-sandbox-verification-records)
Feature 11 still requires the full master audit with `packages=all`.
Sixteen of the 18 features meet their acceptance conditions.
[Feature 15 scope](features/15-open-high-issues/feature.md#1-goal) · [Acceptance ledger](acceptance.md) · [#447](https://github.com/ewe-studios/ewe_platform/issues/447)

## Close the network clock and private firmware issues on 21 December 2026

The owner accepts the recorded local tests for both fixes.
GitHub closes [#2641](https://github.com/ewe-studios/ewe_platform/issues/2641) and [#2456](https://github.com/ewe-studios/ewe_platform/issues/2456) as completed.
The [Feature 15 table](features/15-open-high-issues/feature.md#current-sandbox-verification-records) records the original failures and passing evidence.
The independent hosted audit fails on two other diagnostics.
The [sandbox job](https://github.com/ewe-studios/ewe_platform/actions/runs/50495426874/job/155812216916) reports an unused receiver in `rpc_auth.rs:85`.
The [native APIs job](https://github.com/ewe-studios/ewe_platform/actions/runs/50495426874/job/155812215484) reports an unused import in `native/vfs/shim/mod.rs:31`.
Feature 11 still requires a successful full master audit.
Feature 15 retains #447 and the local release reviews for #2586 and #2792.
Issue #2301 tracks the separate public release.
Sixteen of 18 features meet their acceptance conditions. Sixteen of the 17 original Feature 15 issues are closed.

## Targeted seven-package release on 21 December 2026

Stable Cargo verifies the new NetIO 0.0.22 archive.
All 28 redirect tests pass on the Mac.
Workers 0.3.0 then fails to verify with 232 E0308 errors.
The first failure is in `backends/cloudflare/workers/src/workers/mod.rs:6855`.
The public API common 0.0.3 helper at `src/api_types.rs:168` expects the NetIO 0.0.21 prepared request.
Workers builds the NetIO 0.0.22 request. The two types are incompatible.
Cloudflare Deployment 0.5.0 does not reach archive verification.

[Issue #2810](https://github.com/ewe-studios/ewe_platform/issues/2810) tracks the new version boundary.
The earlier #2307 repair verified API common 0.0.3 and shared Deployment 0.0.9.
Fourteen body stream and re-export tests and 34 shared Deployment tests pass in that earlier record.
The verified generated Access and Workers archives used compatible API common helpers.
[Earlier package record](../../.workbenches/sandbox-agent-closure/workers/agent_specs/progress.md) · [#2307](https://github.com/ewe-studios/ewe_platform/issues/2307)

The owner approves release of the required packages from this Mac.
Start with seven packages in dependency order.
Verify NetIO, API common, shared Deployment, Access, Zones, Workers and Cloudflare Deployment.
Confirm unused release versions and verify additional packages only when the public dependency graph requires them.
Use the [workbench release plan](../../.workbenches/sandbox-agent-closure/RELEASE.md#targeted-public-package-release-on-21-december-2026).

The local release checks for #2586, #2792 and #2810 remain open.
Public publication stays under #2301.
Feature 11 still requires a successful full master audit.


### Public NetIO 0.0.22 on 21 December 2026

The owner-directed Mac release publishes [NetIO 0.0.22](https://crates.io/crates/foundation_netio/0.0.22).
The package uses source [`d9acf3869bb9ae7c33c8a48d056e3a0f3a39c659`](https://github.com/ewe-studios/ewe_platform/commit/d9acf3869bb9ae7c33c8a48d056e3a0f3a39c659).
The public registry and verified temporary registry archive report the same SHA-256 checksum:

`5dd81b5ac4f45edcc76c618d069d37d24aa8b466e4726540500186b7e2498dc7`

The first package in the approved release sequence is available.
The remaining six packages and any additional required dependencies still need verification before publication.

## Cloudflare consumer check on 21 December 2026

Stable Cargo on the Mac uses public NetIO 0.0.22.
The candidate builds replace the earlier shared request types.
Workers 0.3.0 now compiles without the 232 original type errors.

| Check | Result |
| --- | --- |
| Authenticated redirect controls | 28 of 28 pass. |
| Stream handling and shared client exports | 14 of 14 pass. |
| Cloudflare provider cases, including reservation and name conflicts | 46 of 46 pass. |
| Locked dependency metadata | All 24 lock files resolve. |
| Candidate archives | Stable Cargo verifies `foundation_api_common` 0.0.4 and `foundation_deployment` 0.0.10. Access, Workers and Zones 0.3.0 also pass. |

All 88 source tests pass. The candidate dependency checksums match their archives.
The consumer uses the six local candidate archives, including Cloudflare Deployment 0.5.0.
The consumer uses the registry for NetIO and 40 older generated clients.
Each call supplies the shared `ApiClient` and a typed `PreparedRequestBuilder` callback.
For example, the Accounts request expects the earlier shared client and builder.
The compiler rejects all 40 calls before any network request.

| Diagnostic | Count | Cause |
| --- | --- | --- |
| `E0277` | 120 | The old client cannot accept the new shared client type. |
| `E0631` | 120 | The old callback expects the NetIO 0.0.21 request builder. |

These 240 diagnostics affect 40 call sites.
The failed consumer check stops the final Cloudflare Deployment archive review.
The Mac keeps the fixture in `.tmp/downstream-cloudflare-reexports/src/lib.rs` and diagnostics in `check-locked-base.log` beside the source directory.
The release worker records the 40 registry versions and checksums in `.tmp/cloudflare-package-proof-wjuh5axf/default-client-versions.json`.

The [release plan](../../.workbenches/sandbox-agent-closure/RELEASE.md#generated-client-batches) lists eight batches of five clients.
Check all 40 calls with the new candidates and verify the final Deployment archive.
Keep public release verification under [#2301](https://github.com/ewe-studios/ewe_platform/issues/2301).
The local acceptance review covers #2586, #2792 and #2810.

## First six public archives on 21 December 2026

The Mac verifies each public download against its registry checksum and source revision.
The archive lock files match the released dependency checksums.
NetIO uses [`d9acf3869`](https://github.com/ewe-studios/ewe_platform/commit/d9acf3869bb9ae7c33c8a48d056e3a0f3a39c659).
The next five use [`752e8e7de`](https://github.com/ewe-studios/ewe_platform/commit/752e8e7dece38c4401ff54b4b588d633580bab26).
Times use Coordinated Universal Time (UTC).

| Public package | Time (UTC) | Public archive checksum (SHA-256) |
| --- | --- | --- |
| [foundation_netio 0.0.22](https://crates.io/crates/foundation_netio/0.0.22) | 05:14:12 | `5dd81b5ac4f45edcc76c618d069d37d24aa8b466e4726540500186b7e2498dc7` |
| [foundation_api_common 0.0.4](https://crates.io/crates/foundation_api_common/0.0.4) | 05:32:32 | `da6551220651512dc80c656ff473909e7ced1f7cb857b5ca7058fd23dfb560f3` |
| [foundation_deployment 0.0.10](https://crates.io/crates/foundation_deployment/0.0.10) | 05:33:19 | `9df7dd3a3893b7bae4f28ad16f6f7a1b7be05f7e870f7f5f6896acf9a2f52bb3` |
| [foundation_cloudflare_access 0.3.0](https://crates.io/crates/foundation_cloudflare_access/0.3.0) | 05:35:13 | `fa7f18003fe023b417214059ace2f256c1f21a39de73cb3562ddd7e9649ff5bc` |
| [foundation_cloudflare_workers 0.3.0](https://crates.io/crates/foundation_cloudflare_workers/0.3.0) | 05:36:18 | `cc954bd064fbd3991140fa7ceb8660aad3425c089ee2c1c016de7b9d4c08222f` |
| [foundation_cloudflare_zones 0.3.0](https://crates.io/crates/foundation_cloudflare_zones/0.3.0) | 05:37:14 | `05bdae1b8224dcbdaddac24081de299fff97434870a57efbe2747b98ed0b79ac` |

Workers 0.3.0 now provides the corrected request. The provider tests include reservation and name conflicts.
Issue #2586 still requires the default Cloudflare Deployment archive to pass stable Cargo verification.
Issue #2792 still requires the compatible registry dependency chain for that archive.
Issue #2810 requires compatible generated clients and a clean consumer using the public registry.
The [40 additional clients](../../.workbenches/sandbox-agent-closure/RELEASE.md#generated-client-batches) precede the final Deployment package.
Issue #2301 tracks publication separately from the local archive checks.

### Public client batch 1

The first five additional clients use [`e7ada993d`](https://github.com/ewe-studios/ewe_platform/commit/e7ada993d534e1637fc39bf015bf666ee73dec26).
All five downloads match the public checksums, source revision and shared dependency checksums.

| Public package | Time (UTC) | Public archive checksum (SHA-256) |
| --- | --- | --- |
| [foundation_cloudflare_accounts 0.3.0](https://crates.io/crates/foundation_cloudflare_accounts/0.3.0) | 05:40:39 | `5e3ea804445a409b80743469c3727c31310d30586a0fefe4589d66315d09d719` |
| [foundation_cloudflare_ai 0.3.0](https://crates.io/crates/foundation_cloudflare_ai/0.3.0) | 05:40:56 | `fd10b1d9a44f008acfd61b0e7afc0efc04e3fae43984d86bc727dfbfd1902905` |
| [foundation_cloudflare_analytics 0.3.0](https://crates.io/crates/foundation_cloudflare_analytics/0.3.0) | 05:41:14 | `baa79a841da45658099be06bb1d9ad1b0cf22eb807416a1837bd8a04fd43eaf2` |
| [foundation_cloudflare_apps 0.3.0](https://crates.io/crates/foundation_cloudflare_apps/0.3.0) | 05:41:26 | `7d120e985677ddef402cae61227ad632966372048488d0c368846233d485065d` |
| [foundation_cloudflare_billing 0.3.0](https://crates.io/crates/foundation_cloudflare_billing/0.3.0) | 05:41:40 | `eec91992aadb35d1a23c8aa1a903505165e349bb6baa80690c22cc7e9a11ef53` |

### Public client batch 2

All five public downloads match [`09b8c3a47`](https://github.com/ewe-studios/ewe_platform/commit/09b8c3a47c901b081290d793b7d58b159e482e0e) and their registry and shared dependency checksums.

| Public package | Time (UTC) | Public archive checksum (SHA-256) |
| --- | --- | --- |
| [foundation_cloudflare_cache 0.3.0](https://crates.io/crates/foundation_cloudflare_cache/0.3.0) | 05:43:21 | `6f620e8298b860c1b5c7eca2612709d3696341409820473e838fb0dc0e980e2c` |
| [foundation_cloudflare_certificates 0.3.0](https://crates.io/crates/foundation_cloudflare_certificates/0.3.0) | 05:43:36 | `ac2a9e89701f6b61076deaa6026d971d763e8c09f6bdab33a9dd99c9ec02c063` |
| [foundation_cloudflare_data 0.3.0](https://crates.io/crates/foundation_cloudflare_data/0.3.0) | 05:43:56 | `83724ba0ac351d89455bbf67be16fce64a0e156d5effe22e681098844fdd1793` |
| [foundation_cloudflare_devices 0.3.0](https://crates.io/crates/foundation_cloudflare_devices/0.3.0) | 05:44:10 | `19006f5ab72bbf579a11d1a12338340e428f140f33c2264cfa7db99ace160e8d` |
| [foundation_cloudflare_dns 0.3.0](https://crates.io/crates/foundation_cloudflare_dns/0.3.0) | 05:44:31 | `b305a7140805504eeae55be0d9379eef6de61145e393cf80ae23b61a921c7a12` |

### Public client batch 3

All five public downloads match [`7b55c4309`](https://github.com/ewe-studios/ewe_platform/commit/7b55c43095101dfad095982af7d093ea2b714d77) and their registry and shared dependency checksums.

| Public package | Time (UTC) | Public archive checksum (SHA-256) |
| --- | --- | --- |
| [foundation_cloudflare_domains 0.3.0](https://crates.io/crates/foundation_cloudflare_domains/0.3.0) | 05:46:05 | `6cb63f7cd2be72a271a5f69059839105bc1b41f68b0dc65c360f29c0289f4ebd` |
| [foundation_cloudflare_email 0.3.0](https://crates.io/crates/foundation_cloudflare_email/0.3.0) | 05:46:29 | `6f63d703c89f052683735fe5d0e2605775485b32cdb5c31c17ce1aea5c7a29b6` |
| [foundation_cloudflare_entitlements 0.3.0](https://crates.io/crates/foundation_cloudflare_entitlements/0.3.0) | 05:46:42 | `8a99e80d4f87de3c8d9929556ea2d3a3d6e8187dcd44977585e58c6547534142` |
| [foundation_cloudflare_events 0.3.0](https://crates.io/crates/foundation_cloudflare_events/0.3.0) | 05:46:54 | `9b3e70218ea167e249165bd07e0ccc9fe0fbdc3ed6ce516d8940b640a838addf` |
| [foundation_cloudflare_ips 0.3.0](https://crates.io/crates/foundation_cloudflare_ips/0.3.0) | 05:47:18 | `40aad84205f33d7d82a9e7990393425c9e83c4a1243b3bfd1e4a527a27b1c6a1` |

### Public client batch 4

All five public downloads match [`36f89da38`](https://github.com/ewe-studios/ewe_platform/commit/36f89da3868a808f1c29b3802644775e8db91fe6) and their registry and shared dependency checksums.

| Public package | Time (UTC) | Public archive checksum (SHA-256) |
| --- | --- | --- |
| [foundation_cloudflare_load_balancers 0.3.0](https://crates.io/crates/foundation_cloudflare_load_balancers/0.3.0) | 05:49:37 | `4e8106ffbb1d48536b5dfc1524702780567012dbb4addb57dae0f2c15af186a4` |
| [foundation_cloudflare_logs 0.3.0](https://crates.io/crates/foundation_cloudflare_logs/0.3.0) | 05:49:58 | `b7a7968140cf982fede0039f57eef1c3a65b5c0d1c30500ca2b6d5eda3464aea` |
| [foundation_cloudflare_magic_wan 0.3.0](https://crates.io/crates/foundation_cloudflare_magic_wan/0.3.0) | 05:50:20 | `4723d4837a9882c21a274bd91ede781f2e70049de2eaa37047450278b75be6c7` |
| [foundation_cloudflare_media 0.3.0](https://crates.io/crates/foundation_cloudflare_media/0.3.0) | 05:50:44 | `8be9f8f55594a23dc68c71943859a8b572d40bbc511f2327c1f65cf0e178258e` |
| [foundation_cloudflare_migration 0.3.0](https://crates.io/crates/foundation_cloudflare_migration/0.3.0) | 05:50:59 | `11975712df52bd2119dfa880ccb640df97c853c5e0f2ae46667fe6095604ac0c` |

### Public client batch 5

All five public downloads match [`612b9a577`](https://github.com/ewe-studios/ewe_platform/commit/612b9a5772ae3155487642b7c685cb891909f8e1) and their registry and shared dependency checksums.

| Public package | Time (UTC) | Public archive checksum (SHA-256) |
| --- | --- | --- |
| [foundation_cloudflare_network 0.3.0](https://crates.io/crates/foundation_cloudflare_network/0.3.0) | 05:53:17 | `2e6190fce12c3b004b8ef779f020878f6105ccbe7d8f09e865e4c8748c00e506` |
| [foundation_cloudflare_profile 0.3.0](https://crates.io/crates/foundation_cloudflare_profile/0.3.0) | 05:53:40 | `e96baa15c125456db4a06f576ecbcb37764562a3ce399bc43876991421ef625b` |
| [foundation_cloudflare_queues 0.3.0](https://crates.io/crates/foundation_cloudflare_queues/0.3.0) | 05:54:05 | `f2865ea3d6cb3d486c4c93cfd8e7e412ec79349a065cedcf83f9c85e1633ad7e` |
| [foundation_cloudflare_radar 0.3.0](https://crates.io/crates/foundation_cloudflare_radar/0.3.0) | 05:54:29 | `d3af4ee21b8b130470d9ca0cb3c24e979c85a65ed7ce1974a281282fcfa7e4a0` |
| [foundation_cloudflare_reports 0.3.0](https://crates.io/crates/foundation_cloudflare_reports/0.3.0) | 05:54:46 | `fab15a576d69c98e2b3ede2e8875cbe97667a19d2628e0796f465f666c29b022` |

### Public client batch 6

All five public downloads match [`626d56f53`](https://github.com/ewe-studios/ewe_platform/commit/626d56f53f584d4d0e7e02e9cb33d8e844560f9c) and their registry and shared dependency checksums.

| Public package | Time (UTC) | Public archive checksum (SHA-256) |
| --- | --- | --- |
| [foundation_cloudflare_resources 0.3.0](https://crates.io/crates/foundation_cloudflare_resources/0.3.0) | 05:56:44 | `f317427d8da53a4879072e379469b1fd991abbd744829f61de25aa31dc29b96d` |
| [foundation_cloudflare_routes 0.3.0](https://crates.io/crates/foundation_cloudflare_routes/0.3.0) | 05:56:57 | `046f2ad85e2bbbb51016a6c2e48111356b1d2df8f34a23934355514009d045ca` |
| [foundation_cloudflare_rules 0.3.0](https://crates.io/crates/foundation_cloudflare_rules/0.3.0) | 05:57:25 | `c4638aeb5f83341fd6bfc648267bf5cc794ea59be13bcd784eac8f5a8b0284b9` |
| [foundation_cloudflare_secrets 0.3.0](https://crates.io/crates/foundation_cloudflare_secrets/0.3.0) | 05:57:41 | `877acf3ee6c5783844cdfe8a6c4beebee5505df2d96b58934f8f94a4d9a54e9d` |
| [foundation_cloudflare_security 0.3.0](https://crates.io/crates/foundation_cloudflare_security/0.3.0) | 05:58:03 | `bc13d7b79db25b4369047732f7e709b75a341a659776cc82806e8bc6c3372443` |

### Public client batch 7

All five public downloads match [`5f03b6194`](https://github.com/ewe-studios/ewe_platform/commit/5f03b61947084218c619994d5fc6ca3c8f6927e8) and their registry and shared dependency checksums.

| Public package | Time (UTC) | Public archive checksum (SHA-256) |
| --- | --- | --- |
| [foundation_cloudflare_security_center 0.3.0](https://crates.io/crates/foundation_cloudflare_security_center/0.3.0) | 06:00:37 | `cceb6c4a172616720339c9b5f73a852f25969035534d2b71038beebfee78741a` |
| [foundation_cloudflare_shares 0.3.0](https://crates.io/crates/foundation_cloudflare_shares/0.3.0) | 06:01:01 | `4a1e542e2139bf2e8bdbbe8a08d943abeadb2f98a33e32881c43ce3802a88f47` |
| [foundation_cloudflare_storage 0.3.0](https://crates.io/crates/foundation_cloudflare_storage/0.3.0) | 06:01:17 | `00d152d2037a5dfd4c00db09790073d0effde53d7fb1275ad599b63e7263e877` |
| [foundation_cloudflare_stream 0.3.0](https://crates.io/crates/foundation_cloudflare_stream/0.3.0) | 06:01:33 | `83a530d6fe113a7fab4ca1b42cf7d2c3f5fedd6bfdbde3f8fc5cc48070fc6d7e` |
| [foundation_cloudflare_targets 0.3.0](https://crates.io/crates/foundation_cloudflare_targets/0.3.0) | 06:01:45 | `075d8522687659ecf96586e169d16960c98d9036af750955cb84ffea1f688fef` |

### Public client batch 8

All five public downloads match [`110e0c21a`](https://github.com/ewe-studios/ewe_platform/commit/110e0c21a49430d9ea4b70af7821bc92d8ab143c) and their registry and shared dependency checksums.

| Public package | Time (UTC) | Public archive checksum (SHA-256) |
| --- | --- | --- |
| [foundation_cloudflare_tasks 0.3.0](https://crates.io/crates/foundation_cloudflare_tasks/0.3.0) | 06:03:03 | `2a58ae9c18286ba1e5b6a7ba72d1c191be8b9ba9b284e60751828cec65fd6059` |
| [foundation_cloudflare_tenants 0.3.0](https://crates.io/crates/foundation_cloudflare_tenants/0.3.0) | 06:03:18 | `482a4ccb9da7594a2e7dae00eb546dda28fd018274b4c2057a25bfd1585a6b92` |
| [foundation_cloudflare_tokens 0.3.0](https://crates.io/crates/foundation_cloudflare_tokens/0.3.0) | 06:03:42 | `4db0d3b378e6df8bb3f71a30329025f99f8955d79f8127a9cb911fffac4e47c1` |
| [foundation_cloudflare_tracer 0.3.0](https://crates.io/crates/foundation_cloudflare_tracer/0.3.0) | 06:03:55 | `b92162218106d4bb6a319d72f11f469765a00a1c0c6521b1699db48af0fac9d2` |
| [foundation_cloudflare_waiting_rooms 0.3.0](https://crates.io/crates/foundation_cloudflare_waiting_rooms/0.3.0) | 06:04:10 | `17c84d948902339713bbf9d3afb44294a8edcbdd77cb79fc89ef02ebfc64b7e8` |

## Generated Cloudflare source verification

The [batch 8 revision](https://github.com/ewe-studios/ewe_platform/commit/110e0c21a49430d9ea4b70af7821bc92d8ab143c) contains all 43 generated client groups.
The [pinned input tree](https://github.com/ewe-studios/ewe_platform/tree/110e0c21a49430d9ea4b70af7821bc92d8ab143c/artefacts/cloud_providers/cloudflare) includes seven overlays.
The `openapi.json` checksum is `2db03732e4538cfd285b1413bcd8bf04dc51561e207ccf117386ab9a725e632c`.

The Mac uses Rust 1.98.0 and the generator library from `7120a013e`.
The generator, tools and OpenAPI sources match the batch 8 revision.
The check runs the [Deployment build declaration](../../backends/cloudflare/deployment/build.rs) with `codegen.check()` in temporary storage.
Regeneration matches all 43 groups, shared types and the combined client exports.
The formatter succeeds without a fallback. All 129 original manifests and Rust files match the 43 public client archives.

## Verified default Deployment archive

Stable Cargo verifies the default Cloudflare Deployment 0.5.0 archive on the Mac with locked public dependencies.
The normalized manifest names all 44 Cloudflare packages.
The lock file matches all 46 public dependency checksums.
All direct generated clients use NetIO 0.0.22.
The public versions of `foundation_auth` 0.0.20 and `foundation_db` 0.0.15 still require NetIO 0.0.21 indirectly.
The two indirect dependencies explain the second NetIO entry in the lock file.
The corrected Workers request removes the original missing-field error.
NetIO 0.0.22 provides `disable_redirects` for authenticated requests.

The [88 focused tests](#cloudflare-consumer-check-on-21-december-2026) and [generated source checks](#generated-cloudflare-source-verification) pass.
GitHub marks [#2586](https://github.com/ewe-studios/ewe_platform/issues/2586) and [#2792](https://github.com/ewe-studios/ewe_platform/issues/2792) complete on 21 December 2026.
The public consumer check remains separate from this archive check.

## Public Cloudflare Deployment 0.5.0

The Mac verifies the 40 consumer calls against the candidate before publication.
At 06:14:29 UTC on 21 December 2026, the public registry accepts [Cloudflare Deployment 0.5.0](https://crates.io/crates/foundation_deployment_cloudflare/0.5.0).
The downloaded archive identifies source [`80fc407a2`](https://github.com/ewe-studios/ewe_platform/commit/80fc407a226ecebcc579672378a6521591239283).
Its checksum matches the public registry entry.

`a8e9afb0cd9081c204e088928f2f6fec5a0627aa1cb158142e3ddd5ace80d975`

The archive lock file matches all 46 public dependency checksums.
All 47 package uploads succeed without retries.

## Final public consumer check

The original consumer reports 240 compiler errors across 40 calls.
The same 40 calls now compile with the default public Deployment 0.5.0 and NetIO 0.0.22 packages.
The consumer uses no local package override.
Stable Cargo checks the locked consumer offline in 10.15 seconds.
The metadata check resolves all 47 registry checksums.
This check verifies compilation. It sends no live requests.

GitHub marks [#2810](https://github.com/ewe-studios/ewe_platform/issues/2810) and [#2301](https://github.com/ewe-studios/ewe_platform/issues/2301) complete on 21 December 2026.
Feature 15 still requires the root dependency check for #447.
Feature 11 still requires a successful full master run.

## Feature 17 public guide review

On 21 December 2026, [pull request 3](https://github.com/ewe-studios/ewe-sandbox/pull/3) separates local setup from optional remote settings.
The merged guide identifies the driver checks and links to the [task recovery guide](../../backends/foundation_sandbox/docs/guides/local/how-to-recover-a-sandbox-task.md).
Task recovery requires a preview operator.
All 106 local references across seven pages pass.
Browser checks cover direct links and the old task redirect at widths of 375 and 1280 pixels.
These checks cover the source pages. They do not repeat the release tests.
[Commit 76df5003](https://github.com/ewe-studios/ewe-sandbox/commit/76df5003ca6f1cfc6891dfe81b479aa48e568265) contains the merged guide.
The [deployment run](https://github.com/ewe-studios/ewe-sandbox/actions/runs/50750201352) succeeds.
The [live page](https://ewe-studios.github.io/ewe-sandbox/) matches the reviewed source.
Browser checks confirm navigation and the task recovery section at widths of 375 and 1280 pixels.
All four installer files remain unchanged.

## Local readiness repairs

On 21 December 2026, the preview changes the [default driver check](../../backends/foundation_sandbox/docs/guides/release/how-to-install-staged-release-artifacts.md#check-local-readiness-with-the-preview-operator).
[Issue 2825](https://github.com/ewe-studios/ewe_platform/issues/2825) covers local readiness.
[Issue 2826](https://github.com/ewe-studios/ewe_platform/issues/2826) covers the Windows instruction.
Nine macOS tests pass with the installer and images features.
They cover driver selection, mixed results, missing tools and release files.
The debug operator returns status 1 with an empty profile on Apple silicon.
The package script passes the Bash syntax check.
Dark Tower does not answer. The Mac has less than one gigabyte of available build storage.
The Linux jail and Windows package checks remain open. No public release changes.

[Pull request 2831](https://github.com/ewe-studios/ewe_platform/pull/2831) merges both repairs.
The owner defers [hosted package verification](../../.workbenches/sandbox-external-verification/tasks/03-hosted-package-checks/task.md). No owner decision remains open.
The two package checks do not change the acceptance count.

## Feature 11 full audit on 21 December 2026

GitHub reports [the full master audit](https://github.com/ewe-studios/ewe_platform/actions/runs/50857140823) at `5e2be4db` as canceled.
Feature 11 remains open. It does not depend on external verification task 03.

## Master audit queue repair

[Issue 2891](https://github.com/ewe-studios/ewe_platform/issues/2891) records a second [cancellation](https://github.com/ewe-studios/ewe_platform/actions/runs/50868457745) before any job starts.
The [workflow](../../.github/workflows/check.yaml) now permits up to 100 pending master checks and one active check.
Pull requests retain cancellation. The release branch keeps its single pending slot.
All job definitions and runner limits match master at `ddfefb6b`.

On macOS, the GitHub Actions workflow parser 0.3.62 accepts the workflow.
The language service reports the same diagnostics as the original file.
Seven expression checks cover master, the release branch and pull requests.
They include pushes, scheduled runs and manual dispatches.
All 80 project tests for affected packages, shards, macOS, Windows and planning pass.
Six planning tests use the existing local `foundation-ci` executable.
The pinned [actionlint 1.7.12](https://github.com/rhysd/actionlint/issues/657) rejects the queue key.
Feature 11 still requires a successful hosted full audit.

## Root Cargo security update on 21 December 2026

The [security update](https://github.com/ewe-studios/ewe_platform/actions/runs/50902885784/job/157127604391) fails on master `9555e3626`.
Dependabot cannot update `hickory-proto` or `hickory-resolver` within the current version constraints.
It finds no compatible update for `libsql-sqlite3-parser` or `rustls-webpki`.
The [dependency audit](../../.workbenches/sandbox-agent-closure/tasks/06-release-and-safety/dependency-audit.md#root-cargo-security-update-on-21-december-2026) records all four errors and their dependency paths.
Feature 15 still requires a successful root Cargo security update for [issue 447](https://github.com/ewe-studios/ewe_platform/issues/447).
Feature 11 still requires the full hosted audit. Sixteen of 18 conditions pass.
