# Spec 83 Progress: Agent RPC

## Archive review on 21 December 2026

The [acceptance record](acceptance.md) covers all nine features and supersedes earlier planning checklists.

## Model secret references for feature 05 (2026-12-14)

The native service, Worker, and sandbox preset require typed model secret references.
The [migration guide](../../../backends/foundation_ai_agentrpc/README.md#migrate-model-secret-references) shows both object forms.
On macOS, 39 local tests pass. The WebAssembly Worker build and local Worker migration and model turn also pass.
The deployment plan rejects conflicting sources for one binding. [#931](https://github.com/ewe-studios/ewe_platform/issues/931) · [#2262](https://github.com/ewe-studios/ewe_platform/issues/2262)

## Instance table migration

The Worker adds the delivery column only if the instance table lacks it.
Local migration, model turn, and restart checks pass on macOS with fresh and older tables. [#2264](https://github.com/ewe-studios/ewe_platform/issues/2264)

## Worker index migration metadata

The Worker checks all index column names before it selects the migration.
Three focused macOS tests pass. They check malformed results, the three source layouts, and the version check after migration.
The local Worker persistence fixture also passes with Wrangler 4.170.0. [#2197](https://github.com/ewe-studios/ewe_platform/issues/2197)

## Worker create failure handling

The scope limit check and reservation now use one SQL statement.
A nullable claim token protects a replacement reservation from old cleanup and metadata writes.
Version two adds that token to existing indexes.
The native failure tests and the local Worker persistence and failure fixture pass on macOS. [#2196](https://github.com/ewe-studios/ewe_platform/issues/2196)

## Master index migration proof

The unmodified master revision `c090346bc` passes the Worker persistence fixture with Wrangler 4.170.0.
The fixture checks the fresh, composite, and scoped layouts, object addresses, and credential state after restart.
GitHub closed [#1005](https://github.com/ewe-studios/ewe_platform/issues/1005).

## Shell execution context

Tool dispatch now supplies the execution context to each implementation.
The shell reads the timer and process runner from that context.
At the deadline, the runner stops the selected process tree and collects the exit status.
macOS and Linux each pass 343 agentic tests and 154 tool tests. The isolated deterministic suite passes four tests. The updated native runner passes all 10 focused Apple Silicon Bash tests. The [first Windows run](https://github.com/ewe-studios/ewe_platform/actions/runs/49183702867) passes 10 of 11 tests. PowerShell starts after the deadline in the remaining test. The test now observes both running children before it permits the deadline to end. All 10 focused Apple Silicon tests pass again. Windows Server 2025 passes all 11 focused Bash tests. [Windows rerun](https://github.com/ewe-studios/ewe_platform/actions/runs/49186095056) [#191](https://github.com/ewe-studios/ewe_platform/issues/191)

_Renamed from spec 65 to spec 83 on 2026-11-14, after specs 80 and 81 became its prerequisites._

_Last updated: 2026-12-12 (the fetch transport moved to spec 85; the container control and the
deployment stay in spec 77; feature 06 takes spec 77's `CloudflarePlatform` wrapper, and
`foundation_context` gets no change). Read this
first, then `LEARNINGS.md` (the handoff guide at the top) before touching code._

## Status before the original integration

| Feature | State | Where |
|---|---|---|
| 00 — WASM and Workers readiness | 🔧 6/7 (T7 needs Cloudflare credentials) | PR #124 (merged) |
| 01 — agent RPC model server | ✅ 10/10 + GGUF, landed as #126 | `bfff3326d` on master |
| 02 — WASM lazy streaming | ✅ 5/5 | PR #124 (merged) |
| 03 — agent RPC core | ✅ 4/4 | branch `spec83/f03-agent-rpc-core` |
| 04 — native host and DST | 🔎 T17 and T18 done; pull request #909 open. The DST harness uses a scripted registry until #908 part (b) lands | `c9e6f1c85` |
| 05 — Worker host and web client | 🔎 T20, T21, T22 and T26 done; pull request #990 | `973562c5d` |
| 06 — Cloudflare host | 🔎 Local native transport and registrar TCP receipt verified. Workers AI passed over both protocols. Public remote routing and the second listener remain open. | [Acceptance receipts](#feature-06-acceptance-receipts) |
| 07 — pluggable agent RPC landing | ✅ landed (#126 on master); T0 complete | — |
| 08 — key protection at rest | 🔎 K1 to K6 done, the `keys` commands wired; pull request #993 | `b5cddb07b` |

## Feature 04 progress (2026-11-27)

Task T17 is done on branch `spec83/f04-native-host-and-dst`: the native host modules
(`host/native/{mod,config,security,listener,catalog,client}.rs`), two mTLS listeners, the
operator keys with no key generation, and the tests `native_{config,e2e,revocation,shutdown}_tests.rs`.
`foundation_http` `ServerConfig` derives `Clone`.

Task T18 is complete: `foundation_core` `valtron::sim`, `foundation_connectrpc`
`MemNetwork`/`MemTransport`, `foundation_db` `FaultyDocumentStore`, and the new package
`foundation_ai_agentrpc_dst` with `ScriptedCatalog`, `TestWorld` and the 32-seed determinism
test. The crate `foundation_ai_agentrpc` gains a `multi` feature, in `default`, so the harness
gets the single-threaded engine.

Issues #903 to #907 are closed by the change. #908 is split: part (a), the native build
without `multi`, is fixed; part (b), the `TestWorld` on the real registry, waits on a
cooperative event stream in `foundation_ai` (`agentic/turn.rs`), and the harness uses a
scripted registry until then. The determinism guarantee holds; the registry code is not
under test.

## One combined pull request (2026-11-27)

Features 04, 05, 06 and 08 are in pull request #1009 together with spec 77. The earlier
separate pull requests are closed. The branch is `integration/spec77-spec83`.

## Merged (2026-11-27)

Pull request #1009 merged into `master` as `348620340`; it carries features 04, 05, 06 and 08.
The full `packages=all` run on that head is the proof for the Worker, container and native
paths.

## Branches and PRs

- **#124** (`worktree-65-agent-rpc-serving-system`) merged: feature 02 (old 06), feature 00
  T1 to T6, and spec 68.
- **#126** (`65-f01-agent-rpc`) merged: feature 01 and the master merge of 2026-11-13. The
  branch content equals master except `Cargo.lock`; feature 07 T0 is therefore complete.
- Landed on master: #123 (release-PR job on a branch), #127 (releases on stable; Cranelift only
  via mise), #128 (llama.cpp CUDA links NCCL), and #130 to #132 (valtron async-first, async
  foundation_db stores, foundation_ai on the async store traits).

## History that moved out of this spec

The 2026-11-14 split moved features and their history:

| Old feature | New spec | History |
|---|---|---|
| 02 manifest installer | spec 79 | `../79-manifest-installer/progress.md` |
| 03 proxy registration | spec 82 feature 00 | `../82-proxy-registration-and-registrar/progress.md` |
| 04 registrar sidecar | spec 82 feature 01 | same file |
| 08 env and side effects | spec 84 (`Env`, `IdSource`), spec 80 (transport and migrations) | `../84-context-injection/progress.md`; `../80-platform-prerequisites/progress.md` |
| 09 transport prerequisites | spec 80 feature 00 | `../80-platform-prerequisites/progress.md` |
| 10 migration groups | spec 80 feature 01 | same file |
| 11 foundation auth | spec 81 feature 00 | `../81-foundation-auth/progress.md` |

The design files moved with their features. Spec 78 owns the manifest contract.

The same pass fixed stale references that the renumber left: feature 06 now names feature 05
for the Worker host, feature 05 names feature 06 for Cloudflare deployment, and feature 01
names spec 82 feature 00 for the registrar.

## The Cloudflare merge (2026-11-14)

Feature 06 and spec 77 said opposite things about Cloudflare deployment and about the
container surface. Feature 06 put deployment in `foundation_deployment_cloudflare` and added
a `ContainersDeploy` surface. Spec 77 feature 08 deployed by hand with `npx wrangler` and
kept its container API private to the Durable Object. The owner merged both into spec 77
(spec 77 decision D15).

| Item | Before | Now |
|---|---|---|
| Cloudflare deployment | Feature 06 here | Spec 77 feature 08: `CloudflareDeployer`, `DeploymentPlan`, `FoundationCloudflareDeployer` (primary), `WranglerCloudflareDeployer` (fallback) |
| Container control | Feature 06 here (`ContainersDeploy`) | Spec 77 feature 00 section 6.13 and feature 07 section 6.4.1: `ContainerControl`, `ContainerHandle`, `DoContainerOps`, `DoContainerClient` |
| Feature 06 T3 | Add a Sandboxes/Containers surface here | Moved to spec 77 feature 08 |
| Feature 06 name | "Cloudflare Deployment" | "Cloudflare Host" |
| Feature 06 tasks | 6 | 3 (T4, T5, T6) |
| Feature 06 files in `foundation_deployment_cloudflare` | `src/`, `tests/containers_tests.rs` | None. The crate is used, not changed. |

Feature 06 keeps its agent-rpc work: the thin wasm orchestrator on Workers (built on feature
05 T21), the F24 fetch transport for a remote native server (built on feature 05 T19), the
agent-rpc `DeploymentPlan`, and the native server in a Cloudflare container.

Its `depends_on` now includes spec 77.

## Feature 01 — agent RPC model server

| Task | Status | Commit |
|---|---|---|
| T1 — shareability spike (candle: shared weights, per-generation KV) | ✅ | `5ab440281` |
| T2 — crate scaffold, `AgentRpcError` ↔ wire codes | ✅ | `82141d432` |
| T3 — `ModelHandle` (load once, `Arc`) | ✅ | `9f126086c` |
| T4 — `InstanceRegistry` | ✅ | `5d53b2788` |
| T5 — generated `AgentService` (+ codegen fixes) | ✅ | `319b71153` |
| T6 — unary round-trip over Connect | ✅ | `563a146da` |
| T7 — streaming round-trip, proven unbuffered | ✅ | `c46ee3e4b` |
| T8 — client auth (token → client cert → mTLS) | ✅ | `ca7b4d923` |
| T9 — bootstrap payload (base64url + QR) | ✅ | `db79cfcdd` |
| T10 — Connect / gRPC / gRPC-Web end to end | ✅ | `f734645e3` |
| Docker `buildkit` buffa pin | ✅ | `47af8d9ba` |
| GGUF `ModelSource` + llama.cpp shareability tests | ✅ | `9f10b5011` |
| Signed, expiring bootstrap secret + SQL trusted-client store | ✅ | in #126 |

Tests: `PROTOC=~/.local/share/mise/installs/protoc/36.2/bin/protoc cargo test --profile uat -p
foundation_ai_agentrpc` (candle default), and
`... --no-default-features --features gguf --test gguf_share_tests`.

The signed-secret code moved to spec 81. Feature 03 uses `foundation_auth` for it. The old
feature 01 wiring (enrollment service, listeners) stays here.

## Feature 00 — wasm readiness

| Task | Status |
|---|---|
| T1 — `foundation_ai` wasm-clean (getrandom/ahash removed) | ✅ |
| T2 — dependency-crate wasm audit | ✅ |
| T3 — wasm32 CI compile gate | ✅ |
| T4 — Workers AI provider (SSE without `[DONE]`) | ✅ |
| T5 — examples `cf-agent-loop`, `cf-cloud-provider` | ✅ |
| T6 — both examples green under Miniflare | ✅ |
| T7 — `wrangler deploy` + live smoke test | ⏳ needs a Cloudflare account and `OPENROUTER_API_KEY` |

## Feature 02 — WASM lazy streaming (old 06)

| Task | Status | Commit |
|---|---|---|
| T1 — parking `into_future_stream` bridge + pure-lens rename | ✅ | `59c4ef14d` |
| T2 — `run_future` → `block_on_collect`, single-threaded `FutureIterator` fix | ✅ | `35d27d89f` |
| T3 — lazy wasm `send_sse` + `SseProgress::Failed` | ✅ | `4ce7ad6e5` |
| T4 — `Failed` → `ModelState::Error`, wasm `sleep` no-op | ✅ | `89db93212` |
| T5 — `cf-cloud-provider` streams live under `wrangler dev --local` | ✅ | `0e33260b7`, `f69a727eb` |

## Feature 07 — pluggable agent RPC landing

The old feature 07 held only task T0: merge master into `65-f01-agent-rpc` and adapt to the async
APIs. It is complete; #126 is on master and the branch content equals master except `Cargo.lock`.
The shared design of the pluggable server is `agent-rpc-architecture.md`.

## Feature 03 — agent RPC core

The transport-agnostic core is in `src/core/`. Branch `spec83/f03-agent-rpc-core`.

| Task | Status | What landed |
|---|---|---|
| T13 — new `agent.proto`, selection rules | ✅ | `GetCapabilities`, `RefreshAccess`, model kinds and devices, paging, the `BootstrapPayload` URL form; `ModelRequest::from_wire`, `select`, `InstanceSpec::from_wire`; `core::bootstrap::decode`; the legacy feature-01 host adapted to the new wire fields |
| T14 — model catalog | ✅ | `ModelCatalog`, `ModelCapabilities`, `ModelHandle` with kind and device, `RemoteCatalog`; the load-once `LocalCatalog` stays with T17 |
| T15 — instance registry | ✅ | `InstanceRegistry` trait, `Scope`, `ScopePolicy`, `Caller`, `RegistryConfig`, `TurnLimits`, `LocalInstanceRegistry`, `SessionStores`, `guarded_turn` with the idle timeout |
| T16 — service and enrollment | ✅ | `core::service` handlers over the traits, `GetCapabilities`; `core::enroll` with client keys, CSRs, server proofs and `RefreshAccess` |

The enrollment design assumed client-key primitives that spec 81 did not ship. This
change adds them to `foundation_auth`: `ClientPublicKey` (`secret`), `ClientKeyRecord`,
three `TrustStore` methods (`record_client_key`, `client_key`, `consume_refresh_nonce`)
and the `TrustedClients` wrappers. `foundation_auth` is 0.0.16.

Tests: `model_selection_tests`, `proto_compat_tests`, `model_catalog_tests`,
`registry_contract_tests`, `handler_tests`, `enroll_tests`. The legacy certificate service
keeps its typed refusal of `RefreshAccess`; feature 04 replaces that host.

## Work planned at the original integration

1. **Feature 04 (native host and DST)** is next. It builds `host::native` (including
   `LocalCatalog`) on this core. When it is done, the proof of concept works.
2. **Feature 05 (Worker host and web client)** follows 03.
3. **Feature 06 (Cloudflare)** follows 05. Its old T1 and T2 are replaced by feature 05 T19 and
   T21; T3 to T6 stay here.
4. **Feature 08 (key protection)** is last.
5. **Feature 00 T7** when Cloudflare credentials exist.

## Deliberately not done

- **gRPC over TLS.** There is no h2-over-TLS client; `H2Transport` is h2c only. Tracked in
  `docs/bug-backlog.md`.
- **mTLS through the proxy.** A proxy that ends TLS cannot pass a client certificate. A direct
  connection uses mTLS; through the proxy, the client uses the signed secret. SNI passthrough is
  spec 82 open question 3.
- **Wasm runtime suites in CI.** The owned and bindgen suites run by hand (spec 68).
- **The `foundation_proxy` end-to-end intermittent hang.** Branch `fix/proxy-e2e-hang` exists,
  unfinished. See `LEARNINGS.md`.

## Merge of master into `65-f01-agent-rpc` (2026-11-13)

The merge is resolved and landed. What it taught:

- `foundation_connectrpc::Ctx` is now `RpcCtx { ctx, request }`.
- `foundation_db` uses `QueryStore`, and the async methods lost their `_async` suffix.
- `foundation_http` split `ServerApp` and `Serve` into `native::{app,serve}` and takes
  `&Arc<ShutdownSignal>`.
- `foundation_ai` is async all the way; `AgentSession` methods return `'static` futures.
- The merge left two `[packages.foundation_ai_agentrpc]` tables in `ci/packages.toml`; a second
  table for one key is a TOML error. It is fixed.
- CI denies clippy warnings per package. Twelve warnings were fixed.
- The `gguf` test entry failed twice: first on the `LlamaBackends` constructor rename, then on
  worker starvation (#551). The call deadline is now 120 s.

## 2026-11-14 split

The owner split the spec into five focused specifications and narrowed this one to agent RPC. No
code changed. See `LEARNINGS.md` "Spec split (2026-11-14)" for the reasons and the boundary
rules.

## Documentation corrections (2026-11-15)

No code changed.

- **`SealFuture` (feature 08).** The alias was `Send` on native and `!Send` on wasm, so the
  `KeySealer` signature changed shape per target. It is one `Send` alias on every target now,
  and a wasm sealer wraps its future in `foundation_compact::SendWrapper`.
- **Architecture section 3.2.** `foundation_core` does not own `Env` or `Ctx`; both are in
  `foundation_context`, which now has its own row. `foundation_auth` is no longer called
  target-neutral: `client_auth::cloudflare` is wasm only and `client_auth::mtls` is native only.
- Feature 06 takes `&CloudflarePlatform`. The wrapper carries no HTTP client: a call holds a
  `DynNetClient`, and an RPC call is `H1Transport` over it (spec 77 section 6.0).

Issue #556 records the set across the split specifications. It is closed.

## Windows gguf link (2026-11-24)

`3918d563e` fixes the link of the `gguf` test on `x86_64-pc-windows-msvc` (#772).

- `patches/esaxx-rs` vendors `esaxx-rs` 0.1.10 without its forced static MSVC
  runtime. The upstream note is in `patches/esaxx-rs/UPSTREAM.md`.
- `infrastructure/llama-bindings` no longer forces llama.cpp to the static
  runtime; the `msvc_static_runtime.cmake` fragment is deleted.
- Verified locally: the patched `esaxx-rs` builds on macOS, and
  `cargo check -p infrastructure_llama_bindings` passes. CI run `45340309029`
  passes its `Windows 1/1` shard, so the gguf test links and runs on Windows.
  #772 is closed.

## Review findings (2026-11-27)

The audit reviewed exact master commit `39cd005f1` after merge `348620340`. The merged code does
not prove a full `packages=all` run. The progress note names that run as the intended proof, but
it gives no run identifier or output.

- Feature 04 remains blocked by [#1048](https://github.com/ewe-studios/ewe_platform/issues/1048).
  The DST package still inherits root workspace feature unification on this master commit.
- Pull request [#1049](https://github.com/ewe-studios/ewe_platform/pull/1049) contains the
  workspace isolation fix, but it is not in this master commit.
- Feature 04 still uses a scripted catalog. Issue [#908](https://github.com/ewe-studios/ewe_platform/issues/908)
  tracks the real-registry event-stream gap.
- Feature 00 T7 still needs Cloudflare credentials and a live OpenRouter smoke test.
- Feature 06 tests skip when deployment variables are absent. They do not prove a deployed Worker run.
- Feature 08 key-management code exists, but the history archive remains gzip-only. It does not use
  a key sealer. Issue [#1051](https://github.com/ewe-studios/ewe_platform/issues/1051) records the fix.
  Key-store encryption is a separate storage path and does not encrypt history archives.

## Turn shutdown wake fix (2026-12-01)

Issue #1473 is fixed. `TurnShutdown::register` now takes the waker mutex before it checks
the fired flag, so a fire cannot drain an empty list after the check. The crate gains a
test-only `loom` feature and the `turn_shutdown_loom_tests` model. That model failed on
the old order and passes on the fix. `native_shutdown_tests` gains a register-then-fire
handshake case. The red test is commit `9db70f6bf`; the fix follows it.

## Feature 08 native key checks

- The native restart repair uses the configured key store after migration.
  The Linux process test checks the certificate authority, server public key, and an enrolled client.
  It accepts the old unused token and rejects a spent token and a wrong encryption key.
  [Linux runtime proof](https://github.com/ewe-studios/ewe_platform/actions/runs/47844456122/job/146720745440)
  [Startup issue](https://github.com/ewe-studios/ewe_platform/issues/1585)
- The signing rotation check follows this repair. Verify old and new secrets after restart.
  [Rotation issue](https://github.com/ewe-studios/ewe_platform/issues/1589)

## Closure evidence for pull request #1567

Issue 908 closes the real-registry deterministic simulation work. Issue 1048
closes the workspace isolation defect. Issue 1051 closes history archive sealing.
[Registry issue](https://github.com/ewe-studios/ewe_platform/issues/908)
[Isolation issue](https://github.com/ewe-studios/ewe_platform/issues/1048)
[Archive issue](https://github.com/ewe-studios/ewe_platform/issues/1051)

The native restart test passes with migrated keys on Linux and macOS.
The current deployed Worker needs an end-to-end run.
[Linux restart proof](https://github.com/ewe-studios/ewe_platform/actions/runs/47844456122/job/146720745440)
[macOS restart proof](https://github.com/ewe-studios/ewe_platform/actions/runs/47855482614)

## 2026-12-08 Native signing key rotation

The native host loads the active signing key and the public verification keys from earlier store records.
The [Linux regression](https://github.com/ewe-studios/ewe_platform/actions/runs/47856684006) starts a service, migrates and rotates its key, then restarts the host.
It checks previous and active enrollment and access credentials, key identifiers, expiry, and the operator's explicit key.
The same test fails at previous enrollment when GitHub restores the old host code.
This verifies the fix for [#1589](https://github.com/ewe-studios/ewe_platform/issues/1589).


## Feature 08 evidence review

The native migration and rotation runs cover legacy state, restart, and credential expiry.
The Docker test passed with Vault Transit enabled. The job rejects a skipped test.
The browser test has a recorded local pass.
The Linux redaction tests fail before the repair and pass after it.
The same job passes the key, store, and envelope contracts.
It also runs the Vault Transit test against Docker.
[Key protection job](https://github.com/ewe-studios/ewe_platform/actions/runs/48108496341/job/147626698718)

The remote key client keeps the response status and omits response text from errors.
The fixed test key prints its identifier without printing the bytes.
[Feature 08 evidence](features/08-key-protection-at-rest/feature.md#7-verification-evidence)

## 2026-12-09 Nested workspace check

The simulation manifest declares its authentication dependency directly.
The locked Cargo metadata check passes for the simulation workspace.
Cargo regenerates the same lockfile bytes.
[Crate matrix blocker](https://github.com/ewe-studios/ewe_platform/issues/1717)

## Verify separate Agent RPC owners on one Worker

A local workerd session uses the production authentication and Durable Object registry.
Two fixture owners create the same instance name.
The fixture checks distinct object identifiers and separate prompt histories.
Both deletes succeed and leave no instance index rows.
The required test rejects either missing identity. The credential-free suite stays usable.
[Repeat the fixture](../../../examples/cf-agent-rpc/README.md#verify-two-owners-with-the-same-instance-name) · [Issue #987](https://github.com/ewe-studios/ewe_platform/issues/987)

## Feature 00 T7 hosted examples

The Cloudflare provider example and adjacent agent loop example build for WebAssembly.
The deployed mock and OpenRouter stream checks returned Hypertext Transfer Protocol (HTTP) status 403.
Neither produced a live streamed reply. T7 remains open.

A separate disposable Worker used the exact provider example and a private test gate.
Public and authenticated GET and empty POST calls returned HTTP 403 before the gate response.
The test installed no OpenRouter credential.
Both known working Cloudflare program projects use the same workers.dev namespace.
The disposable Worker declares workers.dev enabled and the provider reports a published version.
The observed response does not identify which ingress or account rule refused the request.
The provider lookup confirms all disposable Workers are absent.

[Open ingress issue #1813](https://github.com/ewe-studios/ewe_platform/issues/1813)

## Feature 06 acceptance receipts

- T4. Both Connect and gRPC-Web passed on the exact `cf-agent-rpc` Worker from `cf08c672`.
  Local Workerd used the Workers AI REST adapter and an isolated model fixture.
  The fixture released its second server-sent event only after the client received the first text event.
  Both calls returned the expected text, one Done event, and a clean terminal status.
  The deployed Worker used the real Workers AI binding and model `@cf/meta/llama-3.3-70b-instruct-fp8-fast`.
  Both authenticated protocols returned nonempty text, one Done event, and a clean terminal status.
  The Worker version was `0a45ad66-6735-4d43-8b7a-b6ad669b9cff`.
  Its module SHA-256 was `d491338648b02a2a70e6a753ef4e4e855836101a8c7994972bbd4e8365443575`.
  Each run destroyed both instances. The deployed Worker, database, and fixture credentials were removed.
  [Run the opt-in check](../../../examples/cf-agent-rpc/README.md#verify-workers-ai-over-connect-and-grpc-web).
- T5. The deployed Spec92 demo used the guest service relay to reach a native model container.
  The exact local Spec83 Workerd test uses the generated agent client and the native model server.
  A direct JavaScript Fetch reads the real server's capabilities.
  Two concurrent remote requests return a typed stream with clean completion and a typed `not_found`, respectively.
  The test uses a deterministic loopback model provider and removes the native host.
  Public remote model selection and same-name isolation with two authenticated owners remain open.
- T7. The exact integration build runs the native registrar as a container supervisor.
  A version 2 manifest starts `ai_agentrpc serve`, and the TCP startup and readiness probes pass.
  `GetCapabilities` returns the declared model on the container's loopback port.
  The registrar exits successfully and the test removes the network-isolated container.
  The current native manifest supports one TCP listener. The earlier dual-listener requirement remains open.

[Spec92 deployed and manifest receipts](../../92-sandbox-and-agent-rpc-closure/progress.md) · [Workerd transport issue #1830](https://github.com/ewe-studios/ewe_platform/issues/1830)

### Feature 00 deployed provider stream

The `cf-cloud-provider` example streams a real OpenRouter reply on the approved Cloudflare account.
The test uses the generated WebAssembly (Wasm) entry point and an authenticated disposable Worker.
It waits for the Workers route and checks the fixture's expected HTTP 401 before it installs any provider secret.
The authenticated stream returns HTTP 200, 16 text frames, 182 characters, and terminal completion.
The first text arrives at 1.880 seconds. Completion arrives at 2.298 seconds.
The test removes the Worker `ewe-t7-router-entry-79005ebb8839`.

The `cf-agent-loop` example returns HTTP 200 and the exact text
`Deployed mock provider ready.` for a nonempty prompt on Cloudflare.
An HTTP service binding connects the example to a disposable mock Worker.
The mock checks the method, account path, and synthetic model credential.
It returns answer fragments followed by the end marker.
The test uses the same patched Wasm module as the local workerd check.

The provider reports HTTP 404 for the deleted Workers
`ewe-t7-router-entry-79005ebb8839`, `ewe-t7-loop-bf07a849b50f`,
and `ewe-t7-mock-bf07a849b50f`. Readback also confirms removal of the
earlier T7 fixture variants. The test removes its caller credential.

The tracked local Miniflare test passes on Linux. It also rejects a prompt
above the request limit before a second model call.

### Feature 06 typed request on a registrar-managed container

The native agent and registrar binaries come from integration source `8fbeb683b`.
The test starts the registrar as process 1 in a fresh AMD64 container with network isolation.
A loopback model fixture supplies the expected model text.
The client sends Connect `GetCapabilities`, `CreateInstance`, and `ChatStream` to the declared TCP port.
It checks the typed text, one Done event, and a successful terminal frame.
Destroy and list prove that no instance remains. The registrar exits with code zero and the test removes the container.

This verifies the native TCP entry with the registrar.
The owner-only Unix socket, hosted container handle, and four-image publication chain remain separate acceptance items.

### Feature 06 local model image chain

A local Linux AMD64 build extends the pinned `ewe-platform-ci` image with three images.
The model image adds llama.cpp and the pinned SmolLM2 model.
The agent image adds the verified model-enabled `ai_agentrpc` executable.
The demonstration image adds the registrar and its service manifests.
Each image preserves the preceding root filesystem layers and adds exactly one layer.
The four image descriptors have 19, 20, 21, and 22 root filesystem layers.

| Image | Local descriptor digest |
| --- | --- |
| Continuous integration base | `sha256:bd8be317652fdca5df0deb7b6d4e1c7768b75a2a220dfd9cf2fbce1c0f27e7f7` |
| Model base | `sha256:1ccc7876a30a6410f63497a78e03fefa9ea730287116a7f4b32f97e1b59457d8` |
| Agent server | `sha256:b53e2e2bf4efc1de0e4df288ff864f68108659395ca50e9b1be87d69f106d198` |
| Demonstration | `sha256:e9e8d27b33ab0a81ea15f40db540609055956c5038f327e56c04fcda0e1391b5` |

The registrar starts the real model service as a child and reports it ready.
The typed Connect stream returns model text, one Done event, and a successful terminal frame.
The client destroys the instance and verifies the empty list.
The registrar exits with code zero, and the test removes its container.
Task T6 still needs a hosted deployment and a typed call through the Spec 77 container handle.
The image publication also remains open.

### Container-local agent listeners

One registrar entry starts one agent process on Dark Tower.
The process listens on its private Unix socket and its container loopback port.
The isolated container publishes no network ports.
The client creates an instance through the socket. The network listener lists and destroys that same instance.
The socket client then receives an empty list. Registrar shutdown removes the socket and exits successfully.
The library regression confirms that the network port closes after shutdown.
The five service-manifest tests and focused strict lint pass on Linux.
[Listener issue](https://github.com/ewe-studios/ewe_platform/issues/1924)

### Four-image Cloudflare verification

The base image supplied the Linux tools. The next image added llama.cpp and the pinned SmolLM2 model.
The third image added the native agent. The final image started the registrar as process 1.
The model file had SHA-256 digest `ed5fa30c487b282ec156c29062f1222e5c20875a944ac98289dbd242e947f747`.

The candidate on Dark Tower returned real model text over authenticated HTTP/2.
The same candidate returned HTTP 505 through the hosted Cloudflare container port.
A private prototype used the existing dual-protocol router with the same bearer authentication.
Locally, each protocol returned 200 for the correct token and 401 for missing and incorrect tokens.

The example's Rust task deployed the prototype image. Cloudflare reported the expected image tag and a healthy placement.
The protected test Worker sent a typed start request. The container handle fetched the agent's capabilities.
The model streamed 16 text events, one completion, and a successful terminal frame.
After the client destroyed the agent instance, the list was empty. Container stop returned 200.
The prototype does not change the released agent. Issue #1938 tracks product support and its regression tests.

The same deployment name also exposed a separate problem. The update reported success with the previous image still active.
Issue #1940 tracks the required image rollout and verification.

The Cloudflare rollout endpoint returned HTTP 201 for a controlled return to the original image.
The rollout completed on the same application. The application reported the expected image and two healthy placements.
A new container request returned the original HTTP 505. Container stop returned 200.
The test removed the temporary Worker, container application, and both registry image tags.
Provider readback confirmed all four removals.

### Stream the model after an image update

The Rust project deployment command updates the existing four-image container application in place.
A provider request confirms the new image and two healthy placements.
The typed container request receives 19 model text events and one completion.
The test destroys the agent, verifies an empty agent list, and stops the container.
This run uses the private authenticated HTTP/1.1 prototype from issue #1938.

### Allow authenticated HTTP/1.1 container ingress

The native host and service manifest now support an explicit HTTP/1.1 option for bearer-authenticated ingress.
The product image returns 401 for missing and wrong credentials on both protocols. A valid credential returns 200.

### Verify native authenticated container ingress

The full product image contains the native agent RPC binary built with GGUF support.
The example manifest enables HTTP/1.1 for the private container listener.
The Docker test sends valid, incorrect, and missing credentials on HTTP/1.1 and HTTP/2.
Only the two requests with a valid credential succeed.

The Rust deployment task publishes the same image to Cloudflare.
A provider query confirms the published image digest and two healthy placements.
The Worker rejects an anonymous request and starts the container for an authenticated request.
The first private capabilities request precedes readiness. A retry reaches the model service.
The typed container request receives 15 real text events and one completion.
The agent is removed, the list is empty, and container stop returns 200.
Provider checks confirm removal of the disposable Worker, container application, and registry image.

### Repair master after the Dependabot merges (2026-12-12)

The tree held `LEARNINGS.md` and `learnings.md`.
The names differ only by case, so they collided on Windows and macOS.
The lowercase file is removed. Its unique entries now live in `LEARNINGS.md` (#1891).
The Windows native trial guide no longer excludes the uppercase file.
A Windows extraction of the repair commit keeps one `LEARNINGS.md` record.
The workspace also disables bindgen's unused `prettyplease` default feature.
The lock had paired bindgen's syn 2 with `prettyplease` 0.3 (syn 3), so bindgen failed to compile.
The Linux check of `infrastructure_llama_bindings` passes on Dark Tower.

## Verify a browser turn against Miniflare

Headless Chromium 158 on macOS runs eight WebAssembly browser tests.
The browser context has WebCrypto and IndexedDB. The earlier seven cases pass.
The new case creates one instance through the real local Worker.
The browser receives the first text before the model fixture releases its second chunk.
The browser receives the full reply and one completion. The client destroys the instance.
The Worker database contains zero instance rows after the test.
[Repeat the browser check](../../../examples/agent-rpc-web/README.md#check-browser-streaming-locally)

The two personal Worker check verifies distinct Access applications and identity denials.
It needs two approved sign-ins and independently provisioned model routes for the hosted run.
[Personal Worker proof](../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-provision-a-personal-cloudflare-worker.md#verify-two-personal-agent-workers)


## December 12 Worker storage modes

Feature 05 now records where each Worker mode keeps instances and revocations.
The thin orchestrator keeps those records in one isolate.
The full host uses the D1 database and Durable Objects for records that must survive a restart.
The existing constructors and the demo guide describe this behavior.
[Issue #1002](https://github.com/ewe-studios/ewe_platform/issues/1002).


## December 12 operator help

The native operator prints usage and returns status zero for `--help` and `-h`.
Apple Silicon ran the command test and verified status two for an unknown command.
[Issue #1643](https://github.com/ewe-studios/ewe_platform/issues/1643).


## December 12 strict operator lint

The Apple Silicon checks pass for the default, minimal, and GGUF profiles.
The personal Worker fixture keeps its pair future on the heap.
The GGUF check uses the pinned llama.cpp sources and the package-only Clippy gate.
[Strict package check](https://github.com/ewe-studios/ewe_platform/issues/1906)

### Personal Worker prerequisites

The configured Wrangler session can deploy Worker scripts to the approved account.
The Access organization request returns HTTP 403 with provider error 10000.
The identity provider list is empty.
This check has no two approved owner sign-ins or separate model route credentials.
The two-owner test remains open. The check creates no personal Worker or Access policy.

[Personal Worker guide](../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-provision-a-personal-cloudflare-worker.md)

### Scoped test reset

The Apple Silicon Miniflare check passes from master revision `60469ec6c` with the scoped reset change.
It creates the same name for two separate signed fixture owners.
The unique-name request still works. Ambiguous and unknown scopes return status 404.
Each explicit owner reset preserves the saved instance. Both owners can then destroy their own instance.
Both index results are empty. The test process removes its local persistence directory.

[#1004](https://github.com/ewe-studios/ewe_platform/issues/1004)

### Worker index and credential persistence

Apple Silicon reproduces the old index on exact master revision `11ac769c1`.
The candidate migrates the composite and scoped indexes and preserves their object addresses.
The second Worker verifies the same index version and destroys the legacy object through the public service.
A new registration with the same name uses the scoped object address.
The exact master Worker also verifies that its D1 client registration and credential revocation survive a restart.
The fixture removes the local storage directory.

[#1005](https://github.com/ewe-studios/ewe_platform/issues/1005) · [#1002](https://github.com/ewe-studios/ewe_platform/issues/1002)

### Native certificate activity and compatibility

The Apple Silicon certificate test uses the current native host from master revision `11ac769c1`.
The first authenticated call records activity. A call at 59 seconds keeps that value. A call at 60 seconds updates it.
Revocation rejects the next call on the same connection. Issue 682 closes.
Seven legacy certificate tests and eleven current enrollment and host tests pass.
The operator guide directs new client-key enrollment and access refresh to the current native host.

[#682](https://github.com/ewe-studios/ewe_platform/issues/682) · [#802](https://github.com/ewe-studios/ewe_platform/issues/802)

### Remote-only key diagnostic fixture

The remote-only Apple Silicon package passes strict Clippy with `multi`.
The native configuration and bootstrap suites pass all eleven tests after the diagnostic fixture correction.
The standalone WebAssembly Worker passes locked offline all-target Clippy.
The hosted Linux runner passed the original unary and streaming sandbox checks at `9aee08fbe`.

[#2175](https://github.com/ewe-studios/ewe_platform/issues/2175)

### Native key service credential selection

The native host resolves the AWS and Google Cloud credential sources.
It also resolves the AWS endpoint override after the explicit endpoint choice.
The backend requires supplied credentials or an explicit metadata source.
Four locked transport fakes and 12 native key-selection tests pass on Apple Silicon.
The tests use fake credentials and send no requests to a live service.

[Issue 1484](https://github.com/ewe-studios/ewe_platform/issues/1484)

### Task 04 accepted creation

The seven named Task 04 issues and the typed secret reference issue are closed.
The broader accepted creation test still needs an independent operation on the Worker.
Master ties preparation to the response stream.
The existing hosted case expects cleanup when the client closes during preparation.

[Task 04 gap](https://github.com/ewe-studios/ewe_platform/issues/2324)

### Accept a Cloudflare sandbox creation

Seven native tests pass on Apple Silicon.
A local Worker continues a launch after the accepted response closes.
Two retries keep the same sandbox identifier and container class.
A separate test confirms that an owner can cancel only the selected incomplete operation.

[Issue #2324](https://github.com/ewe-studios/ewe_platform/issues/2324)

## Feature acceptance on 15 December 2026

The implementation baseline is [master ff0e58a2](https://github.com/ewe-studios/ewe_platform/commit/ff0e58a2bf2517a25d55b1ba5ebed52f6e0ee868).
Each row identifies its proof or remaining acceptance.

| Feature | Evidence and remaining work |
| --- | --- |
| [00 Foundation](features/00-foundation/feature.md) | Complete. The disposable Worker streams a real OpenRouter reply. The adjacent example serves the mock stream. Issue [#1813](https://github.com/ewe-studios/ewe_platform/issues/1813) closes. See the deployed provider receipt above. |
| [01 Agent RPC](features/01-agent-rpc/feature.md) | Complete. The model server, streamed response, and local GGUF model path land in [#126](https://github.com/ewe-studios/ewe_platform/pull/126). |
| [02 WebAssembly asynchronous streaming](features/02-wasm-async-streaming/feature.md) | Complete. The five lazy streaming checks land in [#124](https://github.com/ewe-studios/ewe_platform/pull/124). The deployed example exercises the generated streaming entry point. |
| [03 Agent RPC core](features/03-agent-rpc-core/feature.md) | Complete. The four core tasks provide the service, registry, codecs, and streaming paths. [#1564](https://github.com/ewe-studios/ewe_platform/issues/1564) closes after cancellation verification. |
| [04 Native host and deterministic simulation testing](features/04-native-host-and-dst/feature.md) | Implemented. The native host and real-registry simulation are on master. [#908](https://github.com/ewe-studios/ewe_platform/issues/908), [#802](https://github.com/ewe-studios/ewe_platform/issues/802), [#905](https://github.com/ewe-studios/ewe_platform/issues/905), and [#906](https://github.com/ewe-studios/ewe_platform/issues/906) close. The native compatibility receipt describes the legacy and current clients. |
| [05 Worker host and web client](features/05-worker-host-and-web-client/feature.md) | Implemented. The Miniflare database and Worker, browser turn, and archive checks are recorded. Typed references and Worker persistence fixes are on master in [#2268](https://github.com/ewe-studios/ewe_platform/pull/2268). |
| [06 Cloudflare host](features/06-cloudflare/feature.md) | Hosted Workers AI passes Connect and gRPC-Web. Named preset activation [#1939](https://github.com/ewe-studios/ewe_platform/issues/1939) closes. The private Unix and TCP listeners pass, and [#1924](https://github.com/ewe-studios/ewe_platform/issues/1924) closes. Hosted native model transport passed through the protected Worker. Independent public owner isolation remains open. Agent Specs owns the hosted proof for [#2167](https://github.com/ewe-studios/ewe_platform/issues/2167), [#1784](https://github.com/ewe-studios/ewe_platform/issues/1784), and [#1881](https://github.com/ewe-studios/ewe_platform/issues/1881). Both approved owners must sign in. |
| [07 Pluggable Agent RPC](features/07-pluggable-agent-rpc/feature.md) | Complete. The pluggable landing task is on master through [#126](https://github.com/ewe-studios/ewe_platform/pull/126). |
| [08 Key protection at rest](features/08-key-protection-at-rest/feature.md) | Verified. Native restart and signing rotation pass on Linux and macOS. The current credential source tests cover host selection without live credentials. See the restart and rotation receipts above. |

Task 04 also tracks accepted creation [#2324](https://github.com/ewe-studios/ewe_platform/issues/2324).
The local Worker passes lost acknowledgement, repeat request, and explicit cancellation checks.
Accepted creation, restart recovery [#2327](https://github.com/ewe-studios/ewe_platform/issues/2327), and local ownership checks are integrated in [PR #2361](https://github.com/ewe-studios/ewe_platform/pull/2361).
The Cloudflare worker records 37 local checks and two Kiri container runs for the draft.

### Exact-master Cloudflare acceptance

On Apple Silicon, [master be398a401](https://github.com/ewe-studios/ewe_platform/commit/be398a4017bb831b0d409a16bed06c9ef41f61c3) passes all 10 native accepted-creation tests.
The local Worker bundle from the same revision passes both container class runs in Kiri with Wrangler 4.170.0.
One run adds a List call after the client disconnects. List returns one record for the accepted sandbox in the creating state.
Both retries return that same sandbox.
Explicit cancellation cleans the pending sandbox and preserves the independent sandbox.
A third run checks the caller-owned path. Closing its response during preparation stops its container.
All three passing runs leave zero containers and image tags for their test identifiers.
The proxy removal guard matches run-owned names with and without a Workerd hash.
The earlier Kiri run on Apple Silicon left zero containers and tags.
The updated fixture adds a random suffix for each run. Three Node.js tests pass, including repeated process numbers.
The updated fixture passes the syntax check and the [Kiri rerun](#local-creation-recovery-on-16-december-2026).
[#2329](https://github.com/ewe-studios/ewe_platform/issues/2329)
See [the local user guide](../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-run-a-cloudflare-sandbox.md#check-two-pinned-container-classes).

### Reconcile accepted Cloudflare creation after restart

Three native restart checks replace the old control plane and retain its storage.
The checks cover failure, cancellation after a cleanup retry, and preservation of a ready guest.
The local Worker verifies that reconnecting to a live launch retains the original sandbox identifier.
See the [Task 04 verification](../../../.workbenches/sandbox-agent-closure/tasks/04-agent-lifecycle/task.md#restart-recovery-for-accepted-creation).

### Exact-master simulation for feature 04

On Apple Silicon with macOS 27.2.1, both locked, offline runs pass all four tests.
The isolated simulation workspace uses [master ff0e58a2](https://github.com/ewe-studios/ewe_platform/commit/ff0e58a2bf2517a25d55b1ba5ebed52f6e0ee868).
Each run compares identical traces for two runs of each of 32 fixed seeds.
The suite also checks enrollment, real registry lifecycle and a typed storage failure.

### Exact-master native host and Worker archive checks

Apple Silicon with macOS 27.2.1 runs 22 locked, offline tests on [master ff0e58a2](https://github.com/ewe-studios/ewe_platform/commit/ff0e58a2bf2517a25d55b1ba5ebed52f6e0ee868).
The tests verify native enrollment over mutual Transport Layer Security, access secrets, migration, and revocation.
The manifest test runs one agent on a private Unix socket and TCP.
The archive suite includes nine cases, including preservation on upload failure.

### Legacy and current enrollment check

On Apple Silicon with macOS 27.2.1, seven legacy certificate tests pass.
Seven current enrollment tests also pass, including client-key refresh, replay refusal and certificate requests.
Both locked, offline runs use [master ff0e58a2](https://github.com/ewe-studios/ewe_platform/commit/ff0e58a2bf2517a25d55b1ba5ebed52f6e0ee868).
New client-key refresh uses the current host. The legacy host keeps certificate enrollment.
See [#802](https://github.com/ewe-studios/ewe_platform/issues/802) and the [AgentRPC guide](../../../backends/foundation_ai_agentrpc/README.md).

### Model generation disconnect

A new regression test on Apple Silicon macOS reproduced continued generation after a response disconnect.
The client received one model token and then closed its Hypertext Transfer Protocol version 2 (HTTP/2) stream.
The active model iterator remained live after the five-second test limit.
The change adds an abort check to active generation and an abort wake source for waiting models.
A second regression reproduced an empty result after an immediate reconnect.
The change gives each turn a separate abort signal.
The reconnect test checks that the first model stops before its timer expires and that the second turn completes.
All seven Connect streaming tests and 343 agent loop tests pass on Apple Silicon with macOS 27.2.1.
The agent loop suite includes shell cancellation and priority steering.

Task 07 uses the verified personal control-plane key for both services. Five agent storage tests and the local Worker restart check pass.

[Issue #2501](https://github.com/ewe-studios/ewe_platform/issues/2501)
[Issue #2504](https://github.com/ewe-studios/ewe_platform/issues/2504)

At `786ecc19f`, Dark Tower Linux passes all five native agent storage tests.
The tests check restart and isolation on disk. The hosted two-owner check remains open.

### Optional model turn continuation

The service cancels an unfinished turn on disconnect by default.
An operator can allow an accepted turn to finish in its existing conversation.
The host registers a continuation task before model execution starts.
The response transfers its existing turn stream to this task when the caller disconnects.
The task keeps the original execution limits and instance claim.

On Apple Silicon, nine Connect streaming checks pass.
The following turn reads one complete answer from the first disconnected turn.
The checks cover default cancellation, reconnect, execution timeout, explicit destruction, and native shutdown.
The default native store keeps conversation history in process memory.
The Worker uses its existing Durable Object store and lifetime controls.
The locked WebAssembly Worker check passes on Apple Silicon.
The local Worker proof uses a fixture credential and model response.
The client disconnects after the first text. The next turn reads one complete answer from the original turn.
The client destroys the fixture instance after the check.
The [Worker test guide](../../../backends/foundation_ai_agentrpc/examples/cf-agent-rpc/README.md#verify-model-continuation-after-disconnect) gives the local invocation.

[Model continuation issue #2547](https://github.com/ewe-studios/ewe_platform/issues/2547)
and [session teardown issue #2549](https://github.com/ewe-studios/ewe_platform/issues/2549) track the changes.
[Agent service guide](../../../backends/foundation_ai_agentrpc/README.md#continue-a-model-turn-after-disconnect)

## Personal Agent storage on 16 December 2026

Both [migration checks](../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-provision-a-personal-cloudflare-worker.md#verify-an-agent-session-after-a-restart) pass on Apple Silicon with Wrangler 4.170.0.
The test removes the pair metadata from a disposable current session. The original session survives pairing and restart.
A changed owner at the same object receives status 503. Restoring the owner restores access to the same session.
This test checks the session and the file table. The service has no deployment file command.

## Local creation recovery on 16 December 2026

The [two-class test](../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-run-a-cloudflare-sandbox.md#check-two-pinned-container-classes) passes on macOS with Kiri and Wrangler 4.170.0.
The Worker uses source `f5e4090d2`. The WebAssembly digest is `9328e6e6ebc09946f6b2f7638013d5c078a2a7974b4b1ad459dadfef8fff2095`.
Both classes return the expected replies. The Worker rejects an unknown image and a retry with the wrong class.
The original sandbox identifier survives a lost response, two retries and cancellation of a different request.
All three cleanup tests pass. No containers or image tags remain for run `67574-324be855b323ad56`.

## Native listener checks on 16 December 2026

The host checks its listener configuration before startup. All five strict lint profiles pass on macOS for #2619.
Nine stream tests, five native configuration tests and five terminal response tests pass.

## Hosted personal agent prerequisites on 20 December 2026

Both saved personal registrations authenticate and pass the paired hosted named workload check.
The deployed project plans contain only the sandbox and index Durable Object bindings.
They have no agent runtime binding or separate deterministic model routes.
Keep the two sandbox projects and their bindings intact.

The local agent migration fixture passes on macOS with the current Worker and Wrangler 4.170.0.
It checks session pairing, restart and foreign binding rejection.
[Issue #2737](https://github.com/ewe-studios/ewe_platform/issues/2737) tracks the owner check before agent dispatch.

The positive-only runner checks two personal AgentService Workers and two model Workers on Apple M5 with macOS 27.2.1.
The Workers use Wrangler 4.170.0. The local build starts from `1816157fd` in the closure worktree.
The WebAssembly digest is `9ecc4088a672d157dca03463839b0df2c6f1fa3c218cd18f0d4ac32aec335ae8`.
Both services create the same agent name. Three turns return the exact owner replies and one completion each.
The first model sees its original prompt and answer on the repeat turn. The second model sees only its own prompt.
Both agent lists are empty after teardown. All four local Workers close.

The hosted check uses two disposable agent-enabled projects, two approved owner sign-ins, and two independent model routes.
Keep the binding configurations of the existing sandbox projects intact.

[Personal agent guide](../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-verify-paired-personal-agent-workers.md) · [Named workload proof](../100-sandbox-hosts-and-deployment/progress.md#hosted-publication-check-on-20-december-2026)

### Hosted owner sign-in attempt on 20 December 2026

Both disposable model routes return their expected streams.
The first agent Worker's owner sign-in expires before the client saves a registration.
The second agent Worker stays unprovisioned. The native paired test waits for both verified registrations.
The operator removes all first-run resources. Provider readback confirms that the temporary Worker and model resources are absent.

### Hosted positive agent check on 20 December 2026

Both owner sign-ins complete on retry. The two personal registrations and their separate Access applications pass verification.
The native runner on Apple Silicon macOS creates the same new agent name on both Workers.
The first model returns `first fixture reply` twice. The second model returns `second fixture reply` once.
Each turn sends one completion and a successful final status.
The first model accepts its own prior prompt and reply on the second turn. The second model accepts only its own prompt.
Both destroy calls succeed and both agent lists are empty. The positive check takes 17.74 seconds.
An unauthenticated HEAD request to each disposable public origin returns status 401 with its own Access challenge.
The owner excludes cross-owner sign-ins from the hosted check.
The local synthetic authorization fixture checks rejection before agent dispatch.
Provider readback confirms removal of four Workers, two Access applications, two container applications, six Durable Object namespaces, and two image tags.
The operator removes both temporary registries and both model secret files. The original sandbox projects pass their inventory comparison.
[Local synthetic authorization](../../../infrastructure/sandbox_worker/test/personal-agent-owner.mjs)

## Personal agent owner authorization on 20 December 2026

The Access entry checks the verified owner before it forwards an agent request.
Token-mode callers still use the configured bearer check.
The grant handler keeps its own approved sandbox permissions.

On Apple silicon macOS, the local owner fixture passes with Wrangler 4.170.0 and the locked Worker build.
A synthetic owner reads agent capabilities. A synthetic grantee receives status 401.
Token mode accepts the valid bearer and rejects an invalid bearer.
The committed Access workload fixture also passes.
[Issue #2737](https://github.com/ewe-studios/ewe_platform/issues/2737) records this check.
The [local agent guide](../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-provision-a-personal-cloudflare-worker.md#check-personal-agent-owner-authorization-locally) gives the command.

## Acceptance review on 20 December 2026

The [acceptance ledger](acceptance.md) links all nine feature records to their verification.
The hosted personal agent run verifies two separate owner routes, one agent name, different model replies and cleanup.
The local fixture verifies denial of a synthetic grantee before agent dispatch.
The hosted run verifies requests without credentials return an Access challenge.
The approved hosted check excludes cross-owner sign-ins.
