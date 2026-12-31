# Feature matrix inventory

This document maps the existing crates, features, dependency versions, and test commands in this worktree.
Every path, symbol, version, and command comes directly from the worktree files.

## 1. Root workspace and Continuous Integration (CI) configuration

### Root `Cargo.toml` layout

The root manifest uses Cargo resolver version `3`, Rust edition `2021`, and `rust-version = "1.98"`.
The workspace lint table sets `[workspace.lints.clippy]` `pedantic = { level = "warn" }`.
The workspace defines the `uat` profile with `inherits = "dev"` for Low Level Virtual Machine (LLVM) test and CI builds.

| Section | Relevant entries |
| --- | --- |
| `workspace.members` | `backends/foundation_*`, `backends/cloudflare/*`, `infrastructure/*`, `tests`, `integration/*`, `benches` |
| `workspace.exclude` | `backends/foundation_ai_agentrpc_dst`, `infrastructure/sandbox_worker`, `backends/foundation_ai/examples/cf-agent-loop`, `backends/foundation_ai/examples/cf-cloud-provider`, `backends/node_modules`, `backends/*/node_modules` |
| `patch.crates-io` | `esaxx-rs` (`patches/esaxx-rs`), `gemm-common` (`patches/gemm-common`), `gemm-f16` (`patches/gemm-f16`) |

### Relevant `[workspace.dependencies]` versions

All shared crates follow Root Rule 17 and declare one version in `[workspace.dependencies]`.

| Dependency | Version or source | Default features or workspace features |
| --- | --- | --- |
| `foundation_core` | `0.0.28` (`backends/foundation_core`) | default |
| `foundation_context` | `0.0.6` (`backends/foundation_context`) | default |
| `foundation_compact` | `0.2.7` (`backends/foundation_compact`) | `default-features = false` |
| `foundation_errstacks` | `0.0.4` (`backends/foundation_errstacks`) | default |
| `foundation_macros` | `0.0.28` (`backends/foundation_macros`) | default |
| `foundation_netio` | `0.0.22` (`backends/foundation_netio`) | `default-features = false` |
| `foundation_connectrpc` | `0.0.20` (`backends/foundation_connectrpc`) | `default-features = false` |
| `foundation_connectrpc_auth` | `0.0.3` (`backends/foundation_connectrpc_auth`) | `default-features = false` |
| `foundation_db` | `0.0.15` (`backends/foundation_db`) | `default-features = false` |
| `foundation_nativeapis` | `0.0.19` (`backends/foundation_nativeapis`) | `default-features = false`, `features = ["vfs"]` |
| `foundation_wasm_jsruntime` | `0.0.1` (`backends/foundation_wasm_jsruntime`) | default |
| `wasm-bindgen` | `=0.2.130` | default |
| `wasm-bindgen-test` | `=0.3.80` | default |
| `wasm-bindgen-test-macro` | `=0.3.80` | default |
| `wasm-bindgen-futures` | `=0.4.80` | default |
| `web-sys` | `=0.3.107` | default |
| `js-sys` | `=0.3.107` | default |
| `serde-wasm-bindgen` | `0.6.5` | default |
| `serde` | `1.0.197` | `features = ["derive"]` |
| `serde_json` | `1.0.114` | default |
| `async-trait` | `0.1` | default |
| `thiserror` | `2` | default |
| `derive_more` | `>=2.0` | `features = ["full"]` |
| `concurrent-queue` | `2.5.0` | default |
| `futures-lite` | `2.6` | default |
| `futures-channel` | `0.3` | default |
| `futures-util` | `0.3` | default |
| `tracing` | `0.1` | default |
| `tracing-core` | `0.1` | default |
| `tracing-test` | `0.2` | `features = ["no-env-filter"]` |
| `tracing-subscriber` | `0.3` | `features = ["json"]` |
| `serial_test` | `3.3.1` | default |
| `proptest` | `1.12` | default |
| `tempfile` | `3.27` | default |
| `rustls` | `0.23` | `default-features = false`, `features = ["std", "ring", "tls12"]` |

### `ci/packages.toml` settings for target crates

Defaults set `fmt = "report"`, `build = "enforce"`, `clippy = "enforce"`, `clippy-deny-warnings = true`, `test = "enforce"`, and `wasm = "off"`.
Shard concurrency defaults set `macos-shards = 4`, `windows-shards = 4`, `max-parallel-linux = 8`, `max-parallel-macos = 2`, and `max-parallel-windows = 2`.

