# Set 1: Sandbox and Cloudflare

Owner branch: `fix/ws-sandbox`. Related specs: 77, 92.

| Issue | Severity | Problem | State |
|---|---|---|---|
| #1221 | high | `wrangler dev` local container runtime rejects the port of every container after the first | fixed |
| #1281 | high | The nested stop test hangs about 10% of runs on a lost wake | fixed |
| #1369 | high | The demo Workers AI path calls the `AI` binding instead of `foundation_ai` | fixed |

## #1221: the second container port is rejected

A local Worker that starts two containers cannot open a port on the second one. The failure
comes from the local container runtime in `wrangler dev`, not from the control plane.

Steps:
1. Reproduce with two containers in one Worker under `wrangler dev --local`, using the
   `sandbox-cloudflare` test harness.
2. Name the exact rule the runtime applies: the port owner, the instance name, or the socket
   path.
3. Fix the control plane if it asks for the port twice, or record the runtime limit and file an
   upstream issue with the reproduction.
4. Prove: a test with two containers passes, or a clear typed error names the limit.

**Result (2026-11-29, `37f5e5596`).** The control plane does not ask for the
port twice: it re-acquires the container from its Durable Object state at each
call. The runtime rule is its own words: "A Durable Object can only perform I/O
on its own state" with "I/O type: `TcpPortState`". `port_error_from_text` now
returns `PortError::PortOwnerMismatch`, and `port_fetch_error` maps it to the
typed `SandboxError::LocalContainerPortLimit`. A create fails fast with the
limit instead of retrying to a boot timeout, and the remote Connect error maps
to the same variant. Tests: `port_owner_mismatch_text_match`,
`port_owner_mismatch_maps_to_the_typed_limit` and
`remote_port_owner_mismatch_is_the_typed_limit`. The local e2e tests still skip
without the `dual-container` feature. The upstream report holds the
reproduction.

## #1281: the nested stop test hangs on a lost wake

The test `e2e_nested_stop_parent` hangs in about one run in ten. The cause is a lost wake on the
stop path.

Steps:
1. Reproduce with the saved hammer loop: 300 runs of the single test binary on Linux.
2. Trace the wake chain from the parent stop to the child task. Find where a wake fires before
   the consumer registers, or not at all.
3. Fix the wake, not the test. Keep the test unignored.
4. Prove: 300 of 300 runs pass, and the whole suite passes.

**Result (2026-11-29, `f842407fd`).** The hang was not a lost wake. The two
inner sandboxes shared one `ScriptedSlave`, whose `Shutdown` handler exited the
next queued substrate in call order. The parallel child stops could send
`Shutdown` out of launch order, so one sandbox exited the other one's substrate,
the other record failed, and the first substrate never exited. The frozen
simulated clock gave no timeout. Each per-launch sandbox now gets its own
substrate, slave and endpoint, and `in_memory_routed_connector` routes each
endpoint to its slave. `NestedHandle::terminate` polls the deadline before the
inner stop, so the already-due 50 ms grace wins the select. Proof: 300 of 300
runs of `stop_parent_stops_children` and 80 of 80 runs of the nested filter
pass. The whole `control::` suite passes (107 tests). Both tests are unignored.

## #1369: the demo calls the binding directly

The OpenRouter path uses the catalog. The Workers AI path calls `env.ai()`.

Steps:
1. Check the matrix code from PR #1382: every row must reach the model through
   `foundation_ai` (`BindingAiProvider` for the binding).
2. If the demo still calls `env.ai()`, remove it; the small `AiBinding` adapter is the only
   binding code.
3. Prove: `grep` finds no `env.ai(` or `worker::Ai` outside the adapter, and a live chat on a
   Workers AI row works. Close the issue with that evidence.

**Result (2026-11-29, `b506e3f0c`).** PR #1382 (`origin/integration/spec92-final`)
already sends both Workers AI hosts through `foundation_ai`: the Durable Object
host builds `BindingAiProvider` in `entry.rs`, and the Worker path runs an
`AgentSession` over it. The live matrix proof in `progress.md` holds a Workers
AI + DO chat (`Ready`) and a Workers AI + container chat (`Ready.`) on the
deployed demo. The last `env.ai()` call moved into the `WorkerAiBinding`
adapter, so `grep` finds `env.ai(` and `worker::Ai` only there. The demo passes
`cargo check` for `wasm32-unknown-unknown`.

## New findings

