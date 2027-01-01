# LEARNINGS — Agent RPC

## Archive review on 21 December 2026

Use the [acceptance record](acceptance.md) to distinguish hosted owner checks from local access denial tests.

## Personal agent proof boundaries

The two hosted Workers prove real routing, model stream state and provider cleanup.
The local Worker checks the server decision for a synthetic grantee with a verified identity.
An HTTP 401 challenge to an unauthenticated request measures public authentication, before any owner lookup.
The [acceptance ledger](acceptance.md#personal-deployment-boundary) records the environment for each result.

## Local Worker cleanup

A process number can select a proxy from an earlier run.
The regression for #2329 reproduced that match with a saved proxy row.
Match the complete run identifier, including the random suffix, before removing a guest or proxy.
Use that same identifier in each temporary image tag.

## Model secret reference parser

The native service and Worker use the same model configuration type.
The sandbox preset uses its parser for the model reference during admission.
The parser rejects old strings, unknown fields, and invalid names. Errors give the required structure and omit the input.
An equal reference can share a deployment binding. A different source for that binding causes a configuration error.

## Delivery column migration

The Worker now checks the instance table before it adds the delivery column.
The check avoids a repeated schema change and reports errors from the database.
The local fixture checks the column and its default after the first open and after a restart.

## Decode index metadata before schema selection

The index migration now returns a storage error when a column name cannot be decoded.
A test injects a bad row after a valid name. This proves an earlier match cannot hide the bad row.
The valid migration still uses one atomic batch and preserves the previous object addresses.

## Worker create claim tokens

The Worker records a unique token for each pending reservation. A later attempt can use the same name and timestamp.
The token protects the later attempt from a cleanup or metadata update for the earlier one.
The Worker keeps the original claim if it cannot confirm the outcome.
The runtime fixture injects cleanup and update errors and checks that the index retains the original record.

## Shell cancellation

Windows Command Prompt parses a shell script as command text.
The standard Windows argument rules escape the script's quotes.
PowerShell then prints the script as a string. It exits before the deadline.
The native runner now gives Command Prompt a raw script with one outer quote pair.
The injected runner can inspect the original script on every platform.
The runtime deadline test observes both child starts before it allows the timer to finish.
[Windows command rules](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/cmd) · [Rust raw argument API](https://doc.rust-lang.org/std/os/windows/process/trait.CommandExt.html#tymethod.raw_arg)

The earlier shell timeout stopped waiting and left the process running.
The task runner keeps ownership until the shell exits or it stops the process tree.
A deadline cancels only that call. The tool manager does not run the timed-out shell command again.
The agent loop copies the session services while using the executor clock. The session abort test verifies that this path cancels a running command.

_Renamed from spec 65 to spec 83 on 2026-11-14, after specs 80 and 81 became its prerequisites._

_Updated after each milestone/task (see
`.agents/skills/specifications-management/skill.md`). The **Handoff guide** below
is the current state of the world; the dated sections after it are the history,
oldest first._

## Spec split (2026-11-14) — read this before the older sections

The owner split the old spec 83 into five focused specifications. This file keeps the
agent RPC and wasm history. The operator path and the shared platform now have their own
learnings:

| Topic | New home |
|---|---|
| Manifest format and installer | `../78-manifest-contract/` and `../79-manifest-installer/` |
| Env, transport facts and migration groups | `../80-platform-prerequisites/` |
| Signed secrets, CA, trust store and mTLS | `../81-foundation-auth/` |
| Proxy registration authority and registrar sidecar | `../82-proxy-registration-and-registrar/` |

Some dated sections below describe work that moved. Read them for the agent RPC context, and
read the new spec's `LEARNINGS.md` before you change a moved feature. The dated sections use the
old feature numbers (02 to 15). Section 2 of `requirements.md` maps each one to its new home.

The boundary rules that the split added:

1. **This spec owns the server, its hosts and its client auth.** It does not own the manifest,
   the installer, the registrar or the shared auth library.
2. **Spec 80 owns the injection seams.** Do not add a second `Env` or a global clock here.
3. **Spec 81 owns the auth primitives.** This spec wires them.
4. **Spec 82 owns the proxy and the sidecar.** A change to the registration contract is a change
   to 82, not here.
5. **The manifest is read only by the installer and the registrar.** The server never sees it.

### Cloudflare moved to spec 77 (2026-11-14)

Feature 06 and spec 77 gave opposite answers about Cloudflare deployment and about the
container surface. The owner made spec 77 the owner of both (spec 77 decision D15). Feature
06 is now "Cloudflare Host" and builds only the agent-rpc Worker.

| Topic | Owner now |
|---|---|
| Cloudflare container control | Spec 77 feature 00 section 6.13 (`ContainerControl`, `ContainerHandle`) and feature 07 section 6.4.1 (`CloudflareContainerControl`, `DoContainerOps`, `DoContainerClient`, internal `ContainerService`) |
| Cloudflare deployment | Spec 77 feature 08: `DeploymentPlan`, `CloudflareDeployer`, `FoundationCloudflareDeployer` (primary), `WranglerCloudflareDeployer` (fallback) |
| The agent-rpc Worker, its routes, its model path | This specification, feature 06 |

Do not add a container API call or a deployer to this specification. Build a
`DeploymentPlan` and call the spec 77 deployer. Hold a `ContainerHandle` and call it. The
facts and the dead ends are in `../77-foundation-platform-sandbox/learnings.md` section 9.

## Handoff guide (2026-10-21) — read this before anything else

### Where the work lives

- `progress.md` has the task tables, the PR stack and next steps.
- PR #124 (`worktree-65-agent-rpc-serving-system`) → master: F06, F00 T1–T6,
  spec 68. PR #126 (`65-f01-agent-rpc`) → #124's branch: F01. Retarget #126 to
  master once #124 merges. Merge the base into a stacked branch with a merge
  commit (never rebase a pushed branch).

### Build and test recipes (each one cost time to discover)

- **Profiles:** tests use `--profile uat` (`dev` on LLVM). Plain `cargo` builds
  `dev` with LLVM too; only mise's `[env]` switches `dev` to Cranelift
  (`CARGO_PROFILE_DEV_CODEGEN_BACKEND=cranelift` + `CARGO_UNSTABLE_CODEGEN_BACKEND`).
  Never put `codegen-backend` (nightly-only) back in `Cargo.toml` or
  `.cargo/config.toml`: releases build on **stable** (`ci/release-rust-toolchain`)
  and stable cargo refuses to load such a workspace. Cranelift can't do
  `catch_unwind`, coverage or wasm32 — another reason tests use `uat`.
- **protoc:** agent-rpc's `build.rs` needs it:
  `PROTOC=~/.local/share/mise/installs/protoc/36.2/bin/protoc`.
- **Git worktrees have no submodules.** A fresh worktree's `tools/llama.cpp` is
  empty, so llama.cpp "fails to build" (`llama.h` not found). Run
  `git submodule update --init tools/llama.cpp`; the CPU build then works (CUDA
  is exercised by CI's image smoke test). This is what made an earlier agent
  wrongly conclude llama.cpp could not be built.
- **Disk:** the container has ~250 GB but most is used; full `uat` builds of
  agent-rpc + llama.cpp + candle take ~15–18 GB per target dir, and worktrees
  each get their own. Check `df -h /` before big builds; delete stale `target/`
  dirs (never sources). Don't run `mise run`/`mise exec`: it installs every
  pinned tool first and has filled the disk.
- **Wasm suites** (spec 68): owned path `cargo run -p foundation_testbed
--no-default-features --features wasm-embedded-js --profile uat --bin
wasm-testbed -- deno backends/foundation_core/integration/wasm_tests`; bindgen
  path needs `deno` + `wasm-bindgen` 0.2.126 on PATH (mise installs under
  `~/.local/share/mise/installs/`), then `wasm-testbed test bindgen-deno
./backends/foundation_core --features js-wasmbindgen,std --filter
wasm_js_yield_integration`.
- **Miniflare** (F00 T6): `cargo test -p foundation_toolings --features
cf-worker-tests --test cf_examples` (needs wrangler + worker-build).

### Cross-cutting lessons from the 2026-10-20/21 sessions

1. **Wasm: park, never poll; never block.** A wasm task waiting on I/O must
   return `TaskStatus::Depends(WakeSignal)` and be resumed from a JS event
   (`request_executor_resume()` → one coalesced microtask). Any sync
   `HttpClient::send`/`block_on_*` inside a running wasm task freezes the isolate.
   On wasm, `send` errors on purpose; use `send_async`/`send_sse`. Optional work
   that used to be sync (OpenAI model metadata) now runs as its own detached
   valtron task over `send_async` and fills a shared cache (`OpenAIModel::info()`).
2. **Two wasm JS backends, each with its own hooks:** `js-wasmbindgen` (Workers,
   wasm-bindgen glue) and `js-foundation-wasm` (owned runtime, `abi` imports from
   `foundation-wasm.js`). foundation_compact follows the same split: features
   `wasm-bindgen` (default) and `host-abi` (wins when both are on). If an owned
   module imports `__wbindgen_placeholder__`, some crate in its graph pulled in
   wasm-bindgen — check with `cargo tree --target wasm32-unknown-unknown -i
wasm-bindgen`.
3. **"No pool" panics on single-threaded wasm were a harness leak, not
   threading.** The `#[wasm_test]` runner gives each case a fresh instance; a
   case's `yield_for` timer outlived it and fired into the next, pool-less
   instance. Fix: `FoundationWasm.dispose()` (cancel timeouts/intervals/
   microtasks/rAF) per case. `single::is_initialized()` guards the resume
   callback as a safety net. Lesson: when a single-threaded runtime "loses" its
   pool, look for a callback outliving its instance.
4. **Shared models: prove "same output as alone".** Greedy decoding makes a
   generation deterministic, so interleaving two streams on one loaded model and
   comparing against solo runs is an exact cross-talk test. It caught candle's
   shared KV cache (fixed: `CandleWeights` shared, `CandleGeneration` per call).
   llama.cpp passes by construction (fresh context per generation); pinned by
   `gguf_share_tests.rs`.
5. **Generated code must match its runtime:** `buffa-build` = the `buffa`
   runtime version (`=0.8.1`); a 0.9 codegen against the 0.8 runtime does not
   compile (it broke docker's untested `buildkit` feature on master too).
6. **`https` silently didn't work** through connectrpc's `H1Transport` (built
   `http://` URLs) and netio's `open_exchange` (fresh pool, TLS connector
   dropped). Both fixed; test TLS paths end to end, not just "it connects".
7. **connectrpc client error decoding** was wrong three ways (Connect status
   from HTTP code only; gRPC trailers via `transmute`, not marked wire; gRPC-Web
   unary errors decoded as messages). All fixed in F01; assert codes + messages
   in protocol tests.
8. **valtron worker starvation:** a task parked on a worker that then blocks
   (h1 serve in `poll(2)`) is stranded until that call ends. Run agent-rpc with
   ≥ 8 workers + one per concurrent HTTP/1.1 call; in-process h1 streaming tests
   can stall ~30 s. Root fix belongs in valtron/connectrpc (backlog). The
   foundation_proxy e2e intermittent hang (`rpc_proxy_e2e_tests`, 4 unary tests
   hung to the 60-min CI timeout once on master) is probably the same class; an
   agent started on `fix/proxy-e2e-hang` and stopped on a spend limit without a
   conclusion — its worktree has unfinished work.
9. **CUDA/NCCL:** llama.cpp `GGML_CUDA_NCCL` (default ON) compiles NCCL into
   ggml-cuda when found; our `build.rs` links the static archives itself, so it
   must name the library CMake found (`NCCL_LIBRARY` in `CMakeCache.txt`).
   `cuda-no-nccl` opts out. The image smoke tests run on PRs that touch
   `infrastructure/llama-*`.
10. **Missing model files must be errors:** `infrastructure_llama_cpp` used
    `debug_assert!(path.exists())` (panic in debug/uat); now `FileNotFound`.
11. **Releases:** release-plz on stable (`ci/release-rust-toolchain`), triggered
    by a green "Audit: Checks & Tests" on master; the release-PR job checks out a
    local branch (release-plz refuses a detached HEAD). The Publish dry-run job
    also runs on stable and guards stable-buildability.

### Where bugs are tracked

`docs/bug-backlog.md` (grouped by crate) is the source of truth; add an entry in
the same change that finds a bug and remove it in the change that fixes it.

## Durable Streams input (2026-10-30)

The [Durable Streams research note](../../research/edge-data/durable-streams.md) and
[spec 71](../71-durable-streams-in-valtron) give a contract for this spec's
streaming operations. The key takeaways:

- **The cursor is the state, not the connection.** A turn or progress stream
  should carry a resume cursor (`Stream-Next-Offset` in the source protocol), so
  a client reconnects and continues with no skip and no duplicate.
- **`Stream::Wait` + `WakeableStream` is already the long-poll tail.** The
  durable-streams live mode and valtron's parking primitives are the same shape;
  spec 71 names the bridge.
- **Fork = branch a conversation without copying it.** A forked `AgentSession`
  is a fork of the turn log, sharing the prefix and owning only the tail.
- **The mechanism lives in valtron, not here.** `01-agent-rpc` and `05-cloudflare`
  consume the `DurableStream` reader/writer and `DurableStreamStore` trait that
  spec 71 builds. No new feature is added to this spec for it.

## Key finding (creation)

This system is **four single-mission components composed by a manifest and one
live handshake — not a layered stack.** The instinct to make the proxy
"understand" agent-rpc, or to have agent-rpc register itself, or to share a
manifest/secret across components, all reintroduce the coupling the design
explicitly forbids. The two hard seams are: (1) the manifest, read _only_ by
installer + registrar, and (2) the registration handshake, between registrar and
proxy. Everything else is independent.

## Decision (2026-10-19)

- **agent-rpc is a per-machine control plane, not a process-per-instance.**
  Load a model once, run many threaded inference sessions, share the loaded
  model across all instances. Instances are lightweight logical state
  (an `AgentSession` + memory + provider config).
- **Two independent auth channels** — client↔agent-rpc (secret token → mTLS,
  owned by agent-rpc) and registrar↔proxy (token → mTLS, owned by registrar +
  proxy). The proxy does not see agent-rpc's client auth.
- **Only installer + registrar read the manifest.** agent-rpc and the proxy do
  not know it exists.
- **Docker delegates to `foundation_deployment_docker`** (pull-by-tag preferred,
  build as fallback). The sidecar is a deployment-time choice (1/bare-metal host
  vs per-container), not an architecture change.

## Load-bearing assumption to verify first (2026-10-19)

The whole "one model, many threads" memory model rests on `foundation_ai`'s
loaded backend (llamacpp GGUF via `gguf_provider`/`infrastructure_llama_cpp`, or
Candle via `candle_llama`) being `Send + Sync` and handable to many
`AgentSession`s. This is **not assumed** — it is the first task of `01-agent-rpc`
(a spike) and, if it fails, the fallback is a per-backend `Arc<Mutex<…>>`
serialization point rather than per-instance copies.

## Inherited gap (2026-10-19)

gRPC `grpc-status` is not yet observable end-to-end because
`foundation_connectrpc`'s H2 transport does not forward trailing HEADERS
(spec 63 T1). agent-rpc's gRPC status assertions are gated on that landing; until
then, Connect and gRPC-Web round-trips are the verifiable RPC paths.

## Corrections absorbed during design (2026-10-19)

- Do **not** frame agent-rpc as process-per-instance (defeats memory sharing).
- Do **not** say components "share" a manifest or secret — only installer +
  registrar read the manifest; the secret is per-channel, not per-system.
- The registrar owns proxy communication; agent-rpc's auth is client-facing only.

## Cloudflare research (2026-10-19, validated against the repo)

"agent-rpc on Cloudflare" is **two artifacts, not one**, and the split is forced
by the platform, not by taste:

- **Full `foundation_ai` cannot compile to a Worker.** `llamacpp`/`candle`
  backends are already `not(target_family = "wasm")`-gated
  (`src/backends/mod.rs`) and are infeasible anyway (C FFI, threads, mmap, ~128 MB,
  no raw TCP). Do not attempt to port them.
- **The agentic layer + cloud providers are nearly wasm-clean, but the blocker
  is `getrandom 0.3.4`, pulled by two chains — not just `ahash`.** Re-verified
  2026-10-20: the red gate fires on `getrandom 0.3.4`, reached via (a)
  `foundation_ai`'s direct `ahash = "0.8"` (`runtime-rng` feature) and (b)
  `foundation_auth`'s non-optional `rand 0.9` (`os_rng` → `rand_core 0.9`).
  `foundation_auth` itself fails the wasm check today (regression since spec 28):
  its `wasm` feature only enables `getrandom 0.2/js`, but getrandom 0.3+ moved
  wasm support to a `wasm_js` _feature_ that neither `rand_core 0.9` nor `ahash
0.8` forwards. (getrandom 0.4.3 via `jwt-simple`/`ed25519-compact` is already
  fine — `ed25519-compact` forwards `wasm_js`.) Fix: enable `getrandom 0.3`'s
  `wasm_js` in `foundation_auth` (target-gated alias dep) + `ahash`
  `default-features = false` in `foundation_ai` (its 3 `AHasher::default()` sites
  are deterministic content-hashing). Note: getrandom 0.3.4's `compile_error!`
  misleadingly names a `wasm_js` _configuration flag_ (`--cfg
getrandom_backend="wasm_js"`), but its README says that cfg "is no longer
  required and does nothing" — the `wasm_js` **feature flag** is what's needed.
- **The providers already hold `Arc<dyn HttpClient>`.** The three cloud providers
  already declare `http_client: Option<Arc<dyn HttpClient>>` + a
  `with_http_client(Arc<dyn HttpClient>)` builder, and the native
  `foundation_netio::http::default_http_client()` default is already
  `#[cfg(not(target_family = "wasm"))]`-gated (`openai_provider.rs:198,390`,
  `openai_responses_provider.rs:354,536`, `anthropic_messages_provider.rs:483`).
  Remaining runtime-readiness (not compile blockers): `foundation_ai` never
  enables `foundation_netio/wasm-fetch`, and `std::thread::sleep` backoff compiles
  on wasm but panics at runtime.
- **The repo already has the hard parts.** `foundation_netio::wasm::client::
FetchHttpClient` (behind `wasm-fetch`), `foundation_http::wasm::{serve_cf,
dispatch_cf}`, and `foundation_connectrpc::shared::Router` (wasm-compatible
  Connect/gRPC-Web handlers; H2/H3 + `ConnectRpcServe` are native-only). The one
  gap on the RPC side is `foundation_connectrpc::shared::transport::wasm` — a
  capabilities stub ("lands in F24").
- **Deployment gaps.** `foundation_deployment_cloudflare` has Workers + API v4 +
  `generated/ai` (Workers AI control plane) but **no Sandboxes/Containers**;
  `ewe_deployables::cloudflare::CloudflareWorker` uploads Worker scripts.

**Decision:** thin WASM agent orchestrator on Workers (model via Workers AI or a
remote agent-rpc); full native model-server agent-rpc on Sandboxes/Containers.
All cross-crate changes are enumerated in `00-foundation/feature.md` §"Changes
required in existing crates" (readiness) and `05-cloudflare/feature.md` (the
target itself).

## Corrections — foundation-first, not deployment-first (2026-10-19)

Two oversteps corrected during re-scoping:

- **Do not fold wasm readiness into a single "Cloudflare deployment" feature.**
  The readiness work (make `foundation_ai` + deps compile/run on wasm) is a
  **foundation** that precedes agent-rpc. It is now `00-foundation`
  (`has_fundamentals: true`), grounded in the completed
  `28-cloudflare-workers-readiness` spec (cf-valtron-counter example,
  ci-wasm-checks, miniflare harness), verified with miniflare locally and on
  Cloudflare before anything else is built.
- **`foundation_installer` must not care about Cloudflare.** Its deploy targets
  are systemd and Docker. Cloudflare deployment (Worker upload, Sandboxes/
  Containers) lives in `foundation_deployment_cloudflare` / `ewe_deployables`.
  The `cloudflare` deploy-target adapter that was added to the installer was
  removed.

## Cross-platform seams (2026-10-19)

Two substrate homes already exist — reuse them, do not invent new types:

- **HTTP substrate — `foundation_netio`.** `DynNetClient` (`Arc<dyn NetClient>`,
  combined `HttpClient + WebSocketConnector`) and the singular `HttpClient` trait
  (`Arc<dyn HttpClient>`). Use the singular trait for HTTP-only providers, the
  combined one only when WebSocket is needed. **No new `DynHttpClient` type.**
- **Non-I/O substrate — `foundation_compact`.** The central home for
  cross-platform primitives: `time` (JS `Performance.now`/`Date.now` on wasm),
  `entropy` (vendored, all targets), `rng` (ChaCha CSPRNG, no external
  rand/getrandom), `ids` (scru128), `crypto`, `send_wrapper`. See
  `00-foundation/feature.md` §Changes for the current getrandom/ahash resolution.

## WASM T1 resolution (2026-10-20) — getrandom/ahash removed, not patched

The original plan (above) was to _patch_ getrandom 0.3's `wasm_js` feature and
`ahash`'s `runtime-rng`. The actual fix is **stronger**: it removes `getrandom 0.3`
from the wasm graph entirely, by routing both call sites through `foundation_compact`.

- **`foundation_auth` drops `rand = "0.9"`** (the `getrandom 0.3` source) and now
  uses `foundation_compact::rng::rng()` / `Rng` (ChaCha CSPRNG, no getrandom).
  8 files: `server/models/code.rs`, `server/services/{client,provider,pow,token}_service.rs`,
  `shared/{oauth,session,two_factor}.rs`. `user_service.rs` keeps
  `password_hash::rand_core::OsRng` (argon2 → `getrandom 0.2`, already handled).
- **`foundation_ai` drops `ahash = "0.8"`** (the other `getrandom 0.3` edge) and
  routes its 3 `AHasher::default()` content-hash sites through a new
  `foundation_compact::hash::Hasher` — a deterministic newtype over
  **foldhash `quality`** (`foldhash 0.2`, `default-features = false`, `no_std`,
  no getrandom/rand, no AES — fast on wasm). Sites: `agentic/embedding.rs:274`,
  `agentic/loop_detection.rs:103,189`. `quality` over `fast` because SimHash
  relies on per-token hash statistics (foldhash's own docs steer that way).
- **Result:** `getrandom 0.3.4` is gone from the wasm graph (verified via
  `cargo tree -i getrandom@0.3.4`). This is better than the old plan: no
  target-gated `getrandom` alias dep, no `wasm_js` feature plumbing, and the
  hasher is deterministic-by-default.

**But `getrandom 0.3` was only the _first_ of six stacked, pre-existing wasm
breakages** in `foundation_ai`'s wasm build — each fix unmasks the next:

1. **`foundation_netio` pulled `multi` into wasm.** `foundation_ai` declared
   `foundation_netio` in its _unconditional_ `[dependencies]` with default
   features (→ `multi` → `foundation_core/multi`), so valtron's `TaskIteratorExt`
   and `send` resolved to their `+ Send` variants — but the wasm websocket/
   body-reader code is deliberately non-`Send` (single-threaded). Also valtron
   removed the `Iterator → TaskIterator` blanket impl (`task.rs:619`), which
   `websocket/wasm/browser.rs`'s `StreamToTaskAdapter` relied on. **Fix (done):**
   target-gate `foundation_netio` in `foundation_ai` (native = defaults, wasm =
   `default-features = false, features = ["wasm-fetch"]`, mirroring
   `foundation_auth`), and add an explicit `impl TaskIterator for
StreamToTaskAdapter` (forwards `next()` → `next_status`, drops the unused `Ctx`).
2. **`foundation_auth` `password_hash.rs` wasm code gated by target, not
   feature.** Its WebCrypto PBKDF2 paths were `#[cfg(target_family = "wasm")]`
   but use `js_sys`/`web_sys`/`wasm_bindgen`/`wasm_bindgen_futures`, which only
   exist under `wasm-pbkdf2`/`wasm-bindgen-oauth`. **Fix (done):** gate them by
   `#[cfg(all(target_family = "wasm", feature = "wasm-pbkdf2"))]`, matching the
   `wasm-bindgen-oauth` gating in `lib.rs`.
3. **`foundation_ai`'s file/search tools reference `foundation_nativeapis`
   (native-only) on wasm — fixed with a 3-line change, not a relocation.**
   `agentic/tools/files.rs` + `agentic/tools/search.rs` + `harness/tools.rs`
   import the VFS traits/searcher from `foundation_nativeapis`, declared
   `[target.'cfg(not(target_family = "wasm"))'.dependencies]`. The `shared/vfs`
   module was **already wasm-safe** (native searchers are already
   `cfg(not(target_family = "wasm"))`-gated in its `lib.rs`, and `vfs`+`vfs-search`
   only pull `async-trait`+`regex`). **Fix (done):** declare it on the wasm target
   with `default-features = false, features = ["vfs", "vfs-search"]` (no
   `vfs-search-fff`). Verified `foundation_nativeapis` itself checks clean on
   wasm with that feature set. The "relocate VFS to `foundation_vectors`" plan was
   unnecessary — no public API moved.
4. **`foundation_ai` used `std::time::SystemTime` where
   `foundation_compact::SystemTime` is required — fixed.** On wasm the latter is
   a polyfill, so `std::time::SystemTime::now()` no longer matches the struct
   fields. Sites: `agentic/tools/memory.rs` (import + 2 calls) and
   `agentic/agent_loop.rs:1028` (inconsistent with `:473`/`:1254`, which already
   used the compact type).
5. **`foundation_ai`'s agentic tool loop is `!Send` on single-threaded wasm —
   fixed with `SendWrapper`.** `ToolImpl: Send + Sync` (`tool_impl.rs:349`) +
   `async_trait`'s `+ Send` future require `AgentTool<D, M>` →
   `Arc<Mutex<HashMap<String, AgentRun<D, M>>>>` → `TurnStream` →
   `DrivenStreamIterator<AgentLoop<D, M>>` to be `Send`, but `AgentLoop`'s valtron
   handles are `!Send` without `multi`. **Fix (done):** wrap `TurnStream`'s
   iterator in `foundation_compact::SendWrapper` (asserts `Send`+`Sync` on
   single-threaded wasm, transparent on native), and add `Deref`/`DerefMut` to
   `SendWrapper` so `TurnStream`'s forwarding methods keep working
   (`foundation_compact/src/send_wrapper.rs`, `agentic/turn.rs`).

Native `foundation_ai`/`foundation_auth`/`foundation_compact` still compile after
these changes (verified `cargo check`), and the wasm gate is now **green**:
`cargo check --target wasm32-unknown-unknown -p foundation_ai --no-default-features`
exits 0 (only pre-existing dead-code warnings remain). T1 is complete.

## WASM T2 resolution (2026-10-20) — the `multi` leak was transitive

The T2 dependency-crate audit (`cargo check --target wasm32-unknown-unknown` on
`foundation_netio`/`foundation_vectors`/`foundation_compact`/`foundation_arrow`/
`foundation_connectrpc`) found **one real failure**, and it was _not_ the crate the
spec predicted (`foundation_arrow`):

- **`foundation_vectors`, `foundation_compact`, `foundation_arrow` all pass
  unchanged.** `foundation_arrow`'s `arrow-array → ahash/compile-time-rng` edge is
  build-time `const-random` (host-only) and never reaches the wasm runtime graph.
- **`foundation_connectrpc` failed** — but the error was inside `foundation_netio`
  (`body_reader.rs:3370`, `map_ready` on a `!Send` boxed continuation). Root cause:
  the same `multi` leak T1 fixed in `foundation_ai`, but **transitive** and deeper:

  1. `foundation_connectrpc` declared `foundation_netio` and `foundation_http`
     unconditionally with default features → `multi` on wasm.
  2. `foundation_http` declared `foundation_netio` unconditionally with default
     features → another `multi` edge.
  3. `foundation_auth`'s **default feature `turso`** (`foundation_db/turso` →
     `foundation_db/multi` → `foundation_core/multi` + `foundation_netio/multi`) is a
     native-only backend that leaks `multi` on wasm. connectrpc's `auth` feature pulled
     foundation_auth with default features, but its `shared/auth.rs` only needs JWT
     verification (core), not Turso storage.

  **Fix (done):** target-gate `foundation_netio` + `foundation_http` in both
  `foundation_connectrpc` and `foundation_http` (native = defaults, wasm =
  `wasm-fetch`/`wasm` — mirroring `foundation_auth`/`foundation_ai`), and pull
  `foundation_auth` with `default-features = false` (`wasm` feature on the wasm target).

**The rule generalised:** `foundation_netio`'s `multi` feature must never be enabled on
wasm — netio's wasm code (`ExchangeContinuation`, `WasmWebSocketBridge`, the browser
body-reader) is deliberately `!Send` for the single-threaded target, and `multi` flips
valtron's `TaskIteratorExt` to its `+ Send` variant, which then no longer applies to
those types. The leak is **always transitive**: any crate that depends on netio (or on
`foundation_http`/`foundation_auth`/`foundation_db`, whose defaults reach netio/`multi`)
must target-gate that dep and drop `default-features` on wasm. `foundation_db`'s
`turso`/`libsql`/`d1`/`r2` features all pull `multi` — note `d1`/`r2` are Cloudflare
(wasm) features that nevertheless enable `foundation_netio/multi`, a pre-existing smell
to revisit when the DB layer is ported.

## WASM T3 resolution (2026-10-20) — the `wasm-check` job was already gone

The spec-28 feature 07 `wasm-check` job that change #12 set out to "extend" **no
longer exists**. The CI refactor to the per-package model (`.github/workflows/
check.yaml` + `scripts/ci/ci.py` + `ci/packages.toml`) dropped it, so **no** crate
was being wasm-checked on any branch — which is precisely how `foundation_auth`
regressed on wasm (see the T1 note) without CI noticing.

The fix re-introduces wasm checking in the current model rather than bolting a
standalone job back on:

- **New `wasm` step in `ci.py`.** `STEPS` gains `"wasm"`; `Settings` gains `wasm`
  (mode) + `wasm_runs` (feature-flag specs, same syntax as `runs`). `commands()`
  emits `cargo check --target wasm32-unknown-unknown -p <name> <flags>` per entry
  — no `--all-targets`, no `--profile uat` (wasm has neither test binaries nor a
  uat-tuned profile; a plain `check` is the gate). The `wasm32-unknown-unknown`
  target is already installed in the CI image (`check.yaml`'s `rustup toolchain
install ... --target wasm32-unknown-unknown`).
- **`ci/packages.toml` defaults `wasm = "off"`** (most crates aren't wasm targets);
  ten foundation crates opt in with `wasm = "enforce"` + a `wasm-runs` entry.
- **Both CI jobs** (`package` and `package-artifact`) run `--step wasm`, so a fork/
  artifact-image path checks the same thing.

The ten gates (all verified green locally, wasm-relevant feature sets):

| crate                 | wasm-runs                                     |
| --------------------- | --------------------------------------------- |
| foundation_core       | `--no-default-features --features std`        |
| foundation_auth       | `--no-default-features --features wasm`       |
| foundation_http       | `--no-default-features --features wasm`       |
| foundation_db         | `--no-default-features --features wasm`       |
| foundation_netio      | `--no-default-features --features wasm-fetch` |
| foundation_vectors    | `""` (defaults)                               |
| foundation_compact    | `""` (defaults)                               |
| foundation_arrow      | `""` (defaults)                               |
| foundation_connectrpc | `--no-default-features --features rpc`        |
| foundation_ai         | `--no-default-features`                       |

The spec-28 commands are **stale** — `ssl-rustls-awsrc` moved to `foundation_netio`,
`foundation_core`'s wasm surface is now just `std`/`alloc` (+ `js-wasmbindgen`/
`js-foundation-wasm` event-loop backends), and the wasm-relevant features are the
`wasm`/`wasm-fetch`/`rpc` flags above. `--no-default-features` on the `wasm-runs` is
deliberate: several defaults (netio `multi`, auth `turso`, db `turso`/`d1`/`r2`) are
native-only and would re-break the wasm build if enabled.

## WASM T4 resolution (2026-10-20) — Workers AI SSE has no `[DONE]` sentinel

T4 added `WorkersAiProvider`/`WorkersAiModel` (`backends/workers_ai.rs`, always
compiled — no feature flag), a REST provider over the singular `HttpClient` seam:
`POST /client/v4/accounts/{account_id}/ai/run/{model}` with a Bearer token,
non-stream `{"result":{"response":"…"}}` via `send`, and SSE `data:
{"response":"<cumulative text>"}` via `send_sse` (`WorkersAiStream`). Two findings
worth recording:

- **Workers AI SSE streams carry no `[DONE]` sentinel** (unlike OpenAI/Anthropic).
  Each `response` field is the _cumulative_ text so far, and the stream ends only
  when the server closes the connection (EOF). `WorkersAiStream` therefore
  terminates by the inner SSE iterator returning `None` on EOF, not by a sentinel;
  it still tolerates a `[DONE]` if one ever appears.
- **The streaming test must use `SseTestServer`, not `TestHttpServer::with_response`.**
  The first test version used `TestHttpServer::with_response` with a fixed
  `Content-Length` body and _hung forever_ (~1.5 h before it was caught): the SSE
  body reader reads until EOF, not until `Content-Length`, so after consuming the
  whole body it blocks on the next read because `TestHttpServer` keeps the
  connection open. OpenAI/Anthropic's `[DONE]` sentinel masks this in their tests —
  their `*Stream::next()` stops iterating at `[DONE]` and never asks the event
  source for another byte. Workers AI has no such sentinel, so the test server must
  actually close the connection. `SseTestServer` (`SseConnectionResult::clean_close()`
  → `shutdown(Write)` → EOF) is the purpose-built harness for exactly this; switching
  the test to it fixed the hang (`test_workers_ai_stream` passes in ~0.1 s).

## WASM T6 hang (2026-10-20) — the sync `Model::stream` path blocks the isolate

Local `wrangler dev --local` runs the Worker fine, but `POST /generate` hangs
with 0 bytes **and blocks the whole isolate** (`GET /` stops answering too). The
root cause is _not_ the executor selection — the wasm single-threaded executor
correctly selects `JSThreadYielder` (`single/mod.rs:77-88`), which hooks
`setTimeout` to drive the engine. The bug is one layer up, in the **synchronous**
streaming path:

- `AgentLoop::transition_start_generate` (agent_loop.rs:798) calls the sync
  `Model::stream(interaction, params)`.
- `OpenAIModel::stream` calls `HttpClient::send_sse(req)` (sync).
- `FetchHttpClient::send_sse` (wasm/client/client.rs:160) wraps its async
  `do_fetch` future in `run_future(..)`.
- `run_future` (non_sendables.rs:408) is `ReadyValues::new(iter).collect()` — a
  synchronous loop that drives the future **inline** and never returns control to
  JS. The `fetch` completion is scheduled on the JS microtask queue; `run_future`
  re-polls the still-pending future in a tight loop, and the `setTimeout` callback
  that would advance the engine never fires → deadlock.

The transport-level async seam already exists and is the fix's foundation:
`HttpClient::send_sse_async` (wasm/client/client.rs:118) is a real `async fn`
that `.await`s `do_fetch`, genuinely yielding to JS. But its result
(`BoxedSseFutureStream`, built by `into_future_stream()`) is a **raw lens** — it
forwards `Stream::Wait`/`Stream::Pending` as ordinary `Ready(Some(..))` items and
never parks — so it cannot be consumed with `while let Some(x) = stream.next().await`
(that would busy-spin on `Wait`). The missing piece is a parking adapter that turns
`Wait`/`Pending` into `Poll::Pending` (yielding to JS), which `00-foundation`
never built because T5 was only ever compile-checked, never run against a live
model.

Resolution → `06-wasm-async-streaming` (corrected — **zero API change**): the
`Model` trait is unchanged — `Model::stream()` already returns a `StreamIterator`
of `Stream<ParseResult, SseProgress>`. The fix has two parts, both "make the
sync path not block", not "add an async seam":

1. **Make the bridge park.** `into_future_stream()` is rebuilt as a parking
   full-enum lens (`StreamParkingFutureStream`) that registers a
   `WakeableStream::wake` callback and returns `Poll::Pending` on
   `Wait`/`Pending`/`Delayed`/`Init`; the old raw pass-through lens is renamed
   `into_pure_future_stream()` (`StreamAsFutureStream`, no `WakeableStream` bound).
2. **Remove `run_future` from the wasm sync path.** wasm `send_sse` becomes a lazy
   `LazySseIterator` (spawns `do_fetch` via `spawn_local` on first poll, flattens a
   `WasmSseIterator`), and `run_future` is renamed `block_on_collect` + documented
   wasm-unsafe (native-only). Fetch failures surface as `SseProgress::Failed(msg)`,
   mapped to `ModelState::Error` by the OpenAI/Workers-AI streams.

T1 lands the parking bridge; T2 removes `run_future`; T3 makes `send_sse` lazy;
T4 maps the error; T5 verifies `cf-cloud-provider` streams live without blocking
the isolate.

## 06 T1 (2026-10-20) — the parking bridge lands (`into_future_stream` parks)

- `into_future_stream()` now returns `StreamParkingFutureStream`, an await-friendly
  full-enum lens (`Item = Stream<D, P>`) that parks on `Wait`/`Pending`/`Delayed`/
  `Init` via `WakeableStream::wake` (register-then-recheck; `NotSupported` falls
  back to `cx.waker().wake_by_ref()`), yields `Next(v)`/`Spread(items)` as-is, and
  skips `Ignore`. It carries `where Self: WakeableStream`.
- The raw lens is renamed `into_pure_future_stream()` → `StreamAsFutureStream`
  (unchanged: `Poll::Ready(iter.next())`, no `WakeableStream` bound). All existing
  raw-lens callers were moved to it: `http_client_impl.rs` `send_sse_async`,
  `wasm/client/client.rs` `send_sse_async`, `cf-valtron-counter`, and the
  `stream_future`/`spread` tests.
- Six new parking tests in `tests/valtron/bridge_park.rs` pin the new lens:
  park-then-wake-on-push, extension entry point, close-wakes-to-`None`,
  `NotSupported` self-wake, finished-producer-through-`Delayed`, and
  `Spread`-yielded-as-is. All 24 `bridge_park` tests pass under `--profile uat`.
- Native `cargo check -p foundation_core --tests` and wasm
  `cargo check --target wasm32-unknown-unknown -p foundation_core --no-default-features
--features std` both pass; `foundation_netio` (native + `wasm-fetch`) compiles.
- Fixed two pre-existing broken tests (`test_into_ready_future_via_ext` and
  `test_tokio_await_ready_future`) that asserted `remaining.next().is_none()`
  after `into_ready_future()`, though the bridge returns the _remaining_ iterator
  (which still holds the unconsumed item). Corrected to assert the remaining item
  then `None`. Now the whole foundation_core suite is green.

## 06 T2 (2026-10-20) — `run_future` → `block_on_collect` + the single-threaded drop-on-`Pending` fix

- The audit found **two** pre-existing blocking helpers, not one: `block_on_future`
  (returns a single `F::Output`, drives to completion; used by the `#[valtron]`
  macro, tests, `deployment_platform`, `keychain`) and `run_future` (returns
  `GenericResult<Vec<F::Output>>`, the sync `collect()` wasm trap). The feature
  doc's "rename `run_future` → `block_on_future`" would have collided with the
  existing single-output `block_on_future`, so the collect helper was renamed
  **`block_on_collect`** instead, keeping the two blocking helpers distinct
  (`block_on_future` = single output, `block_on_collect` = all outputs).
- `block_on_collect` (both `non_sendables.rs` and `sendables.rs`) is now
  documented `# WASM-unsafe: native-only`: the `collect()` is inherent (a future
  has no stream to return), so it never yields to the JS event loop and deadlocks
  the single-threaded wasm isolate. Its three remaining call sites (netio
  `send`/`send_sse`, ai `backend_utils::sleep`) are the traps T3/T4 remove.
- **Fixed** the single-threaded `FutureIterator` (`future_task.rs`,
  `not(multi)`) that rebuilt + dropped the future on every `next()`, so a future
  that returned `Pending` once could never make progress. It now holds
  `factory: Option<F>` (runs once) + `future: Option<Pin<Box<Fut>>>` and re-polls
  the retained future on each `next()`, yielding `ThreadedValue::Waiting` on
  `Pending` without dropping it.
- Added `test_threaded_future_survives_pending` (a `PendingNTimes` future that is
  `Pending` twice before resolving) asserting two `Waiting`s then the values flow —
  the old code would have yielded `Waiting` then `None`, losing the values.
- Gates green: `cargo check -p foundation_core` (default + `--features multi`) and
  `cargo check -p foundation_core --target wasm32-unknown-unknown`; full
  `cargo test -p foundation_core --profile uat` (742 passed, 0 failed).

## 06 T3 (2026-10-20) — wasm `send_sse` goes lazy; the deferred-error channel lands

- `SseProgress` gained `Failed(String)` (so `Clone, Debug, Eq, PartialEq`, but the
  `Copy` derive is gone — `String` isn't `Copy`). This was safe because no code
  matches `SseProgress` exhaustively: the native `map_progress` only _constructs_
  it, and the model layer maps `Stream::Pending(_)` / `Stream::Pending(p)` by
  wildcard/bind, never by enumerating variants.
- Wasm `send_sse` no longer wraps `fetch` in `block_on_collect`. It returns a
  `LazySseIterator` immediately; the first `next()` spawns the fetch via
  `spawn_local` and yields `Pending(Connecting)`, then `Wait` until the fetch
  resolves, then flattens the body `WasmSseIterator`. A fetch failure surfaces as
  `Pending(Failed(msg))` then `None` (the `failed: Option<String>` terminal guard),
  because a lazy iterator can no longer carry the error on its `Result`.
- The fetch work is a free `async fn fetch_sse(req, max_redirects) -> Result<WasmSseIterator, _>`,
  shared by the async `send_sse_async` seam and the lazy `spawn_local` path. It holds
  `web_sys::Request`/`Response` across `.await`s, so it is `!Send`; `send_sse_async`
  wraps it in `SendWrapper`, `spawn_local` needs no `Send`.
- `impl WakeableStream for WasmSseIterator` registers on a `WakeRegistry` that the
  `spawn_local` reader fires on every queue push and on done/close. `impl
WakeableStream for LazySseIterator` delegates to the body iterator once the fetch
  resolved, else registers on its own fetch-stage registry. Both types carry
  `unsafe impl Send` (wasm is single-threaded; the `!Send` registry/callbacks are
  only touched on that thread).
- `send_sse_async` switched from `into_pure_future_stream()` (raw lens, forwards
  `Wait`/`Pending` and busy-polls) to `into_future_stream()` (parks via
  `WakeableStream`), which is what makes the async seam genuinely await-friendly.
- Gates green: `cargo check -p foundation_netio` (native), wasm `--no-default-features
--features wasm-fetch`, and `cargo test -p foundation_netio --profile uat`
  (979 passed, 1 pre-existing macOS unix-socket failure `EINVAL`, already in the
  backlog). `cargo check -p foundation_ai` (native + wasm) also green after the
  `SseProgress` change.

## 06 T4 (2026-10-20) — model-layer error mapping + the last `block_on_collect` backoff is retired

- `OpenAIStream::next` and `WorkersAiStream::next` now split the `SseProgress::Failed`
  arm out of their `Stream::Pending(_)`/`StreamSpread::Pending(_)` matches and map it
  to `ModelState::Error(msg)`; every other `Pending` still maps to
  `GeneratingTokens(None)`. This is the in-band path a lazy `send_sse` uses to reach a
  sync `Model::stream` consumer with a deferred fetch failure.
- Wasm `backend_utils::sleep` was the third and last wasm `block_on_collect` caller.
  It became a documented **no-op**: there is no synchronous sleep on wasm
  (`std::thread::sleep` panics "time not implemented", and `block_on_collect` deadlocks
  the isolate), and the retry backoff that calls it is unreachable on wasm anyway —
  the non-streaming `generate` path deadlocks earlier at `HttpClient::send`, which
  still wraps `fetch` in `block_on_collect`. Making backoff genuinely yield needs an
  async `generate` seam (a `Model` API change) that feature 06 deliberately avoids;
  the non-streaming wasm path is tracked in `docs/bug-backlog.md` under a new
  `foundation_ai` section.
- Two new tests (`tests/providers/sse_error_mapping_tests.rs`) drive the public
  `Model::stream` path through a mock `HttpClient` whose `send_sse` yields a single
  `Pending(Failed("boom"))`, asserting `OpenAIStream` and `WorkersAiStream` both map
  it to `ModelState::Error("boom")` and then terminate. Gates green: `cargo test -p
foundation_ai --profile uat` (all suites pass, provider_tests 243→245) and wasm
  `cargo check --target wasm32-unknown-unknown -p foundation_ai --no-default-features`.

## 06 T5 (2026-10-20) — the live smoke test: park, don't poll; wake from JS

- **Reproduce before theorising.** `wrangler dev --local` plus a 40-line Python
  mock of `/chat/completions` (SSE chunks 300 ms apart, wired in through
  `OPENROUTER_BASE_URL`) reproduced the hang in seconds and showed the mock
  received **zero** requests, so the isolate was frozen before the fetch, not
  waiting on it.
- **Hang 1: a hidden sync HTTP call.** `OpenAIProvider::get_model` does a sync
  `GET models/{name}` on a cache miss (the first turn). On wasm, sync `send` was
  `block_on_collect`, which runs a nested `run_until` _inside the running agent
  task_. The running task's slot counts as active, so the nested loop spins on
  `CanProgress(None)` forever. Lesson: no sync "block on" helper may be reachable
  from a task on wasm. Wasm `send` now errors (`use send_async`), and `get_model`
  skips the optional lookup on wasm.
- **Hang 2: `TaskStatus::Wait` is not a park.** `Wait` keeps the task active
  _and_ pushes a `Stream::Wait` item to the output queue; every push wakes the
  consumer, whose next poll drives the executor and arms another `setTimeout`
  chain. Chains multiplied (~1,700 timer callbacks/s). Use
  `TaskStatus::Depends(signal)` for I/O waits.
- **Make the boxed streams wakeable.** `BoxedSseIterator`/`ModelStreamBox` became
  `dyn WakeableStream` (the trait's default `wake` = `NotSupported`, so in-process
  streams need only an empty impl). The valtron adapters (`MapPending`, …) and
  `NotifyQueue` already forward `wake`, so native SSE gets real wakes too.
  `NotifyQueue::register_wake` fires immediately if data is already queued; the
  wasm SSE iterators now do the same (register-then-check), so a wake is never lost.
- **Event-driven resume instead of timers.** JS wasm `run_until` now returns to
  the event loop when every task is parked on readiness. Whoever flips the signal
  calls `request_executor_resume()` (`WakeSignal::callback` does), which queues
  one coalesced executor run as a microtask: `spawn_local` on wasm-bindgen, and a
  new `schedule_microtask` host import (`queueMicrotask`) on foundation_wasm.
  `setTimeout` stays only for real timers (`Delayed`/`SpinWait` deadlines).
- **foundation_wasm schedule registry:** callbacks ran under the registry mutex
  and fired timeouts were never removed. A callback that reschedules (valtron's
  yield loop, `testing::run_async`) re-locked the same std `Mutex`. Callbacks are
  now taken out (one-shot) and run after the lock drops; cancelling an
  already-fired one is a no-op.
- **Unrelated bugs the smoke test exposed:** `OPENROUTER_BASE_URL` ended in `/v1`
  while `build_url` appends `api_version`, so every OpenRouter call hit
  `/api/v1/v1/...` (fixed). And the agent loop ran `LoopDetector` on the raw
  streamed chunks: HTTP backends send snapshots (the text so far), so every
  answer looked like a loop (4 model calls, then `LoopDetected`). The loop already
  had the right joiner (`join_text_chunks`); detection and `Turn::text`/`Answer`
  just weren't using it. Fixed; `session_mock_tests::snapshot_stream_*` pin it.
- **`TaskStatus::Wait` on native single-threaded** mapped to `State::Pending(None)`,
  which no driver stop-check sees, so a forever-`Wait` task held the caller
  (`park_busy_loop` was red). It is now `State::Wait` everywhere; the native stream
  driver hands back on it, other native loops keep re-polling.
- **`cargo test -p foundation_ai` skips the agentic suite**: `agentic_tests`
  needs `--features testing`. Run it explicitly.

## 01 T1 (2026-10-20) — shareability spike: shared weights, per-generation KV

- **The assumption was false for Candle, and the test proved it.** `CandleModels`
  was `Arc<Mutex<state>>` with the KV cache _inside_ the shared state, and the
  stream took the lock per token. So it was `Send + Sync`, but two generations on
  one loaded model reset and overwrote each other's KV cache between tokens.
  `interleaved_streams_on_one_gemma2_model_do_not_cross_talk` (two greedy streams
  polled A, B, A, B) was red: their tokens differed from the same streams run
  alone. Greedy decoding makes "same as alone" an exact cross-talk check.
- **Fix (in `foundation_ai/src/backends/candle.rs`), not the `Arc<Mutex>`
  fallback:** split the model into read-only `CandleWeights` (in an `Arc`,
  shared by every clone) and per-generation `CandleGeneration` (its KV cache).
  Llama's cache is external, so a generation is just a fresh `Cache`; Gemma2's is
  internal, so a generation clones the model (candle tensors are refcounted, so
  no weights are copied) and clears the cache. No lock is held across a forward
  pass, so sessions on one model now run in parallel, not serialized.
- **Found on the way: Llama ran with the KV cache off** (`Cache::new(false, ..)`)
  while the stream fed one token per step, so every token after the first
  attended only to itself. Now `true`.
- **Stream errors were swallowed**: a failed forward/sampling ended the stream as
  `Finished`. It now yields `Pending(ModelState::Error(..))` (the loop maps it to
  a `FailedAction`).
- **`CandleModels::shares_weights_with`** (`Arc::ptr_eq`) is the observable proof
  that two handles are one load; agent-rpc's `ModelHandle` builds on it.
- **llama.cpp (`LlamaModels`)** was left unverified here because the agent's
  worktree had no `tools/llama.cpp` submodule checkout; verified later (see
  "01 T2–T3 … GGUF" and `tests/gguf_share_tests.rs`).
- **Build notes:** candle's `pulp` does not link under the default cranelift dev
  backend; build and test with `--profile uat` (LLVM). `foundation_ai`'s own test
  targets cannot build without llama.cpp (unconditional dev-dependency), so the
  spike's tests live in `foundation_ai_agentrpc/tests/model_share_tests.rs`.

## 01 T2–T3 (2026-10-20) — scaffold and `ModelHandle`

- **Scaffold:** one `AgentRpcError` enum (derive_more, not thiserror — the
  rust-clean-code rule) with `code()` as the only Connect/gRPC status table;
  modules are added when their task lands rather than as empty files.
- **No `Arc<Mutex<…>>` fallback was needed** (T1 made candle concurrent), so
  `ModelHandle` is `Arc<{name, ModelId, ProviderRouter}>`. A local model is
  wrapped in `PreloadedProvider`, whose `get_model` hands every session a clone
  of the same `CandleModels`. The handle holds no loader, so nothing downstream
  can reload; `load_with(name, loader)` runs the loader exactly once.
- **`from_router(name, model_id, router)`** serves any router (cloud providers,
  `MockModelProvider` in tests). `MockModel` is not `Clone`, so it cannot go
  through `PreloadedProvider`.
- **GGUF:** `ModelSource::Gguf { name, path, device }` (feature `gguf`) loads a
  `.gguf` file once through `LlamaBackends::load_model`. Each llama.cpp
  generation copies the shared `Arc<LlamaModel>` under a brief lock and builds
  its own context (KV cache), so sessions do not interfere:
  `tests/gguf_share_tests.rs` pins it on the tiny GGUF fixture (interleaved
  streams and two OS threads match their solo greedy output).
  - An earlier note here said llama.cpp "cannot be compiled in this
    environment". Wrong: the agent worked in a **git worktree**, and worktrees do
    not initialize submodules, so `tools/llama.cpp` was empty. Run
    `git submodule update --init tools/llama.cpp` in a fresh worktree; the CPU
    build works.
  - Loading a missing GGUF used to panic (a `debug_assert!` in
    `infrastructure_llama_cpp`'s `load_from_file`); it now returns
    `LlamaModelLoadError::FileNotFound`.

## 01 T4 (2026-10-20) — `InstanceRegistry`

- An instance is `Arc<{name, ModelHandle, AgentSession, busy flag}>` in a
  `RwLock<BTreeMap>`; `create` builds the session on the model's router outside
  the write lock and never loads (ten instances, loader count 1).
- **One turn per instance at a time:** an `AgentSession` shares its steering
  queues across turns, so two concurrent turns would read each other's prompts.
  `begin_turn()` returns a `TurnGuard` or `InstanceBusy` (→ `aborted`).
- Names: 1..=63 of `[a-z0-9._-]`, starting alphanumeric (RFC 1123 label). Limits
  (`max_instances` 1024 = nginx `worker_connections`, `max_name_len` 63) are
  `RegistryConfig` fields.
- `destroy` aborts a running turn and calls `AgentSession::end()` (flush); an
  `end()` error is returned, not dropped, after the instance is removed.

## 01 T5 (2026-10-20) — generated `AgentService`

- **Contract:** `proto/ewe/agent_rpc/v1/agent.proto` — `AgentService` (Health,
  Create/List/DestroyInstance, Chat, ChatStream) + `BootstrapService` (Enroll)
  - `BootstrapPayload`. `build.rs` = the docker BuildKit pattern: `buffa-build`
    for messages, `foundation_connectrpc_codegen::generate_services` once per
    service (each service's `pub mod procedure` needs its own module). Needs
    `protoc` (`PROTOC`; installed under mise at `~/.local/share/mise/installs/protoc`).
- **`buffa-build` must match the `buffa` runtime.** 0.9.2 codegen calls 0.9-only
  APIs (`saturate_size`, `EncodeSink`) and does not compile against connectrpc's
  0.8.1 runtime; pinned `=0.8.1`. The docker crate pairs 0.9.2 with 0.8.1 too
  (backlog §6). Views are off (`generate_views(false)`), unused here.
- **Generator fixes (not local `allow`s):** default trait bodies named their
  unused params `ctx`/`request` (unused-variable warnings in every consumer), and
  the client mocking trait used `async fn` in a public trait without allowing
  `async_fn_in_trait`. Both fixed in `foundation_connectrpc_codegen`.
- **Async turn consumption:** `TurnStream` did not implement `WakeableStream`,
  so it could not use `into_future_stream()`; it now forwards `wake` to its
  `DrivenStreamIterator`. And `TurnEvent::from_stream_item` (public) is the
  record→event mapping `TurnEvents` uses, so an async handler can map raw items
  without the blocking `TurnEvents` iterator.
- **Boundary note:** `DrivenStreamIterator::next` waits up to its park duration
  on the result queue before yielding `Wait`, so a poll of the bridged stream can
  hold a worker briefly. That is valtron's existing boundary behaviour, not new.
- `ChatStream` holds the instance's `TurnGuard` until the stream ends; dropping
  it mid-turn (client gone) or a cancelled `Ctx` aborts the session's turn.

## 01 T6 (2026-10-20) — unary over Connect on loopback

- **Server shape:** one listener, `ServerApp::Both` (HTTP/1.1 for Connect and
  gRPC-Web, h2c for gRPC), every `AgentService` procedure routed to a
  connectrpc handler. `ConnectRpcHandler` is not `Clone`, so the h1 and h2 apps
  each get their own `agent_router` over the same `Arc<AgentRpcService>`. The
  serve loop runs on a named std thread; `RunningServer::graceful_shutdown`
  turns the `OnSignal` and joins it (also on drop). The builder refuses to build
  until auth is chosen explicitly (`insecure_plaintext()` for local use).
- **Worker starvation (important for operators):** the h1 connection driver
  blocks its valtron worker in `poll(2)` for the whole call, and a turn also
  needs workers for the client tasks and the agent loop. With 4 workers a
  `Chat` never ran (client hit its deadline); with 8 it completes, and 10
  sequential calls before it show no per-call leak. The same `chat` future
  completes under `futures::executor::block_on` off the pool, so the wake path
  is fine; it is pure pool exhaustion. Run agent-rpc with ≥ 8 workers plus one
  per concurrent HTTP/1.1 call (backlog §1 has the root cause).
- **connectrpc client bug fixed:** a non-200 Connect unary response was decoded
  from the HTTP status only and the raw JSON body became the message, so
  `aborted`/`already_exists` (both 409) and `invalid_argument`/
  `failed_precondition` (both 400) were indistinguishable, and `is_wire_error()`
  was false. `do_unary_round_trip` now reads the `WireError` body's code and
  message first. connectrpc's connect/error/conformance/grpc-web/client/grpc
  suites still pass.

## 01 T7 (2026-10-20) — `ChatStream`, proven unbuffered

- **Proof design:** a gated model emits token `k+1` only once the _client_ has
  received token `k`; any buffering between model and client keeps the gate shut
  and the turn fails. The gate yields `Stream::Delayed(2ms)` instead of blocking
  (the agent loop turns that into `TaskStatus::Delayed`). An in-process variant
  drives `AgentService::chat_stream` directly.
- **The first red was not buffering.** The first gated model blocked on a
  condvar, and the stream "buffered" over both h1 and h2c. Bisecting: a raw
  socket got head + frame 0 from a bare connectrpc server in 8 ms; `H1Transport`
  alone delivered head (63 ms) and frame 0 (103 ms); but the connectrpc client's
  `server_stream` only returned after the call's deadline. Cause: valtron
  re-polls readiness-parked tasks only on the worker that parked them, so the
  client's reader task (a `from_future` task parked on a waker) is stranded
  when that worker blocks — on my condvar, or in the h1 server's
  `ConnIo::block_on` `poll(2)`. Backlog §4 (valtron) and §1 (h1 serve).
- **Consequence for tests:** the unbuffered proof runs Connect over **h2c**
  (`H2Transport`; the server's h2 path never blocks a worker). Connect over
  HTTP/1.1 streaming is round-tripped with an ungated producer; it passes but can
  stall ~30 s when the client's reader lands on the server call's worker. This
  only affects a client in the _same process_ as the server (tests); a remote
  client is unaffected, though server-side tasks parked on a worker that then
  blocks in an h1 call are affected the same way.

## 01 T8 (2026-10-20) — bootstrap token → client certificate → mTLS

- **Two listeners, no handler-level auth.** The agent listener is mutual TLS
  (rustls `WebPkiClientVerifier` over our CA): a call without a CA-issued client
  certificate fails in the handshake and never reaches a handler, so the router
  has no auth logic (the spec's "auth gates the router"). A second, server-auth
  TLS listener serves only `BootstrapService/Enroll`. One listener with optional
  client auth would need the verified peer certificate plumbed into `Ctx`, which
  `foundation_http` does not do.
- **Enrollment = token + CSR.** The client generates its key locally and sends
  a CSR; the CA copies only the CSR's public key (subject = validated client
  name, non-CA, `clientAuth` EKU, our lifetime). The token is 256 bits of
  `foundation_compact::entropy`, base64url, compared in constant time,
  single-use by default (`MtlsConfig::with_max_enrollments`), rotatable
  (`EnrollmentService::rotate`), zeroed on drop, redacted in `Debug`/`Display`.
- **Before it has the CA, the client pins the server certificate's SHA-256**
  (the fingerprint the bootstrap payload carries); handshake signatures are
  still verified.
- **Bugs fixed on the way (both made "https" silently not work):**
  - `foundation_connectrpc` `H1Transport` rebuilt every URL as `http://`, so an
    `https://` base URL sent plaintext to a TLS port (the client then read the
    TLS alert as an HTTP status line).
  - `foundation_netio` `NativeHttpClient::open_exchange` (the path H1Transport
    uses) built a fresh connection pool, discarding the client's TLS connector
    and custom `Connector` — custom roots and client certificates never applied
    (`UnknownIssuer` against our CA). It now uses the client's pool.
  - Added `RustlsAcceptor::with_config` (server twin of
    `RustlsConnector::with_config`) so a server can use an mTLS `ServerConfig`.
- **Log hygiene test:** `#[traced_test]` cannot coexist with `#[valtron_test]`
  (both set the global subscriber), so `auth_log_tests` is its own binary that
  installs a TRACE-level capturing subscriber before starting the pool and runs
  the whole lifecycle — including logging the token's `Debug` on purpose.
- **Not covered:** gRPC over TLS has no client (`H2Transport` is h2c only), so
  gRPC is exercised in plaintext mode (T10). Proxy forwarding of the mTLS
  channel is out of this feature (the spec's proxy terminates TLS; end-to-end
  client certificates through it need passthrough — spec 83 F3).

## 01 T9 (2026-10-20) — bootstrap payload

- The payload is the generated `BootstrapPayload` message (version, agent
  address, bootstrap address, server-cert SHA-256, token, capabilities),
  protobuf-encoded then base64url without padding: ~200 bytes → a small QR code,
  safe in URLs and shells. `decode` rejects bad base64, bad protobuf, an unknown
  version, and missing addresses/fingerprint/token as `Codec` errors.
- QR: `qrcode` 0.14 with only the `svg` feature (no image codecs); terminal
  rendering uses Unicode half blocks (`Dense1x2`).
- `RunningServer::bootstrap_payload(&token)` builds it (the server never stores
  the token outside the enrollment service); `client::connect_with_payload`
  decodes → enrolls (pinned) → returns an mTLS `AgentServiceClient` and the
  identity, so a client needs nothing but the string.
- The payload holds the token, so `EncodedPayload` redacts `Debug`/`Display`;
  nothing here writes it to disk. Note the generated `BootstrapPayload`'s own
  `Debug` prints every field — never log the message itself.

## 01 T10 (2026-10-20) — gRPC and gRPC-Web end to end; feature complete

- **The inherited gap is closed:** spec 63 T1 landed, so `grpc-status` is
  observable; the gRPC test asserts the `grpc-status: 0` trailer on a unary
  success and `not_found` + server message on an error, over h2c.
- **Two more connectrpc client bugs, fixed:**
  - gRPC trailer errors were built with `ConnectError::new` (not marked as
    server-sent) and mapped the status with an `unsafe transmute`; now
    `ConnectError::wire` + `Code::from_u32`, like the Connect and gRPC-Web
    decoders.
  - A gRPC-Web unary _error_ (body = only the `0x80` trailer frame) was decoded
    as the response message ("proto codec: invalid wire type 7"): the unary path
    never read in-body trailers. The client now splits the body into the message
    envelope and the trailer frame and checks `grpc-status` from it.
    connectrpc's connect/error/conformance/grpc-web/client/grpc/h2-streaming/
    transport/router suites pass after both.
- **Real model, concurrent instances:** `two_instances_chat_concurrently_on_
one_loaded_model` loads the tiny candle Llama once (`load_with` counter = 1),
  creates two instances, and runs two gRPC `Chat`s concurrently
  (`futures::join!`) — both complete.
- **Protocol coverage on loopback:** Connect (h1 unary + stream, h2c stream,
  h1 mTLS), gRPC (h2c unary + stream), gRPC-Web (h1 unary + stream). Not
  covered: gRPC over TLS (no h2-over-TLS client; backlog §1).
- **Running the suite:** `cargo test --profile uat -p foundation_ai_agentrpc`
  (needs `protoc`, e.g. `PROTOC=~/.local/share/mise/installs/protoc/36.2/bin/protoc`).
  56 tests, ~20 s, dominated by the candle spike.

## Feature 07 design (2026-10-22)

- **Read before you design.** valtron already has a `Clock` trait, a `MockClock` in tests and
  a seeded `ChaCha8Rng` in `Ctx`; `foundation_compact` already has wasm-safe `Instant`,
  `SystemTime`, entropy and scru128 IDs. The `Env` design extends these. It does not add a
  second system.
- **Some crypto libraries hide their randomness.** `ring`'s `SystemRandom` is sealed, so
  `rcgen` key generation and ECDSA signing cannot be made deterministic. The design makes
  keys with the pure-Rust `p256` and `ed25519-compact` crates from `Env` entropy, and signs
  certificates through an `rcgen::RemoteKeyPair` with RFC 6979 nonces. TLS handshakes stay
  out of DST.
- **`std::time::Instant::now()` panics on `wasm32-unknown-unknown`.** valtron's sleep and
  connectrpc's deadline timer use it today. Both move to the injected timer (task T2, T3).
- **A design agent can stop before it finishes** (the account spend limit stopped it after
  five of eight files). Commit and push each design file as soon as it is written.

- **Cloudflare has no key management service that a Worker can call** (checked 2026-10-22). The
  best a Worker gets is a Secrets Store or Worker secret, imported as a non-extractable WebCrypto
  key. WebCrypto in Workers supports AES-GCM `encrypt`/`decrypt`, but `wrapKey` only for AES-CTR,
  AES-CBC and RSA-OAEP. On Linux bare metal, systemd encrypted credentials sealed to the TPM2 chip
  are the strongest local choice. Environment variables are the weakest (`/proc/<pid>/environ`
  keeps the start-up value even after `remove_var`).
- **foundation_db migration 023 (`023_create_vectors.sql`) is in the directory but not in
  `MIGRATIONS`,** so it never runs. Nothing checked this. Task T25 adds a test that every file is
  planned.

## "Zero response" root cause (2026-10-24) — a failed turn streamed nothing

Both deployed examples (`cf-cloud-provider`, `cf-agent-loop`) answered a failed
turn with an empty 200 response. The failure was dropped at four layers, so the
terminal `Failed` event never reached the caller.

- **The providers dropped the partial text and the error.** On an in-band error
  after some text had streamed (a bad Server-Sent Events (SSE) chunk, a vendor
  `error` event, or a transport failure), each provider emitted a bare
  `Stream::Pending(ModelState::Error(..))`. The text already streamed was lost.
  Fix: `partial_then_error` emits `Stream::Spread([Done(partial),
Pending(ModelState::Error(..))])` — the accumulated text first, then the failure.
- **`lift_model_item` dropped the error inside a spread.** Its `Stream::Spread`
  arm mapped `StreamSpread::Pending(ModelState::Error(..))` through the general
  progress arm, which returned `Initializing`. The failure became a progress event
  and was never reported. Fix: the spread arm maps `Pending(ModelState::Error(..))`
  to `Done(FailedAction)`.
- **The agent loop dropped all but the first spread item.**
  `transition_inner_generate` emitted only the first element of a `Stream::Spread`.
  A `[partial, error]` spread lost the error. Fix: it fans the whole spread out as
  `TaskStatus::Spread`.
- **`into_text_stream` dropped the terminal `Failed`.** It yielded only text
  chunks; `TurnEvent::Failed` fell into a catch-all and was discarded. Fix: it now
  yields `TurnTextEvent` (`Text` / `Done` / `Failed`), so the terminal outcome
  always reaches the caller.

The mock substrate gained `MockModelProvider::stream_fails_after_partial(..)`
(a `MockSpreadStream` that emits the in-band error shape). This scripts the spread
path in tests, not only the `Err`-returning path.

Tests prove each layer:

- `tests/providers/{openai_provider, anthropic_messages_provider,
workers_ai_provider}.rs`: each has a `*_stream_error_emits_partial_then_failure`
  test. Partial text, then the failure in one spread, for all three providers.
- `tests/agentic/progress_tests.rs`:
  `lift_spread_error_becomes_failed_action_not_progress` — the lift maps the
  spread error to a `FailedAction`.
- `tests/agentic/agent_loop_generation_tests.rs`:
  `stream_error_after_partial_emits_partial_then_failed_action` — the loop fans
  the spread out (partial text plus `FailedAction`).
- `tests/agentic/session_mock_tests.rs`:
  `run_turn_keeps_partial_text_from_an_in_band_stream_error` and
  `text_stream_reports_an_in_band_stream_error_after_partial` — end to end through
  `Turn` and `into_text_stream`, partial text then `Failed`.

All suites pass under `--profile uat --features testing`.

## Text overlapping and the empty-queue EOF bug (2026-10-24)

After the zero-response fix, the deployed `cf-cloud-provider` still showed two
problems. The chat text repeated itself, and the worker log showed
"Failed to parse SSE chunk".

### Overlapping text: snapshots, not deltas

`chat()` mapped `turn.events()`. Each `TurnEvent::Text` carries the full text
so far (a snapshot), because HTTP backends re-send the whole reply each chunk.
The client appends every `content`, so it repeated the whole prefix each time.

The fix: `chat()` now maps `turn.into_text_stream()`. That stream yields
`TurnTextEvent::Text` deltas. It reduces each snapshot to its new suffix. The
client appends each delta once. `event_frame` became `text_frame`.

### The empty-queue EOF bug: a split `data:` line parsed early

The wasm `QueueReader` adapted a `ConcurrentQueue<Vec<u8>>` to `std::io::Read`
for `SseParser`. When the queue was empty for a moment, `read` returned `Ok(0)`,
the end-of-stream signal. A `data:` line split across two JS chunks then parsed
as a complete line. The parser emitted a partial JSON payload and failed with
"Failed to parse SSE chunk".

The fix: `QueueReader` now holds the `done` flag. When the queue is empty and
the stream is not done, `read` returns `ErrorKind::WouldBlock`. `SseParser` parks
and resumes when more data arrives. `read` returns `Ok(0)` only when the queue
is empty and the stream ended.

### The swallowed error kind

`EventSourceError::ReadError` held a `String`, so the `io::ErrorKind` was lost.
`WasmSseIterator::next` could not tell `WouldBlock` from a real error, and mapped
every error to `Wait`. `ReadError` now holds the `io::Error`. `next` logs real
errors with `tracing::error!` and treats only `WouldBlock` as "wait".

### The tracing-wasm hang

The worker used `tracing-wasm`. Its span hooks call
`performance.mark` and `performance.measure`, the User Timing API. Workerd does
not implement that API, so the first span froze the isolate (error 1101). A
custom `tracing_subscriber::fmt` writer that forwards lines to
`web_sys::console::log_1` replaces it. That writer needs only the console API,
which workerd supports.

Deployed and checked: `cf-cloud-provider` streams the poem as five deltas with
no overlap. `cf-agent-loop` answers with text. Both workers run under
`wrangler tail`.

Green under `--profile uat`: `foundation_netio` event-source tests (65 passed),
`foundation_ai` full suite (agentic 324, tools/memory/models 148, doc-tests 8).

## Reusable `#[wasm_logs]` console backend (2026-10-24)

Each example hand-wrote the same tracing subscriber + `console.log` writer in an
`init_logs` function. That is now one reusable attribute macro.

- `#[wasm_logs(console, tracing = "…")]` on a wasm entry point installs the
  console subscriber. `foundation_macros` emits it; `foundation_core` re-exports
  it. The macro injects one idempotent init call into the function body.
- The default backend is `console`. An early `#[derive(Default)]` made the
  default `stdout`, a no-op on wasm, so `#[wasm_logs]` with no arguments logged
  nothing. A manual `Default` impl fixes it to `console`.
- `foundation_compact`'s `host-abi` backend declares a `host_console_log` `abi`
  import (like `host_fill_random`) and a `ConsoleWriter`. This lets the
  no-wasm-bindgen path log too. `foundation-wasm.js` supplies `host_console_log`
  in its `web_abi`.
- Both examples use the macro. Their `init_logs` functions and the unused
  `console_log`/`tracing`/`tracing-subscriber` dependencies are removed.

Verified: `foundation_compact` checks on native, `host-abi`, and `wasm-bindgen`;
both examples check on `wasm32-unknown-unknown`; `foundation_macros` unit tests
(33) pass.

## no_std tracing subscriber — what it takes (investigation)

There is no ready-made no_std formatting subscriber on crates.io.
`tracing-subscriber`'s no_std support (PR #1648) covers only the
`Layer`/`LookupSpan` traits, not `fmt` or `EnvFilter`. `tracing-wasm` uses the
User Timing API and froze workerd. So a no_std subscriber must be hand-rolled.

What a hand-rolled subscriber needs:

- `tracing = { version = "0.1", default-features = false }` in
  `foundation_nostd`. This drops `std` and `attributes`; the `info!`/`debug!`
  macros still work because they are `macro_rules!` inside the crate.
- Seven required `Subscriber` methods: `enabled`, `new_span`, `record`,
  `record_follows_from`, `event`, `enter`, `exit`. A `field::Visit` impl needs
  only `record_debug`; the typed methods default into it. `record_error` is
  `#[cfg(feature = "std")]`, so it is absent in no_std.
- A sink. no_std has no stdout. Two options: (A) a host-injected `fn(&str)`
  set before install, forwarded by `foundation_wasm`'s `host_console_log` seam;
  (B) drop events. Option A is ~90 lines; Option B is ~15 lines.

Implemented Option A in `foundation_nostd::trace` (feature `trace`):
`NoStdSubscriber` (7 methods + a `field::Visit` formatter), `set_sink(fn(&str))`,
and `try_init(Level)`. `set_global_default` is not `std`-gated (only the
thread-local `set_default`/`with_default` are), so install works in no_std.

Two things the first pass got wrong, now fixed:

- `tracing = { workspace = true, default-features = false }` is ignored: the
  workspace dep sets no `default-features`, so the override needs the 2024
  edition. It silently compiled `tracing` with `std` + `attributes`. The fix is
  `tracing = { version = "0.1", default-features = false, optional = true }`,
  which compiles only `tracing` + `tracing-core` in no_std.
- `trace.rs` must declare `extern crate alloc;` itself, like `embeddable.rs` and
  `raw_parts.rs`. The crate root's `extern crate alloc` is `#[cfg(not(feature =
"std"))]`, so a dev-dependency that turns on `std` removes it and breaks
  `use alloc::…` in modules that do not declare their own.

Verified: `--no-default-features --features trace` (no_std) and
`--features "std trace"` both check; the integration test passes. The message
field prints unquoted (`fmt::Arguments`), while `&str` fields print quoted.

## Spec review round 3 (2026-10-26): completeness, correctness, clarity

The owner reviewed features 02, 03, 04 and feature 07's `proto.md` and `migrations.md` on PR #126
(2026-10-25). What we learned:

- **Every type needs four answers.** For each type, field and enum variant, say what it is, who
  makes it, who reads it, and give an example. "`Artifact::Tool(String)`" with no words around
  it is not a design.
- **A reply type with only a `status` field hides the design.** `BackendAck { status }` covered
  three calls and said nothing. Each call now has its own typed reply that carries what the
  other side must do next (report interval, lease time, `REREGISTER`).
- **Write the failure paths as a table, one row per case, with a test for each.** Missed
  heartbeat, proxy restart, sidecar restart, app restart, redeploy at a new address, stale and
  conflicting registrations, certificate expiry.
- **Name the one place where a component authenticates, and why.** The first design gave the
  sidecar "token → mTLS" with no reason, which read as if the sidecar took part in client TLS.
  It does not. The proxy ends client TLS. The sidecar authenticates only on its link to the
  proxy registration authority, because a registration changes where client traffic goes.
- **Read the existing code before you design an extension.** `foundation_proxy` already has
  `control.rs`, `health.rs` (with thresholds), `state.rs`, `persistence.rs` and
  `passthrough.rs`. The first feature 03 did not mention them.
- **A proxy that ends TLS cannot pass a client certificate.** So agent-rpc's mTLS does not work
  through it. Clients behind the proxy use the signed-secret bearer auth of feature 07;
  end-to-end mTLS needs SNI passthrough (feature 03, open question 3).
- **Binaries go in `src/bin/<name>.rs`,** never `src/main.rs` next to `src/lib.rs`. The pattern
  is `backends/foundation_testbed/src/bin/wasm-testbed.rs` with a `[[bin]]` entry.
- **A protobuf message does not need a version field.** Field numbers already let old and new
  readers work together. With one URL for every host, the client derives TLS trust from the
  fingerprint and access from the token purpose. Reserve removed field numbers and names.
- **Migrations belong to a database, in groups.** A shared group runs first, then specific
  groups; each numbers from 1 with no gaps; record rows are keyed by group. Number ranges per
  crate were a work-around for one flat list. Reference: [Migration Management](../80-platform-prerequisites/resources/Migration%20Management.md).
- **Do not fold discussion material into the spec.** `resources/` also holds Cloudflare, Durable
  Object, D1 and NATS notes that the owner wants to discuss first.
- **`async fn` in a trait is not object-safe.** For `Arc<dyn Trait>` with async methods, use
  `#[async_trait::async_trait]`, as `foundation_db`'s storage traits do.
- **A merge can leave a stray conflict marker** (`\=======` was at line 895 of this file). Search
  for markers after each merge.

## Merge of master into `65-f01-agent-rpc` (2026-11-13)

Git showed nine textual conflicts. The real cost was in changes that merged
cleanly but no longer fit together. What we learned:

- **Spec 76 renamed `foundation_connectrpc::Ctx` to `RpcCtx`.** `RpcCtx` wraps a
  `foundation_context::Ctx` in its public `ctx` field. Every request context out
  of `foundation_connectrpc` is an `RpcCtx`; a side-effect bundle for a store or
  a model is a `foundation_context::Ctx`. Never mix the two names.
- **`TursoStorage` gained a connection gate.** `new`, `in_memory` and
  `with_encryption` take a `Ctx`, and the branch-only `TursoStorage::open` must
  take one too (`open(url, ctx)`), or the struct initializer misses `gate`.
- **`foundation_db` renamed the async storage trait.** `AsyncQueryStore` is now
  `QueryStore`, and `query_async`/`execute_async`/`execute_batch_async` lost
  their suffix (`query`, `execute`, `execute_batch`). Old names compile nowhere.
- **`foundation_http` split native from shared.** `ServerApp` and the `Serve`
  trait moved to `native::{app, serve}`; `HttpApp` stays in `shared::app`. The
  serve methods take `&Arc<foundation_iogate::ShutdownSignal>`, not the passive
  `foundation_core::synca::OnSignal`: a parked accept loop only wakes on the
  former. `foundation_http` re-exports `ShutdownSignal`.
- **`foundation_ai` is async all the way (rule 6).** `AgentSession::builder`
  takes a `Ctx`, and `build`, `ask`, `run_turn` and `end` return `'static`
  futures. A synchronous caller wraps them with
  `foundation_core::valtron::block_on_future`. `CandleBackend::cpu`, `cuda`,
  `metal` and their `_with_config` forms also take a `Ctx`.
- **A round of the merge dropped an import.** `turn.rs` lost
  `WakeCallback`/`WakeResult`/`WakeableStream` from its `foundation_core::valtron`
  import (commit 319b71153 added them), so an `impl WakeableStream` no longer
  compiled. After each merge, build every crate the conflict touched; do not
  trust that a clean auto-merge kept the imports.
- **Auto-merge can pin two versions of one build tool.** `foundation_deployment_docker`
  kept `buffa-build = "=0.8.1"` from the branch while the runtime was 0.9.2;
  cargo then resolved a second `buffa` 0.8.1 and `smoothutf8` 0.1.1 into the
  lock. Rule 17 wants one version: the pin is now 0.9.2.
- **The `turso` and candle async chains overflow the default recursion limit**
  when a `#[valtron_test]` body forces a `Send` check through them. Test crates
  that open a `TursoStorage` or build a candle session set
  `#![recursion_limit = "256"]` (same fix as `foundation_db/tests`).
- **`expect_err` needs the `Ok` type to be `Debug`.** A test that wants only the
  error from a call that returns a tuple without `Debug` uses `.err().expect(..)`.
- **The `.agents` submodule needs a checkout, not just a merge.** The worktree
  sat on an ancestor of master's commit; `git submodule update --checkout
  .agents` moved it to the recorded pointer.
- **The repo keeps `Ctx` out of library code.** `AgentRpcServerBuilder` takes
  `with_ctx`; `build()` returns `AgentRpcError::Config` when it is missing. No
  `Ctx::host()` inside the crate, so tests choose their own clock and RNG.
- **A merge can duplicate a TOML table without a conflict marker.** Both sides
  added one `[packages.foundation_ai_agentrpc]` table in `ci/packages.toml`.
  Git saw two separate hunks, and the merge kept both. Two tables with one key
  are a TOML error, so `ci.py` could not read the file. Parse every merged
  `.toml` with `tomllib`; a plain text diff does not show the problem.
- **CI denies clippy warnings for every package by default.** `[defaults]` in
  `ci/packages.toml` sets `clippy-deny-warnings = true`, and `ci.py` adds
  `--no-deps -- -D warnings`. Warnings in dependencies do not fail the run, but
  every pedantic warning in the package does. A merged crate must reach zero.
- **Master carried one clippy warning in `foundation_connectrpc`.** The
  `call_unary_post_inner` function had 133 lines, over the 100-line pedantic
  limit. Moved the pre-decode protocol checks to `run_unary_interceptors`.
- **Some test failures on macOS are expected.** `foundation_connectrpc` fails
  `a_blackholed_dial_does_not_block_the_worker` (#466), and `foundation_netio`
  fails its blackhole connect test (#485) and a quic poll test (#530). Their
  `macos-tests = "none"` entries name the issues, so a local macOS failure of
  these targets is not a merge regression. Run `scripts/ci/linux.sh` for the
  Linux result.
- **A feature-gated tree hides a master API rename.** `foundation_ai` replaced
  the `LlamaBackends` enum variants (`LLamaCPU`, `LLamaGPU`, `LLamaMetal`) with
  the constructors `cpu(ctx)`, `gpu(ctx)` and `metal(ctx)`, each of which now
  takes a `Ctx`. Only the `gguf` feature compiles `model.rs`'s GGUF loader and
  `tests/gguf_share_tests.rs`, so every default-feature build and test passed.
  The Linux CI run of the package's second `runs` entry found the break. After a
  merge, run every entry of a package's `runs` list, not just the default one.
- **Tests in one binary share one valtron worker pool.** The pool is global to
  the process, and cargo runs every test of one binary in that process. A test
  that holds workers for a long time (the gated streaming test waits on the
  client, up to 5 × 10 s plus the poll turns) leaves the other tests waiting for
  a worker. On a small CI runner the wait reached the 30 s call deadline, and
  `chat_stream_round_trips_over_http1` failed with `[deadline_exceeded]`. The
  test passed alone and in the default entry. The starvation can also show as
  a server task that starts late. A call deadline in a test must outlast the
  other tests of the same binary, not just the call itself; it is now 120 s.
  The root cause is #551 (severity medium): one pool serves tests that block
  workers. A test count or a thread count does not bound this wait.

## Target-neutral types and `Send` seams (2026-11-15)

The owner reviewed the platform injection design of spec 77 section 6.0 and asked one question:
"can you check where else you have made similar mistake". The mistake has two shapes:

1. A public type whose shape or bounds change per target. A `cfg` decides which variant, which
   alias or which struct field exists, so the same source names two different types.
2. A `!Send` value in a slot that requires `Send` or `Send + Sync`.

Both shapes were present in this specification:

- `features/08-key-protection-at-rest/key-protection.md` defined `SealFuture` as a `Send` alias
  on native and a `!Send` alias on wasm. `KeySealer` is `Send + Sync`, so the trait signature
  changed meaning per target. The alias is now `Send` on every target, and a wasm sealer wraps
  its JS or network future in `foundation_compact::SendWrapper`. `SendWrapper` implements
  `Future` and asserts `Send` on single-threaded wasm.
- `agent-rpc-architecture.md` section 3.2 said `foundation_core` owns the "`Env` bundle" and the
  `Ctx`. Both are in `foundation_context` (spec 84 and spec 76). The `foundation_auth` row also
  called `client_auth` target-neutral, but `client_auth::cloudflare` needs `worker` and is wasm
  only, while `client_auth::mtls` needs the peer certificate chain and is native only. Both rows
  are corrected.

The rule to keep: a `cfg` belongs on a private inner type, a method, a module or a dependency.
It never changes the shape of a public type. When one target cannot have a value, make the inner
type private and uninhabited there, keep the outer type identical, and report the missing
capability with a typed error. Spec 77's part wrappers are the reference form: one public type
on every target, over a private inner type that differs.

The other specs got the same audit: spec 81 (`KeySource`), spec 80 (`MigrationSource`). Spec
85's `FetchTransport` did not survive a second review: the owner replaced the whole design with
`DynNetClient` and `H1Transport`, which already exist on both targets. The table is in spec 77
`learnings.md` section 10.1.

## Windows gguf link: the MSVC runtime must be one runtime (2026-11-24)

The `gguf` test of `foundation_ai_agentrpc` did not link on `x86_64-pc-windows-msvc`
(issue #772). Three fixes were tried. The first two moved the conflict.

1. **`LNK2038`: `/MT` against `/MD`.** `esaxx-rs`, a dependency of `tokenizers`,
   called `cc::Build::static_crt(true)` on every platform, so its C++ objects used
   the static runtime. Rust's standard library, `cc`'s default and CMake's default
   use the dynamic runtime.
2. **A CMake fragment forced llama.cpp to `/MT`.** That matched esaxx but broke the
   `cc`-built wrapper objects of `infrastructure_llama_bindings`, which stayed
   `/MD`. The link then failed with `LNK2005` on `std::` symbols defined in both
   `msvcprt.lib` and `libcpmt.lib`, and with `LNK1169`.
3. **The fix: one runtime, chosen by the target.** `patches/esaxx-rs` drops the
   `static_crt` calls, so `cc` follows the target's `crt-static` feature. The
   fragment is deleted, so llama.cpp keeps the `/MD` that
   `Config::static_crt(false)` gives it. Rust, the wrappers, esaxx and llama.cpp
   then all use `/MD`.

**Rule for the future.** Every C and C++ object in one link must use the same MSVC
runtime. Never force a runtime in one dependency. Let the target decision
(`crt-static`) reach every `cc` and CMake build. A crate that hard-codes
`static_crt` needs a vendored patch, as `patches/gemm-common` already does.

## Feature 03 — the core meets the tree (2026-11-25)

Feature 03 adds `foundation_ai_agentrpc::core`. The design was complete, but four parts did
not match the tree. Each one is recorded here.

1. **The client-key enrollment primitives did not exist.** `auth.md` section 9.1 calls
   `ClientPublicKey`, `TrustedClient::for_key`, `TrustedClients::mark_refresh_nonce` and
   `client.check_refresh_signature`. Spec 81 shipped none of them, and `TrustedClient`
   stores no public key. A refresh signature cannot be checked from a fingerprint. This
   change adds the missing pieces to `foundation_auth`: `ClientPublicKey` in `secret`, a
   `ClientKeyRecord`, three `TrustStore` methods (`record_client_key`, `client_key`,
   `consume_refresh_nonce`), the `TrustedClients` wrappers, and the SQL, key-value and
   memory backends. The timer and the ID source come from `Ctx`.
2. **`AgentSession::builder` takes a `Ctx`.** The design writes `builder(router)`. The tree
   needs `builder(router, ctx)`. The provider constructors also take a `Ctx` and a
   `DynNetClient`, not the `Arc<dyn HttpClient>` in the design. `RemoteCatalog::from_config`
   takes `DynNetClient` and `&Ctx`.
3. **`Ctx::host()` installs no `Env`.** A host must call
   `foundation_core::env::install(&ctx, foundation_core::env::system)`. The registry reads
   the ID source and the timer from the `Env`, so a test context must install one. Do not
   fall back to a global clock or ID source.
4. **The load-once `LocalCatalog` is task T17, not T14.** Feature 03's T14 row names
   load-once tests, but the design puts `LocalCatalog` in `host::native`. The core tests
   prove the property that T14 can own: many resolves return one shared `ModelHandle`.

Other facts that cost time:

- `foundation_auth::secret::SignedSecret` does not implement `PartialEq` or `Eq`, so
  `Bootstrap` and `BootstrapAccess` derive `Debug` and `Clone` only.
- The legacy feature-01 service (`src/service.rs`, `src/auth.rs`) must compile against the
  new proto. It reports `RefreshAccess` as `UNIMPLEMENTED` with a typed error. The core
  `EnrollmentService` serves the client-key flow. Feature 04 replaces the legacy host.
- `buffa` oneof variants box a message: `Credential::ClientKey(Box<ClientKey>)`. Every
  generated message has `__buffa_unknown_fields`, so a literal in a test needs
  `..Default::default()`.
- The new trait methods made `foundation_auth` a breaking change for a `TrustStore`
  implementor. The version is 0.0.16, and every workspace consumer names it.

## A `Send` bound must follow the engine, not one crate (2026-11-27)

The `multi` split broke `bin/ewe_ui`. The error was `error[E0599]` in
`foundation_netio/src/shared/client/body_reader.rs`: `map_ready` needed `Send`, and the box it
was called on was not `Send`.

The cause was a feature-graph mismatch:

- `ExchangeContinuation` took its `Send` bound from `foundation_netio`'s own `multi` feature.
- `valtron::send` and `TaskIteratorExt` take theirs from `foundation_core`'s `multi` feature.
- Cargo can enable `foundation_core`'s `multi` without `foundation_netio`'s (the path through
  `foundation_ui_native` and `foundation_repl` does exactly that).

**The fix.** A type in `foundation_core`, `EngineTask`, is `TaskIterator + Send` when the
engine is multi and `TaskIterator` alone otherwise. `ExchangeContinuation` is
`Box<dyn EngineTask<...>>`, so the bound follows the engine in every consumer's graph.

**The rule.** A `Send` bound belongs to the crate that owns the engine and its feature. A
second crate must not define its own copy of that switch. A feature name is not a global
contract; Cargo unifies it per crate.

## Review findings: archive and verification gaps (2026-11-27)

The audit reviewed exact master commit `39cd005f1` after merge `348620340`.

`core/archive.rs` writes JSON lines into gzip and sends the stream to the blob store. It does not
call `KeySealer` or `EnvelopeSealer`. Feature 08 K4 requires envelope encryption for each history
archive object. Issue [#1051](https://github.com/ewe-studios/ewe_platform/issues/1051) records this
high-severity gap and its scoped fix.

The key-store encryption code in `foundation_auth` protects key records. It does not protect the
history archive. Key-store encryption does not satisfy K4.

The full `packages=all` run is not independently verified. The progress note calls it proof but
gives no run output. Issue [#1048](https://github.com/ewe-studios/ewe_platform/issues/1048) still
affects the DST package on this master commit. Pull request [#1049](https://github.com/ewe-studios/ewe_platform/pull/1049)
contains the workspace isolation fix. Issue [#908](https://github.com/ewe-studios/ewe_platform/issues/908)
tracks the real-registry event-stream gap. Feature 00 T7 still needs live Cloudflare credentials.

## Turn shutdown wake handshake (2026-12-01)

`TurnShutdown::register` checked `is_fired()` before it took the waker mutex. A fire that
ran between the check and the push drained an empty list. The pushed waker then stayed
asleep. The registry aborted the session after the grace period, and the client got a
dropped stream instead of `TurnFailed` (issue #1473).

**The fix.** `register` takes the mutex first and checks the flag while it holds the mutex.
`fire` sets the flag, then drains the list under the same mutex. Either the push happens
before the drain, or the check sees the flag.

**The proof.** A loom model in `tests/turn_shutdown_loom_tests.rs` runs `register` and
`fire` on two threads. It failed on the old order and passes on the fix. The crate's
`loom` feature swaps the sync types in `core::turn`, so a normal build uses std and does
not compile loom.

**The build trap.** A global `RUSTFLAGS="--cfg loom"` also builds every dependency with
that cfg. A dependency that hooks loom in its own tests then fails, because loom is only a
dev-dependency to it. `concurrent-queue` is one example. Use a crate feature named `loom`.
It scopes the setting to this crate.

## Native restart after private key migration

The key migration removes the legacy files after it verifies the sealed records.
The native startup path still read the legacy files, so it stopped after migration.
The startup path must distinguish an absent sealed record from one it cannot open.
The certificate authority certificate and server public key identify the restarted service.
A service restart renews its leaf certificate and keeps the server public key.
[Native restart issue](https://github.com/ewe-studios/ewe_platform/issues/1585)

## 2026-12-08 Native signing key rotation

The key rotation command preserves prior key records.
The old host loaded only the active signing key into both verifiers.
After a restart, it treated a previous enrollment token as an unknown key.
The host now also loads the previous public verification keys.
An explicit operator key still sets the only signing authority.
The [Linux regression](https://github.com/ewe-studios/ewe_platform/actions/runs/47856684006) verifies both policies and expired credential rejection.

## Feature 08 key redaction

A remote key service can return raw request values in an error body.
A size limit on that body does not redact the values.
The key client keeps the response status and omits the response text.
The fixed test key formatter prints only the key identifier.
The hosted checks fail against the old code and pass against the repairs.
[Key protection job](https://github.com/ewe-studios/ewe_platform/actions/runs/48108496341/job/147626698718)

## Nested workspace dependencies

The main workspace excludes the simulation crate so its tests use a single-threaded build.
Cargo inherits dependencies from the current workspace only.
The simulation manifest declares the local authentication crate at the same version as the main workspace.
The locked metadata check detects invalid inheritance before the crate matrix runs.

### Share agent state between local listeners

Registrar endpoint declarations describe where a service listens. The child service must bind those endpoints itself.
The agent manifest now supplies the optional Unix socket path to the native host.
Both listeners route requests to one agent service. The socket restricts access through its owner permissions.
The network listener retains its existing loopback restriction.
The host tracks the socket inode and removes only its own socket during shutdown.

## Merged lowercase record (2026-12-12)

Issue #1891 records the Windows collision.
The former `learnings.md` file differed from this file only by case.
This section keeps its unique entries.
The history above stays in the uppercase file.

## Verify the distinct owner boundary

A successful second create cannot prove that the first create succeeded.
The fixture checks both responses and reads both Durable Object identifiers from the instance index.
The model stub observes the actual prompt histories on the local Worker.
History for the second owner contains its own marker and no marker from the first owner.
[Issue #987](https://github.com/ewe-studios/ewe_platform/issues/987)

## Feature 00 T7 Worker ingress

Distinguish an HTTP response from the Worker from a provider error in its event stream.
The example gate returns HTTP 401 for an unauthorized request.
The error response from the outer path carried no gate marker.
Read only the first 256 error bytes and record the known markers.
Keep both example rows open until the authorized ingress returns the expected stream.

## Feature 06 model transport and registrar

The request-scoped Workerd Fetch control reached the native model server.
The previous generated agent client hung before its first outbound request.
A diagnostic executor poll produced an outbound request but did not deliver the model event.
The repair keeps the Fetch response and the protocol reader within the calling request.
It preserves bounded body flow, terminal status and ownership of the transport on drop.

The Worker model list contains typed provider names, model identifiers and secret references.
The older remote agent helper reads a deployment URL and optional bearer secret.
Its public Worker entry does not select or call the helper.
Evidence for direct remote transport does not establish public owner isolation.

The current manifest selects one native listener and one security policy.
The local registrar test uses the supported private TCP loopback policy.
The deployed model demo also declares a loopback service rather than a public container listener.

The request cancellation test returns the typed canceled status after the first frame.
The next Fetch succeeds on the same host.
All 28 ConnectRPC WebAssembly integration cases pass in both Workerd and Chromium.
The optional strict WebAssembly profile has a separate lint repair.
[ConnectRPC WebAssembly lint issue #1832](https://github.com/ewe-studios/ewe_platform/issues/1832)

## Feature 06 Workers AI protocols

A local Workers AI fixture can hold the second server-sent event until the client receives the first text event.
The test checks that both protocol clients receive text before the provider sends the remainder.
The hosted proof uses the real Workers AI binding.
It verifies public streaming and terminal handling through each protocol. Provider event timing comes from the local REST check.

### Feature 00 hosted Worker fixture

The initial 404 comes before the deployment route is ready.
The authorized route later returns the test gate's marked HTTP 401.
The generated WebAssembly (Wasm) default export is a Worker entry-point class.
The test subclasses that class and calls its instance method with the platform context.
The trusted curl client verifies the transport certificate.
The local Python client used an incomplete trust store and failed before the application request.

The deployed mock returned HTTP 404 when the example used the mock
`workers.dev` route. The test uses a named HTTP service binding instead.
The temporary fixture sends only the configured model request through that
binding. The provider response still runs through the example's client and
parser.
[Cloudflare HTTP service bindings](https://developers.cloudflare.com/workers/runtime-apis/bindings/service-bindings/http/)

### Verify typed model frames in the container

The model reply in the test must include the required provider fields before the agent can decode its text.
The fixture uses the complete server-sent event response and validates the agent's typed terminal frame.
The test runs the registrar as container process 1, so an extra init supervisor does not mask shutdown behavior.

### Feature 06 model image build environment

The pinned llama.cpp source is `5b1ba66b59ef0e53d614ef525e6c1541855d3ca2`.
The Dark Tower build used newer runtime libraries than the pinned continuous integration image.
The executable failed on missing GNU C and OpenSSL versions.
Building from the same source inside the pinned image resolved the mismatch.
The final executable digest is `815c23db6349e1ce08d8ca40c2789a06533f8dbd7699467825411f6e084bc1a9`.
The model file digest is `ed5fa30c487b282ec156c29062f1222e5c20875a944ac98289dbd242e947f747`.
The model-enabled agent digest is `5954b0cebf911ee0caa383158d0f12d496d27460f33955be0237fc4463f40f0d`.
The agent artifact comes from the verified AMD64 job in workflow run 47992915759.

### Cloudflare container protocol and image updates

Build the native agent inside a system with compatible runtime libraries.
A Dark Tower build required GNU C Library 2.44. The product image supplied version 2.39.
Building inside the product base fixed the loader error.

A healthy placement can belong to a previous image.
Check the container application image and the instance image before using a successful request as release evidence.
The deployed container port forwarded HTTP/1.1. The original authenticated agent accepted only HTTP/2.
Testing inside the container over HTTP/2 alone could not reveal this mismatch.

For a scheduler-backed application, submit a rollout with the target image and instance size.
Wait for completion and match the application's reported image to the requested digest.
The test verified this process with two distinct binaries and the same application identifier.

### Allow authenticated HTTP/1.1 container ingress

Cloudflare ContainerHandle::fetch uses HTTP/1.1 to call the native process. Both protocol routes share the same authentication interceptor.

## Browser streaming needs a provider pause

Wait for a browser acknowledgment before the provider sends the second event.
A reply assembled before the promise resolves could otherwise pass a text-only assertion.
A successful Node run does not exercise IndexedDB. The Chromium proof checks the browser context.


## Worker storage and restart

A shared remote procedure call (RPC) interface does not give both Worker modes the same storage.
The thin orchestrator uses an in-memory instance registry and an in-memory trust store.
The full host uses SQL-backed trust and a separate Durable Object for each session.
Use the full host for a restart test that must preserve those records.


## Check help at the process entry point

The original key parser sent both help flags to the unknown-command path.
The native operator now replies to help before it loads a host configuration.
The process test checks the exit status and both output streams.


## Keep the personal Worker proof within the future size limit

Owner checks, streamed replies, and cleanup share a future of 23,144 bytes.
Pin the fixture future on the heap at its call site.
The default profile compiles the fixture. The minimal profile does not enable it.
The GGUF lint command needs the pinned llama.cpp source and a working native compiler launcher.

### Scoped test reset

A name alone can identify more than one durable object. The test reset can use the same scope key as the registry.
The fixture needs separate persistence for each run. The default Wrangler data directory can retain old index rows.
The fixture also needs its archive key. Destroy archives the instance before removing its index row.
The test uses independently signed bearer secrets without a client identifier. Client-bound secrets require prior client enrollment.

[#1004](https://github.com/ewe-studios/ewe_platform/issues/1004)

### Worker index and credential persistence

The earliest composite index stored the owner scope and the instance name.
Revision `313136991` addressed the Durable Object by the unscoped name.
The migration separates the scoped index key from the original object address.
Rebuilding the index and writing its version in one Cloudflare database (D1) batch prevents a partial upgrade.
The oldest objects kept the registration and session settings in memory but stored session data in SQL.
The index migration cannot recover settings or their links if that Worker never persisted them.

[#1005](https://github.com/ewe-studios/ewe_platform/issues/1005) · [#1002](https://github.com/ewe-studios/ewe_platform/issues/1002)

### Native certificate activity and compatibility

The current native host records last-seen activity on an authenticated call.
The trust interval controls later writes. The certificate handshake only verifies trust.
The legacy embedded host continues to enroll certificates. Client-key enrollment and access token refresh use the current native host.

[#682](https://github.com/ewe-studios/ewe_platform/issues/682) · [#802](https://github.com/ewe-studios/ewe_platform/issues/802)

### Remote-only key diagnostic fixture

The operator-key diagnostic test must supply a catalog in the remote-only profile.
Otherwise startup fails at the earlier model validation step.
The test uses an empty remote catalog to reach the signing-key diagnostic without loading a model.

[#2175](https://github.com/ewe-studios/ewe_platform/issues/2175)

### Key service credential boundary

The native host resolves environment and file references only when it loads the selected key service.
The configuration description can run without reading the credential.
The request backend refuses absent, empty, or invalid credentials before a key service request.
A metadata source must be selected explicitly. A failed supplied source never selects metadata.

[Issue 1484](https://github.com/ewe-studios/ewe_platform/issues/1484)

### Accepted creation and response ownership

The existing Create stream emits an accepted event before the guest becomes ready.
The response still owns the preparation future.
The entry Worker generates a new sandbox identifier for each request.
Keep a durable, owner-scoped identity before notifying a caller of acceptance.
A retry cannot use a fresh random identity as an operation key.

### Create response ownership

Register the complete preparation future with the Durable Object before sending acceptance.
Preparing the create response can run the launch itself on WebAssembly.
A key must select the same container class across retries.
An explicit cancellation reaches the launch separately from the observer's disconnect.

### Recover the accepted result after restart

The accepted slot persists after the process that owns the launch disappears.
A pending slot can also coexist with a ready sandbox if the guest record was saved first.
The Worker restores the sandbox and index before it saves readiness. It releases orphaned resources before it saves failure or cancellation.

## Exact-master simulation

The simulator uses an independent Cargo workspace and lockfile.
The isolated workspace preserves the single-threaded engine for the fixed-seed test.
The test runs each seed twice and compares the trace.

## Enrollment protocol compatibility

Legacy clients keep mutual Transport Layer Security certificate enrollment.
The current host accepts enrolled client keys for access-secret refresh and refuses replay.
A certificate-only service has no enrolled client key with which to verify a refresh signature.

## Model generation after a caller disconnects

A response drop requests a session abort and releases the wire stream.
The agent loop runs in a separate task. Before the fix, it checked abort before generation and during tools.
It could continue to poll the active model after the response stream closed.
A model that waited for input could also park the loop without an abort wake source.

The original response owned the guarded turn stream.
The optional policy transfers that stream to the service when the caller disconnects.
Transferring one stream keeps the existing model execution, instance claim, timer, and session storage.
The next turn reads the final answer from the same conversation.

The personal agent service uses the same verified control-plane key as the sandbox.
The principal and session identifiers still select records within that plane.
See [Task 07](../../../.workbenches/sandbox-agent-closure/tasks/07-deployment-storage/task.md).
See [issue #2501](https://github.com/ewe-studios/ewe_platform/issues/2501).

A reconnect started a second loop while the first model waited on a timer.
The second loop consumed the shared abort. It returned an empty result.
Each turn now has its own abort signal. Model waits can end on that signal or their original readiness condition.
See [issue #2504](https://github.com/ewe-studios/ewe_platform/issues/2504).

Destroying an instance requests an abort and then flushes the session history.
The flush also reset the running turn's abort before the parked model could observe it.
Session teardown now resets shared steering. The active turn keeps its own abort until it exits.
See [issue #2549](https://github.com/ewe-studios/ewe_platform/issues/2549).

The legacy migration fixture has no personal plane binding. It cannot verify the personal Agent storage pair.
Keep the object name fixed during a binding change. Otherwise a different object can hide an ownership error.

The class fixture and the private service fixture use different request paths.
Use the class fixture to check retries after a lost creation response and cleanup of its proxy containers.

## Native listener checks on 16 December 2026

Keep the listener checks together before model loading or address binding. This preserves the original error order.

## Project ownership and agent dispatch

A personal sandbox project can pass workload verification without the agent runtime.
The agent proof needs its own runtime binding, model routes and upstream instance state.
The Access entry checks the verified owner before agent dispatch.
Sandbox grants continue to use the grant handler.
The local fixture checks the synthetic grantee case and confirms that token-mode authentication still works.
[Issue #2737](https://github.com/ewe-studios/ewe_platform/issues/2737) records the repair.

The paired positive test uses the generated agent client with a separate verified owner session for each Worker.
Read the capabilities first. The expected model must be present before the client creates the agent.
The first model requires its exact earlier prompt and answer on the repeat turn.
The second model requires only its own prompt. This checks upstream state with the same agent name on both Workers.
Check both lists after teardown and close each local model Worker.
[Paired personal agent guide](../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-verify-paired-personal-agent-workers.md)