| Package or group | `runs` and `clippy-runs` | WebAssembly (WASM) gate | Operating System (OS) notes |
| --- | --- | --- | --- |
| `foundation_ai` | `["testing", "--no-default-features --features testing"]` | `wasm = "enforce"`, `wasm-runs = ["--no-default-features"]` | `clippy-deny-warnings = false` (`#441`), `windows-tests = "none"` (`#526`), `timeout-minutes = 90` |
| `foundation_core` | `separate-features = ["multi", "js-foundation-wasm"]` | `wasm = "enforce"`, 4 `wasm-runs`, `wasm-expect-error` without `std` | `clippy-deny-warnings = true`, `windows-tests = "none"` (`#522`), gate `[gates.durable-valtron]` |
| `foundation_http` | Native full feature string; `clippy-runs` adds `wasm-bindgen-http,wasm-test` | `wasm = "enforce"`, `wasm-runs = ["--no-default-features --features wasm"]` | `clippy-deny-warnings = true`, `windows-runs` omits `ssl-openssl` |
| `foundation_connectrpc` | Default (`rpc_multi`) | `wasm = "enforce"`, `wasm-runs = ["--no-default-features --features rpc"]`, `wasm-deny-warnings = true` | `windows-tests = "none"` (`#531`) |
| `foundation_wasm_jsruntime` | Inherits defaults | `wasm = "off"` | Inherits `clippy-deny-warnings = true` |
| `sandbox_worker` | Group recipe `sandbox-worker` | `wasm = "off"` (wasm32-only workspace) | `fmt/build/clippy = "enforce"`, `test = "off"`, `windows-tests = "none"` |
| `examples` | Group recipe `example-applications` | `wasm = "off"` | Builds `cf-agent-loop`, `cf-cloud-provider`, and other examples; `windows-tests = "none"` |

## 2. `backends/foundation_ai/` inventory

`foundation_ai` version `0.0.11` implements the core Artificial Intelligence (AI) provider, model, router, tool, costing, and agentic layers.
It compiles for both native hosts and `wasm32-unknown-unknown`.

### Cargo features

| Feature | Purpose |
| --- | --- |
| `default` | Enables `llamacpp`, `candle`, and `multi` |
| `llamacpp` | Enables `infrastructure_llama_cpp` and `foundation_deployment_huggingface` |
| `candle` | Enables `candle-core`, `candle-nn`, `candle-transformers`, `tokenizers`, `fastrand`, `minijinja`, and `foundation_deployment_huggingface` |
| `multi` | Enables multi-threaded Valtron execution across dependencies |
| `toolbox` | Enables `crate::toolbox` test and server harness utilities |
| `testing-mock` | Enables `toolbox` and `agentic::testing` without `multi` for Deterministic Simulation Testing (DST) |
| `testing` | Enables `testing-mock` and `multi` |
| `metal`, `vulkan`, `cuda`, `cuda_static`, `android`, `openmp`, `mtmd` | Hardware and platform extensions for `llamacpp` |
| `candle-cuda`, `candle-gpu` | Compute Unified Device Architecture (CUDA) support for Candle |
| `live-model-tests`, `integration_tests`, `external-service-tests` | Gates for downloaded local models and live network Application Programming Interface (API) tests |

### Core traits and types

