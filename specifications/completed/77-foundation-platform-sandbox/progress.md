# Spec 77 progress

## Archive review on 21 December 2026

All 23 active features pass. The [acceptance record](acceptance.md) excludes Features 11 and 16.

_Written in ASD-STE100 Simplified Technical English (STE). Code and identifiers stay as they
are._

**Abbreviations in this file.** remote procedure call (RPC); Hypertext Transfer Protocol
(HTTP); command-line interface (CLI); virtual machine (VM); Durable
Object (DO); minimum viable product (MVP); pull request (PR); continuous integration (CI);
AeroSpace and Defence Industries Association of Europe (ASD), the owner of the STE standard
ASD-STE100.

**Current status, 20 December 2026.** All 23 active features have accepted evidence. See the [feature acceptance ledger](acceptance.md).

## Landed

- 2026-11-11: the research. The Firecracker, libkrun (1.19 and `main`), libkrunfw,
  Cloudflare sandbox-sdk, Cloudflare containers and Rust `worker` crate sources were read.
  The facts and their sources are in `learnings.md`.
- 2026-11-11: the first design (one guest agent with an own frame protocol; a TypeScript
  bridge Worker). The owner replaced it the same day; `learnings.md` section 7 records why
  each part went.
- 2026-11-11: the owner's architecture. A control plane (`agent-sandbox`) and a slave in
  each sandbox (`agent-slave`) that talk over Connect RPC. All logic is library code in
  `foundation_sandbox`, split into `shared`, `native` and `cloudflare`. Programs,
  the DO and the `Provider` implementations are boundaries. The MVP is Firecracker, then
  Cloudflare.
- 2026-11-11: the spec in the story-driven form: `requirements.md` and 16 feature files.
  Each feature has its story, bounded context, law worksheet, invariants, must-have lists,
  acceptance scenarios, technical breakdown and a table from laws to tests.
- 2026-11-12: a review by a fresh agent (a smaller model with no context, as the owner
  asked). It found design defects and gaps; the spec was changed for each. The main ones:
  a program start no longer needs `chroot` when the root is `/`; children are spawned from
  one long-lived thread, because the parent-death signal follows the spawning thread; a
  Durable Object stores its sandbox ID and restores before it handles an alarm; a manager
  has a drop policy, so a restart does not kill what `restore` must find; one boot
  deadline covers the launch, the readiness wait and `Prepare`; file paths resolve inside
  the program root with `openat2`; the slave is a child subreaper when it is not PID 1;
  `ControlService`, `SandboxRpcClient` and the bearer check moved to feature 02, so feature
  07 does not need feature 06.
- 2026-11-11: the skill `story-driven-specification` in the `.agents` repository (on its
  `master`), and `specifications-management` version 5.0, which makes that layout
  mandatory. The submodule pointer of this repository moved to that commit.

- 2026-11-12: the owner's answers. "Docker sandbox" and "Cloudflare sandbox" are the
  products. Feature 16 (the driver for Docker Sandboxes, through the `sbx` program) and
  feature 17 (support for the Cloudflare Sandbox product: product images and a plain HTTP
  way in) were added. Requirements section 2.3 was rewritten. Decisions D10 to D13 record
  the answers; questions Q1 and Q3 are closed. `agent-slave` stays in `bin/agent_slave`
  (superseded on 2026-11-25: decision D11 puts it in `foundation_sandbox/src/bin/`).

- 2026-11-12: the owner made feature 16 (Docker Sandboxes product) a draft that is not a
  must have, because the product is not ready (decision D14). It is out of the lane order.

- 2026-11-14: the split-review fixes. The product examples use the control service path
  `ewe.sandbox.control.v1`. Features 12, 13 and 15 match the feature graph. Feature 08 names
  the crate `sandbox_worker`. Features 07 and 17 use `worker` 0.8.7, and learnings section 4.2
  records the re-check. The spec has a `start.md` at its root and in every feature directory;
  Q5 is closed.

- 2026-11-14: the Cloudflare merge. Spec 83 feature 06 said the opposite of this spec: it put
  Cloudflare deployment and a Sandboxes/Containers surface in `foundation_deployment_cloudflare`.
  The owner merged both pathways into this spec (decision D15):
  - A provider-neutral container surface: `ContainerControl`, `ContainerHandle`,
    `ContainerOps`, `ContainerSpec`, `ContainerInfo`, `ContainerStatus`,
    `ContainerResources`, `ContainerCapabilities`, `ContainerId`, `PortRequest`,
    `PortResponse` and `PortError` (requirements section 6.6, feature 00 section 6.13).
    `SandboxHandle::container()` and `SubstrateHandle::container()` return the handle of the
    sandbox's own container.
  - Feature 07 adds `CloudflareContainerControl`, `DoContainerOps`, `DoContainerClient` and
    the internal `ContainerService` (section 6.4.1).
  - Feature 08 owns Cloudflare deployment. Both paths are supported and apply one
    `DeploymentPlan`: `FoundationCloudflareDeployer` (Rust, primary) and
    `WranglerCloudflareDeployer` (manual, fallback) (section 6.8).
  - Feature 10 adds `DockerContainerControl` and `DockerContainerOps` (section 6.7.1).
  - Feature 17 deploys the product image through the same `DeploymentPlan`.
  - Spec 83 feature 06 now consumes these surfaces. It is renamed "Cloudflare Host". It
    adds no file to `foundation_deployment_cloudflare` or `foundation_sandbox`.
  - Q4 is closed.

- 2026-11-15: the six-conflict review. The owner sent six defects with one direction each.
  Five of them change this spec:

  | Defect | Direction | What changed here |
  |---|---|---|
  | The wasm fetch pump was planned in three places | One owner, delivered first | [Spec 85](../85-wasm-fetch-transport/requirements.md) owns the wasm gaps: the streaming response body of the wasm client, the streaming bridges and sink, and `StubHttpClient`. Feature 07 section 6.5 and feature 08 section 6.4 use `H1Transport` over a `DynNetClient` and write no pump. |
  | Mutual TLS was deferred to spec 65, which no longer owns it | One specification for mTLS | [Spec 87](../87-mutual-tls/requirements.md) owns the CA, the trust store, the verifiers and the mTLS providers. Question Q4 points there. Feature 06 section 6.5 names `ServerTlsConfig` and `MtlsAuth`. |
  | Two `Secret` types and two bearer parsers | One small specification in `foundation_auth` | [Spec 86](../86-auth-primitives/requirements.md) owns `Secret`, `constant_time_eq` and the bearer parser. Feature 00 section 6.10 defines none; feature 02 section 6.10 has `authorize` over spec 86's `Secret`. |
  | Two meanings of `IdSource`, and an `Env` design that did not match `Ctx` | One featureless specification | [Spec 84](../84-context-injection/requirements.md) owns the `Env` entry. Feature 02's enum is renamed `SandboxIdPolicy`, and the field is `id_policy`. |
  | No central handle for containers and sandboxes | One control surface at two levels | Section 6.0 states the handle doctrine and the `Platform` wrapper. `foundation_context` gets no change; each part adds a wrapper of its own (`NativePlatform`, `DockerPlatform`, `CloudflarePlatform`). `SandboxControl` is renamed `SandboxProvider`; `Sandbox` is renamed `SandboxHandle`; feature 06's deployment adapter is renamed `SandboxDeploymentProvider` and `SandboxDeploymentHandle` (decision D16). |

  `related_specs` now names spec 84, 85, 86 and 87.

- 2026-11-15 (second note): the owner rejected a `Platform` entry in the `Ctx` and a `Ctx`
  method. "We wont go edit foundation_context, but rather wrap Ctx with whatever the cloudflare
  part needs that provides the other cloudflare specific handles", and "same for others". So
  section 6.0 gives a wrapper value instead: `Platform` holds the `Ctx` and the two controls,
  and each part adds one wrapper (`NativePlatform` in features 05 and 09, `DockerPlatform` in
  feature 10, `CloudflarePlatform` in feature 07). The wrappers share the `Platform` trait and
  the `PlatformKind` enum, with `as_*` downcast helpers that give `PlatformMismatch` on a wrong
  part. A function for one part takes the concrete type; a function that serves several takes
  `&dyn Platform`. Spec 83 feature 06 takes `&CloudflarePlatform`. Feature 09 reuses
  `NativePlatform`: a libkrun host registers a different driver in the same manager, so the
  wrapper names no driver.
- 2026-11-15 (third note): "just wrap the js with a SendWrapper to make it look Send, wasm is
  non-send anyway". `CloudflarePlatform` now carries `Option<RuntimeFetch>`, with
  `foundation_compact::SendWrapper` (no new dependency), and the spec forbids a wasm `atomics`
  build. The owner also rejected a wasm-only wrapper: "this should properly separate whats wasm
  and native, so the same API services both". So the wrapper lives in
  `shared/cloudflare/platform.rs` and compiles everywhere. The deployer is not in the wrapper;
  both deployers are native deployment-crate values.
- 2026-11-15 (fourth note): "you know you can just add a RuntimeFetchInner with a
  RuntimeFetchOuter(RuntimeFetchInner) that wraps it and hides away the presence or absence of a
  SendWrapper". `RuntimeFetch` is now one outer newtype on every target, over a private inner
  type: `SendWrapper<Rc<dyn Fetcher>>` on wasm, an uninhabited enum on native. The accessors
  (`new`, `fetcher`) are wasm-only; the type and its fields are the same everywhere, and the
  type is `Send + Sync` on both.
- 2026-11-15 (audit): the owner asked "can you check where else you have made similar mistake".
  Seven places had the same two shapes of defect, and all are fixed: the section 2.4 module
  table, the `cloudflare` feature row, spec 85's `FetchTransport` field and body stream, spec
  81's `KeySource` variant, spec 80's `MigrationSource` variant, spec 83's `SealFuture` and the
  two crate rows of `agent-rpc-architecture.md`. The `worker` adapters of feature 07 now show
  the wrapper, and `DockerApi` names its `Send + Sync + 'static` bound. The table is in
  `learnings.md` section 10.1. Issue #556 records the set, and it is closed.

- 2026-11-15 (fifth note): "should it not use our Http api that properly abstract out wasm/web
  fetch vs native http as well? the `DynHttpClient` trait from foundation_netio". Section 6.0
  now says what `RuntimeFetch` is not. It holds the JavaScript `fetch` function that spec 85
  needs; a plain HTTP request goes through the `DynNetClient` of the `Env`. The wasm
  `HttpClient` reads whole response bodies (`wasm/client/client.rs:334`), so it cannot carry a
  streamed RPC response. There is no `DynHttpClient` type; the names are `HttpClient` and
  `DynNetClient`. The two code defects are issues #557 and #558. `learnings.md` section 10.4
  records the answer.

No product code exists. The spec is a draft in a pull request for the owner's review.

## Feature 00 design corrections (2026-11-24)

The design file contradicted the tree in five places. `features/00-contract/feature.md`
section 11 records the fix for each:

- `proptest` is this crate's own dev-dependency (`foundation_core` has none, and dev-dependencies are not transitive).
- The process types are `#[cfg(unix)]`, because `OwnedFd` does not exist on wasm.
- `SlaveHost` stays in feature 01.
- Feature 00 defines the opaque handle layer (`shared/handles.rs`); feature 02 adds behaviour.
- `foundation_auth` is a dependency, and the `secret_is_redacted` test leaves this feature.

## Owner corrections (2026-11-25)

Two corrections from the owner changed the design.

1. **The crate is `foundation_sandbox`.** It was `foundation_platform_sandbox`. The
   directory is `backends/foundation_sandbox`, and the version is 0.0.2.
2. **The programs and the provider facades live in that crate.** Both binaries are
   `backends/foundation_sandbox/src/bin/agent_sandbox.rs` and `agent_slave.rs`. The
   `Provider` facades are in `src/providers/`, behind the `provider` feature. Only the
   `Provider` trait stays in `foundation_deployment_platform`. Decisions D1, D4 and D11 are
   revised.
3. **(Superseded 2026-11-28 by spec 92 feature 08.)** A Cloudflare slave may be another
   Durable Object (DO). That DO answers `SlaveService` with agent turns against OpenRouter or
   the Cloudflare Model API. The driver id is `cloudflare-do`. It gives no
   operating-system isolation. Decision D16, feature 07 section 6.10, and feature 08's Worker
   hosts the class `ModelSlaveDo` beside `SandboxDo` and `SandboxIndexDo`.

## Feature 01: the slave core (2026-11-25)