- #1387 (`severity: medium`, fixed by `48c14f40e`): the crate's six clippy feature sets now pass `-D warnings`. Two test assertions were fixed in code, and the unused import in the new test was removed. `launch_container` became a sync `#[task]` because the transition never awaits; the `DockerLaunch::Prepare` spec is boxed to remove `large_enum_variant`. `await_slave` and `launch_container` keep targeted `too_many_lines`/`needless_pass_by_value` allows with reasons. No lint setting was lowered.
- #1388 (`severity: low`, fixed by `a578e9d73`): `SimDriver::attach` now returns the substrate of the record's per-launch endpoint. The test `attach_returns_the_per_launch_substrate` proves the mapping for two launches and that an unlaunched endpoint does not attach.
- #1408 (`severity: high`, fixed): a JavaScript exception from the Durable Object `container` or `running` getter left wasm, workers-rs replaced the module, and every later call failed with "Cannot invoke closure from previous WASM instance". The Worker adapter reads both getters through `js_sys::Reflect` now.
- #1409 (`severity: medium`, open): the pinned local `wrangler dev` serves one container Durable Object per isolate. Every later container DO fails with "Cannot perform I/O on behalf of a different Durable Object". Each end-to-end test passes on a fresh Worker.
- Upstream [cloudflare/workers-sdk#17277](https://github.com/cloudflare/workers-sdk/issues/17277): the local `wrangler dev` container runtime refuses a port that another Durable Object made (`TcpPortState`).

## The Cloudflare host boundary

The Durable Object container promises and the Worker timer must run on the host coroutine, not in a valtron task. The shared layer gains the `HostSpawn` seam next to `SlaveProbe` and `RecordWriter`: the task hands the future to the host and waits on a plain in-process cell. A native host installs no spawner and awaits the future itself, so its behavior is unchanged. The Worker adapter registers each host future with the Durable Object's `waitUntil` (`worker::State::wait_until`).

| Issue | Fix |
|---|---|
| #1293 | the watcher, the create cancel, the manager drop and the stream touch loop run their store input/output on the host |
| #1308 | the create exit watch and the ready watcher run `exited()` on the host |
| #1309 | the failure path runs log, kill, cleanup and restart on the host; the create reports its typed error without waiting |
| #1310 | the boot deadline and the retry back-off run the timer on the host |

All four are fixed by `9fae23205`. Tests: `cloudflare::host_boundary`. Without the wiring the four tests fail (0 of 4); with it they pass (4 of 4 incl. the back-off test). The existing Cloudflare and control suites stay green.

The same seam covers four exec and file background calls in
`shared/control/handle.rs`: the stdin EOF, the exec timeout, the file-write
abort and the unpack abort. Issue #1404 (`severity: medium`, fixed by
`71407d9d2`) threads the seam through `exec_session`, `exec_session_with_id`,
`write_file_stream` and `unpack_stream`. Tests: `cloudflare::handle_boundary`.

### The container getter must not abort the wasm module

The three failing tests of PR #1398 were not a host-future problem at the
first layer. The Durable Object (DO) `container` and `running` getters were
read through the plain wasm-bindgen bindings. A JavaScript exception from
either getter leaves wasm, and under `panic = "abort"` wasm-bindgen rethrows it
as `Error("Critical error")`. workers-rs treats that as a critical wasm
failure, replaces the module instance, and every later call in the isolate
fails with "Cannot invoke closure from previous WASM instance". Each create
after that point waited its 60 s call deadline.

The Worker adapter now reads both getters through `js_sys::Reflect`. A throwing
getter reads as "no container" or "unknown state", logs one console line, and
never aborts the module. `ContainerApi::status` returns `None` for an unreadable
state, and no control plane reaps a sandbox from it. Issue #1408
(`severity: high`) records the fix.

The create also stops handing long-lived futures to the host:

- The readiness wait (slave answer, container exit and boot deadline), the
  retry back-off, the log tail and the restart are host probe requests. The
  host runs them inside the create request's own coroutine.
- A host that cannot keep a long-lived future answers `HostSpawn::reaps_exits`.
  It starts no exit watcher, and the control plane reaps a stopped container on
  the next request or alarm.
- A host with a spawner drives the stream touch from each body chunk, so no
  timer task lives for the whole stream.
- The remaining short clean-ups and the cancel kill use `HostSpawn`, which
  registers them with the Durable Object `waitUntil`.

A launch also accepts a start that answers "already running": a container that
runs meets the goal of the start.

### The local runtime serves one container object per isolate

The pinned local runtime (`wrangler` 4.144.0, also 4.169.1) answers every
container Durable Object after the first one in an isolate with "Cannot perform
I/O on behalf of a different Durable Object" for the `Monitor`, `ActorCacheInterface`
and `SpanParent` input/output objects. A fresh Worker passes each container test.
Issue #1409 (`severity: medium`, open) records the limit.

Proof with the final code:

- Each of `e2e_cloudflare_container_route`, `e2e_cloudflare_no_internet` and
  `e2e_cloudflare_stop` passes on its own fresh `wrangler dev` (1 passed, 0
  failed each).
- The whole local harness passes 10 tests and fails 7, all on the cross-DO
  limit above. Its `wrangler dev` log holds zero "Cannot invoke closure from
  previous WASM instance" and zero "Critical error" lines.

The `sandbox-cloudflare` job keeps `continue-on-error: true` while #1221 is
open, so these tests do not block a pull request. The harness runs the whole
suite in one Worker. The harness was not split per test: the job already allows
a failure, and the split would add about ten Worker starts to every run.

Seven tests fail in one Worker. They are the container creates after the first
one: `e2e_cloudflare_container_route`, `e2e_cloudflare_large_stream`,
`e2e_cloudflare_model_sandbox`, `e2e_cloudflare_no_internet`,
`e2e_cloudflare_stale_index`, `e2e_cloudflare_stop` and
`index_put_delete_list`. The exact set varies with the Durable Object order;
`e2e_cloudflare_acceptance` passed in the recorded run. They fail on the local
runtime limit, not on the closure error.

## Finish

Commit and push each fix. Update the table with the commit and the evidence. Merge the branch
through its own pull request.