| Symbol | File | Role and key methods |
| --- | --- | --- |
| `AuthProvider` | `src/types/base_types.rs` | Exposes `fn auth(&self) -> Option<&AuthCredential>` using `foundation_auth::AuthCredential` |
| `ModelProvider` | `src/types/base_types.rs` | Associated types `Config: AuthProvider` and `Model: Model`; methods `create`, `describe`, `get_model`, `get_model_by_spec`, `get_one`, `get_all` |
| `Model` | `src/types/base_types.rs` | `Send + Sync` trait; methods `spec`, `tool_formatter`, `descriptor`, `costing`, `generate`, `generate_async`, `stream` |
| `ModelStreamBox` | `src/types/base_types.rs` | `Box<dyn WakeableStream<D = Messages, P = ModelState, Item = Stream<Messages, ModelState>> + Send>` |
| `ModelState` | `src/types/base_types.rs` | `GeneratingEmbeddings`, `GeneratingTokens(Option<UsageReport>)`, `Finished`, `Error(String)` |
| `RoutableProvider` | `src/types/routable_provider.rs` | Object-safe provider surface (`name`, `provider_id`, `describe`, `serves`, `get_one`, `get_all`, `get_model`) |
| `RoutableProviderBox<P>` | `src/types/routable_provider.rs` | Wraps any `ModelProvider` with `new` or `with_identity` |
| `PreloadedProvider<M>` | `src/types/routable_provider.rs` | Wraps one already-loaded `Model + Clone` |
| `ProviderRouter` | `src/types/routable_provider.rs` | Routes `ModelId` by explicit `RoutingRule`, cached route, `serves()`, or single-provider mode |
| `RouterMix`, `RouterPreset` | `src/harness/router.rs`, `src/harness/agents.rs` | Composes primary, memory, and fallback providers and bridges via `into_agent_builder(ctx)` |
| `CloudPresets` | `src/harness/providers.rs` | Preset constructors for `claude_opus`, `claude_sonnet`, `openai_gpt4`, `openai_gpt4o`, `openai_responses` |
| `AiBinding`, `BindingAiProvider<B>` | `src/backends/workers_ai.rs` | Cloudflare Workers AI binding trait (`async fn run`) and provider wrapper (`multi` or `wasm`) |

### Providers, streaming, tool calling, errors, and costing

- **Backends (`src/backends/`)**: `anthropic_messages_provider.rs` (`AnthropicMessagesProvider`), `openai_provider.rs` (`OpenAIProvider`), `openai_responses_provider.rs` (`ResponsesProvider`), `workers_ai.rs` (`WorkersAiProvider`, `BindingAiProvider`), `llamacpp.rs`, `huggingface_gguf_provider.rs`, `candle.rs`, `huggingface_candle_provider.rs`, and `backend_utils.rs`.
- **Provider catalog (`src/models/providers/`)**: Generated `model_descriptors()` across 13 modules (`amazon_bedrock`, `anthropic`, `azure_openai_responses`, `google_antigravity`, `google_gemini_cli`, `google_vertex`, `kimi_coding`, `openai`, `openai_codex`, `opencode`, `openrouter`, `vercel_ai_gateway`, `xai`).
- **Provider and API identifiers (`src/types/base_types.rs`)**: `ModelProviders` enum (includes `ANTHROPIC`, `OPENAI`, `OPENAIRESPONSES`, `GOOGLE`, `GOOGLEGEMINICLI`, `OPENAICODEX`, `Custom(String)`) and `ModelAPI` enum.
- **Messages and outputs (`src/types/base_types.rs`)**: `Messages` (`User`, `Assistant`, `ToolResult`), `ModelOutput` (`Text`, `Image`, `ThinkingContent`, `ToolCall` with `depends_on` and `execution_hint`, `Embedding`), `StopReason`, `ModelInteraction`, and `ModelParams`.
- **Tool calling (`src/types/base_types.rs`, `src/agentic/tool_impl.rs`)**: `Tool` (`SingleCommand`, `MultiCommands`), `ToolDefinition`, `Args` (JavaScript Object Notation (JSON) Schema plus `foundation_jsonschema::ValidationOptions`), `ToolDeclarations`, `ToolFunctionSpec`, `ToolFormatter`, `TextBasedFormatter`, `ToolChoice`, and `ToolImpl`.
- **Errors (`src/errors/mod.rs`, `src/agentic/errors.rs`)**: `GenerationError`, `ModelErrors`, `ModelProviderErrors`, `FoundationAIErrors`, `ToolCallingError`, `AgenticError`, `GenerationFailure`, `GenKind` (`ContextOverflow`, `RateLimit`, `Provider`, `Network`, `Other`), `AuthError`, `ErrorPolicy`, `AgentAction`, and `CircuitBreaker`.
- **Usage and costing (`src/types/base_types.rs`, `src/costing.rs`)**: `ModelUsageCosting`, `UsageCosting`, `UsageReport`, `CostStatus` (`Estimated`, `Actual`, `Unknown`), `CostAccumulator`, `calculate_cost`, `estimate_tokens`, and `message_cost`.

### `tests/` directory layout

All tests live in `backends/foundation_ai/tests/` rather than inline `#[cfg(test)]` modules.