Feature 01 is on the branch `spec77/f01-slave-core`, stacked on the crate rename
(`spec77/rename-foundation-sandbox`, pull request #824).

The crate gains `src/native/slave/` behind `#[cfg(all(target_os = "linux", feature =
"slave"))]`: `mod.rs` (`Slave`, `SlaveArgs`, `run`), `serve.rs` (UDS, TCP and vsock
acceptors, the HTTP/1.1 Connect server), `state.rs`, `pid1.rs`, `root.rs`, `exec.rs`,
`reaper.rs`, `files.rs` and `sys.rs`. `shared/host.rs` gains `SlaveHost`, `GuestMounts`
and `GuestPower`.

The `slave` feature links no C TLS library. The dependency change is in
`learnings.md` section 12.1: `foundation_http`, `foundation_connectrpc`, `foundation_iogate`,
`foundation_auth` and `foundation_db` gain a TLS-free feature set, and their default sets
keep today's behaviour. `foundation_netio` now compiles without a TLS provider, and
`Connection::from_stream_fd` wraps an accepted vsock descriptor.

The tests are `tests/slave/` in the crate's single test binary: the scenarios and the
property tests of feature section 7. They need Linux; `ci/packages.toml` runs them there
with `runs = ["", "slave"]` and keeps the contract tests on macOS and Windows.

Checks on the macOS host: see the pull request. The Linux test run is the pull request's
CI job.

## Feature 02: the control-plane core (2026-11-25)

Feature 02 is on the branch `spec77/f02-control-plane-core`, stacked on feature 01
(`spec77/f01-slave-core`, pull request #848) and, through it, on the crate rename
(`spec77/rename-foundation-sandbox`, pull request #824).

`src/shared/control/` is now a directory. `mod.rs` keeps the feature-00 interface and
adds one method, `SandboxHandle::run`, which captures the output of a command. The
`control` feature adds:

- `manager.rs`: `SandboxManager`, `ManagerConfig`, the registry, the driver choice,
  `restore` and `containers`.
- `create.rs`: the `#[task]` create state machine, the one deadline and the fault
  table of section 6.4.
- `record.rs`: `SandboxRecord`, the state machine, `RecordStore` and
  `MemoryRecordStore`.
- `slave_client.rs`: `SlaveClient`, the typed client of `SlaveService`.
- `handle.rs`: `exec_session`, `run_capture`, `write_file_stream`, `read_file_stream`,
  `LocalSandboxOps`, `RemoteSandboxOps` and the scoped `ExecFileCalls` client.
- `stop.rs`: the stop and kill stories and the watcher.
- `service.rs`: `ControlService`, `SandboxRpcClient` and `authorize`.
- `testing.rs` (feature `testing`): `SimDriver`, `ScriptedSlave`, `in_memory_connector`,
  `in_memory_control_transport` and the counting and failing stores.

The tests are `tests/control/` in the crate's single test binary. They run the real
slave client, codec and router in the same process with no socket. They need the
`testing` feature; the default `cargo test` builds them but runs none, so CI runs
`cargo test -p foundation_sandbox --features testing control_`. The wasm32 check
passes with the default features and with no default features.

Checks on the macOS host pass: `cargo check` for native, with `slave`, and for
wasm32 with and without the default features; `cargo test` (25 contract tests);
`cargo test --features testing control_` (62 control tests); `cargo fmt --check`;
and `cargo clippy --no-deps --all-targets` with `-D warnings`, with and without
`testing`. `ci/packages.toml` adds `testing` to the Linux, macOS and Windows runs.

The real slave process tests of feature section 7 (`control_slave_process_*`) are not
in this change: they need Linux with the `slave` feature, and this host is macOS. They
stay for the Linux CI job that feature 06 adds.

The review added two tests: `state_machine_model` (a small proptest of the state table
with `Exec`, `Stop`, `Kill`, substrate exit and lookup steps) and
`store_error_after_ready_is_logged` (a store that fails after `Ready`; the stop result
does not change and the manager stays usable).

Issue [#852](https://github.com/ewe-studios/ewe_platform/issues/852) (severity: high)
recorded the dropped-create defect: dropping the create receiver did not drop the pool
task, so the create guard of section 6.4 did not run at the drop. It is fixed in this
branch by a receiver-owned `CreateGuard`. Dropping the create stream or the create
future cancels the task, kills and cleans up any launched substrate, and removes the
record. `drop_create_receiver_cancels` and `drop_create_future_cancels` prove it: both
fail on `befb4397d` and pass after the fix.

## Feature 01 Linux CI fixes (2026-11-26)

The first Linux run of the slave tests (job of run 45541929114, commit `3c3eb07fa`) failed
in three groups. The branch now carries:

- #850 (`21c254bfe`), which rebuilds the wire details of a server error on the client.
  Every typed-error check passes without a slave change.

- The slave process of the tests is `tests/support/slave_main.rs`, a `[[bin]]` target
  (`test = false`, `required-features = ["slave"]`). Its `main` blocks `SIGCHLD` before
  any thread starts. A libtest test cannot be the slave: the harness runs it on a spawned
  thread and leaves the process main thread's mask clear, so `SIGCHLD` went there and the
  `signalfd` missed every child.

- A descriptor's readiness is cleared in the caller, before the I/O attempt, not before
  the wait. The shared selector is edge-triggered, so the old order erased the edge that
  the wake carried; a pending `SIGCHLD` or end of file then never woke the task. The
  output pump drains its pipe to `WouldBlock` before it parks.

- The exit watch no longer wakes on a finished output stream while the exit status is
  absent; that condition made it spin on one worker.

- A finished `exec_id` is remembered before the session leaves the table, so a signal
  that arrives just after `Exit` is accepted. `signal_bad_number` drops its stream
  instead of draining a one-minute program.

Residual pass on 2026-11-26:

- `stream_drop_kills` passes now. The HTTP/1.1 transport in `foundation_connectrpc`
  ends the exchange when the caller drops the response body (`StopOnDrop` sets a
  `ResumeSignal`, `StopDrive` ends the drive task and adds the signal to every wait).
  The exchange drops, the connection closes, the server sees the hangup, and the
  handler stream drops with the `Drop` that sends `SIGKILL`. Fail-then-pass: 1.67 s
  FAILED without the change, 0.42 s ok with it, Linux container. The crate goes from
  0.0.18 to 0.0.19 and every pin follows.

- Issue #866 (severity: medium) records the intermittent lost wake
  (`exec_output_property`, `input_model`). The branch does not close it.

- The full Linux run with `--test-threads=1` hangs at the first slave test,
  `slave::exec::drain_timeout`. The hang is pre-existing: it reproduces on
  `8ee13b8db` without this change, and the test passes alone in 0.87 s. Issue
  #867 (severity: medium) records it. The slave module alone (`-- slave::`) runs
  to the end: 35 pass; the ten `slave::files` cases fail for the missing
  `openat2` of this host, and `slave::input::input_model` hit #866 once.

- `slave::lifecycle::no_blocking_calls` failed: the source scan matched
  `Files::read`, a domain method, not a blocking descriptor read. The method is
  now `Files::read_file`. Issue #868 (severity: high) records it, and this change
  closes it.

- The real Linux job (run 45676172618) failed on two input tests:
  - `input_model` compared a repeat before the first chunk with an idempotent
    repeat. The slave applies `seq 0` there, as `Sequence::accept` says. The model
    now follows it, the case has its own test, and the seed is committed in
    `tests/slave/input.proptest-regressions`.
  - `input_queue_full_then_retry` depended on a one-second sleep in the child.
    `SlaveLimits::input_pipe_bytes` (default 64 KiB) now bounds the input pipe
    with `F_SETPIPE_SZ`, and the test stops the reader, fills the bounded storage
    by one chunk, and retries on a `Stdout` event, with no sleep.

  In the Linux container: the seven input tests pass; the queue test passes five
  times in a row (0.78 to 0.84 s each), and `input_model` passes three times.

Open: the lost wake of #866 stays intermittent; it is a wake race in the shared
HTTP/1.1 streaming path (`learnings.md` section 13.5). The two named stalls and every
typed-error check pass.
## Feature 03: the guest artifacts (2026-11-25)

Feature 03 is on the branch `spec77/f03-guest-artifacts`, stacked on feature 02
(`spec77/f02-control-plane-core`, pull request #851) and, through it, on feature 01
(`spec77/f01-slave-core`, pull request #848) and the crate rename (pull request #824).

`src/native/artifacts/` holds the store:

- `mod.rs`: `ArtifactStore`, `ArtifactSpec`, `ArtifactKind`, `ArtifactProgress`,
  `ArtifactUpdate`, `ArtifactStream` and the `Job` that both `ensure` and
  `ensure_with_progress` drive. The cache is `<cache_dir>/<kind>/<hash prefix 16>/` with a
  `.ready` marker, a `<entry>.tmp-<random>` build and a rename as the commit.
- `manifest.rs`: the pinned Alpine 3.22.8, Firecracker CI `v1.15` kernel 6.1.155 and
  Ubuntu 24.04 squashfs entries for both architectures.
- `fetch.rs`: the streamed download with a SHA-256 check, the status check first, the
  bounded error body, the download limit and the idle deadline from `ctx`.
- `tarball.rs`: the streamed unpack with the `..`/absolute check, the symbolic-link
  defence, the mode copy, the device skip and the byte and entry limits.
- `cpio.rs`: the deterministic `newc` writer.

`src/native/host.rs` adds `NativeFs`, the real `HostFs`. `HostFs` gains `rename` and
`create_file`. `HostConfig` gains `artifact_limits` (`ArtifactLimits`), and the `artifacts`
feature is in the default set. The native `foundation_netio` dependency keeps its base
features and takes TLS through `foundation_netio?/ssl`, so the musl slave build stays free
of a C TLS library.

The tests are `tests/artifacts/` in the crate's single test binary, with the fixtures under
`tests/fixtures/artifacts/`. They cover every row of feature section 7:
`cpio_golden` (checked one time with `cpio -tv`), `cpio_read_by_gnu_cpio`,
`cpio_is_deterministic`, `fetch_checks_hash`, `fetch_stops_at_limit`,
`fetch_reads_bounded_error`, `fetch_streams` (64 MiB with a recording writer),
`store_is_atomic`, `store_reuses_entry`, `store_concurrent_ensure`, `tar_rejects_escape`,
`tar_stops_at_limits`, `alpine_dir_real` and `ci_rootfs_real`. Two tests start every test
binary from one pool (`tests/pool/mod.rs`); the two support modules had started it twice
and the second start blocked.

The download uses the streamed exchange of `foundation_netio`. Two client defects appeared
during the work: `send_async` ended a large HTTPS body early (issue #861, the store does not
use it), and the exchange task pooled a `Connection: close` socket (issue #860, fixed in
this change). `learnings.md` section 14 has the details.

The real x86_64 Alpine 3.22.8 archive, with its pinned hash, unpacked through the store on
macOS: `bin/busybox` is a `0755` file and `usr/bin/yes` links to `/bin/busybox`. The two
real-download tests skipped on this host because the content delivery networks measured 13 to
17 KiB/s on 2026-11-25; `learnings.md` section 14.9 records the bounded probe. The Linux run
and a full-link run of the network tests are the pull request's CI job.

## Feature 04: the Firecracker API client (2026-11-26)

Feature 04 is on the branch `spec77/f04-firecracker-api-client`, stacked on feature 03
(`spec77/f03-guest-artifacts`, pull request #863) and, through it, on features 02 and 01
and the crate rename.

- `backends/foundation_sandbox/specs/firecracker-v1.19.yaml`: the vendored Firecracker
  Swagger 2.0 file, commit `778a26c`, API version `1.19.0-dev`, with `specs/README.md`.
- `artefacts/cloud_providers/firecracker/openapi.json`: the OpenAPI 3 form.
- `scripts/openapi/swagger2openapi.py`: the shared Swagger 2.0 converter. The Docker script
  is now a thin wrapper, so one implementation converts both specifications.
- `backends/foundation_sandbox/build.rs`: the generator declaration and the staleness
  check. On a stale tree it regenerates `src/native/firecracker/generated/`.
- The generator gained three opt-in rules: inline string enums with renames, optional
  fields that are absent when `None`, and error-response schemas. The rules are off by
  default, so the other providers keep their committed output.
- `src/native/firecracker/client.rs`: `FirecrackerClient` and `FirecrackerLimits` over a
  Unix domain socket. Each call races the generated request with the injected timer at
  `rpc_timeout`. A non-2xx answer becomes `SubstrateApi` with the vendor `fault_message`;
  a silent server becomes the new `ApiTimeout` error.

The tests are `tests/firecracker/` in the crate's single test binary. They use a mock HTTP
server on a Unix socket. The time-out test uses `SimulatedClock`; no real sleep bounds a
call. `generator_is_stable` is `scripts/sandbox/check-firecracker-gen.sh`: it hashes the
generated tree, runs the build script again and compares the hash.

Checks on the macOS host pass: `cargo check` for native, with `firecracker`, for wasm32,
with no default features and with `--no-default-features --features libkrun`; `cargo test`
(66 tests); `cargo test --features testing` (128 tests); `cargo fmt --check`; and clippy
with `-D warnings` for `foundation_sandbox`, `foundation_openapi` and
`foundation_codegentools`. The generator script passes.

`types_match_real_firecracker` needs the `firecracker` program and `/dev/kvm`; this host has
neither, so the test prints a skip message. The Linux CI job runs it. All other tests run on
macOS and Linux. Windows compiles the generated module but not the client.

The change also moves three crate versions: `foundation_openapi` 0.0.8 to 0.0.9,
`foundation_codegentools` 0.1.7 to 0.1.8 and `foundation_sandbox` 0.0.5 to 0.0.6.

Issue [#864](https://github.com/ewe-studios/ewe_platform/issues/864) (severity: low) records
a finding: the committed Docker OpenAPI artefact is stale relative to its script and YAML.
The shared-script move is behaviour-preserving; the stale value predates this change.

## Feature 05: the Firecracker driver (2026-11-26)

Feature 05 is on the branch `spec77/f05-firecracker-driver`, stacked on feature 04
(`spec77/f04-firecracker-api-client`, pull request #865) and, through it, on #863, #848 and
merged #824.

- `src/native/firecracker/driver.rs`: `FirecrackerDriver`, `FcPlan`, the launch state
  machine `FcLaunch`, `ConfigStep`, `FcHandle`, the boot argument builder, the host probe,
  the stale run-directory sweep and the `FirecrackerApi` trait with its factory. The module
  is behind the `firecracker` feature and `cfg(target_os = "linux")`.
- `src/native/host.rs`: `NativeProcessSpawner` (one dedicated thread, `PR_SET_PDEATHSIG`,
  empty environment, `/dev/null` input, log files), `NativeConnector` (Unix, TCP and the
  Firecracker vsock with the `CONNECT <port>` preamble), `SandboxHost::native` and
  `HostConfig::discover` with the documented source order.
- `src/native/platform.rs`: `NativePlatform` and `dyn Platform::as_native`.
- `foundation_netio`: `HttpClientBuilder::unix_socket_preamble`, the preamble step in the
  Unix connect path, `HttpClientBuilder::unix_read_timeout`, and three tests.
- `ci/sandbox.toml`: `min_firecracker_version = "1.15.0"`, the version of the CI artifact prefix; the build script reads it into
  `FOUNDATION_SANDBOX_MIN_FIRECRACKER_VERSION`.
- Tests: `tests/firecracker/driver.rs` (23 simulation tests), `tests/firecracker/e2e.rs`
  (the real microVM tests, Linux with KVM) and `tests/native_host/` (7 tests on macOS and
  Linux, 2 more Linux-only).

Checks on the macOS host pass: `cargo check` (default, with `firecracker`, for
wasm32-unknown-unknown and with no default features), `cargo test` (73 tests), `cargo test
--features testing` (135 tests), `cargo fmt --check`, clippy with `-D warnings` for
`foundation_sandbox` and `foundation_netio`, and the three `foundation_netio`
`unix_socket_preamble` tests. The driver is Linux only, so the macOS test run does not
compile it; during development it ran with a temporary `cfg(unix)` gate and its 23
simulation tests passed. The Linux continuous integration (CI) image compiles the driver and
its tests, clippy with `-D warnings` passes for all targets with the `testing` feature, and
the 33 driver and native side-effect tests pass there, the two Linux-only process tests
included.

The real microVM tests need Linux with `/dev/kvm`, the `firecracker` program and the slave
program. This host has no `/dev/kvm`, so those tests print a skip message. The CI job of
feature 06 runs them and records the boot time and the oldest Firecracker version.

The change moves two crate versions: `foundation_netio` 0.0.18 to 0.0.19 and
`foundation_sandbox` 0.0.6 to 0.0.7, with every consumer.

Issue [#872](https://github.com/ewe-studios/ewe_platform/issues/872) (severity: medium)
records that the generic `SandboxSpec::validate` does not enforce
`Capabilities::max_vcpus`; the Firecracker driver checks the value in its `Prepare` state.

## The chain merges and the decision-16 correction (2026-11-26)

Features 00 to 05 and the two fixes merged into `master`:

- `5329c1c46` merge `fix/sync-target-tables`;
- `9928e2aea` merge `spec77/f01-slave-core`;
- `9a6f64274` merge `spec77/f03-guest-artifacts`;
- `d1d79a0cf` merge `spec77/f04-firecracker-api-client`;
- `6fc3b8c34` merge `spec77/f05-firecracker-driver`;
- `7ba24e558` merge `fix/registrar-proto-reuse`.

`scripts/ci/sync_release_tree.py` then set every path requirement to the tree version and
regenerated 28 nested lock files (`5f1c6362e`).

The full check of the merged tree is the `check.yaml` run with `packages=all`. A run
cancelled by a newer push is not a failure (specifications rule 2). The run of the final
commit is the record.

The feature 07 and feature 08 documents now agree with decision D16. One part was not
written down before: where each piece lives.

**Historical record (2026-11-25). Superseded 2026-11-28 by spec 92 feature 08.** A model
runtime is not a sandbox, and a turn does not travel on `exec`.

| Piece | Owner |
|---|---|
| `DoSlaveConnector`, `ModelSlave`, `ModelClient`, `CloudflareDoDriver`, `SlaveEndpoint::CloudflareDo` | feature 07 library, `shared/cloudflare/` |
| `ModelSlaveDo` (the `#[durable_object]` wrapper), `WorkerModelClient`, the `SLAVE` and `AI` bindings | feature 08 Worker |

The other corrections:

- `DoControlPlane::open` builds the manager with **two** drivers and one connector that
  dispatches on the endpoint. Before, it named one driver and one `PortConnector`.
- The `CloudflareAi` backend uses the `AI` binding and needs no key. Only `OpenRouter`
  reads a key, from the `Ctx` environment entry that `ModelConfig.api_key_entry` names.
- The model tests use a local fake model server. A model key is not in CI.

Issue [#880](https://github.com/ewe-studios/ewe_platform/issues/880) (severity: low)
records that `worker` has nine crate-local declarations, no `[workspace.dependencies]`
entry, and a lock at 0.8.5 while the latest stable is 0.9.0.

## Feature 06: the programs, the RPC server and the Provider (2026-11-27)

Feature 06 is on the branch `spec77/f06-programs-rpc-provider`, from `master` at
`35cd63630`, as pull request #881. Commits `4b9e2de92` and `22cff605a`.

- `src/bin/agent_sandbox.rs` and `src/bin/agent_slave.rs`; the slave binary needs only
  `slave,cli`.
- `src/cli/`: `SandboxCli`, `SlaveCli`, `run(ctx, cli) -> i32`, `parse_listen`,
  `parse_connect`, exit codes 64, 69, 125 and 1, signal handling, progress lines.
- `src/native/serve.rs`: `SandboxService` on a Unix domain socket (mode 0600, stale-file
  handling, path limit) and on TCP (constant-time bearer check, no start without a token).
  `bind_control`, `serve_bound` and `serve_control_with` let a test read the port that the
  kernel gives.
- `src/native/connect.rs`: `ConnectAddr` and `SandboxRpcClient::connect` for `unix:`,
  `tcp:` and `http(s)://`.
- `src/providers/` behind the `provider` feature.
- `foundation_deployment_platform`: `ProviderId::Firecracker` and the `sandbox` feature.
- `sandbox-e2e.yaml` (Firecracker 1.15.0, KVM, mise slave build, `EWE_SANDBOX_E2E_REQUIRED=1`),
  `ci/packages.toml` runs, the `agent` profile, the `sandbox:slave` task, `docs/sandbox.md`.
- Versions: `foundation_sandbox` 0.0.8 and `foundation_deployment_platform` 0.1.9.

The checks on the macOS host pass: 149 tests with `cli,provider,testing`, clippy with
`-D warnings`, the wasm32 check, both musl checks, and `sync_release_tree.py --check`.

The agent did not update this file, because the coordinator held uncommitted edits here and
asked for explicit paths only. This section is that update.

**Not done, and why:**

| Item | Reason |
|---|---|
| `rpc_create_dropped_cleans_up`, `rpc_input_duplicate_and_gap` over a real Unix domain socket | The simulation half exists in feature 02. The real-socket half needs a Linux run. |
| `token_never_logged` | No tracing-capture dev-dependency. A source scan is a cheaper proof. |
| `cli_remote_flow`, `cli_run_*`, `provider_e2e_firecracker` | They need Linux with KVM. |
| `agent_sandbox_cli.rs` as the test path | The tests live in `foundation_sandbox/tests/`, where the binary is built. |
| The musl static-link `file` check | Only `cargo check` for both musl targets ran on macOS. `mise run sandbox:slave` runs it on Linux. |

The source scan of invariant I12 treats `src/cli/` as a boundary, because
`cli::sandbox::run` is the body of the `agent-sandbox` main function. The test documents
this.

## The Durable Streams study and feature 18 (2026-11-27)

`research.md` records how `durable-streams-cloudflare` keeps its Cloudflare bill low. Two
findings shape our design:

1. A DO has one alarm. The project sets it to an absolute time for the expiry of a session.
   Our idle deadline uses the only alarm, so a second deadline must share it.
2. Every dollar figure in that project is an arithmetic model. The hit rates are measured;
   the totals are not. The techniques are tested; the saving is an estimate.

Feature 18 adopts two techniques: a lifetime limit that shares the alarm, and a
`stream_max_duration` bound on an open `Exec` stream. Hibernation behind a WebSocket is not
adopted, because `SandboxService` is RPC over HTTP. The edge cache of `Probe` and `List`, the
Analytics Engine view and in-isolate coalescing wait for a later feature.

## Feature 08: the Worker and the deployment (2026-11-27)

Feature 08 is on branch `spec77/f08-cloudflare-worker`, from feature 07, with feature 06
merged in. Commit `02fb725e4` is the first complete state.

- Routing: `shared/cloudflare/routing.rs` with the property test.
- Deployment: `foundation_deployment_cloudflare/src/deploy/{mod,plan,host,foundation,wrangler}.rs`,
  both adapters, and `tests/deploy_plan.rs` (8 tests).
- Provider: `ProviderId::CloudflareContainer` and `SandboxDeploymentProvider::cloudflare`.
- Worker: `infrastructure/sandbox_worker/` with the entry, three DO classes, the model client,
  `wrangler.toml`, the image, the README and `test/run.sh`. `worker-build --release` succeeds.
- End to end: `tests/e2e_cloudflare/` (they print the reason and return without a URL).
- CI: the `sandbox-cloudflare` job in `sandbox-e2e.yaml`.

Local checks: 69 sandbox tests, 12 deployment tests, 4 provider tests, clippy clean, the wasm
check clean.

The review and two fix rounds closed thirteen issues: #910 (the multipart upload body),
#911 (the container-application operations), #912 (the container route), #914 to #921, #933
(the parallel test hang) and #934 (the route and deployment request shapes). The change is
pull request #936.

#913 is fixed here: the specification named the `ewe_deployables::cloudflare` module that
spec 70 feature 22 removed. #935 records that a promoted Worker URL needs the account
subdomain.

## Feature 06: the end-to-end job timeout (2026-11-27)

The `sandbox-e2e` job of pull request #881 ran its full 60 minutes and was cancelled. The
job now allows 90 minutes and caches the musl slave build under a key that names the
operating system and the `agent` profile (`611e7a77c`). No test changed. A cancelled run is
not a failure (specifications rule 2).

## One combined pull request (2026-11-27)

The owner asked for one pull request instead of twelve. Branch `integration/spec77-spec83`
merges features 06, 07, 08, 09, 10, 11, 12, 13, 17 and 18 (and the spec 83 branches below)
into `master`. It is pull request #1009. The twelve earlier pull requests are closed with a
pointer to it.

The integration resolved the conflicts between the feature branches: one `ProviderId` and one
`DriverId` union, one `Cargo.toml` per crate with every feature, one `ci/packages.toml` with
every run, and the later `extract_path` that accepts a full URL. It also found and fixed a
test that expected the old 404 and a nested-driver timer that used the native module.

Checks on the branch: 302 sandbox tests, the agent-rpc suites (including 17 Cloudflare tests
and the 4 simulation tests), the deployment and keystore suites, the wasm checks, and the
lockfile checks. The CI matrix is the proof for the real Firecracker, Docker, Cloudflare and
image-import paths.

## Merged (2026-11-27)

The owner merged the combined pull request #1009 into `master` as `348620340`, and the
dependency pull request #1040 as `811d4682b`. Spec 77 features 00 to 15 and spec 83 features
00 to 08 are on master. Feature 16 stays a draft.

The full `check.yaml` run with `packages=all` on `348620340` is the proof for the real
Firecracker, Docker, Cloudflare and image-import paths; its failures, if any, are routed by
component.

## Feature 16 is rejected (2026-11-27)

The owner rejected the Docker Sandboxes product driver (`sbx`) and closed it out: the
feature file says `status: rejected`, the requirements table and the graph drop it, and
decision D18 records the reason. The Docker Sandboxes product stays unsupported.

## A cold container start retries before it reports an exit (2026-11-29, #1361)

`test/live.sh` failed a create sometimes with `SubstrateExited { code: None }`.
The Cloudflare `ContainerApi::wait_for_exit` reported an exit before the cold
container was ready, and the create treated every exit as final.

The create now restarts the substrate when all of these are true:

- the exit has no code,
- it has no signal,
- it is not forced,
- the restart count is below `SandboxLimits::start_retry_attempts`,
- the boot deadline has not passed.

`SandboxLimits` gains two fields with documented defaults:
`start_retry_attempts` (2) and `start_retry_backoff` (250 ms, doubled on each
retry and capped by `boot_timeout`). Each retry logs the substrate log tail.
A coded, signalled or forced exit is a real failure and is reported at once.
`SubstrateHandle::restart` is the new seam; its default returns `Ok(false)`,
and the Cloudflare container handle implements it.

Tests: `tests/control/create.rs` proves a substrate that exits twice with no
code and then stays up, one that never stays up (the typed error after two
restarts), and a coded exit that is not retried. The restore path has the same
gap and is recorded in #1372.

Live proof (2026-11-29): the preview Worker `fix1361-1795949495` ran
`examples/cf-sandbox-demo/test/live.sh`. All 20 steps passed. The first create
took 4 s, and the two-sandbox create took 3 s. Exec, file write and read, the
Workers AI turn, the OpenRouter turn, the central chat and destroy-all passed.
The script deleted the Worker and its container and proved that nothing
remains.

## The launch retries a cold container start (2026-11-29, #1378)

A matrix deploy failed once with `the substrate exited during the start (code
None)` even though the branch had the readiness retry. The deployed demo branch
`fix/create-storage` at `7a23386e7` does not contain the retry: a search for
`start_retry_attempts` on that branch finds nothing. The failure is still a
real risk, so the retry now starts in the driver launch.

- The Cloudflare driver's `start` and `settle` steps retry a start error and an
  exit inside `SandboxLimits::start_settle` (default 200 ms). The attempts and
  backoff are `start_retry_attempts` (default 2) and `start_retry_backoff`
  (default 250 ms, doubled and capped by `boot_timeout`).
- The launch and the readiness wait share one budget.
  `SubstrateHandle::start_restarts` reports the launch attempts, and the create
  starts its readiness retry count from that value.
- Each start attempt gets its own `boot_timeout` readiness window. An exit
  after an earlier window still retries.
- The typed error is kept when every attempt fails.

Tests: three launch cases in `tests/cloudflare/driver.rs`: an exit twice and
then success, an exit on every attempt, and a start error then success. The
control create suite keeps its 96 tests.

Live proof (2026-11-29): the preview Worker `fix1378-1795953799` ran
`examples/cf-sandbox-demo/test/live.sh`, which has no create retry. Three
container creates passed: the first in 3 s, the next two in 4 s. All 20 steps
passed, 0 failed. The script deleted the Worker and its container and proved
that nothing remains.

## The master `sandbox-e2e` job (2026-11-30, #1432 to #1459)

The job failed 17 tests after pull request #1427. The same 17 failed before it
(run 46365492222), so #1427 did not cause them. #1427 made the runner devices
usable and added a start report, and the report showed the real causes.

- The slave read `/proc/cmdline` before `/proc` was mounted (#1432). Every
  microVM exited with `no listen address`. `pid1::mount_kernel_file_systems` is
  now a separate step that the command-line parser calls first.
- `agent-fc-net` mapped the overflow identifier 65534 (#1433). The uid map
  write returned `EPERM`. The helper now reads the identifiers before the
  `unshare` call, and its errors name the failed step.
- A child of a PID 1 slave exited at once (#1439). The parent-death guard read
  parent PID 1 as a dead parent, so the nested control plane could not start
  Firecracker. The guard now compares the child's parent with the process that
  spawned it.
- The guest root bind-mounted the kernel file systems by type (#1443).
  `sysfs` gave a missing `/sysfs`, so every `Prepare` failed. The bind sources
  are now `/proc`, `/sys` and `/dev`.
- The program check followed an absolute guest link outside the root (#1445).
  Alpine's `/bin/echo` then looked missing. The check now uses
  `RESOLVE_IN_ROOT`.
- The network request sent the optional `mtu`, which Firecracker 1.15 rejects
  (#1446). The request leaves it unset.
- Process identifier (PID) 1 kept the kernel name `init` (#1447). The slave now
  names itself `agent-slave`.
- The read-only end-to-end test used a work directory that the image lacks
  (#1448). It uses `/root`.
- The serve watchdog counted the shared test-pool wait as a hang (#1449). The
  bound now starts after the set-up.
- `serve_with_acceptor` left each accepted connection blocking (#1455). An idle
  keep-alive read held a pool worker and starved the `run` stream. The accepted
  connection is now non-blocking.
- A lost readiness edge parked a task for ever on the runner (#866). The
  slave's readiness wait now polls the descriptor once per reactor interval.
- A second `Run` call on a network guest stopped at the transport connect
  (#1457). The host-network test checks the interface and the link in one
  command; the second call stays open in the issue.
- The `spawn_kill_with_parent` test counted a zombie as live (#1459). It now
  reads `/proc/<pid>/stat` and treats state `Z` as ended.
- `clone_file` had no sparse copy (#1434). A snapshot of a sparse image wrote
  its full size on ext4. The copy now uses `SEEK_DATA` and `SEEK_HOLE`.
- The `path_escape` test asserted the rule before #1154 (#1435). It now keeps
  the escape cases and proves that a relative path joins the work directory.
- The guest-network helper needs `CAP_NET_ADMIN` for the TAP creation. A file
  capability on the helper blocks `unshare(CLONE_NEWUSER)` with `EPERM` (run
  46472307405), so the helper now runs as the plain runner user, makes a user
  and network namespace and holds the capability as root inside them. A root
  helper makes the network namespace alone; a container that denies it falls
  back to the user namespace. The workflow grants no capability to the helper
  and fails if one is present. The helper's standard error goes to `helper.log`,
  apart from the guest console, and the test prints it on failure with the
  console head and tail.
- The unpack commit had no limit. It removed the session from the map at its
  start, so the idle sweeper could not end it, and a child that never exits held
  the caller for ever (rule 8). The commit now races the child result against
  the configured idle timeout and kills the child on expiry. A test-only stage
  map and the child kernel state show where a stuck writer is.
- The host-network command has a 15 s time limit and prints the guest route and
  address-resolution-protocol (ARP) tables, so a dead link reports the guest
  state instead of consuming the call deadline.

The last run was 46435675997: 368 passed and 2 failed (`e2e_host_network`
and `unpack_writes_park_on_a_slow_reader`). Run 46446074016 measured the two
changes above.

Run 46446221354 passed 367 and failed 3:

- `e2e_host_network` ran the guest command. The guest had `eth0`, the default
  route and the on-link route, and an empty ARP table, so the link sent no
  answer. The command ended at its 15 s limit.
- `e2e_kill_parent_kills_vm` counted the zombie of the killed virtual machine.
  The test now reads `/proc/<pid>/stat` like `native_host` does.
- `unpack_writes_park_on_a_slow_reader`: all eight commits were at stage 1, all
  eight children were asleep in `read`, and the test process held no input
  descriptor. The input readiness registration keeps the pipe end referenced;
  the commit now drops it before it waits.

The service thread now writes `network.log` with the frame counts, and the test
prints it with the helper log and the console.

Run 46456829031 failed the same three tests with more detail:

- `e2e_host_network`: `frames_in=13 frames_out=1 accepted=0`. The guest sent
  frames, the stack wrote one back and no connection was accepted. The logs now
  keep the first frames in each direction, and the guest prints six interface
  counters and its address table before and after the connection.
- `e2e_kill_parent_kills_vm`: the virtual machine was genuinely alive. The
  Firecracker program had a file capability, and the `exec` of a binary that has
  one clears the parent-death signal. The workflow grants no capability to the
  Firecracker program; the helper sets its own parent-death signal from
  `--parent`, and a non-root helper gives Firecracker the capability as root in
  its user namespace.
- `slave::unpack::unpack_writes_park_on_a_slow_reader`: all commits were at
  stage 1 with the children asleep in `read`; the input readiness registration
  kept the pipe end open. The commit drops it before the wait.

Run 46472307405 passed 369 and failed 1: `e2e_host_network`. The helper answered
`make the private namespaces: Permission denied` because a file capability on it
blocked `unshare(CLONE_NEWUSER)`. The workflow now grants no capability to the
helper, and the user namespace gives the capability instead.

Run 46482053419 passed 369 and failed 1: `e2e_host_network`. The frame dumps
showed the tap and layer 2 working: a correct ARP reply, then the guest's IPv4
SYN to the host MAC, and no SYN-ACK. A virtio-net guest offloads the TCP
checksum, and the packet-socket tap reads the frame before the kernel completes
it; the stack dropped the SYN. The Ethernet device now reports
`Checksum::Tx` (compute outbound, do not verify inbound); the IP medium keeps
full verification. The relay and its listener run in the control plane, not in
the namespace.

The pull request is #1436.

## The merge with master (2026-12-01)

The branch merged master `9dd331997`. The failures that remained after the merge
were master's own: the time-source guard, the installer fixture copy, the Python
planner tests and clippy or doc-test lints in seven crates. The pull request fixes
them so its audit can pass. The sandbox failures in the same audit belong to
master, which lacks this branch's fixes, and are resolved by the merge.

## In progress

Feature 06 is pull request #881. Feature 07 is pull request #901, after a fix round for
issues #885 to #891 (the streaming handler, the port deadline, the CI feature gate, the
container service calls, the error cap and the exec id). Both wait on continuous
integration (CI).

Features 00 to 05 are on `master` and their tests pass in CI.

## Next

1. Feature 07 (the Cloudflare control plane, library): pull request #901, in review.
2. Feature 08 (the Worker, the deployment and the end-to-end path): MVP-B, pull request
   #936.
3. Feature 09 (the libkrun driver): pull request #925, in review.
4. Feature 18 (the lifetime deadline and the stream bound): pull request #964.
5. Spec 83 feature 04: pull request #909, in review.
6. Feature 10 (the Docker driver): pull request #946, in review. The real engine subset passes.
7. Feature 17 (the Cloudflare Sandbox product): pull request #962.
8. Feature 12 (sandbox images): pull request #982.
9. Feature 13 (container image source): on branch `spec77/f13-container-image-source`, from
   feature 12, with feature 10 merged.
10. Feature 14 (the Sandboxfile builder): branch `spec77/f14-sandboxfile-builder`, merged
    into pull request #1009.
11. Feature 15 (registry pull): branch `spec77/f15-registry-pull`, merged into pull request
    #1009. No spec 77 feature branch remains.

## 2026-12-12. Feature 11 (nested sandboxes) is dropped

The owner dropped [feature 11](features/11-nested-sandboxes/feature.md) on 2026-12-12.
Nested sandboxes are not supported. The feature file stays as history with `status: "dropped"`.
Decision D7 is dropped. The create command no longer offers the `nested` target.
The nested-drop task removes the code and tests in the same change.

## Milestones

| Milestone | Features | Features deep (longest path) | State |
|---|---|---|---|
| MVP-A: a command runs in a Firecracker microVM through `agent-sandbox`, the library, RPC and a `Provider` | 00 to 06 | 4 (00, then one of 01 to 04, then 05, then 06) | not started |
| MVP-B: the same calls work against a Cloudflare Worker | 07, 08 | 2 more (07 can start after 01 and 02; 08 also needs 06) | not started |
| Phase 2: libkrun, Docker, Cloudflare Sandbox product, lifetime and stream cost | 09, 10, 17, 18 | 1 to 2 more each | not started |
| Draft, not scheduled: Docker Sandboxes product | 16 | 1 more after 10 | draft |
| Phase 3: sandbox images | 12, 13, 14, 15 | 4 more | not started |

## What was checked while the spec was written, and what was not

Checked by a command in the specification session:

- `foundation_nativeapis` with the `fd` feature compiles for `x86_64-unknown-linux-musl`.
- `foundation_deployment_platform` does not compile for that target with default features
  (a C dependency through TLS).
- `foundation_deployment` depends on `foundation_db`.

Taken from source code and documents, with file and line in `learnings.md`: every
Firecracker, libkrun, libkrunfw, Cloudflare and `worker` crate fact.

Not run: no microVM, no container and no Worker was started. The session had no
`/dev/kvm`. The first real run of each driver is in its feature, and each feature's "Done
when" needs that run.

## Things a feature decides by a run

These are not open design questions. The design does not depend on the answer; the feature
records the value.

| Feature | Value to record |
|---|---|
| 05 | The boot time; the oldest Firecracker version that the real tests pass on. |
| 06 | The size of `agent-slave` for each target. |
| 08 | Whether `wrangler dev` keeps a container across a restart (the test accepts both). |
| 09 | The boot time on Linux and macOS; the libkrun version of each run. |
| 12 | Which hosts have a libkrun with block support. |
| 16 | The `sbx` version of the first real run; the template name for the README; whether the slave stays when the `sbx exec` client stops (the test accepts both). |
| 17 | The digests of the two pinned images. |

## Open questions for the owner

Known layout difference: features 03, 04 and 09 have the story, context, rules and
scenario sections with letters (A to D) between "1. Goal" and their numbered technical
sections; the other features use the nine numbered sections of the skill. The content is
the same. A renumber is a mechanical edit for a later pass.

Requirements section 10.2: every question is closed. Q2 is decided: the Docker client stays
`foundation_deployment_docker`, and a rename is a separate change. Q1 and Q3 are closed
(decisions D10 and D11). Q5 is closed: the 2026-11-14 pass added the `start.md` files. Q4 is
closed by decisions D15 and D17: a signed secret or Cloudflare's own mTLS, through the
`Secret` of spec 86 and the `CfMtlsAuth` of spec 87.

- 2026-11-15 (sixth note): "the core idea is `DynNetClient` is the platform agnostic way",
  and "and connectrpc already builds on it". So `RuntimeFetch` leaves this specification
  completely. `CloudflarePlatform` holds the `Ctx`, the two controls and the container
  control; it carries no HTTP client. Section 6.0 says why: `HttpClient`, `DynNetClient`,
  `HttpClientBuilder::build()` and `H1Transport` already exist on both targets, so a wrapper
  around the raw JavaScript `fetch` repeats a solved problem. Feature 07 section 6.5 makes
  `ContainerPortTransport` a thin wrapper over `H1Transport`. Feature 08's Worker entry is
  `foundation_http`'s `HttpApp<Arc<dyn CfServe>>`. Spec 85 was rewritten for the same reason:
  it now fills four gaps inside the existing types instead of adding a transport.

## Findings to file as GitHub issues

Decision D9: no issue is filed while the spec is in review. Feature 06, section 6.10, has
the list to file when the owner approves.

## Firecracker command-line demo

The [runnable demo](../../../backends/foundation_sandbox/examples/firecracker-sandbox-demo/README.md) builds a guest image from an empty directory.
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

## Stream lifetime process cleanup

The required Linux run passes `cloudflare::stream_cost_linux::stream_cap_kills_program`.
The test starts a real slave through its Unix domain socket. It exercises the control plane cap.
The stream ends with `deadline_exceeded`. The original process is gone, and another guest command runs.
The deployed Worker also passes the required stream deadline test.
The guest starts process 11. The Worker returns `deadline_exceeded`.
The guest removes process 11, runs a second command, and stops.
The account lists no temporary container app or image after cleanup.
The deleted Worker URL returns HTTP 404.
[Linux check](https://github.com/ewe-studios/ewe_platform/actions/runs/47831761745/job/146672349369)

## Unified sandbox command

[Feature 19](features/19-unified-sandbox-command/feature.md) defines one command for host and guest roles. Implementation starts with the command dispatcher.

The host and guest now share a Clap dispatcher in the feature worktree.
The host starts Valtron after command selection. The guest sets its signal mask before it starts threads.
Seven Linux command tests pass. They cover both command names, guest startup, driver roles, and exit codes.
The local macOS build awaits the shared Cargo lock.
[Linux command results](https://github.com/ewe-studios/ewe_platform/actions/runs/47841810088/job/146709827508)

## Feature 19 native launch work

- Linux prefers Firecracker. macOS prefers libkrun. The `krun` and `libkrun` names select the same driver.
- The native executable is `agent_sandbox`. The Linux guest artifacts are `agent_sandbox-x86_64` and `agent_sandbox-aarch64`.
- The Firecracker demo builds a Linux x86-64 host executable and an x86-64 static Linux guest.
- All launch paths use the `agent_sandbox` executable and select its role.
- The Linux runner checks the Firecracker kernel and image from a downloaded build artifact.
- The first Linux host build fails in the Docker launch path. The corrected build and command checks pass.
  [Closed build issue](https://github.com/ewe-studios/ewe_platform/issues/1599)
- A fresh Linux Kernel-based Virtual Machine (KVM) run builds the kernel and static x86-64 guest executable.
- The separate KVM job verifies the downloaded artifact and runs `agent_sandbox install --driver firecracker`.
- Both guests boot Linux 6.1.155 as `/init slave`. Each guest returns its own file and validates a public certificate.
- Both guest services reply from the host. One service stays available after the other guest stops.
- Both run directories and published ports disappear after a clean shutdown.
  [Artifact](https://github.com/ewe-studios/ewe_platform/actions/runs/47850298465/artifacts/16076085194) · [KVM job](https://github.com/ewe-studios/ewe_platform/actions/runs/47850298465/job/146751526269)
- The same Linux run passes 393 sandbox tests. Its process identifier 1 test includes extra Firecracker boot arguments.
  [Linux sandbox test job](https://github.com/ewe-studios/ewe_platform/actions/runs/47850298465/job/146737128146)
- The first Fedora libkrun check starts a container with closed standard input. No guest command runs.
- The corrected Fedora check passes. The guest prints Linux x86_64, exits with status 7, and leaves no run directory.
  [Test harness issue](https://github.com/ewe-studios/ewe_platform/issues/1603) · [Linux libkrun rerun](https://github.com/ewe-studios/ewe_platform/actions/runs/47854797160/job/146752787271)
- The macOS proof uses libkrun 1.19.8 and the checksummed Alpine arm64 root file system.
- The library provides all 13 runner symbols. The signed host build and guest boot wait for the shared Cargo target.

### Installer

- The release build stages only `agent_sandbox` for each of the four host targets.
- Linux targets are `x86_64-unknown-linux-gnu` and `aarch64-unknown-linux-gnu`.
- The macOS target is `aarch64-apple-darwin`. The Windows client target is `x86_64-pc-windows-msvc`.
- The Unix packages include static `x86_64-unknown-linux-musl` or `aarch64-unknown-linux-musl` guests.
- The installer places Firecracker at `<cache>/tools/firecracker`.
- The installer places the Linux guest at `<cache>/tools/guest/<arch>/agent_sandbox`.
- Bash syntax and release workflow checks pass. Both Firecracker release checksums match the downloaded files.
- The executable verifier accepts both Firecracker target files and rejects the wrong processor.
- Local Rust checks wait on the shared Cargo package cache lock.
- Linux and Windows pass the installer unit checks. The macOS check waits for a runner.
  [Installer unit check](https://github.com/ewe-studios/ewe_platform/actions/runs/47844688838)
- Hosted package checks for all four targets run against the integrated source.
  [Sandbox package check](https://github.com/ewe-studios/ewe_platform/actions/runs/47850055994)
- Guest boots through the packaged installer and a Windows remote connection need runtime proof.

### Single command and installation task

Cargo metadata lists one product target, `agent_sandbox`, and two test fixtures.
The host and guest use the same command name. The images start the guest with the `slave` role.
The `install` command invokes the registered `sandbox:install` task.
A typed host caller uses the same installation function and task context.
Only the native installer feature enables `foundation_tasks`.

- The updated caller scripts pass shell syntax checks.
- A hosted Arm64 build verifies the static guest before the host build needs rustfmt.
- A hosted Windows build completes after it uses the short Cargo home.
- The local compile and test commands wait on the shared Cargo package cache lock.
- The Linux command job passes 24 command-line tests and 7 installer tests.
- The locked Linux guest graph excludes `foundation_tasks`. The resolved lockfile matches the committed file.
  [Linux command and task check](https://github.com/ewe-studios/ewe_platform/actions/runs/47849897523/job/146736113376)
- Windows passes 16 command-line tests and 5 installer tests.
  [Windows command and task check](https://github.com/ewe-studios/ewe_platform/actions/runs/47849897523/job/146736113377)
- macOS passes 17 command-line tests and 7 installer tests.
  [macOS command and task check](https://github.com/ewe-studios/ewe_platform/actions/runs/47849897523/job/146736113550)
- The Linux x86-64 and Arm64 packages contain one command and pass both installation runs.
- Both packages verify the static guest, reuse both installed files, and discover them during a later check.
- Both package hosts report missing Kernel-based Virtual Machine (KVM) access.
  [Linux x86-64 package](https://github.com/ewe-studios/ewe_platform/actions/runs/47850055994/job/146738768965)
  [Linux Arm64 package](https://github.com/ewe-studios/ewe_platform/actions/runs/47850055994/job/146738768938)
- The Windows package passes. It reports a missing Linux endpoint with setup instructions.
  [Windows package check](https://github.com/ewe-studios/ewe_platform/actions/runs/47850055994/job/146738768813)
- Two macOS package attempts were cancelled before a runner began the package steps.
  [Package matrix](https://github.com/ewe-studios/ewe_platform/actions/runs/47850055994)
- The release generator and Windows path fixes pass their setup checks.
  [Closed build settings issue](https://github.com/ewe-studios/ewe_platform/issues/1596)
- The workspace lock includes the optional task dependency. The locked Linux build passes.
  [Closed dependency lock issue](https://github.com/ewe-studios/ewe_platform/issues/1601)

## Closure evidence for pull request #1567

The clean example builds the kernel and guest image in one job. A second job
verifies the downloaded artifact and installs Firecracker with `agent_sandbox install`.
Two guests reach the internet and serve Python requests. Both listeners are removed.
[Build proof](https://github.com/ewe-studios/ewe_platform/actions/runs/47850298465/job/146737127372)
[Runtime proof](https://github.com/ewe-studios/ewe_platform/actions/runs/47850298465/job/146751526269)

The command and installer tests pass on Linux, macOS and Windows. Both Linux
packages install twice and reuse the verified files. The Windows package reports
a missing Linux endpoint with instructions. The local macOS package check passes.
[Command tests](https://github.com/ewe-studios/ewe_platform/actions/runs/47849897523)
[Package tests](https://github.com/ewe-studios/ewe_platform/actions/runs/47850055994)

The Cloudflare Worker build failed in the same clean example run. A new run must
prove the Cloudflare path. The native macOS libkrun guest and a Windows client
connected to a Linux sandbox service also need runtime evidence.
[Cloudflare job](https://github.com/ewe-studios/ewe_platform/actions/runs/47850298465/job/146737127843)
[Pull request checks](https://github.com/ewe-studios/ewe_platform/pull/1567/checks)

### macOS release archive check

The package script passes on Apple Silicon with Rust 1.98.0 at `242f2922b`.
The archive checksum passes. It contains one arm64 executable named `agent_sandbox`.
Strict signature verification passes. The executable has the hypervisor entitlement.
The first install extracts the static Linux arm64 guest. The second verifies and reuses it.
Both runs report the available hypervisor, libkrun 1.19.8, and block device support.
The later macOS guest boot uses the file descriptor repair and has its own runtime evidence.

### Firecracker release alignment

The installer, generator, and Linux runtime job now use release 1.15.0
from one manifest. The manifest records the upstream commit and file digests.
The sandbox workflow verifies the tag and API files before it builds the driver.
The hosted Linux check regenerates the API and passes 58 Firecracker tests and 7 installer tests.
[Verification job](https://github.com/ewe-studios/ewe_platform/actions/runs/47858057395/job/146764296277)
[Issue 1602](https://github.com/ewe-studios/ewe_platform/issues/1602)

### 2026-12-08 · Cloudflare Worker build

The Worker release build succeeds after the duration parser returns the sandbox error type.
The native stream deadline test also passes in this run.
The local Worker starts. Its agent capability test stops on a gzip response.
[Worker build and test job](https://github.com/ewe-studios/ewe_platform/actions/runs/47860370792/job/146772535670)

The Cloudflare product suite runs the unified guest as process identifier 1.
The route, shell, JSON stream, and separate missing-guest checks pass.
The local runtime still skips the full acceptance case under issue #1526.
[Cloudflare product job](https://github.com/ewe-studios/ewe_platform/actions/runs/47865956688/job/146792231971)

### 2026-12-08 · Apple Silicon guest launch

The native `agent_sandbox run` selects libkrun and boots Alpine 3.22.8.
The guest prints `Linux aarch64` and the expected marker, then returns status 7.
The launcher finds the signed native program and the matching static Linux guest.
The process descriptor test passes. The run directory has no sandbox state after exit.
[Launch defect](https://github.com/ewe-studios/ewe_platform/issues/1608)

The local agent service passes its gzip capability check and streams a complete model turn.
The pinned Wrangler test uses an actual Worker and a local test model server.
[Response encoding issue](https://github.com/ewe-studios/ewe_platform/issues/1607)

Both hosted local Worker harnesses pass on the corrected response encoding.
The local runtime still skips the cases in issues #1526 and #1528.
The separate deployed check proves the stream deadline and guest process removal.
[Hosted Worker verification](https://github.com/ewe-studios/ewe_platform/actions/runs/47875209184/job/146824941684)

## December 8, 2026. Build a named kernel

The owner approves [feature 20](features/20-kernelfile-builder/feature.md). Implementation and the two-guest boot check remain open.

## December 8, 2026. Cloudflare control plane deployment

[Feature 22](features/22-deploy-cloudflare/feature.md) connects the native command to the typed Rust deployment and Docker Engine client.
The Linux AMD64 guest image builds from the demo Dockerfile.
The configured account permits reads of the Worker subdomain and issues temporary registry credentials.
The first authorized preview pushed the guest image and uploaded the Worker.
The Containers application response used nested health counts, which the old type rejected.
The cleanup check confirms that the preview Worker, application, and image are absent.
A later preview lists with the correct token and rejects a different token.
The first create exits while the application has five placements in scheduling.
After a healthy placement appears, create reaches slave readiness, exec returns the expected text, and stop succeeds.
The second deployment reaches the traffic switch, where the older response type requires an absent timestamp.
Candidate `fdef8f13d8d0169fa696bd4d134563960de51e71` passes the live Rust deployment and repeat deployment.
The test checks one Worker and one application, then confirms removal of the Worker, application, and registry image.
The optional diagnostic reports a `/dev/kvm` character device and `can_control=false`.
The test leaves the persistent interactive demo in place.
The [hosted Linux check](https://github.com/ewe-studios/ewe_platform/actions/runs/47974556376) passes the provider and command tests.
The local macOS all-targets check and three focused tests pass.
The Linux slave feature graph excludes the deployment provider.
[Issue #1634](https://github.com/ewe-studios/ewe_platform/issues/1634) tracks the intermittent response framing failure in other live runs.
[Provider repair issue](https://github.com/ewe-studios/ewe_platform/issues/1630)

## Feature 21 create execution targets

The create command accepts Firecracker, libkrun, Docker, nested, and Cloudflare container targets.
The typed sandbox request checks the driver and parent before the client connects.
An authenticated local TCP smoke test checks exact driver rejection and an empty sandbox list.
The deployed Cloudflare service offers the container target. A Durable Object manages that container.
A new live deployment check for this command spelling remains pending.
The local run passes 17 command tests and 25 create tests, including the direct Rust target selection test.

## December 8, 2026. Named kernel checks

[Feature 20](features/20-kernelfile-builder/feature.md) has a local implementation and a hosted test snapshot.
The Linux-target library check and strict Clippy pass.
A macOS test confirms that the default kernel name selects the pinned cache entry.
The [first Linux run](https://github.com/ewe-studios/ewe_platform/actions/runs/47898340288) rejects an incorrect source checksum.
That run stops before compilation because GNU awk rejects a variable name.
The implementation fixes that error.
The [updated two-guest run](https://github.com/ewe-studios/ewe_platform/actions/runs/47900063057) waits for a runner.
The named kernel build and both guest boots still need verification.

### 2026-12-08 · Required Linux Docker tests

The job loads Alpine and nginx before it runs the sandbox tests.
The sidecar exit test reaches readiness, signals the main process, and verifies cleanup.
The required suite still finds a Docker daemon timeout and a concurrent removal error.
[Linux Docker evidence](https://github.com/ewe-studios/ewe_platform/actions/runs/47878799042/job/146837597805)

All 17 Docker simulation tests pass with the removal and error reporting changes.
A real Docker daemon confirms that its removal wait completes after deletion.
The required Linux run is in progress. The Engine time limits stay the same.
[Linux Docker rerun](https://github.com/ewe-studios/ewe_platform/actions/runs/47882688217)

The Linux runner passes the real Docker restore and cleanup test.
A diagnostic run measures a successful cold Engine Create at 6,100 milliseconds.
The next required run uses the remaining sandbox boot deadline for Create.
[Cold Create evidence](https://github.com/ewe-studios/ewe_platform/actions/runs/47885488762/job/146861386742) · [Required Linux proof](https://github.com/ewe-studios/ewe_platform/actions/runs/47889752167)

The normal Linux run passes cold Docker Create, restore, and sidecar exit.
The sidecar HTTP check now waits for the server. A delayed nginx listener confirms the check.
[Linux result](https://github.com/ewe-studios/ewe_platform/actions/runs/47889752167/job/146876532272)

The required Linux job passes all seven Docker tests without skips.
The same job passes all seven again in the broader 396-test suite.
That suite reports skips for the two artifact cases and the host with no KVM.
[Required Docker proof](https://github.com/ewe-studios/ewe_platform/actions/runs/47891910872/job/146884143859)

### 2026-12-08 · Required artifact downloads

Both pinned artifact downloads and the probe regression pass locally with skips disabled.
The required Linux job passes both downloads and the response head regression without skips.
[Linux artifact proof](https://github.com/ewe-studios/ewe_platform/actions/runs/47894633485/job/146893756233)

### 2026-12-08 · Native image runtime

The signed Apple Silicon runner boots a real ext4 image and prints `Linux aarch64`.
The command exits with status zero. The sandbox removes its run directory.
The image build now reaches the native unpack child after the route repair.
The child rejects the first directory marker in the pinned Alpine archive.
[Missing routes](https://github.com/ewe-studios/ewe_platform/issues/1619) · [Linux image run](https://github.com/ewe-studios/ewe_platform/actions/runs/47899864376)

A real Linux Arm64 container starts on a Docker host with no KVM device.
Its probe reports the missing device. The shutdown call exits with status zero.
The direct check uses a Linux volume for the control socket and removes its test resources.
The exact `nested::no_kvm::e2e_nested_no_kvm_host` test passes in 0.98 seconds.
The Linux controller and guest use the real Arm64 Docker host. The test volume and image are removed.

The Linux unpack child now accepts the unmodified pinned Alpine archive.
It applies 520 entries with 8,532,050 bytes of file data. The seven unpack tests pass.
The exact Apple Silicon build then reaches Commit and reproduces a child reaper race.
[Alpine archive defect](https://github.com/ewe-studios/ewe_platform/issues/1620)

The real Linux slave accepts a valid archive and writes the expected file.
A malformed archive returns the child checksum error during the write.
The slave shuts down with status zero and the test container is removed.
[Child error](https://github.com/ewe-studios/ewe_platform/issues/1621) · [Child reaper](https://github.com/ewe-studios/ewe_platform/issues/1622) · [Linux image run](https://github.com/ewe-studios/ewe_platform/actions/runs/47900106708)

The Apple Silicon ext4 guest also receives an HTTP 200 response from the host loopback server.
The full image build still has no passing result. Its latest runs time out during the host probe.
The Linux image job remains queued. The native child checks above pass.
[Apple Silicon probe limit](https://github.com/ewe-studios/ewe_platform/issues/1624) · [Linux image run](https://github.com/ewe-studios/ewe_platform/actions/runs/47900106708)

## December 8, 2026. Agent Sandbox v0.0.8 release

The [Agent Sandbox release](https://github.com/ewe-studios/ewe_platform/releases/tag/agent_sandbox-v0.0.8) tags source commit `179c432f2126c2ea7a3f1b1b5fc37ee7284b681b`.
It includes Linux x86-64, Linux arm64, macOS arm64, and Windows x86-64 packages.
Each archive passes the host package check and the separate checksum and executable architecture checks.
The [public installer check](https://github.com/ewe-studios/ewe_platform/actions/runs/47966438943) passes on all four hosts.
The [Linux sample](https://github.com/ewe-studios/ewe_platform/actions/runs/47966438943/job/147141495207) boots a guest with the released command and prints `Hello from a Firecracker guest.`

## December 8, 2026. Named kernel guest boot

The hosted Linux job builds the checked Linux 6.1.155 kernel.
The job verifies the packet socket and packet diagnostic configuration.
It rejects a wrong source checksum, a conflicting lock, and a missing required kernel setting.
Two Firecracker guests select the same checked image kernel by name.
Both guests report Linux 6.1.155 and return distinct replies.
The second service responds after the first guest stops.
[Hosted build and boot](https://github.com/ewe-studios/ewe_platform/actions/runs/47965744366)

## December 8, 2026. Portable kernel exports

[Feature 20](features/20-kernelfile-builder/feature.md) exports both targets from one recipe.
Hosted Linux builds both Firecracker kernels from revision `cf76e895`.
The Dockerfile copies both files from a separate build context.
The copied files match the original bytes.
The AMD64 output matches the checksum of the kernel in the earlier two-guest proof.
The separate libkrun run verifies each single-target flag and checks every output file.
The local macOS crate check passes.
[Firecracker export and Docker copy](https://github.com/ewe-studios/ewe_platform/actions/runs/47978377436/job/147181366367)
[libkrun single-target checks](https://github.com/ewe-studios/ewe_platform/actions/runs/47978579776/job/147182051400)
[Earlier AMD64 two-guest boot](https://github.com/ewe-studios/ewe_platform/actions/runs/47969471189/job/147159166411)

Direct Arm64 Firecracker boot still needs a Linux host with access to the Kernel-based Virtual Machine (KVM).
The libkrun driver tests use the portable outputs separately.
[Arm64 Firecracker runtime blocker](https://github.com/ewe-studios/ewe_platform/issues/1636)

## December 8, 2026. Portable guest filesystem

A Sandboxfile build exports the disk, its architecture record, and its checksum to `builds/`.
The same output directory keeps both kernel target folders.
The repeat build uses the same image key and skips the generated output during ADD.
The public export test rejects corrupt cached bytes and keeps the prior disk.
The hosted Linux run verifies the exact 48 MiB file size and every checksum.
Docker copies the disk and AMD64 kernel from a separate context.
The extracted files match the originals.
Firecracker boots the relative paths, reports AMD64, and reads the file from the Sandboxfile.
[Hosted guest build, copy, and boot](https://github.com/ewe-studios/ewe_platform/actions/runs/47986126485)


## December 8, 2026. Native library and Cloudflare response framing

The deployment deadline and HTTP transport setup live in the native library.
The installer takes a typed request. A native consumer can enable `installer-runtime` without command parsing.
The native manager takes the injected host and driver order.
The source scan, direct API tests, and affected all-target checks pass.
[Deployment boundary](https://github.com/ewe-studios/ewe_platform/actions/runs/47984530301) · [Installer and framing](https://github.com/ewe-studios/ewe_platform/actions/runs/47987291242) · [Native manager](https://github.com/ewe-studios/ewe_platform/actions/runs/47987553338)

The decompression path now waits for the HTTP framing to finish before it can return a connection to the pool.
Tests cover a delayed final chunk and a compressed response with a fixed length.
The checksum-verified Apple Silicon binary from the hosted build passes the live Cloudflare preview.
Create, both exec calls, the authenticated capability request, stop, and repeat deployment pass.
The Worker, application, and registry image are absent after cleanup.
[Native binary build](https://github.com/ewe-studios/ewe_platform/actions/runs/47987149535) · [Framing issue](https://github.com/ewe-studios/ewe_platform/issues/1634)

The owner approves the project-owned deployment task in [Feature 22](features/22-deploy-cloudflare/feature.md#approved-project-deployment-task).
The native example task, independent plans, and isolated demo deployment require their own proof.

Feature 23 has owner approval. The deployment worker takes it after feature 22 verification.

## Feature 22 project deployment proof

The demo registers `tasks deploy` through `foundation_tasks`.
Its public plan includes the project bindings, container, CPU limit, and Durable Object migrations.
The native task uses the Rust Cloudflare provider and the Docker Engine image publisher.
It reads credentials at execution and sends the model credential as a Worker secret.

The standalone sandbox command keeps its own authenticated control-plane plan.
The two public plan tests verify their separate names, configuration, and secrets.
The WebAssembly build excludes the native task, Docker client, and deployment provider.

[Exact product build](https://github.com/ewe-studios/ewe_platform/actions/runs/48003390568)
checked revision `384191d5fc3590f86ac124d1c29757dfce3be93e`.
The macOS job checked formatting, native targets, and task help.
All 12 provider tests and both demo tests passed.
The Linux job checked the agent deployment feature and built the Worker for WebAssembly.

The preview used the hosted artifacts after SHA-256 checks.
It served its interactive page and created one selected container.
A guest command returned `project-task-guest-ok` and exit code 0.
The test stopped the guest and checked for an empty sandbox list.
The Worker, container application, and registry image were absent after cleanup.
The test used a temporary model secret.
The local model proof remains in [specification 92](../../92-sandbox-and-agent-rpc-closure/progress.md).

## Feature 23 project deployment registry

`foundation_sandbox::project_deploy` owns the typed deployment service and records.
Registration stores the definition without reading credentials.
The file registry uses the project VFS. The SQL registry uses `foundation_db`.
The generated native task calls the existing Rust Cloudflare provider.

The common registry tests cover missing records, duplicate names, and conditional updates.
They also cover a keyed deployment guard, partial provider failures, and retry.
The file tests cover an interrupted write and a second setup that preserves the edited task.
Both native jobs passed the registry tests.
The Linux job also checked the standalone deployment path.
The WebAssembly check builds the library with its Durable Object SQLite adapter.

The test uses the checksum-verified macOS command and generated task.
It uses the prepared Worker and guest image from the feature 22 proof.
The real Cloudflare test registers and deploys two named control planes.
Each plane lists only its own test guest.
The test updates preview and checks the production address, files, and running guest.
Cleanup verified both Workers, both container applications, and both registry images absent.

[Exact hosted verification](https://github.com/ewe-studios/ewe_platform/actions/runs/48010367411)
checked revision `dc5652cf5d4a04f5a899a2ef9981e2b3a8efe769`.

### 2026-12-08 — Two agent services with built kernels

The owner approved the two-agent demonstration for libkrun and Firecracker.
The supported build profiles cover AMD64 and Arm64 for both drivers.
The demo files are in `examples/sandbox-agent-demo`. The acceptance plan is in
`.workbenches/sandbox-agent-closure/firecracker-agent-container.md`.

The Arm64 Ubuntu base builds in Kiri. A native agent service creates an
instance through the OpenAI fixture and returns two text events and a final
result. This diagnostic runs without a virtual machine.
The Linux Kernel-based Virtual Machine (KVM) check for Firecracker on Arm64
remains open. [#1636](https://github.com/ewe-studios/ewe_platform/issues/1636) tracks the missing Linux Arm64 KVM host.

Native Apple Silicon libkrun boots the checked Linux 6.12.62 Image from
[artifact 16132001984](https://github.com/ewe-studios/ewe_platform/actions/runs/47978579776/artifacts/16132001984).
The demo now uses the exported `builds/guest.ext4` and its checksum.
The two-guest test checks different writable values at the same guest path.

The complete native Apple Silicon demo exits zero. Both libkrun guests boot
the exported 384 mebibyte disk and report the explicit Linux 6.12.62 release.
The disk digest is `f869ad5f0cf04e9b1071e7158488d698f2cc5e628e15d14723daeb0eff209a2d`.
Each guest writes a different value at the same path. The real agent services
return two text events and a final result through the deterministic fixture.
After the first guest stops, the other guest retains its value and answers
again. Both run directories are removed. The disk digest stays unchanged.
The [first AMD64 check](https://github.com/ewe-studios/ewe_platform/actions/runs/47997490294/job/147244306445)
builds both kernels, then stops at Firecracker helper discovery. The
[corrected AMD64 check](https://github.com/ewe-studios/ewe_platform/actions/runs/48001183766/job/147256418815)
passes on commit `fb04c944e`. It builds both kernels and exports the guest disk
before it starts the two driver checks.

| Driver | Architecture | Guest kernel release | Two-agent check |
|---|---|---|---|
| libkrun | Arm64 | `6.12.62` | Passed on native Apple Silicon |
| libkrun | AMD64 | `6.12.62-ewe-agent-libkrun` | Passed on Linux |
| Firecracker | AMD64 | `6.1.155-ewe-agent-firecracker` | Passed on Linux |
| Firecracker | Arm64 | Pending | Requires a Linux Arm64 KVM host |

Both Linux drivers boot the same exported disk. Its digest is
`0315b6d066dd47fc1371f55c5ccbd4c1f06d0f9b867db591ac65bd93fcb2d0db`.
Each driver boots two guests with independent writes. Both agents stream two
text events and a final result. The surviving agent repeats its reply after
the other guest stops. Both run directories are removed and the disk digest
stays unchanged. The model replies come from the local test fixture.

## Durable Object placement, native boundaries, and installer build tools

- Feature 23 accepts the optional `durable_object_location_hint` in a deployment definition.
  File and database registry tests cover an explicit hint and its absence.
  The location parser accepts the documented values and rejects unknown values.
  Linux and macOS pass these tests. The Worker builds for WebAssembly.
  [Exact placement checks](https://github.com/ewe-studios/ewe_platform/actions/runs/48019978125)
- A generated deployment task changes a hint from `apac-ne` to `apac-se`.
  Cloudflare Worker settings confirm the new text binding before guest creation.
  A hinted guest and an unhinted guest both reach slave readiness.
  Redeploying the hinted Worker preserves the other Worker record and guest execution.
  The command rejects an unknown hint and clears the saved hint on request.
  Both Workers, container applications, and registry images are absent after cleanup.
- The generated project task uses the shared native task entry.
  The guest entry reads the bounded manifest and passes its bytes for parsing.
  Both blocking boundary scans, three guest service tests, and generated task help pass.
  [Issue #1657](https://github.com/ewe-studios/ewe_platform/issues/1657)
  [Exact boundary checks](https://github.com/ewe-studios/ewe_platform/actions/runs/48020602108)
- Feature 19 renames the installer setting to `--build-tools`.
  The compiled command describes AMD64 Ubuntu Firecracker build tools.
  It rejects the former flag and the libkrun driver combination.
  Nine installer tests and the command help test pass on Linux.
  [Exact installer checks](https://github.com/ewe-studios/ewe_platform/actions/runs/48021352298)
- The interactive demo also applies the `apac-se` binding.
  Its live preview creates a guest, runs a command, and stops the guest.
  Cleanup confirms its Worker, container application, and registry image are absent.
- Integrated source `e25e51eb2d950af743e60cf1ae61c57291677434` passes the placement, boundary, and installer checks.
  Its native task also creates a hinted guest and runs a command in a live preview.
  Cleanup confirms the preview resources are absent.
  [Exact integration checks](https://github.com/ewe-studios/ewe_platform/actions/runs/48022428485)

## Project site installer

The project site publishes the one-command installer at a stable address.
The script selects the latest stable sandbox archive and verifies its checksum.
On Apple Silicon macOS, the live command installs the signed v0.0.8 package.
It checks libkrun with the prepared library. A new Zsh shell finds the command.
Fixtures check repeat setup for Bash, Zsh, and Fish, custom paths, and failure status.
The driver-specific doctor and Firecracker sample guide require a compatible stable release.
[Pages deployment](https://github.com/ewe-studios/agent-sandbox/actions/runs/48037991885)

## Public operator walkthroughs

The site publishes the local control, portable kernel and image, and Cloudflare walkthroughs.
The checked v0.0.8 Arm64 Linux package runs the standalone slave on Unix and loopback TCP.
The private host control plane starts a real Docker slave, runs a command, and stops its container.
The checked v0.0.8 AMD64 Linux package creates the ext4 base.
The published ADD example requires matching source programs because the release guest rejects its unpack request.
[Released ADD limitation](https://github.com/ewe-studios/ewe_platform/issues/1666)
[Prior source guest build and boot proof](https://github.com/ewe-studios/ewe_platform/actions/runs/47986126485)

The worked Cloudflare client replays the recorded live local-model stream.
The test checks the sandbox selection, model headers, and cleanup.
This guide change creates no Cloudflare resources.
[Exact Pages deployment and delivered examples](https://github.com/ewe-studios/agent-sandbox/actions/runs/48044321030)

The exact custom-program example passes with the matching source host and Linux guest.
The build formats the ext4 base, applies the Sandboxfile, and prints `Hello from the custom guest.`
The test removes its temporary build tree.
[Hosted custom-program proof](https://github.com/ewe-studios/ewe_platform/actions/runs/48043753266)

## Generic Cloudflare project example

The Ubuntu Firecracker check built both Sandboxfiles and verified both exported ext4 disks.
Each extracted program matched its workload source. Both Linux AMD64 images used the static sandbox slave.
The Rust project task deployed separate greeting and report previews with separate tokens.
Each sandbox reached SlaveReady, listed only under its own address, and printed its expected result.
Both addresses rejected the other token. The cleanup verified both Workers, applications, and registry tags were absent.
[Hosted workload build](https://github.com/ewe-studios/ewe_platform/actions/runs/48069536365)

## Build an Alpine image with the released package

The v0.0.8 check started with an empty directory and verified the release archive checksum.
Docker exported an AMD64 Alpine file tree. Image Create formatted the tree as ext4.
A Sandboxfile selected that image and Firecracker ran its shell.
The check verified the BusyBox file mode, the shell link, and the guest output.
[Hosted release proof](https://github.com/ewe-studios/ewe_platform/actions/runs/48100640669)

The matching preview builds from pinned Alpine, Docker Alpine, and the public Alpine registry.
Each exported disk passes its checksum and contains the expected BusyBox mode and shell link.
Firecracker runs the shell from each disk with x86-64 output.
The malformed upload returns the unpack child's checksum error.
Eight archive tests and seven registry authentication tests pass.
[Live Firecracker check](https://github.com/ewe-studios/ewe_platform/actions/runs/48102036968) · [Focused Rust checks](https://github.com/ewe-studios/ewe_platform/actions/runs/48106806150)

The standalone AMD64 slave runs the guest protocol on a private socket.
The command rejects host commands and extracts the packaged test program.
The common operator feature profile compiles on Apple Silicon.
The release matrix must verify all four archives and run the packaged ADD example.
The stable v0.0.8 release still has the ADD limitation in issue #1666.

The sandbox release workflow accepts tags in the installer namespace.
The package check builds the Firecracker example kernel with the packaged operator.
It selects the exported kernel and Sandboxfile image for the boot check.
The test requires the expected kernel release and program output.
The attachment task checks both standalone guest binaries and their checksums.

The sandbox tag workflow stages the public installer with a checksum.
Publication checks the tag's master ancestry and all seven file pairs.
The release becomes public after the uploaded digests match.

Dark Tower runs Linux AMD64 with read and write access to the KVM device.
The Firecracker test selection at `fffde84f5` reports 58 passed and zero failures.
The run uses required mode and includes real guest networking and shutdown.
The generated schema test also passes separately with Firecracker v1.15.0 on the path.
The host records are in `/tmp/ewe-fc-proof.ztq875/firecracker-tests.log` and
`/tmp/ewe-fc-source.JHMhym/real-schema.log`.
The checks use the native AMD64 architecture.

The Linux AMD64 and Arm64 packages pass the standalone slave service test.
The packaged AMD64 operator applies the Sandboxfile and runs the installed program.
The Apple Silicon operator archive also passes its packaging checks.
[Operator package test](https://github.com/ewe-studios/ewe_platform/actions/runs/48096537076)

The Dark Tower examples use the verified source archive for `fffde84f5`.
The native Python example boots two guests from its built Linux 6.1.155 kernel.
Both validate external domain resolution and HTTPS.
Both published ports answer, and the second service survives the first guest shutdown.
The example confirms that both ports and run directories disappear.
The Python log is `/tmp/ewe-fc-source.JHMhym/python-runtime.log`.

The project Linux container runs two Firecracker guests with the kernel and tunnel devices.
Both report Linux 6.1.155-ewe-agent-firecracker and preserve independent writes.
The first and second agent instances stream replies from the local model fixture.
The second instance accepts another turn after the first guest stops.
The test verifies both run directory removals and the original image digest.
The container agent log is `/tmp/ewe-fc-source.JHMhym/agent-runtime.log`.

All four operator packages pass on Linux AMD64, Linux Arm64, Apple Silicon, and Windows.
The stable attachment fixture passes on Dark Tower Linux at `c9cc77c6a`.
It verifies failed uploads, draft retry, and public digest checks with a test release service.

The packaged AMD64 operator builds Linux 6.1.155-ewe-agent-firecracker.
The guest reports that kernel release and runs the installed Sandboxfile program.
[Packaged Firecracker kernel and program check](https://github.com/ewe-studios/ewe_platform/actions/runs/48101191551/job/147612523925)

Dark Tower also runs the Python HTTP example inside the project Linux Docker container.
This is separate from the native run and the two-agent service example.
The container uses the verified `fffde84f5` build and gives Firecracker access to KVM and TUN.
The guest services run Python only.
Requests inside the container reach guest ports through Firecracker publishing.
Requests from Dark Tower reach Docker host ports `18181` and `18182`.
They return `firecracker-first` and `firecracker-second` respectively.
After the first guest stops, the second port still returns `firecracker-second`.
Both guests validate external domain lookup and HTTPS.
Both run directories disappear, the container exits, and both host ports close.
The logs are `/tmp/ewe-fc-docker-http.NW0uhQ/host.log` and `/tmp/ewe-fc-docker-http.NW0uhQ/container.log`.

## Feature 24 named host slaves

Linux can launch a new named host slave through the existing control plane.
The control plane discovers names from authenticated external slaves.
A name selects one exact route. A duplicate name cannot replace a route.
The hosted test verifies duplicate requests, token mismatch, endpoint replacement, and control-plane restart.
It also checks identifier-based execution, exit status, and owned process cleanup.
[Hosted Linux verification](https://github.com/ewe-studios/ewe_platform/actions/runs/48121319231).
The Linux test uses private Unix sockets.
Publish the operator examples with the first release that includes both workflows.
The host command dispatcher awaits its operations on the executable runtime.
The slave starts that runtime after process identifier 1 initialization and signal setup.
The Linux process test sends several input chunks and checks the byte count after input ends.
The command source check rejects direct future drives in the sandbox commands and runtime helpers.

### 2026-12-09 — Short two-agent example

Dark Tower runs the reader build from revision `9ff976fce`.
The Dockerfile builds the operator, the matching guest executable, and the Ubuntu base.
The Sandboxfile reads the local Docker image and exports a 384 MiB `guest.ext4`.
The Kernelfile exports `vmlinux` with release `6.1.155-ewe-agent-firecracker`.
The separate acceptance command boots both AMD64 guests with these files.
Both agents stream two text events and complete a turn.
The second instance completes a new turn after the first guest stops.
Both run directories disappear, and the guest disk checksum stays the same.
The log is `/tmp/ewe-simple-agent-demo.ZkVA54/build-and-runtime.log`.
The runner keeps the libkrun acceptance separate from the reader guide.
[Hosted Firecracker and libkrun acceptance](https://github.com/ewe-studios/ewe_platform/actions/runs/48126279843)

Dark Tower runs the relocated acceptance again in Fedora 44 with libkrun 1.19.8.
It reuses the new guest disk and the checked portable AMD64 libkrun kernel.
Both guests report Linux 6.12.62 and pass the same agent and teardown checks.
This run reuses a kernel rather than making a new libkrun build.
The log is `/tmp/ewe-simple-agent-demo.ZkVA54/libkrun-reused-kernel.log`.
[Reused portable libkrun kernel](https://github.com/ewe-studios/ewe_platform/actions/runs/47978579776/artifacts/16132001984)

The first hosted demo loses access to the KVM device after the Docker build.
The corrected job installs the same persistent device rule as the other sandbox jobs.
[Hosted KVM access issue](https://github.com/ewe-studios/ewe_platform/issues/1686)
[Hosted retry](https://github.com/ewe-studios/ewe_platform/actions/runs/48131499144)

## Feature 19 release verification

The worker for specification 100 also owns feature 19 on pull request #1617.
The project site runs the installed Firecracker command directly.
Stable v0.0.8 uses `doctor --driver-order firecracker` before that command.

The integrated release check of `c03ae71fe` passes on Linux x86-64, Linux Arm64, and Windows.
The Linux x86-64 job also boots the packaged guest with a built kernel.
The first macOS job is cancelled before it starts. The retry checks the signed package and passes.
[Integrated release check](https://github.com/ewe-studios/ewe_platform/actions/runs/48111173052)

The Linux slave fixture now supplies the native environment and lets the slave start one executor pool.
The hosted Cloudflare stream cap test passes against a real Linux slave.
The Linux sandbox and Cloudflare suites pass on the integration pull request.
[Issue #1688](https://github.com/ewe-studios/ewe_platform/issues/1688)
[Hosted stream cap test](https://github.com/ewe-studios/ewe_platform/actions/runs/48158592357/job/147804657723)
[Linux sandbox suite](https://github.com/ewe-studios/ewe_platform/actions/runs/48162128667/job/147817359315)
[Cloudflare suite](https://github.com/ewe-studios/ewe_platform/actions/runs/48162128667/job/147817358587)
The direct Firecracker demo boots from the downloaded integration artifacts.
[Downloaded artifact boot](https://github.com/ewe-studios/ewe_platform/actions/runs/48162128667/job/147837016146)

## Typed Firecracker network helper

The library exposes the network probe and the launch operation.
The launch takes an owned Unix datagram channel. The command checks its inherited descriptor before it opens the channel.
Linux builds the candidate and boots two guests from downloaded artifacts.
The second Python service still responds after the first guest stops.
[Firecracker boot proof](https://github.com/ewe-studios/ewe_platform/actions/runs/48174605294/job/147874418323)
The library test rejects a negative frame check interval with the full operator feature set.
[Typed helper verification](https://github.com/ewe-studios/ewe_platform/actions/runs/48179125400)

## Typed sandbox run

The public `SandboxRun` creates a sandbox and executes one command with a typed stream.
It reports startup and cleanup failures separately. A command exit stops the sandbox.
A failed command startup or a caller abort kills it.
Three external library tests pass. The host command uses the same lifecycle.
The hosted Linux command starts the static guest twice.
The first run returns the expected text. The second preserves program exit code `7`.
Both run directories disappear.
[Typed run and Firecracker verification](https://github.com/ewe-studios/ewe_platform/actions/runs/48190172752)

## Driver checks for the released sample

The sandbox command accepts an explicit Firecracker or libkrun check.
An operator can check both drivers with `doctor --driver=all`.
The existing `--driver-order` option remains available.
The packaged sample runs a guest command with the default verified artifacts.
The published guide waits for a stable sandbox release with this command.
A signed Apple Silicon build reports libkrun usable and Firecracker unavailable.
Both focused command tests pass. The Linux release feature set compiles.
The shared installer selects the current stable release in an isolated home.
It verifies the archive, starts the runtime installer, and updates the shell path.
[Package and guest check](https://github.com/ewe-studios/ewe_platform/actions/runs/48039884956)
The hosted AMD64 package detects a denied tunnel device and a working namespace.
With tunnel access restored, Firecracker passes and the sample prints its exact reply.
The sample removes its temporary state.
[AMD64 package job](https://github.com/ewe-studios/ewe_platform/actions/runs/48039884956/job/147386626486)

The public installer accepts the hosted runner bearer token format.
The released installer boots a Firecracker guest and prints both guide messages.
[Public quickstart check](https://github.com/ewe-studios/agent-sandbox/actions/runs/48098353773)

### Strict WebAssembly sandbox checks

The sandbox `control,cloudflare` WebAssembly profile passes strict Clippy with no lint allowances.
The standalone Worker also passes strict Clippy. The Linux suite passes 91 Cloudflare tests.
[WebAssembly lint issue](https://github.com/ewe-studios/ewe_platform/issues/1744)

### Hosted isolation and recovery checks

- Two sandboxes on one Cloudflare Worker kept separate work directories.
  Both stopped, and neither identifier appeared in List.
- An authenticated fixture call destroyed a container while its Ready record remained.
  After deployment, Get recovered the same identifier and ran a command in a fresh guest.
  The original container's temporary marker was absent.
- The local restart check reused one Worker storage directory.
  Get, Exec, and Stop completed after a new Worker process started.
- The stream regression reconstructs a typed missing-file error from a split Connect terminal frame.
  Strict WebAssembly Clippy passes for the Cloudflare library profile.
- The old model sandbox moved to the separate agent runtime in specification 83.
  The retired container scenario does not run in this sandbox suite.
- After Stop and a second deployment, Get returned NotFound and List omitted the identifier.
- Both hosted guest versions matched the Worker version. Both guests stopped.
- The updated hosted Worker returned a typed NotFound error for a missing guest file.
  The full native Cloudflare test set passed 92 tests.

### Native remote call and connection reuse checks

- The same bearer client receives Unauthorized before and after rejected upload and stage calls.
- A loopback HTTP/1.0 fixture receives two requests on separate sockets and returns both bodies.
- The native HTTP exchange tests and the Connect remote procedure call connection-pool test pass.
- A temporary hosted Worker reproduced the Cloudflare provider's instance availability error.
  The known provider error remains visible in the investigation record.
- One broader native test fails on both the unchanged and repaired source.
  The advancing Create fixture stalls after the last reported byte. [Issue #1776](https://github.com/ewe-studios/ewe_platform/issues/1776)

## Cold libkrun host probe

The signed Apple Silicon operator reproduced a library probe timeout and correctly detected the hypervisor and runner entitlement.
The direct signed runner returned block support and 64 processors.
Its first probe took 13.194 seconds. Two warm repeats took 0.010 and 0.009 seconds.

Libkrun now uses a configurable host probe deadline. The default is 30 seconds.
The driver reports unknown block support if the library probe fails.
An actual child that answers after six seconds passes the configured probe.
The focused checks also distinguish a timeout from a successful probe with no block support.
The check uses no virtual machine. The repaired Apple Silicon image build remains under verification.
The exact branch check found an unused old deadline declaration. The correction removes it.
[Cold libkrun probe issue](https://github.com/ewe-studios/ewe_platform/issues/1624)

### Create progress across two downloads

- The native socket test receives root progress before preparation finishes.
  The same Create receives new kernel bytes and completes.
- The tests retain checks for duplicate bytes, heartbeat silence, and an explicit deadline.
- The ordering test checks phase regressions and the names used in serialized events.
- All 22 native serve tests pass on Linux.
  Strict native all-target and WebAssembly library lint pass.

### Cloudflare startup failure diagnostics

- The provider refusal test failed with a process-exit error before the fix.
- The driver reports the provider error and retains its original operation and message.
- A completed guest exit retains its process-exit diagnostic.
  A successful wait after a retry clears the old provider error.
- The driver keeps the existing start retry limits.
- The 94 Linux Cloudflare tests pass.
  Strict native test and WebAssembly library lint pass.

## Apply the Cloudflare port error limit

The Worker uses the caller's byte limit for request errors and response stream errors.
A four-byte limit preserves complete characters and the typed port-owner error.
The focused Linux run passes 94 Cloudflare tests. Strict WebAssembly lint passes.
[Issue #889](https://github.com/ewe-studios/ewe_platform/issues/889)

### Signed Apple Silicon image build

The signed macOS operator came from [run 48375498452](https://github.com/ewe-studios/ewe_platform/actions/runs/48375498452).
The [Arm64 archive](https://github.com/ewe-studios/ewe_platform/actions/runs/48375498452/artifacts/16329235441) used revision `2b5949a49644fa9e449ddedad8eb41ba583e5dec`.
The operator SHA-256 digest was `88fe68dafb7d357ffe82d50a0025ce14d90c01547f52d8c6af94fcd38c617641`.
Strict code-signature verification passed.

Doctor reported the hypervisor, signed runner, and block device support in 0.12 seconds total.
The guest ran `RUN --network host wget` and reached the isolated host endpoint.
The image catalog contained Arm64 image `e65dcefbca265a23a01e594ea333a9e0` after the build.
The full image build took 11,322.48 seconds. The record below tracks the slow commit separately.

### Image phase checks on the Apple M5

Baseline `c91d48b5f` passes 75 image tests and 28 Sandboxfile tests on macOS.
Nine store tests pass on Apple File System (APFS) and on a disposable HFS Plus disk image.
APFS accepts the clone call. The HFS Plus image rejects the clone and extent seek calls.
The disk image uses internal storage. Timing on a physical HFS Plus drive remains open.

The two-mebibyte import control stops its guest and reaches commit at 28.183 seconds.
The command finishes at 170.537 seconds. The host sample shows the disk hash during commit.
The Dark Tower run reports guest writes after 17 minutes. Its original import log is unavailable.
A new Linux profile must measure the guest transfer and writes before the host commit.

The store resolve path reads the manifest. A portable export checks the staged disk digest.
The resolve verification scope and cost remain under review.
[Image worker record](../../../.workbenches/sandbox-agent-closure/workers/import_1637/progress.md#image-phase-checks)

### Guest processor limit and Unix socket checks

The guest specification checks the selected driver's processor limit before preparation.
The new case rejects a request above the limit and accepts a request at the limit.
On Apple Silicon, 11 contract tests and 110 control tests pass.
The existing Unix socket fix passes all five socket tests on the same host.
[Worker check record](../../../.workbenches/sandbox-agent-closure/workers/import_1637/progress.md#guest-processor-and-socket-checks)

### Guest execution deadline

The guest uses the request deadline to stop and reap an overdue command.
The execution stream reports the existing typed timeout error when the guest stops the command.
Linux Arm64 passes all 18 guest execution tests and all 18 host execution tests.
[Worker check record](../../../.workbenches/sandbox-agent-closure/workers/import_1637/progress.md#guest-command-deadline)

### Host timeout events under test load

A guest timeout keeps the host stream's terminal signal exit. Waiting still returns `ExecTimeout`.
The 19 host execution tests pass on Apple Silicon.
The Linux Arm64 serial check reaches the end of the slave tests. Two separate source boundary checks fail.
The scoped Linux Arm64 parallel run passes 386 tests. It excludes those two source boundary checks.
[Worker check record](../../../.workbenches/sandbox-agent-closure/workers/import_1637/progress.md#host-timeout-events-and-linux-test-order)

### Sandboxfile cache eviction order

Snapshots with the same timestamp leave the cache in key order.
The equal-timestamp case fails before the repair on Linux Arm64.
The 29 Sandboxfile tests pass on Linux Arm64 and Apple Silicon.
[Worker check record](../../../.workbenches/sandbox-agent-closure/workers/import_1637/progress.md#sandboxfile-cache-order)

### Metadata builds with a local image

On Apple Silicon, the preview operator builds the recipe with an empty driver registry.
The exported disk checksum and file system check pass. The manifest contains the selected kernel name.
The builder reports the line attachment with a missing network capability or a hash mismatch.
[Worker check record](../../../.workbenches/sandbox-agent-closure/workers/import_1637/progress.md#sandboxfile-metadata-and-error-messages)

### Cancel an active Sandboxfile step

The build stream cancels the blocked guest command when the caller drops it.
The regression checks that the guest stops, the work disk disappears, and the base remains.
All 31 Sandboxfile tests pass on Apple Silicon and Linux Arm64.
[Worker check record](../../../.workbenches/sandbox-agent-closure/workers/import_1637/progress.md#sandboxfile-cancellation)

### Image guard and formatter checks

The Alpine version error lists the exact version and its shorter alias.
A direct commit uses the disk digest prefix, and an import supplies its source key.
The image guide provides the formatter setup. The format deadline is independent of downloads.
On Apple Silicon, 76 image tests, five archive tests, and six fetch tests pass.
[Worker check record](../../../.workbenches/sandbox-agent-closure/workers/import_1637/progress.md#image-guards-and-formatter-setup)

### Container execution identity

Docker execution handles report the process identifier supplied by the Engine.
The 16 Docker simulations and two local RPC stream tests pass on Apple Silicon.
The per-command signal design remains open.
[Worker check record](../../../.workbenches/sandbox-agent-closure/workers/import_1637/progress.md#container-execution-checks)

### Driver stop limits and the emulated guest tests

Firecracker and libkrun use the host process signal grace. The default is one second.
The driver checks pass on Linux Arm64 and Apple Silicon.
The slave tests accept a deadline override. The emulated Linux AMD64 run reports three separate confinement failures.
[Worker check record](../../../.workbenches/sandbox-agent-closure/workers/import_1637/progress.md#driver-signal-grace-and-emulated-guest-tests)

## Feature 19 direct command guide

The operator guide uses the installed command after the driver check.
The optional release smoke script remains a separate check.
The public product release is `agent_sandbox-v0.0.8`.
The site labels its named Firecracker example as a preview package command.
[Operator guide](https://ewe-studios.github.io/agent-sandbox/#sample)

### Apple Silicon driver probe timing

The packaged Apple Silicon image build and guest receipt remain recorded above.
A local native build of the diagnostic change passed the real library probe with the default 30-second budget.
The hypervisor check took 4.689 seconds. The signature check took 1.327 seconds. The runner took 16.154 seconds.
The report confirmed block device support.

A signed test wrapper added six seconds before starting the same real runner.
With the configured 60-second limit the runner completed in 17.941 seconds and the block check passed.
The 2-second check reported a deadline and unknown block support, and the probe process was reaped.
A separate loaded 30-second run had the same timeout classification after a slow hypervisor check.

### Managed invitation and startup sweep checks

Dark Tower ran both checks from `81526b540ec60f695fa64c42dd35102204090bc0`.
The signed-invitation check used one private managed listener and two independent client settings directories.
A separate process issued each invitation while the same listener kept its trust database open.
Each client enrolled and successfully ran a named list in a fresh process.
The listener stopped and removed its discovery record. No guest was needed.
The operator executable has SHA-256 digest `49d56bb384bc27b0170596fa078e72561b3f8f21db7ea5c80ae3c0850e1fff67`.
This verifies [#1704](https://github.com/ewe-studios/ewe_platform/issues/1704).

All three Linux Firecracker sweep tests passed in the `operator-cli,testing` profile.
The sweep removed a dead process directory and an old Firecracker directory without a process identifier.
A live process, the record and enrollment directories, and a sibling driver directory survived.
This verifies [#1707](https://github.com/ewe-studios/ewe_platform/issues/1707).

### #1707 Docker run-directory regression (2026-12-12)

The focused test passed on master `626ddba82` on Dark Tower Linux.
The test keeps a stale Docker-shaped directory with `slave.sock` and no `vmm.log`.
It also keeps the directory and socket after the Firecracker sweep.
The test passed with one case and 318 filtered cases.

### macOS Create fixture replay

The hosted `cli,testing` profile at `8d2b06e2a` stopped reporting three Create results.
The later hosted [macOS replay](https://github.com/ewe-studios/ewe_platform/actions/runs/48426042700/job/148742615534) passed all 286 integration tests at `f4a53d643`.

Apple Silicon ran the same profile with default test parallelism four times at `81526b540`.
All three named Create cases passed in all four runs.
Each run passed 285 of 286 integration tests. The single failure was the separate command boundary in [#1836](https://github.com/ewe-studios/ewe_platform/issues/1836).
The four integration runs completed in 49.53 to 69.64 seconds.
The original cause of [#1736](https://github.com/ewe-studios/ewe_platform/issues/1736) remains unproven.

The launch-mode repair passed strict Clippy in the Linux `cli,testing` profile.
The full profile passed 349 integration tests in 46.15 seconds against `a38fdd8b` plus the three-file repair.
The boundary scan and the explicit launch selection regression passed.
The corrected full macOS test is in progress.

The original hosted revision `8d2b06e2a` ran three more times on Apple Silicon with macOS 27.2.1.
Each run used default test parallelism across ten logical processors and passed all 274 integration tests.
The integration runs took 39.62 to 44.58 seconds.
All three named Create cases passed each time, and no process reached the hang sampling threshold.

The macOS source boundary scan also passed on the corrected `288ce397e` files in 8.34 seconds.
The scan used the existing native test executable to read the corrected source files.
The full rebuilt macOS profile waits for the shared Cargo target.

### Verify container image updates

Issue #1940 tracks image updates on existing Cloudflare container applications.
The provider uses application rollouts and checks the active image and instance size.
The tests cover a conflicting update, a matching retry, and an old healthy image.
They also cover repeated requests when Cloudflare reports resource dimensions.

### Repeat the Rust container deployment on Cloudflare

The project deploys the original four-image container and then deploys a changed image through the Rust provider.
Both commands target the same named Worker. Provider readback confirms that the container application keeps its identifier.
The update command exits successfully when the application reports the new image and two healthy placements.
A third deployment requests the same image. The provider then reports one rollout, with status completed.
The test removes the Worker, application, and both registry tags. Independent provider requests confirm removal.

The initial placement took longer than the guest boot timeout. Issue #1948 tracks the first-placement deadline.

### Wait for the requested Cloudflare image with a placement deadline

The Cloudflare provider now uses a separate, configurable placement deadline and polling interval.
It checks the published image before reporting readiness. It logs changes to the instance counts.
The tests cover older configuration files and both smaller deployment feature profiles.

### Verify initial placement of the product container

The first project deployment publishes a 14.2 GB uncompressed image with the new placement deadline.
The application initially reports three starting placements. The deployment command continues waiting.
The command exits successfully. Independent provider readback confirms the requested image digest and two healthy placements.

## 2026-12-12. Spec 77 acceptance and the nested-sandbox drop

The feature 11 drop and its specification changes are recorded above.
The nested-drop task removes the code and tests in the same change.
On 2026-12-12 the code and tests are removed. The `DriverId::Nested` variant, the
`NestedDriver`, the `parent` and `nested_host` spec fields, the `Parent` endpoint, the
Docker KVM options, the `create nested` target and the nested tests are gone. The nested
host image and its `mise` task are also gone.

The hosted Linux job in [run 47965744366](https://github.com/ewe-studios/ewe_platform/actions/runs/47965744366)
verifies the feature 20 named-kernel row.
`build-named.sh` builds from a quoted source address with `WITH_SHA`, checks the source
checksum in the lock, and fails a later build with a conflicting checksum. The lock and the
tag keep their values. Two guests select the kernel by name.
The Arm64 Firecracker boot passed on 2026-12-09 on an Apple M5 Linux host with KVM.
[Arm64 Firecracker acceptance](../../92-sandbox-and-agent-rpc-closure/progress.md#arm64-firecracker-acceptance).
Issue #1636 is closed.

The feature status table for features 00 to 24 is in
[Spec 77 status pass](#2026-12-12-spec-77-status-pass).

### Feature 21 live Cloudflare check

The built `ewe_sandbox` (source `3a3720d23`, Dark Tower Linux x86-64) deployed a disposable
control plane on 2026-12-12.
The `create cloudflare container` command returned sandbox `60f2deca9279`.
`exec` returned `spec77-create-ok`, and `stop` ended the sandbox.
A `create firecracker` request against the same control plane failed with
`invalid spec field driver: the driver firecracker is not registered`.
The sandbox list stayed empty, so no substitute started.
Cleanup removed the preview Worker, container application, and registry image.
The workflow guide is
[How to run a Cloudflare container sandbox](../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-run-a-cloudflare-sandbox.md).
A prior attempt also passed create, exec, and stop, then stopped at a narrower error check.
Its cleanup removed every resource.

## 2026-12-12. Remove the slave control role

Issue #2013 removes the slave control role that the nested-sandbox drop left behind.
The role existed only so a slave in a container could run nested micro virtual
machines (VMs). No other feature uses it.

The change removes the `--control` flag and the kernel key `ewe.control=1`.
It removes the `can_control` field of `SlaveInfo` and the inner `SandboxService`
registration. It deletes `src/native/slave/control.rs` and `tests/slave/control.rs`.
It keeps the guest runtime, the normal `SlaveService` and the Docker container
workload path. The `DisabledControl` helper moves to `shared::control::testing`
for the diagnostics test. A source scan in `tests/boundary` fails when the role returns.

Checks on Dark Tower (Linux x86-64):

| Check | Result |
|---|---|
| `cargo test --features "slave cli testing"` | 412 passed, 0 failed |
| `cargo test` (default features) | 134 passed, 0 failed |
| `cargo test --features "docker testing"` | 340 passed, 0 failed |
| `cargo clippy --all-targets -- -D warnings` for `""`, `slave cli testing`, `operator-cli testing` and `docker testing` | pass |

The pull request runs the macOS and Windows jobs for the crate.

### Fix the preset upload boundary

Issue #2022: `boundary::managed_storage_uses_native_vfs` failed on master after #2008.
Master fixed the same boundary in #2012 (#2019): `stage_preset_upload` scopes the
archive and the staging directory through `NativeFs`. The merge keeps that fix.
The preset task tests store a host `NativeFs`.

### Issue #2005: a shutdown cut a chunked `Exec` stream

The parallel `operator-cli,testing` run on Dark Tower failed
`slave::lifecycle::shutdown_grace` with a transport error.
The client read the end of the socket between two chunks.
The cause was the shutdown drain checkpoint: the server dropped a parked async response.
The response pipeline is parked between polls on purpose, so the drop cut the stream.

`ServerConfig` now has `drain_async_on_shutdown`.
The slave server sets it.
An in-flight async response may finish within `shutdown_grace`.
The default is `false`; the existing prompt-stop rule and its test do not change.

Evidence:
- New test `slave::lifecycle::shutdown_does_not_cut_a_stream_the_caller_reads_later`: red
  in 0.9 s before the fix ("connection closed with 21894 bytes of the chunk unread"), green
  in 1.0 s after it.
- The new test passed 20 repeated runs.
- The `slave::` module passed 6 parallel runs.
- `foundation_http` with `multi` passed; `async_result_shutdown_drops_future` still passes.
- Before the rebase, the older base reached 671 passed and 4 failed in each profile. The 4
  failures were the operator tests of issues #1992 and #2022.
- The branch rebased onto master `35c9acc95`, which contains the operator test fixes
  (#2012), the Clippy split (#2025) and the slave control role removal (#2018).
- The four named operator tests pass.
- The default parallel `operator-cli,testing` profile reached 673 passed and 0 failed in
  588.24 s.
- The serial `operator-cli,testing` profile reached 673 passed and 0 failed in 607.20 s.
- Both shutdown tests pass in both profiles.
- `cargo clippy --all-targets -- -D warnings` passes for `foundation_http`
  (`multi quic ssl`) and `foundation_sandbox` (`operator-cli testing`).
- An earlier default parallel attempt on the older base hit the shared-pool hang in issue
  #867 after 196 tests. The rebased profiles did not reproduce it, and the slave group
  passes in parallel, so the hang is outside this change.

### Issue #2027: a shutdown cut a chunked `Exec` stream on the host control plane

The host control plane built `ServerConfig::defaults` in both `serve_bound` paths.
A SIGTERM dropped a parked server-streaming response at the drain checkpoint.
The client reported `ChunkSizeNotFound`, as in issue #2005.

Both paths now set `drain_async_on_shutdown(true)`.
An in-flight response may finish within the default 30 s grace.
The deadline force-closes a response that does not finish.

Evidence:
- New test `serve::shutdown_does_not_cut_a_stream_the_caller_reads_later`: red in 0.64 s
  before the fix (`ChunkSizeNotFound`), green in 0.80 s after it.
- All 13 `serve::` tests pass on Dark Tower.
- `cargo clippy -p foundation_sandbox --features testing --all-targets -- -D warnings`
  passes.

## 2026-12-12. Remove unused dependencies

Issues #2009, #2026, #2031, #2038 and #2040.

- `foundation_sandbox`: remove the `blocking` dependency. Issue #2012 removed its last caller.
- `foundation_sandbox`: make `foundation_logging` optional. The `control` feature enables it
  for `native/diagnostics.rs`. The `cli` and `slave-cli` features enable it for
  `cli/slave.rs`. The Firecracker-only and slave-only profiles no longer declare it.
- `foundation_codegentools`: remove the unused `foundation_core` dependency.
- `foundation_codegentools`: make `foundation_context` optional. Only the `cli` feature
  uses it. Cargo reported it after the `foundation_core` removal (issue #2038).
- `foundation_codegentools`: make `foundation_compact` optional. Only the `cli` feature
  uses it. Cargo reported it after the `foundation_context` fix (issue #2040).

Checks on Dark Tower:
- `cargo check -p foundation_sandbox --no-default-features --features firecracker` passes.
  It reports no unused dependency.
- `cargo clippy -p foundation_sandbox --all-targets -- -D warnings` passes.
- `cargo clippy -p foundation_codegentools --all-targets -- -D warnings` passes.
- `cargo check -p foundation_codegentools` passes. It reports no unused dependency.
- `cargo check -p foundation_codegentools --features cli --all-targets` passes.
- `cargo clippy -p foundation_codegentools --features cli --all-targets -- -D warnings`
  passes.
- `cargo check -p foundation_sandbox --no-default-features --features slave` passes.
  It reports no unused dependency.
- `cargo check -p foundation_sandbox --no-default-features --features "slave cli"` passes.
- `cargo check -p foundation_sandbox --no-default-features --features slave-cli` passes.
- `cargo check -p foundation_sandbox --no-default-features --features control,cloudflare
  --target wasm32-unknown-unknown` passes.

### Issue #1838: a closed workload stream left its connection active

The relay starts the workload HTTP exchange as a valtron task.
A 404 response drops the response body, but the task stays parked on the guest connection.
The caller closes the call and the connection stays active until the idle deadline.

`foundation_netio` adds `ExchangeCancellation`.
`HttpExchangeTask` records its live connection in the guard and checks the token on each poll.
The native `HttpClient` has `open_exchange_with_cancel`.
The relay races the response head against the call cancellation and keeps the guard with the body.
The `workload_fetch` handler passes the call cancel signal to the relay.

Evidence:
- New test `serve::workload_cancel::a_closed_workload_call_closes_its_service_connection`:
  red in 5.11 s ("the closed call must close its service connection"),
  green in 0.10 s.
- New test
  `simple_http::http_exchange_task_tests::cancelling_the_exchange_closes_the_server_connection`:
  red in 2.10 s ("the server write must fail after the exchange is cancelled"),
  green in 0.10 s.
- All 10 `simple_http::http_exchange_task_tests` pass.
- All 25 `serve::` tests pass with `operator-cli testing` on Dark Tower.

Process check on Dark Tower with the fixed operator:
- A Docker program service returned a 404 and the caller closed the call.
  The named sandbox stopped first, and SIGTERM ended the control plane in 1 s.
- A Firecracker guest service returned a 404 and the caller closed the call.
  The named sandbox stopped first, and SIGTERM ended the control plane in 1 s.
## 2026-12-15. Spec 77 status reconciliation

This pass reconciles features 00 to 24 with the latest recorded evidence. It adds no code.
Feature 17 keeps a pending state for its missing local runtime check.

| Feature | Status | Evidence |
|---|---|---|
| 00 Contract | implemented and verified | The crate is on `master`. The contract tests pass for native, wasm32 and musl. |
| 01 Slave core | implemented and verified | The Linux slave tests pass, and the `slave` feature builds for both musl targets. |
| 02 Control-plane core | implemented and verified | The control tests and the wasm32 `control` check pass. |
| 03 Guest artifacts | implemented and verified | The required Linux artifact downloads pass (run 47894633485). |
| 04 Firecracker API client | implemented and verified | The hosted Linux check regenerates the API and passes 58 Firecracker tests (run 47858057395). |
| 05 Firecracker driver | implemented; service recovery remains open | The direct two-guest recovery check passes on Dark Tower and in hosted run 49331097441. It does not restore a guest control connection or published port. Issue #1580 remains open. |
| 06 Programs, RPC and Provider | implemented and verified | The `sandbox-e2e` job and the Linux 393-test suite pass (run 47850298465). |
| 07 Cloudflare control plane | implemented; latest validation awaits master | The Cloudflare suite passes 124 native tests after commit `4701c75ad`. Issue #2364 awaits master verification. |
| 08 Cloudflare Worker and deployment | implemented and verified | The Worker build, the hosted Worker harness (run 47875209184) and the product job pass. |
| 09 libkrun driver | implemented and verified | The native Apple Silicon guest and the Linux libkrun guest pass their checks. |
| 10 Docker driver | implemented and verified | The required Linux job passes all seven Docker tests (run 47891910872). |
| 11 Nested sandboxes | dropped | The owner dropped it on 2026-12-12. The code and tests are removed. |
| 12 Sandbox images | implemented and verified | The image build and the guest boot proofs pass, and the disk digests match. |
| 13 Container image source | implemented and verified | The Docker image import path passes in the full `check.yaml` run on `348620340`. |
| 14 Sandboxfile builder | implemented and verified | The Sandboxfile build, export and boot proof passes (run 47986126485). |
| 15 Registry pull | implemented and verified | The public registry build and the seven authentication tests pass (run 48102036968). |
| 16 Docker Sandboxes product | rejected | The owner rejected it on 2026-11-27. |
| 17 Cloudflare Sandbox product | implemented; verification pending | Hosted product checks and the deployed Worker path pass. The local runtime check skips under issue #1526. Private owner access passes, but public port forwarding remains open under #954. |
| 18 Sandbox lifetime and stream cost | implemented and verified | The Linux stream cap test and deployed Worker deadline test pass. The 15 December Workerd/Kiri run verifies timeout cleanup, restart expiry, later command execution and final stop/list behavior. |
| 19 Unified sandbox command | implemented and verified | The command tests pass on Linux, macOS and Windows. |
| 20 Kernelfile builder | implemented and verified | The named kernel build and the two-guest boot pass (run 47965744366). |
| 21 Create targets | implemented and verified | The live Cloudflare create, execute and stop check passes on 2026-12-12. |
| 22 Deploy Cloudflare | implemented and verified | The live provider deployment and the cleanup proof pass. |
| 23 Project deployment registry | implemented and verified | The registry tests and the two-Worker live proof pass (run 48010367411). |
| 24 Named host slaves | implemented and verified | The hosted Linux run 48121319231 passes. The two operator guides are in the sandbox guide index. The release attachment waits for the owner's release tag. |

### Feature 24 publication

The feature has two operator workflows: register an existing named slave, and create a named
slave on the control-plane host.
Each workflow now has a guide:

- `backends/foundation_sandbox/docs/guides/hosts/how-to-register-a-named-host-slave.md`.
- `backends/foundation_sandbox/docs/guides/local/how-to-create-a-named-host-slave.md`.

The sandbox guide index links both guides.
The guides give the prerequisites, the machine for each step, the shortest `ewe_sandbox`
commands, the expected results and the cleanup.
The commands match `src/cli/sandbox.rs` and `src/cli/slave.rs`.
`slave --name` requires `--token-file`. `serve --slave` takes
`address=ADDRESS,token-file=PATH`. `create --driver host` requires `--name`. The Linux
control plane registers the host driver without a `--driver` option.
`tests/named_slaves/mod.rs` runs both workflows with private Unix sockets on Linux, and the
hosted Linux run 48121319231 passes.

The release archive adds the two examples with the first release that includes both
workflows. The release attachment waits for the owner's release tag. This pass adds no code
that attaches the examples before that tag.

The merged-tree process check found a second cause of the same symptom.
A stop call ended at its client deadline before the handler finished.
The record stayed `stopping`, and SIGTERM waited on its stop gate with no budget.
The control plane stayed alive for more than 120 s.

`stop_record` and `kill_record` now wait for a pending stop with
`shutdown_grace` as the budget. The pending stop returns an error at the
deadline, and the control plane can exit.

- New test `control::stop::a_second_stop_of_a_pending_stop_is_bounded`:
  red in 0.10 s ("the second stop did not finish within its shutdown budget"),
  green in 0.10 s.
- All 9 `control::stop` tests pass.
- All 26 `serve::` tests pass.
- `cargo clippy -p foundation_sandbox --features "operator-cli testing" --all-targets -- -D warnings`
  passes.

Process check with a paused Docker container:
- The stop client left while the record was `stopping`.
- SIGTERM ended the control plane in 6 s.
- Before the stop fix, the same class of run stayed alive for more than 120 s.

### A dropped stop completes

Issue #2074 closes the remaining risk of the pending-stop bound.
The stop and kill work now run as a manager task.
The task runs on the host coroutine when the host installs a spawner, else on
the shared executor.
Dropping the caller future does not cancel the task.
The task forces the substrate down at the grace deadline and completes the
stop gate.
A second stop reads the completed gate and gets the report.

- New test `control::stop::dropped_stop_future_still_stops_the_substrate`.
- `control::stop::a_second_stop_of_a_dropped_stop_finishes` now expects the
  report, because the manager task completes the gate.
- All 10 `control::stop` tests pass.
- Strict Clippy passes.

### Stage the named host slave examples with the release

The release workflow packages the existing Linux registration and creation guides.
The archive contains both guide files and has a SHA-256 checksum file.
The package task compares each archived guide with its source.
The release inventory includes both the archive and its checksum.
Public delivery still needs owner authorization for the release tag.

Two independent archive builds on macOS produced identical files.
The checksum check passed. The package task verified both archived guides.

### Apple Silicon tar import readiness

The guest checks the socket after it registers its wake callback.
The deterministic request-body test fails before this repair and passes after it.
The signed operator installs the repaired guest on an Apple M5.
Three fresh imports of the 150,026,240-byte archive pass.
All 143 files in each image match the archive. The filesystem and cleanup checks pass.
Both small controls pass. A truncated archive returns a request error and leaves no image or guest files.
[Issue #1637](https://github.com/ewe-studios/ewe_platform/issues/1637) · [Import guide](../../../backends/foundation_sandbox/docs/guides/local/how-to-import-a-sandbox-image.md)


### Check the donor image layer

Feature 17 now matches the product check. The script saves the image and lists its first layer.
The earlier hosted Cloudflare job passed in under 25 minutes with the existing script.
[Hosted product check](https://github.com/ewe-studios/ewe_platform/actions/runs/48936866223/job/150512265136)


### Match test file helpers to their driver

The focused Apple Silicon installer test build has no warnings.
The retry test group passes all three cases.
The file probe compiles with its Linux Firecracker callers.

## Strict minimal and runner lint profiles

Apple Silicon passes strict Clippy for all targets of the minimal sandbox profile.
The runner-only library profile also passes. The release crate passes 22 tests.
The operator and deployment platform compile together with the locked dependencies.
The full platform matrix remains open.
[#1581](https://github.com/ewe-studios/ewe_platform/issues/1581) · [#1626](https://github.com/ewe-studios/ewe_platform/issues/1626) · [#1629](https://github.com/ewe-studios/ewe_platform/issues/1629)

### Wait for the agent demo control plane to answer

The two-agent check waits for a successful List response before it creates a guest.
A local fixture proves that a failed readiness check remains within the startup budget.
The Create operation runs once after readiness.
[Control readiness issue](https://github.com/ewe-studios/ewe_platform/issues/1659)

## Linux diagnostic compiler setup

The Linux diagnostic workflow installs the pinned Protocol Buffers compiler before Cargo.
Dark Tower passes the archive checksum, tool version, and Durable Streams descriptor generation.
The hosted diagnostic passes its current selector. Dark Tower passes all seven tests from the original named selector.
[#1693](https://github.com/ewe-studios/ewe_platform/issues/1693)

### Check the first container process through procfs

The Cloudflare product test reads the first process command line through the sandbox file service.
The focused Apple Silicon test target compiles. The runtime case needs the product fixture.
[Process identifier issue](https://github.com/ewe-studios/ewe_platform/issues/960)

## Installer fixture feature boundary

The Apple Silicon test installer compiles with and without the images feature.
Three control service tests verify wake, no-spin, and progress delivery.
Dark Tower passes all eight Linux kernel recipe tests, including named kernel verification.
[#2134](https://github.com/ewe-studios/ewe_platform/issues/2134)

## Released Sandboxfile ADD on Dark Tower

The checksum-verified Linux AMD64 v0.0.9 package builds and boots a Sandboxfile with ADD on Dark Tower.
The guest prints the added file in the local Firecracker mode. The default jailed Docker import remains open.
See the [package proof](../../../backends/foundation_sandbox/docs/guides/local/how-to-run-guests-with-a-selected-kernel.md#published-package-check).

## Private writable disk for jailed import

The linked GNU operator imports tar and Docker images on Dark Tower. Both guests boot and pass readback.
The monitor uses the reserved non-root user and group. The private disk remains mode 0600.
The supervisor restores ownership through its open descriptor before the importer commits the disk.
The fixture verifies startup failure, cancellation, substituted files, links, and invalid access settings.
The failed paths leave no image, work disk, control group, or identity reservation.
The operator digest is `8685825f9461c071e8341d861c6ea22c8fdcf54c94633ba668421fd4d16089e1`.
The jailed Sandboxfile build and file readback pass. Apple Silicon passes all 12 importer tests.
[Import guide](../../../backends/foundation_sandbox/docs/guides/local/how-to-import-a-sandbox-image.md#import-on-a-linked-firecracker-host) · [#2135](https://github.com/ewe-studios/ewe_platform/issues/2135)

## Stored image verification

Apple Silicon passes all 92 image tests and the explicit image verification command test.
The suite checks receipt reuse, byte changes, file replacement and a rejected corrupt portable export.
The command reports failure for corrupt data under the manual policy.
See the [verification guide](../../../backends/foundation_sandbox/docs/guides/local/how-to-import-a-sandbox-image.md#verify-a-stored-image) and [issue #980](https://github.com/ewe-studios/ewe_platform/issues/980).

## Guest path check under emulation

Native Linux Arm64 and emulated AMD64 pass all 69 guest tests, including the three original link checks.
A separate emulated check forces the kernel call to report unavailable. The resolver reads only the guest copy.
A disposable root without the process descriptor filesystem returns an operation-not-supported error.
[Guest link guide](../../../backends/foundation_sandbox/docs/guides/local/how-to-run-local-sandboxes.md#run-a-program-through-a-guest-link) · [#2144](https://github.com/ewe-studios/ewe_platform/issues/2144)

## File metadata boundary for image verification

The Apple Silicon storage boundary check and all ten image store tests pass.
The native virtual filesystem supplies the identity and change fields without changes to the receipt.
[Image verification guide](../../../backends/foundation_sandbox/docs/guides/local/how-to-import-a-sandbox-image.md#verify-a-stored-image) · [#2154](https://github.com/ewe-studios/ewe_platform/issues/2154)

### Native Docker source build

Dark Tower builds the original #1685 Docker fixture with the static GNU preview and Firecracker 1.18.0.
The cold command uses a fresh image store and the checked kernel and guest files.
Build commit starts at 136.7895 seconds. The command publishes and exits at 143.1419 seconds.
The resulting portable disk passes all five read-only file system checks.
Removal keeps the original Docker image and leaves no private guest control group.
[Local Docker build guide](../../../backends/foundation_sandbox/docs/guides/local/how-to-run-guests-with-a-selected-kernel.md#build-a-sandbox-image-from-a-local-docker-image)

### 13 December 2026: Cancel one managed command

Linux AMD64 passes 74 guest tests, including pending launch and repeated cancellation.
Apple Silicon Docker runs a Linux Arm64 guest and passes the managed cancellation test.
The selected command exits on signal 9. Another command exits with its expected code.
The test stops the sandbox and checks the guest command path.
See [Cancel one command](../../../backends/foundation_sandbox/docs/guides/local/how-to-run-local-sandboxes.md#cancel-one-command-in-a-managed-sandbox).

## Docker container information

The Docker handle saves the engine creation time and state at launch or attach.
The synchronous information method returns that snapshot. The asynchronous inspection method reads the current state.
On native AMD64 Arch Linux, 19 Docker simulation tests pass.
The Docker Engine 29.7.2 test starts and stops an Alpine sandbox.
It verifies creation time, live state, the saved state, and the typed error after removal.
[Container inspection guide](../../../backends/foundation_sandbox/docs/guides/local/how-to-run-local-sandboxes.md#read-a-docker-containers-current-state) · [Issue 945](https://github.com/ewe-studios/ewe_platform/issues/945)

## Invalid Firecracker guest listener

On Dark Tower, Firecracker 1.18.0 boots the pinned Linux 6.1.155 kernel and Ubuntu SquashFS fixture.
The rebuilt static guest reports the invalid listener in 16 concurrent trials, and the normal command still runs.
The command-line fixture retains exit code 64 for a process that does not run as the guest init.
See [the Firecracker guide](../../../backends/foundation_sandbox/docs/guides/local/how-to-run-local-sandboxes.md#firecracker-on-amd64-linux).
[Issue #2195](https://github.com/ewe-studios/ewe_platform/issues/2195)

## Image receipt limit and context export on 14 December 2026

The image store receipt limit now uses `ImageLimits` with a 2,048-byte default.
The focused test passes one case, and all 11 image store tests pass.
The image build command now writes portable files under its selected context.
The CLI regression passes for relative and absolute contexts outside the file provider root.
The import guide and guide index link to this workflow and test.
Issues [#2198](https://github.com/ewe-studios/ewe_platform/issues/2198) and [#2168](https://github.com/ewe-studios/ewe_platform/issues/2168) await master verification.

## 14 December 2026: strict feature profiles

The private JSON helpers compile only with both `deploy-cloudflare-cli` and `native-lan`.
The image builder output helper compiles with `images`, which owns its importer callers.
Both strict Apple Silicon Clippy profiles pass with `-D warnings` after these narrow gates.
The image importer passes 15 tests, and the registry passes 7 tests.
The runner-only strict profile also passes. Cargo reports one existing unused optional dependency warning.
The combined CI lockfile check passes after the approved #191 task runner changes.
Issue [#2132](https://github.com/ewe-studios/ewe_platform/issues/2132) remains open pending hosted checks.

## Repair spec 77 example links on 14 December 2026

Five links now point to their existing sandbox example files under `backends/foundation_sandbox/examples/`.
The spec 77 document check reads 49 Markdown files and reports zero problems.
The files in the example directories remain unchanged.
Issue [#2275](https://github.com/ewe-studios/ewe_platform/issues/2275) stays open until master verification.

## Strict sandbox profiles on 14 December 2026

Draft #2268 gates the test pool on features that have callers.
It gates unpack stage reports on `testing` and uses an explicit empty manifest assertion.
Dark Tower passes three locked strict profiles: Cloudflare tests, slave command tests, and image tests.
The image importer passes all 15 tests, including rejected timestamp publication.
Mac master `c090346bc` passes all 30 Create tests for the command-line interface and testing features.
Issue [#1581](https://github.com/ewe-studios/ewe_platform/issues/1581) remains open until master verification.
## Linux streaming readiness

Dark Tower rebuilds master `c090346bcc` with locked inputs. Three slave suite runs pass.
Each run passes all 75 tests and includes the two streaming cases from the issue.
The direct pipe readiness test passes in a separate local Cargo fixture.
That fixture uses the unchanged master reactor as a dependency.
Keep the issue open for the original timing in the shared response transport.

[Issue 866](https://github.com/ewe-studios/ewe_platform/issues/866) · [Local sandbox guide](../../../backends/foundation_sandbox/docs/guides/local/how-to-run-local-sandboxes.md)

## Operator image flow

The command test imports and lists a Docker image from a fake Engine.
It runs an explicit program against the imported disk and removes the image.
All 18 importer tests and two run routing tests pass on Apple Silicon.
The unavailable Docker control also verifies a successful tar import.

On Dark Tower, master `c090346bcc` passes the locked local routing test.
Its operator reaches the local store lookup for an absent image key and returns status 125.
The archived guest proof on candidate `eb8ee827c` prints Alpine 3.22.8 without a remote address.
The same run command code is present in both revisions.

[Image guide](../../../backends/foundation_sandbox/docs/guides/local/how-to-import-a-sandbox-image.md) · [Image flow issue](https://github.com/ewe-studios/ewe_platform/issues/997) · [Local routing issue](https://github.com/ewe-studios/ewe_platform/issues/1572)

## Firecracker recovery on 14 December 2026

[Task 03](../../../.workbenches/sandbox-agent-closure/tasks/03-operator-and-runtime/task.md#firecracker-recovery-checks-for-1580) updates the original feature 05 restart behavior.
The driver returns a handle only for a verified surviving monitor.
The Linux Arm64 run passes 33 driver tests and seven manager restore tests.
A live guest restart with a published service remains open under #1580.

The hosted two-guest restart check is ready for the existing Sandbox E2E workflow.
It requires Linux hardware virtualization. The local container cannot run it.
The test covers the approved case where the runtime preserves direct guests.
The Linux Arm64 test binary compiles. All 40 Firecracker driver and manager restore tests pass.
The required live check reports unavailable hardware virtualization and guest tools in the local container.

### Live restart on Linux AMD64

On 15 December 2026, Dark Tower passes the two-guest restart check at `ea2d46d9b`.
Firecracker 1.18.0 matches the executable checksum in the release pin.
The replacement operator reads both original guest markers after the first operator exits.
It stops the first guest. The second monitor stays live, and its guest answers another command.
The test stops the second guest and leaves no recovery run directory or monitor in its test lane.
The hosted check passes at the same source revision. Both checks use direct guests without published services.
These checks prove direct guest recovery after operator exit. They do not restore a guest control connection or published port binding after a daemon restart.
Issue [#1580](https://github.com/ewe-studios/ewe_platform/issues/1580) stays open for that service case.
[Hosted restart result](https://github.com/ewe-studios/ewe_platform/actions/runs/49331097441/job/151800186990)

## Cloudflare container classes, issue 952

The deployment plan checks class names, application names and image pins before deployment.
The library selects a configured control by its full image reference.
See [Task 05](../../../.workbenches/sandbox-agent-closure/tasks/05-cloudflare/task.md) for the local checks.
The stock Worker still exports one sandbox class. Hosted acceptance remains open.

## Interactive terminals, issue 953

The library streams terminal events through the execution handle.
The session applies the disconnect policy only before exit.
The macOS fixture passes. The stock Worker has no terminal provider.
See [Task 05](../../../.workbenches/sandbox-agent-closure/tasks/05-cloudflare/task.md).

## Private service access, issue 954

On the integrated Worker candidate, the service activates after its readiness probe.
The owner fetch returns the expected service reply. Anonymous and foreign-subject fetches fail.
These checks prove private owner authorization and readiness.
They do not provide the caller's public `getTcpPort(port).fetch` route for a sandbox port.
Issue [#954](https://github.com/ewe-studios/ewe_platform/issues/954) stays open for public port forwarding.
See [Task 05](../../../.workbenches/sandbox-agent-closure/tasks/05-cloudflare/task.md) for the local results.

## Feature 18 lifetime and stream-cost acceptance on 15 December 2026

The local Workerd and Kiri check runs the built Worker with a Linux AMD64 guest.
The command stream reaches its configured 35-second limit and returns `deadline_exceeded`.
The guest removes process 11, then completes a second command.
After Workerd restarts, the expired sandbox returns `not_found`.
The sandbox without a fixed lifetime remains available, runs a command, and stops.
The final list is empty.
See the [operator guide](../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-run-a-cloudflare-sandbox.md#check-the-command-deadline-and-sandbox-lifetime)
and [feature 18](features/18-sandbox-lifetime-and-stream-cost/feature.md).

The separate Cloudflare driver suite passes 124 native tests after commit
[`4701c75`](https://github.com/ewe-studios/ewe_platform/commit/4701c75ad).
It checks rejection above the one virtual central processing unit limit and a successful one-unit start.
Issue [#2364](https://github.com/ewe-studios/ewe_platform/issues/2364) remains open until master verification.

## Portable filesystem snapshots, issue 955

The host can export a guest directory and restore the archive into a fresh guest. Runtime state remains unsupported.
See [Task 05](../../../.workbenches/sandbox-agent-closure/tasks/05-cloudflare/task.md) for the local results.

## Outbound destinations, issue 956

The provider must enforce the configured policy or reject restricted networking. The stock provider rejects it before startup.
See [Task 05](../../../.workbenches/sandbox-agent-closure/tasks/05-cloudflare/task.md) for the local results.

## Private bucket backups, issue 957

The private bucket adapter saves and restores directory backups. Direct bucket mounts remain unavailable.
See [Task 05](../../../.workbenches/sandbox-agent-closure/tasks/05-cloudflare/task.md) for the local results.

## Shipped Worker class selection, issue 952

The Worker selects two configured pinned images through one endpoint.
The macOS fixture starts both Linux containers and verifies different replies and image digests.
See [Task 05](../../../.workbenches/sandbox-agent-closure/tasks/05-cloudflare/task.md) for the result.

## Imported image run commands

The local operator runs the stored command when the caller omits the program.
An explicit program takes priority.
The operator releases the guest when its image has no stored command.

On Apple Silicon, the operator fixture passes three cases with the change.
It checks an explicit override, a stored command, and cleanup when the command is missing.
It also checks usage errors before guest creation for remote runs and runs without an image.
The [unmodified master revision](https://github.com/ewe-studios/ewe_platform/commit/673cf2719caa51689373e2ee98d313f55695c64f) passes both earlier command-line cases.

[Image import guide](../../../backends/foundation_sandbox/docs/guides/local/how-to-import-a-sandbox-image.md) · [Issue #2287](https://github.com/ewe-studios/ewe_platform/issues/2287)

## Cloudflare Task 05 after merge 2321

The Worker starts both image classes locally. Its private fetch returns the expected reply only to the fixture owner.
The six native checks for issues 953 through 957 pass.
See the [Task 05 record](../../../.workbenches/sandbox-agent-closure/tasks/05-cloudflare/task.md).

## Cloudflare dynamic service acceptance after 2324

The local Worker stages and activates the Python service on the integrated 2324 revision.
The owner fetch succeeds after the readiness probe. Anonymous and foreign-subject calls fail.
The [Task 05 record](../../../.workbenches/sandbox-agent-closure/tasks/05-cloudflare/task.md) holds the source and module hashes.

## Cloudflare virtual CPU validation

The stale driver test fails on pull request 2361 at `779ded399`. It requests eight virtual central processing units (vCPUs).
The corrected tests check a typed rejection before container start and a successful start with one vCPU.
All 124 local Cloudflare tests pass on Apple Silicon macOS with the correction.

[Issue #2364](https://github.com/ewe-studios/ewe_platform/issues/2364)

## Local Worker command deadline and lifetime

On Apple Silicon macOS, Workerd and Kiri run the built Worker with a Linux AMD64 guest.
The WebAssembly module has SHA-256 `12046c5cc88220f5f5b822762b1373639b02689362189bfec47225ee60fbd2f3`.
The Worker source and refreshed lock file match pull request 2361 at `779ded399`.

The typed command stream reaches its configured 35-second limit and returns `deadline_exceeded`.
The guest removes process 11 and runs a second command.
The fixture then restarts Workerd with the same storage after the second sandbox's saved lifetime deadline.
Get returns `not_found` for the expired sandbox. List returns the sandbox without a fixed lifetime.
The remaining sandbox runs a command and stops. The final List response is empty.

[Operator guide](../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-run-a-cloudflare-sandbox.md#check-the-command-deadline-and-sandbox-lifetime) · [Feature 18](features/18-sandbox-lifetime-and-stream-cost/feature.md)

## Shared libkrun on Dark Tower on 15 December 2026

Linux AMD64 passes diagnosis and real guest launch with a private shared runtime at master `ff0e58a2b`.
The signed test library also passes private sibling diagnosis, missing file rejection, and offline repair.
[Private runtime guide](../../../backends/foundation_sandbox/docs/guides/release/how-to-install-private-libkrun.md#linux-shared-runtime-verification)

## Published Firecracker service recovery

[Task 03](../../../.workbenches/sandbox-agent-closure/tasks/03-operator-and-runtime/task.md#recover-guests-with-published-services) defines the approved restart behavior.
The implementation prepares direct launches with published Transmission Control Protocol (TCP) ports for reattachment.
The Linux Arm64 driver suite passes 36 tests. The test container has loopback access only.
The combined Linux Arm64 run passes 114 control tests with the manager source and tests from `6f2997491`.
Issue [#1580](https://github.com/ewe-studios/ewe_platform/issues/1580) remains open pending the two-guest live restart check.
The linked jail supervisor keeps its existing exit policy.
The first hosted attempt, [run 49416144737](https://github.com/ewe-studios/ewe_platform/actions/runs/49416144737), passed 468 tests and failed the new helper before guest boot.
The fixture omitted explicit Firecracker driver selection. No recovery assertion ran. A corrected hosted run remains required.
The next attempt, [run 49419131195](https://github.com/ewe-studios/ewe_platform/actions/runs/49419131195), passed 468 tests and failed the helper before guest boot because its manager lacked guest network configuration.
No recovery assertion ran. A corrected hosted run must configure the Firecracker network and pin the monitor from the published identity.
The following attempt, [run 49422168986](https://github.com/ewe-studios/ewe_platform/actions/runs/49422168986), passed 468 tests and failed after guest boot when the second published port returned no data.
This happened before the hard operator kill. The fixture must wait for both distinct service replies before it announces readiness.

The readiness handshake passes on source `dc27cde5182d2467da1f211872ab5bf4d7ffb612` in [hosted run 49425286217](https://github.com/ewe-studios/ewe_platform/actions/runs/49425286217/job/152136094757).
The named test confirms operator `SIGKILL`, reattachment to both guest identifiers, the first guest stop, and continued service from the second guest.
The sandbox step reports 469 passed and 0 failed on hosted Linux AMD64.
The guide's manual commands were not run separately. Issue #1580 remains open pending master verification.

## Firecracker restart verification on master

Master `b22af4aa4e412f4ad192b508faf9920f9029457f` contains pull request #2361.
The [master sandbox job](https://github.com/ewe-studios/ewe_platform/actions/runs/49442566462/job/152195444757) passes 469 tests.
The published-service test restores both original guest identifiers and checks both service replies.
It releases the first guest's port. The second service still replies.
GitHub closes [#1580](https://github.com/ewe-studios/ewe_platform/issues/1580).

The [downloaded demo job](https://github.com/ewe-studios/ewe_platform/actions/runs/49442566462/job/152206505352) still fails guest Domain Name System (DNS) resolution.
[#2428](https://github.com/ewe-studios/ewe_platform/issues/2428) tracks that failure.

## Registry base fixture verification

Issue [#2459](https://github.com/ewe-studios/ewe_platform/issues/2459) reproduces on Apple Silicon at master `be398a401`.
The Sandboxfile build fails with a short read before it can publish the disk image.
A Linux AMD64 archive check reports a truncated header for the same fixture bytes.

The fix uses the shared registry tar fixture and a 64 mebibyte disk.
On Apple Silicon, both image feature profiles pass the Sandboxfile check and seven registry tests per profile.
The profiles are `images,docker,testing,slave` and `images,docker,testing,slave,cli`.
The baseline log digest is `809bf567f54875a128d3ea21fd53cc9b4d29545558db6d6792be280fa7eb90eb`.
The fixed macOS log digest is `d9176c804a8237fb2837d83b45e06ab701a7ee3178fb425ab08aa08a3623bfeb`.
The focused Linux AMD64 run also passes the Sandboxfile check with `images,docker,testing,slave`.
It uses the repository CI image, locked dependencies, and a local test registry.
The Linux test runs in Kiri with loopback access and does not start a guest.
The tested patch digest is `6f6357aaa1b6a357405dcee05475afe57af3aa921562ee45413bb72873bb0e96`.
The Linux log digest is `1a6e2e5844c66468a01d17fa6190e155fffa80120d1cdab6f48acd53192eb543`.
[User guide](../../../backends/foundation_sandbox/docs/guides/local/how-to-import-a-sandbox-image.md#build-from-a-registry-image)

## Firecracker guest proof after pull request 2438

On master `1b5ba1e85`, the [hosted sandbox job](https://github.com/ewe-studios/ewe_platform/actions/runs/49477456051/job/152330309482) passes 469 tests.
The tests recover a published service and two surviving guests after operator exit.
The [downloaded demo](https://github.com/ewe-studios/ewe_platform/actions/runs/49477456051/job/152344791325) resolves `example.com` from both guests.

## Image import disconnect checks on 15 December 2026

[Issue #2499](https://github.com/ewe-studios/ewe_platform/issues/2499) tracks this change.

The importer stops a partial Docker export when its observer disconnects.
It completes disk publication after it receives all required input, even if the observer disconnects.
The new checks hold the export before end of input and hold disk output reservation after end of input.
Both disconnect checks pass on Apple Silicon macOS in the `operator-cli testing` test binary.
Both checks also pass on Dark Tower Linux at `786ecc19f` in 0.20 seconds.
The [test entry point](../../../backends/foundation_sandbox/tests/mod.rs) enables the image suite only on Unix systems.
Windows runs the storage tests separately.
The early disconnect removes the partial archive and temporary container without publishing an image.
The later disconnect publishes the tag and an intact disk after the observer leaves.
The first image suite passes 98 checks. Its completion fixture exceeds ten seconds with a 64 mebibyte disk.
The final completion fixture uses a one mebibyte disk and passes alongside the early disconnect check.

[Image import guide](../../../backends/foundation_sandbox/docs/guides/local/how-to-import-a-sandbox-image.md#observe-an-import)

## Remaining verification and release outcomes

The hosted Firecracker check supersedes the earlier pending service recovery entries.
The [master recovery job](https://github.com/ewe-studios/ewe_platform/actions/runs/49442566462/job/152195444757) passes the two-guest restart check.

| Area | Current evidence and remaining outcome |
| --- | --- |
| Feature 07, Cloudflare control plane | Master contains the [#2364 fix](https://github.com/ewe-studios/ewe_platform/commit/b22af4aa4e412f4ad192b508faf9920f9029457f). Both processor limit tests pass on Apple Silicon macOS in 0.44 seconds. The driver and its tests match master `c62768359`. |
| Feature 17, Cloudflare Sandbox product | [#1526](https://github.com/ewe-studios/ewe_platform/issues/1526) closes with [hosted isolation evidence](https://github.com/ewe-studios/ewe_platform/commit/d4a1d57726a06c4aeb2813180081627c03022887). The local product test still skips the second container. |
| Feature 17, public port forwarding | [#954](https://github.com/ewe-studios/ewe_platform/issues/954) remains open. The private readiness and owner access checks do not verify the public port route. |
| Cloudflare class selection | [#952](https://github.com/ewe-studios/ewe_platform/issues/952) remains open for hosted verification of the two-class Worker. |
| Cloudflare product limits | The stock Worker lacks a terminal provider ([#953](https://github.com/ewe-studios/ewe_platform/issues/953)). Runtime state snapshots ([#955](https://github.com/ewe-studios/ewe_platform/issues/955)), outbound allow lists ([#956](https://github.com/ewe-studios/ewe_platform/issues/956)), and bucket mounts ([#957](https://github.com/ewe-studios/ewe_platform/issues/957)) remain open. |
| Feature 24, named host slaves | [The draft](https://github.com/ewe-studios/ewe_platform/releases/tag/untagged-5ce0b8d570399eed8803) contains the examples archive and its checksum. Publication waits for the owner. |
| Task 01, private runtime release | The staged Windows capability and macOS install, repair, and boot checks pass. The ordinary macOS install cannot fetch the draft catalog checksum. [#2076](https://github.com/ewe-studios/ewe_platform/issues/2076) tracks the release catalog. |

### Staged Windows operator on 16 December 2026

The Windows Server 2022 guest on Dark Tower runs the version 0.0.10 operator.
The package comes from [release run 49345326158](https://github.com/ewe-studios/ewe_platform/actions/runs/49345326158).
The archive SHA-256 digest is `ce9aace43d3d1ebcffa2c5e4286964dc65e54b76d1db9c2bc908d36fe4adf053`.
The executable matches the package inventory.

- `--version` prints 0.0.10.
- Default install and explicit libkrun install request a configured execution host.
- Default doctor reports unavailable Docker without `DOCKER_HOST` and exits 1.
- Explicit libkrun doctor reports the Linux and macOS requirement.
- The checks leave the private profile empty. The guest returns to its stopped state.

### Focused image and Docker checks on 16 December 2026

The existing Apple Silicon operator test binary passes three checks in 0.61 seconds.
The image policy check covers a changed disk and the three approved verification modes.
The two Docker checks cover saved state, current inspection, and a daemon failure.
See [Task 02](../../../.workbenches/sandbox-agent-closure/tasks/02-image-verification/task.md) and [Task 03](../../../.workbenches/sandbox-agent-closure/tasks/03-operator-and-runtime/task.md).

### Staged macOS private runtime on 16 December 2026

The local signed Apple Silicon package has version 0.0.10.
Its SHA-256 digest is `51fd658fe708311c11247b8380194376233a27000083e11b1e37ea078b9b9967`.
The package and the downloaded workflow package have different operator and firmware digests.
The local package uses the version 3 catalog and checked Arm64 archives from [release run 49345326158](https://github.com/ewe-studios/ewe_platform/actions/runs/49345326158).
Install succeeds and a second install reuses the private runtime generation.
After the extracted package moves, the standalone operator reports static libkrun ready.
The Alpine guest prints `ready`. Doctor names the exact path after the private firmware moves.
The staged install restores the firmware in a new private generation.
Doctor passes again, and the Alpine guest prints `ready` after repair.
The operator processes use a private home with no loader search variables.
The test removes its private home and retains logs in `.tmp/spec77-private-runtime-20261216`.

## Background command deadline on 16 December 2026

Dark Tower Linux passes both background command checks in 3.51 seconds.
A request deadline ends the caller wait after the guest accepts the command.
A separate command finishes while the original command waits. A new owner request reads the file from the original command.
[Issue #2525](https://github.com/ewe-studios/ewe_platform/issues/2525) tracks replay of the original output and exit event.
See the [background command guide](../../../backends/foundation_sandbox/docs/guides/local/how-to-check-background-command-deadlines.md).

## Image build cancellation on 16 December 2026

The macOS test passes when the caller closes the image build stream.
The guest stops. The test confirms removal of the work disk and retention of the base image.
[Issue 2527](https://github.com/ewe-studios/ewe_platform/issues/2527) tracks the service case in Task 04.

## Signed preview verification on 16 December 2026

The [installation record](../../../backends/foundation_sandbox/docs/guides/release/how-to-install-staged-release-artifacts.md#version-0010-preview-verification) covers all 38 files from `a69e6e61e`.
The preview uses a disposable key. Linux installs the operator, Firecracker runtime and both x86-64 guest images.
The privileged installer stops at the root directory permissions. [Issue 2532](https://github.com/ewe-studios/ewe_platform/issues/2532) tracks this check.
A separate guest boot succeeds with a temporary copy. The check removes its temporary files and control group.

## Downloaded Firecracker demo on 16 December 2026

[Issue 2540](https://github.com/ewe-studios/ewe_platform/issues/2540) records the producer metadata in the demo checksums.
The Dark Tower replay uses the downloaded binaries, guest disk and kernel from [run 49619129534](https://github.com/ewe-studios/ewe_platform/actions/runs/49619129534).
It removes two checksum entries for missing producer files in a temporary copy.
The corrected packaging step checks all 12 portable entries.
The [two-guest check](../../../backends/foundation_sandbox/docs/guides/local/how-to-run-guests-with-a-selected-kernel.md) passes networking, service replies and cleanup.

## Service operation recovery on 16 December 2026

The [service image test](../../../backends/foundation_sandbox/tests/sandboxfile/service.rs) and the local cancellation test pass on Dark Tower Linux.
A complete upload starts one build. An identical retry returns the same operation. The service rejects changed input.
The service rejects incomplete input before acceptance. It rejects a foreign read or cancellation.
The owner can reconnect, cancel a running build and read a completed result after the listener restarts.
The test also checks the build deadline. See the [image guide](../../../backends/foundation_sandbox/docs/guides/local/how-to-build-images-on-a-sandbox-host.md).

Seven Linux guest checks verify command output, error output, exit status, concurrent reads, expiry, truncation and explicit cancellation.
The guest accepts a new connection from the original owner. It rejects another owner's read, input and signal.
Replacing the guest releases retained output. The [command guide](../../../backends/foundation_sandbox/docs/guides/local/how-to-check-background-command-deadlines.md) describes the limits.

Dark Tower runs the native operator again with the same guest after a disconnect.
The owner reads the original output and exit code 19 without starting the command again.
The local Worker check uses two signed test identities and two Linux guests on Kiri.
Each owner reads both output streams and exit code 19 twice. The service denies a foreign caller.
Both guests stop. This test uses local identities. Hosted Cloudflare acceptance remains open.

## Firecracker storage fixture on 16 December 2026

The [linked Firecracker checks](../../../backends/foundation_sandbox/docs/guides/release/how-to-run-linked-firecracker.md) pass on Dark Tower Linux with Firecracker 1.18.0.
One command boot and two recovery checks pass. Both published services survive operator termination.
Stopping one guest releases only its port. [Issue 2553](https://github.com/ewe-studios/ewe_platform/issues/2553) awaits integration.

## Recovery regression checks on 16 December 2026

Dark Tower Linux passes 258 of 261 checks in the first run. The three remaining checks pass separately.
Two listeners need independent cache paths. The guest check passes after the in-memory lookup changes its name.
The [blocking call check](https://github.com/ewe-studios/ewe_platform/issues/2555) stays in place.
Windows compiles and links the operator test target at bbc420010. The compiler cache reports 346 requests and no errors.
This build does not run the Windows tests.

## Linux installer on 16 December 2026

All 40 isolated installer tests pass on Dark Tower.
The [staged installation guide](../../../backends/foundation_sandbox/docs/guides/release/how-to-install-staged-release-artifacts.md) records the root permission check.
The host permissions stay unchanged. The signed release still needs a separate installation check.

## Native recovery lint on 16 December 2026

Apple Silicon passes strict Clippy for the reduced operator library and binaries without dependency lint checks.
Dark Tower passes 18 checks after the preset change. These include five preset checks and eight storage checks.
The [test target warnings](https://github.com/ewe-studios/ewe_platform/issues/2556) and [drawing documentation](https://github.com/ewe-studios/ewe_platform/issues/2557) remain separate.

The final Linux run passes all 23 selected tests with the same ten source and test files as macOS.
The compiler cache reports 73 requests and no errors. The run covers both image policies and storage migration.

## Sandbox test checks on 16 December 2026

Dark Tower Linux passes all 48 affected tests after the fixture changes.
The tests cover named host restart, owner isolation, image import cancellation, image storage and workload transfer limits.
The test fixtures use the shared clock and compare credentials without displaying their contents.

### Cloudflare class and private service checks

The offline macOS run passes 17 container tests. Three cleanup tests pass.
The tests check distinct replies for pinned images and reject ambiguous image selection.
The private service checks the saved owner before it sends a request.
The standard hosted job omits the two dedicated fixtures. Use the [hosted checks](../../../.workbenches/sandbox-agent-closure/tasks/05-cloudflare/hosted-acceptance.md) for provider evidence.

### Strict lint verification

The reduced operator passes strict Clippy on macOS for all targets, including the tests.
The check excludes dependencies. The four test files match the files in the Linux run.
[Issue 2556](https://github.com/ewe-studios/ewe_platform/issues/2556) awaits integration.

## Production Linux package inspection on 16 December 2026

[Release run 49664915875](https://github.com/ewe-studios/ewe_platform/actions/runs/49664915875) uses tag `agent_sandbox-v0.0.10` at `4ccd0f2fd`.
All eight Linux artifact digests match the run metadata.
The offline checks on macOS cover both Linux architectures.

- Each operator package matches all nine manifest checksums. Only `bin/ewe_sandbox` has executable permissions.
- Each embedded guest matches its standalone guest byte for byte. Both standalone guests pass the static verifier.
- The packages contain the expected firmware and no separate driver program.
- All eight recipe archive checksums and 16 internal checksums match. Kernel headers and recipe settings match the tagged inputs.
- The installer and public verification key match the tag. The key matches the runtime copy.
- The Worker archive contains one upload with the expected entry point, WebAssembly header, compatibility settings and four bindings.

The inspection runs no downloaded program. It does not verify guest filesystem contents or runtime behavior.
The signed catalog and installed agent check remain open.

## Stored image verification on 16 December 2026

Four Dark Tower Linux tests pass for [stored image verification](../../../backends/foundation_sandbox/docs/guides/local/how-to-import-a-sandbox-image.md#verify-a-stored-image).
Three unchanged lookups reuse the record without a full read or rewrite.
The explicit command detects same-length damage and exits with status 125.
A failed staged export preserves all previous files and removes the temporary copy.
The offline macOS Cloudflare suite passes 133 tests. This run excludes hosted tests.

## Automatic guest disk capacity on 16 December 2026

The [image guide](../../../backends/foundation_sandbox/docs/guides/local/how-to-import-a-sandbox-image.md#choose-guest-disk-capacity) describes automatic and exact capacity.
A fresh import or directory image uses its input, filesystem overhead and a configurable free space reserve.
A stored base retains its capacity. The operator cannot predict extra writes in later build steps.
The new option is `--guest-disk-size-mib`. The existing `--size-mib` alias works for create, import and build.

Dark Tower Linux passes 44 checks and strict Clippy for the reduced configuration.
All 24 import checks pass on macOS. The Linux run also verifies the corrected concurrent build test.
The directory fixture contains 1,024 small files and a larger file. Its disk has 35,696,640 free bytes and 10,722 free file identifiers.
The startup log fixture now uses a private runtime directory. The isolated macOS check passes.

## Command cancellation on 16 December 2026

Dark Tower Linux passes all nine [background command tests](../../../backends/foundation_sandbox/docs/guides/local/how-to-check-background-command-deadlines.md).
The launch test pauses after process registration and before the guest acknowledges launch.
The guest stops and collects the child before the test releases the reply.
The completion test keeps an output pipe open after exit. Cancellation preserves the original exit status of 23.
The guest test driver also builds without the testing feature. The compiler cache reports 153 requests and no errors.

## Tagged platform checks on 16 December 2026

The [production package jobs](https://github.com/ewe-studios/ewe_platform/actions/runs/49664915875) pass on all four platforms.
The Windows and macOS archive digests and all seven manifest checksums match.
The Mac operator passes signature and entitlement checks. Its embedded Linux guest matches its recorded digest.
The Mac operator uses system libraries and the packaged firmware.

Dark Tower runs the tagged Windows operator on Windows Server 2022.
All five [platform checks](../../../.workbenches/sandbox-agent-closure/tasks/01-private-libkrun/task.md#platform-checks) return the expected results.
The default installation requests a configured host. Default diagnosis reports the unavailable Docker transport.
Only default diagnosis creates two empty directories. Both explicit libkrun commands leave the test profile empty.
The worker removes the fixture and returns the Windows guest to its stopped state.

The separate development build passes all 59 macOS command and concurrent build checks after the fixture corrections.

## Full operator and guest checks on 16 December 2026

Dark Tower Linux passes strict Clippy for all targets with `operator-cli testing` and `slave cli testing` in issue #2563.
All 43 personal host, control and enrollment checks pass. They include an existing client after storage migration.
All 28 guest execution checks pass. They include cancellation during launch and after exit.

Both native preset jobs pass for the production tag. GitHub accepts the review for `sandbox-image-push` and queues the image upload.
The tag precedes the native storage migration. Package checks on that tag do not verify the migration.

The macOS operator passes 90 tests. The suite skips one separate staged installation check.
The [Windows guide](../../../backends/foundation_sandbox/docs/guides/release/how-to-install-staged-release-artifacts.md#windows-client) lists all five tagged checks.
The full macOS operator also passes strict Clippy for all targets.

## Production preset verification on 16 December 2026

[Run 49664915875](https://github.com/ewe-studios/ewe_platform/actions/runs/49664915875) uses revision `4ccd0f2fd`.
Both Linux operator archives and both native presets match their checksums.
All four native preset entries reference the correct Firecracker and libkrun kernel archives.
The kernel checksums and processor types match the recipe records.
Each disk contains the executable agent for its processor type. The guest checksums and sizes match the manifests.
These archive checks do not execute the agent or verify the final catalog signature.

The [tagged Mac operator](../../../backends/foundation_sandbox/docs/guides/release/how-to-install-staged-release-artifacts.md#tagged-macos-package-verification) uses the same revision's staged version 3 catalog.
The default installation and both explicit installs select one runtime generation.
After the original package moves, the operator starts Alpine without network access.
The diagnostic identifies the missing firmware. Repair restores the packaged bytes. The second boot also prints `ready`.
The release workflow uploads the verified Worker image after review. The version 6 catalog remains a separate check.

## Version 6 preset inputs on 16 December 2026

The [assembly job](https://github.com/ewe-studios/ewe_platform/actions/runs/49664915875/job/153041198852) passes.
All seven entries in [the input archive](https://github.com/ewe-studios/ewe_platform/actions/runs/49664915875/artifacts/16948836357) match the same release revision.
Four entries select the native disks and kernels. Two entries select one Docker index in `ewestudios/agent-rpc-preset`.
The job checks both Linux processor types and their exact image digests.
The seventh entry matches the protected Worker image and its deployment archive.

## Local Cloudflare checks on 16 December 2026

On macOS, 152 native Cloudflare tests and two filesystem and backup tests pass.
The deployment digest check and three cleanup checks also pass.
The Worker build uses source from `097e15c0f`. The WebAssembly digest is `41021226d85d131b1cb4bd92997643d80715d82074b69ac7c5edd7dcc2cae003`.
The [two-class check](../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-run-a-cloudflare-sandbox.md#check-two-pinned-container-classes) runs both pinned images with Kiri.
Each image returns its own reply. The Worker rejects an unknown digest. All three stop requests succeed.
The [private services check](../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-run-a-cloudflare-sandbox.md#private-services) verifies distinct replies for two local owners.
The check uses signed test identities. Hosted checks still need the approved Cloudflare environment.
Each owner receives the expected reply through the named service and explicit port.
A valid owner who supplies the other sandbox identifier receives one error and no service bytes on either path.
The Worker rejects anonymous requests and requests from other owners. Both stop requests succeed.

## Staged version 6 installation on 16 December 2026

All seven catalog entries match the production preset inputs. All 12 installation archives match their checksums.
The [Mac installation](../../../backends/foundation_sandbox/docs/guides/release/how-to-install-staged-release-artifacts.md#staged-macos-install-with-the-version-6-catalog) passes on Apple M5.
The cached catalog and checksum match the production artifacts byte for byte.
The guest disks, preset disk, kernel, configuration, firmware and embedded guest match their source files.
The libkrun diagnostic passes. This check does not boot the version 6 guest.

## Linux version 6 installation on 16 December 2026

The [Linux installation job](https://github.com/ewe-studios/ewe_platform/actions/runs/49664915875/job/153053413688) passes.
The agent in the Firecracker guest returns `release-probe-model` from its capabilities call.
The installed catalog matches the input bytes. The Firecracker and libkrun diagnostics pass.
The [staged installation guide](../../../backends/foundation_sandbox/docs/guides/release/how-to-install-staged-release-artifacts.md) distinguishes these checks from published installation.

The same tagged agent preset also boots on Apple M5 through libkrun.
The read-only guest uses no external network. Its capabilities reply names `release-probe-model`.
The check removes the private profile after it verifies that no test processes or sockets remain.

## Published version 0.0.10 on 16 December 2026

The [production job](https://github.com/ewe-studios/ewe_platform/actions/runs/49664915875/job/153069869181) publishes [48 files](https://github.com/ewe-studios/ewe_platform/releases/tag/agent_sandbox-v0.0.10).
The tagged verifier and an independent OpenSSL check verify the manifest against the repository key.
All 23 payloads and 23 checksum files match. The Worker archive and seven catalog entries match the original build.
The [public Mac installer](../../../backends/foundation_sandbox/docs/guides/release/how-to-install-staged-release-artifacts.md#install-the-published-version-6-release-on-macos) and a repeat install pass.
The default installation caches the published catalog without changes. The libkrun diagnostic passes.
The preset disk and firmware match the earlier guest boot. This check does not repeat that boot.
[Issue 2076](https://github.com/ewe-studios/ewe_platform/issues/2076) closes.
The release uses `4ccd0f2fd`. It excludes the later storage migration and deployment cancellation fixes.

[Issue 1792](https://github.com/ewe-studios/ewe_platform/issues/1792) closes after [two](https://github.com/ewe-studios/ewe_platform/actions/runs/49656475150/job/152943134306) [master builds](https://github.com/ewe-studios/ewe_platform/actions/runs/49665039913/job/153004327657).
Both jobs install the dependencies from Ubuntu sources and build the Firecracker kernel and Python guest image.

## Firecracker issue review on 16 December 2026

The [hosted Linux test](https://github.com/ewe-studios/ewe_platform/actions/runs/49656475150/job/152943134870) passes the required host network check for #1430.
The operator supplies the network helper. Commit `c3963b5ed` removes the unused function in #1663.
Both tagged Linux operator builds pass. The historical combined feature command has no separate result.
Both issues are closed. The hosted two-agent boot check for #1686 remains open.

## Public Linux installation on 16 December 2026

The [public installation check](../../../backends/foundation_sandbox/docs/guides/release/how-to-install-staged-release-artifacts.md#linux-execution-host) uses the signed version 0.0.10 operator on Dark Tower.
The Firecracker retry exits successfully in six seconds. The full default installation completes in 434 seconds.
Both commands print the final installation message once. The catalog, checksum, Firecracker kernel and agent disk match the verified inputs.
The local guest needs the jail root. The [hosted guest](https://github.com/ewe-studios/ewe_platform/actions/runs/49664915875/job/153053413688) returns the expected model.

## Master verification on 16 December 2026

Master `8c1d9cbe6` includes the image fixes from [change 2268](https://github.com/ewe-studios/ewe_platform/pull/2268).
Both focused checks pass on macOS. Issue #2168 closes for relative and absolute image contexts.
Issue #2198 closes for the configured receipt limit and disk verification above that limit.
[Local command routing](https://github.com/ewe-studios/ewe_platform/actions/runs/49656475150/job/152943134870) passes on master.
The [release job](https://github.com/ewe-studios/ewe_platform/actions/runs/49664915875/job/153053413688) runs the guest without a remote address. Issue #1572 closes.

The [image command checks](../../../backends/foundation_sandbox/docs/guides/local/how-to-import-a-sandbox-image.md#import-and-run-a-local-docker-image) pass three cases on Dark Tower Linux.
The tests at `c0d9b7abc` use a simulated guest. Master and version 0.0.10 contain the same test file.
The stored command runs when the caller omits the program. An explicit program takes priority.
The missing command case verifies cleanup. Issue #2287 closes.

## Explicit recovery socket on 16 December 2026

The [linked Firecracker guide](../../../backends/foundation_sandbox/docs/guides/release/how-to-run-linked-firecracker.md) selects the same socket for nine control calls in #2582.
Dark Tower Linux verifies the address before and after listener restart. The private socket test starts no guest.

## Two-agent Firecracker check on 16 December 2026

Dark Tower builds the linked operator and separate guest program from the preview source.
The jailed build adds all five files and exports a 384 mebibyte disk.
The check reuses a verified Linux 6.1.155 kernel.
Both Firecracker agents stream two text events each. The second agent answers again after the first stops.
Both run directories disappear. The disk checksum stays the same.
The hosted two-agent check for #1686 remains open.

[Agent guest guide](../../../backends/foundation_sandbox/docs/guides/local/how-to-run-guests-with-a-selected-kernel.md#start-an-agent-guest) · [Issue 2585](https://github.com/ewe-studios/ewe_platform/issues/2585)

## Linux libkrun and stable Cargo on 16 December 2026

Dark Tower verifies the same guest disk on Fedora 44 with libkrun 1.19.8 and Linux 6.12.62.
Both agents stream their own replies. The second responds after the first stops.
Both run directories disappear. The original disk checksum stays unchanged.
The hosted job now installs the pinned protocol compiler without the nightly Cargo environment.
The hosted kernel builds still need verification.

[Agent guest guide](../../../backends/foundation_sandbox/docs/guides/local/how-to-run-guests-with-a-selected-kernel.md#start-an-agent-guest) · [Issue 2587](https://github.com/ewe-studios/ewe_platform/issues/2587)

## Create and command event checks on 16 December 2026

Dark Tower checks revision `4898d56a5` for [issue 1250](https://github.com/ewe-studios/ewe_platform/issues/1250).
Three service tests, two temporary probes and the manager progress order test pass.
The two delayed progress events each wake the consumer with heartbeats disabled.
A custom source without wake support polls again immediately. The requested timer fallback remains open.

For [issue 891](https://github.com/ewe-studios/ewe_platform/issues/891), the service keeps the command identifier for signals.
The first event lacks this identifier. The signal test does not verify event contents.

## Linux guest streaming on 16 December 2026

Dark Tower runs the full guest command suite five times on revision `4898d56a5`.
All 79 tests pass each time with normal concurrency and no extra tracing.
Each run includes `exec_output_property` and `input_model`.
The 395 passes do not reproduce [issue 866](https://github.com/ewe-studios/ewe_platform/issues/866).

## Named kernel checks on 16 December 2026

Dark Tower passes nine [kernel selection checks](../../../backends/foundation_sandbox/docs/guides/local/how-to-run-guests-with-a-selected-kernel.md#record-a-kernel-name-for-a-local-image).
The operator resolves a local name, rejects changed bytes and preserves the pinned default.
An explicit kernel takes precedence. The [published guest](https://github.com/ewe-studios/ewe_platform/actions/runs/49664915875/job/153053413688) boots with the named release kernel.
[Commit 56cac7fd5](https://github.com/ewe-studios/ewe_platform/commit/56cac7fd5) is on master. Issue #981 closes.

## Linux tunnel compile check on 16 December 2026

Dark Tower compiles `foundation_nativeapis` for `x86_64-unknown-linux-musl` with only `netstack,tun` enabled.
The [Sandbox workflow](../../../.github/workflows/sandbox-e2e.yaml) adds this check to the existing Ubuntu job for [issue 1249](https://github.com/ewe-studios/ewe_platform/issues/1249).
Workflow lint and shell syntax checks pass. The check skips dedicated libkrun runs.
The existing path filters exclude pull requests that change only the native tunnel source.

## Linked operator prerequisites on 16 December 2026

The [hosted build](https://github.com/ewe-studios/ewe_platform/actions/runs/49707957120) reaches Firecracker and fails to link the system call filter library.
The two-agent job now installs the release prerequisites and checks both library forms for [issue 2591](https://github.com/ewe-studios/ewe_platform/issues/2591).
Workflow and shell checks pass. The [operator guide](../../../backends/foundation_sandbox/docs/guides/local/how-to-run-guests-with-a-selected-kernel.md#start-an-agent-guest) lists the Ubuntu package. Hosted verification remains open.

## Operator image commands on 16 December 2026

All three [operator image checks](../../../backends/foundation_sandbox/docs/guides/local/how-to-import-a-sandbox-image.md#verification) and the importer cleanup case pass on Apple silicon.
The operator imports, lists, runs and removes the tagged disk. The explicit command returns 7. The stored command returns 9.
Invalid input returns 64. The command removes the guest and tag.
The [test on master](https://github.com/ewe-studios/ewe_platform/commit/b22af4aa4) matches the candidate. Issue #997 closes.

## Python image import on 16 December 2026

The signed Linux operator passes the [Python import and boot check](../../../backends/foundation_sandbox/docs/guides/local/how-to-import-a-sandbox-image.md#run-python-on-linux) on Dark Tower.
The guest prints `1` with exit status zero. The import container and temporary jail are absent after cleanup.
The full export buffer measurement and separate ownership, size and tar cases still need verification.

## Archive and ownership checks on 16 December 2026

The signed 0.0.10 operator passes [three more Linux checks](../../../backends/foundation_sandbox/docs/guides/local/how-to-import-a-sandbox-image.md#check-archive-size-and-file-ownership-on-linux).
The 32 MiB disk rejects a 64 MiB file. No image or staging file remains.
The Alpine guest prints `ok`. The other guests report `640 1000 1000` and `4755`.
These runs use the linked operator directly. [Issue #2594](https://github.com/ewe-studios/ewe_platform/issues/2594) tracks the automated harness.

All 21 image import tests pass on Dark Tower Linux. The [complete export](features/13-container-image-source/feature.md#export-and-archive-verification-on-16-december-2026) peaks at 65,536 bytes awaiting a write.

## Owner image isolation on 16 December 2026

The [Docker ownership fixture](../../../backends/foundation_sandbox/tests/e2e_images/mod.rs) passes twice on Dark Tower Linux.
Each run uses a new tag and verifies its label before removal.
The pre-existing `ewe-e2e-owners:1` image, other owner tags and container identifiers stay unchanged.
The [guest checks](../../../backends/foundation_sandbox/docs/guides/local/how-to-import-a-sandbox-image.md#check-archive-size-and-file-ownership-on-linux) remain separate.

## Signed installer comparison on 16 December 2026

The [public installation command](../../../backends/foundation_sandbox/docs/guides/release/how-to-install-staged-release-artifacts.md) exits successfully on Dark Tower Linux.
A fresh checksum-verified 0.0.9 installation takes 188.49 seconds.
A fresh signed 0.0.10 installation takes 462.22 seconds. It exits within 0.2 seconds of the observed success message.
The test samples process state every 0.2 seconds. Neither first installation reproduces the shutdown failure in #2139.

Two repeat logs for each version end with the asset success message.
The second 0.0.10 repeat takes about 264 seconds to reach that message while extracting the agent disk again.
The transport stops delivering results before it returns the repeat exit codes.
The six process logs remain available. The four repeat messages alone cannot verify process exit status.

## Required Linux operator check on 16 December 2026

The [required check](features/13-container-image-source/feature.md#required-linux-image-checks) passes with signed 0.0.10 on Dark Tower Linux.
The check exits with an error before launch when the kernel is missing.
A Docker import fails with a missing socket. All four jailed guest runs succeed with the same missing socket.
Their output matches `ok`, `1`, `640 1000 1000` and `4755`, each with one trailing newline.
The 32 MiB disk rejects a 64 MiB archive input. The 256 MiB limit rejects a 600 MiB Docker file with status 125. No image, work file or container remains.
The test removes its private resources. Existing Docker tags and containers remain unchanged.

## Docker imports without a default command on 16 December 2026

The [first import check](../../../backends/foundation_sandbox/docs/guides/local/how-to-import-a-sandbox-image.md#import-a-docker-image-without-a-default-command) verifies [#2599](https://github.com/ewe-studios/ewe_platform/issues/2599).
Dark Tower Linux imports two Docker images without a default command.
The first manifest has no command. The second stores the explicit override.
Docker creates, exports and removes each temporary container without starting it.
The focused Linux regression passes. All 45 selected image and Docker tests pass on macOS.
[Issue #2602](https://github.com/ewe-studios/ewe_platform/issues/2602) tracks a changed command on a later cache hit.

## Local image tag commands on 16 December 2026

[Issue #2602](https://github.com/ewe-studios/ewe_platform/issues/2602) adds a bounded command record to each local image tag.
The record retains the original disk key. The store reads existing plain-key tags and release tags.
An explicit command updates the local tag. An omitted command preserves an existing command for the same tag and disk.

On Dark Tower Linux x86-64, the operator imported two tags for one Docker image through separate invocations.
The second import reported a cache hit. The existing disk and manifest kept their SHA-256 digests.
Independent invocations verified both tags and the disk key. An untagged command change exited with status 125.
The removal command removed the shared disk and all aliases. The test removed only its Docker tag and temporary state.
The simulated command-line test observed four guest commands in order: first, second, override, and second again.
The image and concurrent build sweep passed 111 tests. Six focused tests passed after the bounded read correction.
The command-line suite passed four tests, including the new dispatch test.
The [import guide](../../../backends/foundation_sandbox/docs/guides/local/how-to-import-a-sandbox-image.md#keep-a-different-default-command-for-each-local-tag) records the workflow.
The Linux import test streams a 200 mebibyte archive. It passes with the receipt tests in an 18-test run under strict lint.

## Firecracker installation replay on 16 December 2026

The [public verification](https://github.com/ewe-studios/ewe-sandbox/actions/runs/49704645862/job/153110163774) passes for #2583.
Six Dark Tower installations across versions 0.0.9 and 0.0.10 exit within 0.20 seconds of the final message.
The checks do not reproduce #2139. The separate boot check exposes #2617 with a restrictive file creation mask.

## Jail input permissions on 16 December 2026

The [staged installation check](../../../backends/foundation_sandbox/docs/guides/release/how-to-install-staged-release-artifacts.md) passes on Dark Tower with masks 077 and 022.
Both boots use the signed release guest assets and the updated operator. The private directories retain mode 0700.

## One-command installation on 16 December 2026

[Site change 7a9e44a](https://github.com/ewe-studios/ewe-sandbox/commit/7a9e44a47faff9780a25d24df8af398b871ea74a) restores one installation command for #2621.
The site pins version 0.0.10. Update the tag and file digests when the site adopts a new release.
The [installation guide](../../../backends/foundation_sandbox/docs/guides/release/how-to-install-staged-release-artifacts.md) uses the same command.
On Apple silicon macOS, the published source script installs the operator and Linux guest in a clean profile.
The version, help and libkrun checks pass. Failed downloads, changed files and installer errors stop installation.

## Local version 0.0.11 package verification on 20 December 2026

The newest published sandbox release is signed version 0.0.10.
The next local candidate uses master `7120a013e` and includes the package repairs from pull request #2644.
The private source copy sets version 0.0.11 in two manifests and five lockfiles.
The release selector accepts `agent_sandbox-v0.0.11`. The candidate stays local.
[Source revision](https://github.com/ewe-studios/ewe_platform/commit/7120a013e68549a3f08410c385545822c8f491e3) · [Package repairs](https://github.com/ewe-studios/ewe_platform/pull/2644)

The candidate passes six macOS contract checks with default features disabled.
Four Cloudflare host storage checks pass, including the identifier storage error check.
The Worker passes strict WebAssembly lint with default features disabled and with the entry feature alone.
The package build verifies its embedded Arm64 Linux guest and continues with the macOS runtime.
The archived macOS operator matches the updated command inventory of 19 commands.
The candidate includes the exact inventory repair from `c854b2ce7`.
[Release gate repair](https://github.com/ewe-studios/ewe_platform/issues/2733)
The candidate includes private profile isolation from `0b6c9f29a`.
Both installations verify the embedded guest. The three driver selections pass with the same private profile.
[Package profile isolation](https://github.com/ewe-studios/ewe_platform/issues/2736)
The Secure Shell (SSH) connection to Dark Tower times out. Linux and Windows package checks wait for host access.

The release script builds and checks the tagged Mac package on Apple M5 with macOS 27.2.1.
The production release key signs the manifest. The manifest covers the archive and all source revision records and patches.
The release verifier and OpenSSL both accept this signature with the committed public key.
The local installer reports `agent_sandbox 0.0.11`. All package checksums, command checks, and the private libkrun probe pass.
The installer rejects a modified copy of the archive with the same byte count.
The candidate stays local. The signed manifest digest is `ca270e42e479662ac0237734046c68fbbf9b51f185f0cd49e75ba9967ec0bbb9`.
[Release installation guide](../../../backends/foundation_sandbox/docs/guides/release/how-to-install-staged-release-artifacts.md#install-the-local-signed-version-0011-package)

## Acceptance review on 20 December 2026

The [feature ledger](acceptance.md) links the original scope and approved extensions to their evidence.
The 45 focused contract checks and all four product deployment-plan checks pass on macOS with the locked dependencies.
The deployment check uses both adapters with the product plan.
The older hosted product test returns before it creates the second sandbox.
The hosted job also verifies the shim digest, the guest entry point, the raw requests, and the missing guest fault.
The deployed Worker has a separate container isolation proof.
[Hosted skip receipt](https://github.com/ewe-studios/ewe_platform/actions/runs/47805838513/job/146583579771) · [Test repair #2758](https://github.com/ewe-studios/ewe_platform/issues/2758)

The signed 0.0.10 release lists the named host process examples archive and its checksum.
[Published assets](https://github.com/ewe-studios/ewe_platform/releases/tag/agent_sandbox-v0.0.10)

### First local product isolation run

The locked Apple Silicon Kiri run builds both Linux guest targets and starts the product Worker with Wrangler 4.170.0.
The donor layer, shim digest, bearer checks, and raw command stream pass.
The isolation check creates two distinct sandboxes and stops both. Its file check only inspects the stream open result.
The process check reads the guest entry after an exact Rosetta wrapper on Apple Silicon.
The focused rerun reads the exact guest error `SlaveErrorCode::NotFound` from the second file stream.
The revised checks require this code and validate the guest path in both process argument forms.
[#2758](https://github.com/ewe-studios/ewe_platform/issues/2758)

### Operator product isolation on Apple Silicon

The signed local 0.0.11 operator runs the published guide commands against the local product Worker in Kiri.
It creates two different sandbox identifiers. The second lacks the marker, and the first still returns `kept`.
Both stops succeed. Kiri shows no container from the guide fixture.
[Product isolation guide](../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-run-a-cloudflare-sandbox.md#check-isolation-in-a-cloudflare-sandbox-product-image)

### Focused product file-stream isolation in Kiri

The locked product acceptance test passes on Apple Silicon macOS with the product Worker and Wrangler 4.170.0.
It checks different sandbox identifiers, the typed guest missing-file error, the first file's original bytes, and both stops.
Both identifiers are absent on a later Get request. The test reports one passed in 7.87 seconds.

### Registered product suite in Kiri

The locked registered product runner exits zero on Apple Silicon macOS with Kiri and Wrangler 4.170.0.
The first Worker passes all seven live product checks in 4.81 seconds.
The isolation test verifies two distinct identifiers, the guest missing-file code, and the unchanged first file.
It stops both sandboxes and verifies both identifiers are absent.
The process check verifies the exact Rosetta arguments and sandbox guest role.
The second Worker passes the missing-guest fault in 1.37 seconds. That test waits for its own endpoint.
Both Worker ports close. Kiri shows zero containers from the product run.
[Product test repair #2758](https://github.com/ewe-studios/ewe_platform/issues/2758)