| Cargo `[[test]]` target | Path | Required features |
| --- | --- | --- |
| `foundation_ai_tests` | `tests/mod.rs` | `llamacpp`, `candle`, `testing` |
| `agentic_tests` | `tests/agentic_tests.rs` | `testing` |
| `provider_tests` | `tests/providers/mod.rs` | `llamacpp` |
| `tool_tests` | `tests/tools/mod.rs` | None |
| `sse_provider_tests` | `tests/providers/sse_turn_coverage_tests.rs` | None |
| `candle_tests` | `tests/candle/mod.rs` | `candle` |
| `gpu_tests` | `tests/gpu/mod.rs` | `candle`, `candle-gpu`, `cuda`, `cuda_static` |
| `model_tests` | `tests/models/mod.rs` | `testing` |
| `memory_tests` | `tests/memory/mod.rs` | None |

Additional top-level test files in `tests/` are `clock_injection_tests.rs`, `durable_session_store_tests.rs`, and `durable_store_scenario_tests.rs`.

## 3. `backends/foundation_core/` Valtron primitives

Valtron exports all stream, task, readiness, context, and macro symbols through `foundation_core::valtron`.

### Primitives and exact import paths

| Primitive | Exact import path | Role |
| --- | --- | --- |
| `EventQueue<T>` | `foundation_core::valtron::EventQueue` | `ConcurrentQueue<T>` wrapper with `ReadinessNotifier`; `unbounded()`, `bounded(n)`, `push`, `force_push`, `pop`, `close`, `readiness()`, `vacancy()`, `closed_readiness()` |
| `QueueReadiness<T>` | `foundation_core::valtron::QueueReadiness` | Implements `EventReadiness`; exposes `push`, `close`, and `is_ready` (`!is_empty() \|\| is_closed()`) |
| `ReadinessNotifier`, `ReadinessWaker` | `foundation_core::valtron::{ReadinessNotifier, ReadinessWaker}` | Per-task readiness registration and targeted wake signaling |
| `WakeableStream`, `WakeResult` | `foundation_core::valtron::{WakeableStream, WakeResult}` | Opt-in readiness trait over `StreamIterator` (`wake`, `wake_send`, `drives_its_producer`, `can_make_progress`, `announce`) |
| `Stream<D, P>`, `StreamSpread<D, P>` | `foundation_core::valtron::{Stream, StreamSpread}` | Stream states (`Init`, `Ignore`, `Delayed`, `Pending(P)`, `Next(D)`, `Wait`, `Spread`) |
| `StreamIterator`, `StreamIteratorExt` | `foundation_core::valtron::{StreamIterator, StreamIteratorExt}` | Sync iterator trait and combinators (`into_ready_future`, `into_collect_future`, `into_future_stream`, `into_next_stream`) |
| `TaskIterator`, `TaskStatus` | `foundation_core::valtron::{TaskIterator, TaskStatus}` | State-machine task trait (`next_status(&mut self, ctx: Ctx)`) and status enum (`Delayed`, `Spawn`, `Depends`, `Ready`, `Pending`, etc.) |
| `execute`, `from_stream`, `from_future` | `foundation_core::valtron::{execute, from_stream, from_future}` | Executor scheduling and async stream/future task adapters |
| `#[valtron_test]` | `foundation_core::valtron::valtron_test` | Test attribute macro (re-exported from `foundation_macros::valtron_test`; note: the crate uses `valtron_test`, not `valtron::test`) |
| `#[valtron]` | `foundation_core::valtron::valtron` | Entry-point macro (`PoolGuard` lifecycle around a function) |
| `Ctx`, `Clock`, `MonotonicClock` | `foundation_core::valtron::{Ctx, Clock, MonotonicClock}` | Re-exported from `foundation_context`; carries `Config`, `Clock`, Random Number Generator (RNG), and typed `Env` |
| `SimulatedClock` | `foundation_core::valtron::SimulatedClock` | Deterministic test clock (`feature = "test-clock"`) |
| `Env`, `EnvError`, `ValtronTimer` | `foundation_core::env::{Env, EnvError, ValtronTimer, host, try_host, system, wasm, simulated, simulated_ctx}` | Injected side-effect bundle stored in `Ctx` (`ctx.get::<Env>()`) |

### WebAssembly (WASM) execution constraint

On `wasm32` targets with `js-wasmbindgen` or `js-foundation-wasm`, `foundation_core::valtron::BLOCKING_BOUNDARY` is `false`.
Callers must never spin on `Stream::Wait` or use `.block()` / `.blocking()` there.
Use `blocking_boundary!` for native-only blocking entry points and use async stream bridges (`into_next_stream`, `into_future_stream`, `into_ready_future`) everywhere else.

## 4. `foundation_http`, `foundation_netio`, and `foundation_connectrpc` APIs for Agent2Agent (A2A)

### HTTP serving vs. outbound HTTP/Server-Sent Events (SSE) client

`foundation_http` (`0.0.20`) owns the server routing and response layer:
- `foundation_http::shared::router::{Router, RouterHandle, Route, WeakRouterHandle}`
- `foundation_http::shared::serve::{ConnectionResult, ServeOutcome}`
- `foundation_http::native::serve::{Serve, Connection}` (non-WASM)
- `foundation_http::wasm::response::WasmResponse` and `foundation_http::wasm::stream::WasmStream` (`wasm` or `wasm-test`)
- Re-exported shared wire types from `foundation_netio::shared::http`: `SimpleMethod`, `SimpleHeaders`, `SimpleHeader`, `SimpleUrl`, `Status`, `SendSafeBody`, `Proto`, `SimpleIncomingRequest`, `SimpleOutgoingResponse`

Outbound Hypertext Transfer Protocol (HTTP) and SSE client calls live in `foundation_netio` (`0.0.22`):
- `foundation_netio::HttpClientBuilder` builds `DynNetClient` (`Arc<dyn NetClient>`, combining `HttpClient + WebSocketConnector`).
- `foundation_netio::shared::client::http_client::HttpClient` provides `send_async`, `send_sse_async` (returns `BoxedSseFutureStream`), `send`, `send_sse` (returns `BoxedSseIterator` implementing `WakeableStream`), and `open_exchange`.
- `foundation_netio::PreparedRequestBuilder` builds `PreparedRequest`.
- `foundation_netio::shared::client::http_client::SseProgress` surfaces `Connecting`, `Reading`, `Reconnecting`, and `Failed(String)` alongside `foundation_netio::event_source::ParseResult`.

### `foundation_connectrpc` (`0.0.20`) client and streaming APIs

| Surface | Exact symbols | Notes for A2A |
| --- | --- | --- |
| Client builder and handle | `Client<Req, Res>`, `ClientConfig`, `ClientOptions`, `ProtocolSelection` | Supports `Connect`, `Grpc`, and `GrpcWeb` (`with_connect`, `with_grpc`, `with_grpc_web`, `with_codec`, `with_header`, `with_timeout`, `with_default_deadline`) |
| Four async Remote Procedure Call (RPC) methods | `Client::unary`, `Client::server_stream`, `Client::client_stream`, `Client::bidi_stream` | Returns `ConnectResult<Response<Res>>`, `ConnectResult<ServerStream<Res>>`, or `ConnectResult<BidiStream<Req, Res>>` |
| Stream facades | `ServerStream<Res>`, `ClientStream<Req, Res>`, `BidiStream<Req, Res>` | Wraps `ClientSender` and `ClientReceiver` frame seams with `futures::Stream` |
| Codecs | `JsonCodec`, `ProtoCodec`, `ProcedureCodecs`, `Codec`, `CodecFor` | `JsonCodec` enables JSON-RPC or JSON-encoded A2A payloads over Connect |
| Transports | `Transport`, `H1Transport`, `WsTransport`, `H2Transport` (native), `H3Transport` (native + `h3`) | `H1Transport` and `WsTransport` compile on native and `wasm32` (`wasm-fetch`) |
| Context and errors | `RpcCtx`, `Spec`, `StreamType`, `CancelSignal`, `ConnectError`, `ConnectResult`, `Code` | Carries deadlines, linked cancellation, and coded errors (`foundation_errstacks`) |

## 5. TypeScript (TS), JavaScript (JS), and WebAssembly (WASM) tooling

### `mise.toml`, `package.json`, and workspace packages

| Tool or package | Version or path | Details |
| --- | --- | --- |
| `node` (`mise.toml`) | `24.21.0` | JavaScript runtime |
| `pnpm` (`mise.toml` / `package.json`) | `10.34.6` / `10.34.5` | Workspace package manager |
| `deno` (`mise.toml`) | `2.9.7` (`aqua:denoland/deno`) | External Deno Command-Line Interface (CLI) for WASM tests |
| `wasm-bindgen` CLI (`mise.toml`) | `0.2.130` (`github:wasm-bindgen/wasm-bindgen`) | Matches `wasm-bindgen = "=0.2.130"` in `Cargo.lock` |
| `wasm-pack`, `binaryen`, `wasmtime` (`mise.toml`) | `0.15.0`, `version_133`, `49.0.2` | WASM build and optimization tools |
| `wrangler` (`mise.toml` / `package.json`) | `4.156.2` (`WRANGLER_VERSION`) / `^4.170.0` | Cloudflare Workers local runtime (`miniflare ^5.20261123.1-beta`) |
| `pnpm-workspace.yaml` | `["backends/foundation_ui_wire/ts"]` | `allowBuilds`: `esbuild`, `sharp`, `workerd` |
| `backends/foundation_ui_wire/ts/package.json` | `foundation-ui-wire-bindings` | Uses `esbuild = "0.28.2"` and `flatbuffers = "25.9.23"`; no `tsconfig.json` |
| `backends/foundation_inspect/js/package.json` | `@ewe-studios/foundation-inspect` | Plain ECMAScript Module (ESM) (`"type": "module"`) |
| `backends/foundation_wasm_jsruntime` | `backends/foundation_wasm_jsruntime/Cargo.toml` | Embeds `runtimes/bundle.js` and browser tools via `include` |

There is no root `tsconfig.json` or `typescript` devDependency in root `package.json` today.
Any new TS package must add its own `tsconfig.json`, `package.json` scripts (`typecheck`, `lint`, `test`, `build`), and register in `pnpm-workspace.yaml` if managed by `pnpm`.

### Existing `wasm-bindgen` and Cloudflare Worker crates

- `infrastructure/sandbox_worker/`: standalone `wasm32` workspace (`cdylib`, `rlib`); depends on `worker = "0.8.7"`, `wasm-bindgen = "0.2"`, `js-sys = "0.3"`, `getrandom = { version = "0.2", features = ["js"] }`, `foundation_core` (`js-wasmbindgen`, `std`), `foundation_http` (`wasm-bindgen-http`), and `foundation_netio` (`wasm-fetch`). Its `wrangler.toml` sets `build.command = "worker-build --release"` and `compatibility_flags = ["enable_request_signal"]`.
- `backends/foundation_ai/examples/cf-agent-loop/` and `cf-cloud-provider/`: standalone `wasm32` example workspaces using `worker = "0.8.3"`, `foundation_ai` (`default-features = false`), `foundation_core` (`js-wasmbindgen`, `std`), and `foundation_netio` (`wasm-fetch`).

## 6. `deno_runtime`, `deno_core`, `deno_crypto`, `aes`, and `wasm-bindgen` in `Cargo.toml` and `Cargo.lock`

| Crate | Presence in `Cargo.toml` / `Cargo.lock` | Findings and compatibility notes |
| --- | --- | --- |
| `deno_core` | `0.414.0` in `Cargo.lock` and `backends/foundation_testbed/Cargo.toml` (`optional = true`) | Used by `foundation_testbed` feature `wasm-embedded-js` with `tokio = "1.54.1"` |
| `deno_*` extensions | `deno_web` (`0.292`), `deno_webidl` (`0.261`), `deno_fetch` (`0.285`), `deno_websocket` (`0.266`), `deno_net` (`0.253`), `deno_permissions` (`0.120`), `deno_error` (`0.7`) | Declared in `backends/foundation_testbed/Cargo.toml` |
| `deno_runtime` | Absent from `Cargo.toml` and `Cargo.lock` | Not yet in workspace |
| `deno_crypto` | Absent from `Cargo.toml` and `Cargo.lock` | Explicitly excluded by `foundation_testbed` |
| `aes` | `0.8.4` and `0.9.4` in `Cargo.lock` (`backends/foundation_keychain` uses `aes = "0.8.4"`) | `backends/foundation_testbed/Cargo.toml` documents that `deno_crypto` pins `aes =0.8.3`, conflicting with `turso`'s `aes ^0.8.4` workspace-wide |
| `wasm-bindgen` | `=0.2.130` in root `Cargo.toml` and `Cargo.lock` | Matches `mise.toml` CLI version `0.2.130` |

### Compatibility choice for `foundation_ai_js_providers`

1. Either compose `deno_core = "0.414"` plus `deno_web`, `deno_fetch`, `deno_net`, `deno_permissions`, `deno_error`, and `foundation_compact` (the proven `foundation_testbed` pattern with zero `deno_crypto` or `aes` patch needed), OR
2. If embedding `deno_runtime` `0.270.0`, test Cargo resolution early and patch `deno_crypto` under root `[patch.crates-io]` if it pulls a conflicting `aes =0.8.3` pin.
3. Keep `deno_core` / `deno_runtime` strictly inside `[target.'cfg(not(target_family = "wasm"))'.dependencies]` so `wasm32` builds never link V8.

## 7. Verification commands across Linux, macOS, and Windows

### Local workbench stack checks and telemetry checks

Run these commands inside the worktree `/Users/darkvoid/Dev/ewe_platform/.worktrees/ai-sdk-and-protocol-providers`:

- **Rust crate check (`10-stack-rust`)**:
  ```bash
  .workbenches/ai-sdk-and-protocol-providers/checks/10-stack-rust/run.sh <crate>
  ```
  It runs:
  1. `cargo fmt -p <crate> --check`
  2. `cargo clippy -p <crate> --profile uat --no-deps -- -D warnings`
  3. `cargo test -p <crate> --profile uat`
  4. `cargo hack check -p <crate> --profile uat --feature-powerset ...`
  5. `cargo hack test -p <crate> --profile uat --feature-powerset ... -- --nocapture`

- **TypeScript or JavaScript package check (`10-stack-typescript`)**:
  ```bash
  PACKAGE_MANAGER=pnpm .workbenches/ai-sdk-and-protocol-providers/checks/10-stack-typescript/run.sh <package-directory>
  ```
  It runs `pnpm run typecheck`, `pnpm run lint`, `pnpm run test`, and `pnpm run build` when present in `package.json`.

- **Telemetry verification (`tracing` instrumentation and no ad-hoc logging)**:
  ```bash
  rg -n "tracing::(info|error|debug|warn|instrument)|#\[.*instrument" <changed-crate-src>
  rg -n "println!|eprintln!|dbg!" <changed-crate-src>
  ```

### Host matrix commands (Dark Tower and local Mac)

Use `foundation_ci` (or `make ci-package`) to match `.github/workflows/check.yaml` and `ci/packages.toml`.

| Host | Role | Exact commands |
| --- | --- | --- |
| **Linux (Dark Tower)** | Default Linux build, lint, test, WASM check | `cargo run --locked --profile uat -p foundation_ci -- run <package> --step fmt`, `--step build`, `--step clippy`, `--step test`, `--step wasm` (or `make ci-package PACKAGE=<package>`) |
| **macOS (local Mac)** | macOS and Apple tests (`macos-26` in CI) | `cargo run --locked --profile uat -p foundation_ci -- run-many --step test --step desktop-headless-test --step desktop-test <package>`; Cargo target links to `/Volumes/MacSSD/worktrees/<name>/target` and `CARGO_HOME=/Volumes/MacSSD/worktrees/<name>/cache` |
| **Windows (Dark Tower)** | Windows tests (`windows-2025` in CI) | `cargo run --locked --profile uat -p foundation_ci -- run-many --step test --step desktop-headless-test --step desktop-test <package>` (with `PYTHONUTF8=1`, `CARGO_NET_GIT_FETCH_WITH_CLI=true`, and Visual Studio (VS) CMake on `PATH`; skips packages with `windows-tests = "none"`) |

### `foundation_ai` specific verification commands

Per `ci/packages.toml` (`[packages.foundation_ai]`):

```bash
# Native full + cloud-only test runs
cargo test --locked --profile uat -p foundation_ai --features testing
cargo test --locked --profile uat -p foundation_ai --no-default-features --features testing

# Native full + cloud-only clippy runs
cargo clippy --locked --profile uat -p foundation_ai --all-targets --features testing
cargo clippy --locked --profile uat -p foundation_ai --all-targets --no-default-features --features testing

# WebAssembly compile gate (cloud + agentic layer without local llamacpp/candle backends)
cargo check --locked --profile uat -p foundation_ai --target wasm32-unknown-unknown --no-default-features
```
