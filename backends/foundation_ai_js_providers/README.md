# `foundation_ai_js_providers`

This crate runs official Artificial Intelligence (AI) vendor JavaScript (JS) Software Development Kit (SDK) packages inside an isolated runtime for `foundation_ai`.
It bridges Rust `ModelProvider`, `Model`, and Valtron `ModelStreamBox` calls into `@anthropic-ai/sdk`, `openai`, and `@google/genai`.
It runs on native hosts through an embedded Deno V8 runtime and on WebAssembly (`wasm32`) edge workers.

## Glossary

| Short form | Full term | Meaning |
| --- | --- | --- |
| A2A | Agent2Agent | Protocol for remote agent discovery and task execution. |
| ACP | Agent Client Protocol | Protocol for local coding harness communication over standard input and output. |
| AI | Artificial Intelligence | Automated model and agent software systems. |
| API | Application Programming Interface | Defined contract between software components. |
| CLI | Command Line Interface | Text program that runs in a terminal. |
| DNS | Domain Name System | Service that translates hostnames into network addresses. |
| ESM | ECMAScript Module | Standard JavaScript module format. |
| HTTP | Hypertext Transfer Protocol | Network protocol for web requests and responses. |
| HTTPS | Hypertext Transfer Protocol Secure | Encrypted HTTP over Transport Layer Security. |
| JS | JavaScript | Scripting language executed by V8 and edge runtimes. |
| JSON | JavaScript Object Notation | Structured text format for data exchange. |
| JSON-RPC | JavaScript Object Notation Remote Procedure Call | Lightweight request, response, and notification protocol encoded as JSON. |
| KiB | Kibibyte | Binary unit equal to 1,024 bytes. |
| MiB | Mebibyte | Binary unit equal to 1,048,576 bytes. |
| ms | Millisecond | Time unit equal to one thousandth of a second. |
| OS | Operating System | System software that manages hardware and processes. |
| SDK | Software Development Kit | Official vendor library for calling a remote service. |
| SSE | Server-Sent Events | Streaming HTTP format for incremental server messages. |
| stdio | Standard Input and Output | Process byte streams used for local subprocess communication. |
| TLS | Transport Layer Security | Cryptographic protocol that secures network connections. |
| TS | TypeScript | Typed superset of JavaScript compiled into `providers.bundle.mjs`. |
| URL | Uniform Resource Locator | Address string for a network resource. |
| `wasm32` | WebAssembly 32-bit target | Portable sandboxed compilation target for browsers and edge workers. |

## Overview and Architecture

`foundation_ai_js_providers` connects Rust callers to official vendor JavaScript libraries without giving adapters ambient host access.
Each provider implements `ModelProvider`, `Model`, and `RoutableProvider` from `foundation_ai`.
Every execution streams incremental `StreamEvent` items through a bounded Valtron queue into `ModelStreamBox`.

```mermaid
flowchart LR
    Caller["Rust Caller (foundation_ai)"] --> Router["ProviderRouter and MultiLayerRouterBuilder"]
    Router --> Preflight["AuthPreflightValidator (Fail-Closed)"]
    Preflight --> Runtime["JsProviderRuntime"]
    Runtime --> Native["NativeDenoBackend (native-deno feature)"]
    Runtime --> Edge["EdgeWorkerBackend (wasm32 and no-default-features)"]
    Native --> Bundle["providers.bundle.mjs (ESM Bundle)"]
    Edge --> Bundle
    Bundle --> Anthropic["@anthropic-ai/sdk"]
    Bundle --> OpenAi["openai"]
    Bundle --> Gemini["@google/genai/web"]
    Native --> Net["GuardedHttpClient (DNS-pinned tokio-rustls)"]
    Edge --> EdgeNet["Edge Fetch Guard (Allowlist and AbortSignal)"]
```

_Architecture of `foundation_ai_js_providers` from `ProviderRouter` through native and edge runtimes to official vendor SDKs._

### Dual Execution Targets

This crate supports two compilation targets from one shared TypeScript (TS) bundle (`js/dist/providers.bundle.mjs`).

1. **Native hosts (`default = ["native-deno"]`)**:
   - `JsProviderRuntime::native` embeds `deno_core` and V8.
   - Each execution starts a fresh isolate with no shared state or globals.
   - `NativeHttpTransport` resolves hostnames once and checks disallowed addresses.
   - It then pins Domain Name System (DNS) results into `tokio-rustls` Transport Layer Security (TLS) sockets.
   - Responses stream incrementally into a Web `ReadableStream` without full-body buffering.
2. **Edge workers and WebAssembly (`--no-default-features`)**:
   - Disabling `native-deno` compiles the runtime-agnostic core for `wasm32-unknown-unknown`.
   - `EdgeWorkerBackend` and `EdgeExecutionBridge` enforce the same permission snapshot, redaction, and queue bounds.
   - Cloudflare Workers execute `js/dist/providers.bundle.mjs` directly inside `workerd`.

```mermaid
sequenceDiagram
    participant App as Rust Caller
    participant RT as JsProviderRuntime
    participant V8 as Fresh V8 Isolate (or Edge Worker)
    participant Net as GuardedHttpClient (DNS-pinned TLS)
    participant Vendor as Official Vendor API

    App->>RT: start_execution(ExecutionRequest)
    RT->>RT: Validate auth, limits, and PermissionSnapshot
    RT->>V8: Start adapter with execution token and WireRequest
    V8->>Net: guardedFetch(url, headers, body)
    Net->>Vendor: HTTPS request to allowlisted host
    Vendor-->>Net: Streaming SSE chunks
    Net-->>V8: ReadableStream pull chunks
    V8-->>RT: emit(text_chunk / tool_call / usage_update / completion)
    RT-->>App: Ordered StreamEvent on JsExecutionStream / ModelStreamBox
```

_Streaming request and response sequence across `JsProviderRuntime`, guarded fetch, and Valtron delivery._

### Security and Isolation Boundary

The runtime enforces fail-closed isolation on every execution:

- **Zero ambient environment access**: Adapters read only keys declared in `PermissionProfile`.
- **Zero filesystem and subprocess access**: The native bootstrap omits `deno_fs`, `deno_process`, `deno_ffi`, `deno_webstorage`, and `deno_crypto`. It also blocks dynamic `eval` and `Function`.
- **Zero CLI credential scraping**: Callers pass explicit `AuthMode` values (`ApiKey`, `BearerToken`, or `CloudCredentials`). The runtime never reads local CLI credential files or OS keychains.
- **Strict host allowlists**: Each official provider permits only its vendor HTTPS host unless a test explicitly opts into one loopback port.
- **Secret redaction**: `SecretRedactor` scrubs sensitive headers, query parameters, and secret values from errors, events, and diagnostic logs.
- **Configurable `ExecutionLimits` and `RuntimeConfig`**: Every timeout, size cap, queue size, and concurrency limit is a struct field, not a hidden constant.

| Configuration field | Struct | Default value |
| --- | --- | --- |
| `total_deadline_ms` | `ExecutionLimits` | `120_000` ms (`max_total_deadline_ms`: `600_000` ms) |
| `idle_chunk_timeout_ms` | `ExecutionLimits` | `30_000` ms (`max_idle_chunk_timeout_ms`: `120_000` ms) |
| `queue_capacity` | `ExecutionLimits` | `64` events (`max_queue_capacity`: `1_024` events) |
| `max_payload_bytes` | `ExecutionLimits` | `4_194_304` bytes (4 MiB) |
| `max_event_bytes` | `ExecutionLimits` | `1_048_576` bytes (1 MiB) |
| `max_diagnostic_bytes` | `ExecutionLimits` | `65_536` bytes (64 KiB) |
| `max_redirect_hops` | `ExecutionLimits` | `5` hops |
| `min_redaction_secret_len` | `ExecutionLimits` | `6` characters |
| `max_v8_heap_bytes` | `RuntimeConfig` | `67_108_864` bytes (64 MiB) |
| `max_concurrent_executions` | `RuntimeConfig` | `64` concurrent executions |

## Providers Reference

### Official JS SDK Providers

| Provider struct | Official package | Default HTTPS host | Allowed `AuthMode` kinds | Catalog models and prefixes |
| --- | --- | --- | --- | --- |
| `AnthropicJsProvider` | `@anthropic-ai/sdk` | `api.anthropic.com` | `ApiKey`, `BearerToken` | `claude-sonnet-4-6`, `claude-opus-4-6`, `claude-sonnet-4-5`, `claude-haiku-4-5` (`claude-`) |
| `OpenAiJsProvider` | `openai` | `api.openai.com` | `ApiKey`, `BearerToken` | `gpt-6.3-astra`, `gpt-4.1`, `gpt-4.1-mini`, `gpt-4o`, `gpt-4o-mini`, `o3-mini` (`gpt-`, `o1`, `o3`, `o4`, `chatgpt-`) |
| `GeminiJsProvider` | `@google/genai/web` | `generativelanguage.googleapis.com` | `ApiKey`, `BearerToken`, `CloudCredentials` | `gemini-4-neon`, `antigravity-preview-09-2026`, `gemini-2.5-pro`, `gemini-2.5-flash`, `gemini-2.0-flash` (`gemini-`, `antigravity-`) |

- **`AnthropicJsProvider`**: Configures through `AnthropicJsConfig` (`api_key`, `bearer_token`, `with_api_version`, `with_base_url`, `with_limits`).
- **`OpenAiJsProvider`**: Configures through `OpenAiJsConfig` (`api_key`, `bearer_token`, `with_base_url`, `with_limits`). It serves `gpt-6.3-astra` and other OpenAI models.
- **`GeminiJsProvider`**: Configures through `GeminiJsConfig` (`api_key`, `bearer_token`, `cloud_credentials`, `with_interaction_environment`, `with_limits`).
  - Standard `gemini-*` models (such as `gemini-4-neon`) stream through `ai.models.generateContentStream`.
  - Antigravity `antigravity-*` models (such as `antigravity-preview-09-2026`) stream through `ai.interactions.create` with `api_version: "v1beta"` and `agent_config: { type: "antigravity" }`.
  - The interaction environment defaults to `{ "type": "remote" }` when you omit `interaction_environment`. Call `GeminiJsConfig::with_interaction_environment(...)` to override it.

### Composition with Native Pure-Rust Protocol Providers

`MultiLayerRouterBuilder` composes official JS SDK providers with two pure-Rust protocol layers from `foundation_ai` inside one `ProviderRouter`:

1. **`AcpProvider` (`ProviderLayer::AcpHarness`)**: Drives local CLI coding harnesses over `stdio` with `AcpAuthMode::HarnessManagedSubscription` or explicit keys.
   - `AcpHarnessKind::Antigravity` runs `agy acp` (for example `acp:antigravity/gemini-4-neon-high`).
   - `AcpHarnessKind::CodexAppServer` runs `codex app-server --listen stdio:// --forced-login-method chatgpt` (for example `acp:codex-app-server/gpt-6.3-astra`).
2. **`A2aProvider` (`ProviderLayer::A2aRemoteAgent`)**: Discovers remote Agent Cards with explicit `A2aAuthMode`. It streams remote tasks over HTTP JSON-RPC SSE or ConnectRPC.

## Helpers and Routing Presets

### `JsRouterPreset` and `MultiLayerRouterBuilder`

`JsRouterPreset` declares which architectural layers must pass preflight validation before `MultiLayerRouterBuilder::build` creates `BuiltMultiLayerRouter`:

| `JsRouterPreset` variant | Label | Required `ProviderLayer` values |
| --- | --- | --- |
| `JsRouterPreset::OfficialCloudSdks` | `official_cloud_sdks` | `JsSdk` |
| `JsRouterPreset::HybridSdkAndHarnesses` | `hybrid_sdk_and_harnesses` | `JsSdk`, `AcpHarness` |
| `JsRouterPreset::FullThreeLayer` | `full_three_layer` | `JsSdk`, `AcpHarness`, `A2aRemoteAgent` |

`MultiLayerRouterBuilder` offers preset constructors (`official_cloud_sdks()`, `hybrid_sdk_and_harnesses()`, `full_three_layer()`) and policy overrides (`with_policy(...)`).
Register providers with `with_anthropic_js_config(...)`, `with_openai_js_config(...)`, `with_gemini_js_config(...)`, `with_acp_provider(...)`, and `with_a2a_provider(...)`.
Configure routing with `with_rule(...)`, `with_primary_model(...)`, `with_memory_model(...)`, and `with_fallback_model(...)`.
Call `preflight_audit()` to inspect verdicts or `build()` to create `BuiltMultiLayerRouter`.
`BuiltMultiLayerRouter` holds `router: ProviderRouter` and `audit: ComplianceAuditReport`. Call `into_router_preset()` to pass it to `AgentSession::builder`.

### `JsPresets` Helper Reference

Every `JsPresets` constructor validates credentials with `AuthPreflightValidator` before it registers any provider.
Runtime-injected constructors accept `Arc<JsProviderRuntime>` and compile on both native hosts and `wasm32`.
Native constructors require the `native-deno` feature and create a `JsProviderRuntime::native` instance internally.

| `JsPresets` method | Target | Primary / fallback / memory models | Return type |
| --- | --- | --- | --- |
| `anthropic(api_key, runtime, ctx)` | Native and `wasm32` | `claude-sonnet-4-5` / memory `claude-haiku-4-5` | `BuiltMultiLayerRouter` |
| `openai(api_key, runtime, ctx)` | Native and `wasm32` | `gpt-6.3-astra` / memory `gpt-4.1-mini` | `BuiltMultiLayerRouter` |
| `gemini(api_key, runtime, ctx)` | Native and `wasm32` | `gemini-4-neon` / memory `gemini-2.5-flash` | `BuiltMultiLayerRouter` |
| `antigravity_sdk(api_key, runtime, ctx)` | Native and `wasm32` | `antigravity-preview-09-2026` / memory `gemini-4-neon` (`120_000` ms idle, `300_000` ms total) | `BuiltMultiLayerRouter` |
| `antigravity_sdk_with_limits(api_key, runtime, limits, ctx)` | Native and `wasm32` | `antigravity-preview-09-2026` / memory `gemini-4-neon` (custom limits) | `BuiltMultiLayerRouter` |
| `chatgpt_and_gemini(openai_key, gemini_key, runtime, ctx)` | Native and `wasm32` | `gpt-6.3-astra` / fallback `gemini-4-neon` / memory `gpt-4.1-mini` | `BuiltMultiLayerRouter` |
| `hybrid_antigravity_and_sdks(openai_key, gemini_key, runtime, ctx)` | Native and `wasm32` | `acp:antigravity/gemini-4-neon-high` / fallbacks `gpt-6.3-astra`, `gemini-4-neon` | `BuiltMultiLayerRouter` |
| `antigravity_acp(ctx)` | Native ACP | `acp:antigravity/gemini-4-neon-high` | `BuiltProtocolRouter` |
| `codex_acp(ctx)` | Native ACP | `acp:codex-app-server/gpt-6.3-astra` | `BuiltProtocolRouter` |
| `antigravity_and_codex_acp(ctx)` | Native ACP | `acp:antigravity/gemini-4-neon-high` / fallback `acp:codex-app-server/gpt-6.3-astra` | `BuiltProtocolRouter` |
| `anthropic_native(api_key, ctx)` | Native (`native-deno`) | Same as `anthropic` with default native runtime | `BuiltMultiLayerRouter` |
| `openai_native(api_key, ctx)` | Native (`native-deno`) | Same as `openai` with default native runtime | `BuiltMultiLayerRouter` |
| `gemini_native(api_key, ctx)` | Native (`native-deno`) | Same as `gemini` with default native runtime | `BuiltMultiLayerRouter` |
| `antigravity_sdk_native(api_key, ctx)` | Native (`native-deno`) | Same as `antigravity_sdk` with native runtime limits | `BuiltMultiLayerRouter` |
| `antigravity_sdk_native_with_limits(api_key, limits, ctx)` | Native (`native-deno`) | Same as `antigravity_sdk_with_limits` with native runtime | `BuiltMultiLayerRouter` |
| `chatgpt_and_gemini_native(openai_key, gemini_key, ctx)` | Native (`native-deno`) | Same as `chatgpt_and_gemini` with shared native runtime | `BuiltMultiLayerRouter` |
| `hybrid_antigravity_and_sdks_native(openai_key, gemini_key, ctx)` | Native (`native-deno`) | Same as `hybrid_antigravity_and_sdks` with shared native runtime | `BuiltMultiLayerRouter` |

To share one native runtime with custom `ExecutionLimits`, create `JsProviderRuntime::native` with `RuntimeConfig::default().with_default_limits(limits)`.
Pass that `Arc<JsProviderRuntime>` into any runtime-injected `JsPresets` constructor.

### `AuthPreflightValidator` and Compliance Auditing

`MultiLayerRouterBuilder` converts each JS SDK `AuthMode` into a non-secret `ComplianceAuthDescriptor` through `descriptor_from_js_auth`.
`AuthPreflightValidator` inspects every descriptor against `CompliancePolicy` before creating any provider:

- Rejects missing authentication, empty secrets, and layer mismatches.
- Rejects forbidden credential origin markers such as `.claude`, `.codex`, `.gemini`, `keychain`, `credentials.json`, and `oauth_creds.json`.
- Also rejects `auth.json`, `security find-generic-password`, `cli_token_extract`, `secret-tool`, `kwallet`, and `credential-manager`.
- Sets `audit.zero_cli_token_extraction_verified` to `true` on `ComplianceAuditReport` (`Zero CLI token extraction verified: true` in CLI output).
- Omits all secret bytes from errors and audit verdicts.

## How to Use with `foundation_ai`

### Single Provider with `JsPresets`

Use a native preset to build a verified `foundation_ai::ProviderRouter` in one call.

```rust
use foundation_ai::types::{Messages, ModelId, ModelInteraction, ToolDeclarations};
use foundation_ai_js_providers::JsPresets;
use foundation_context::Ctx;

async fn ask_openai(openai_api_key: String) -> Result<Vec<Messages>, Box<dyn std::error::Error>> {
    let ctx = Ctx::host();
    let built = JsPresets::openai_native(openai_api_key, ctx)?;
    assert!(built.audit.zero_cli_token_extraction_verified);

    let model = built.router.get_model(&ModelId::from("gpt-6.3-astra"))?;
    let interaction = ModelInteraction {
        system_prompt: Some("Reply in one short sentence.".to_string()),
        soul: None,
        tools_shed: ToolDeclarations::default(),
        messages: vec![Messages::user("Say hello.")],
        chat_template: None,
        tool_choice: None,
    };
    Ok(model.generate_async(interaction, None).await?)
}
```

### Multi-Layer Routing (`JS SDK` + `ACP` + `A2A`) with Valtron Streaming

Combine all three provider layers inside one `ProviderRouter` and consume incremental chunks from Valtron `ModelStreamBox`.

```rust
use std::future::poll_fn;
use std::sync::Arc;
use std::task::Poll;

use foundation_ai::backends::a2a::{A2aAuthMode, A2aConfig, A2aProvider};
use foundation_ai::backends::acp::{AcpAuthMode, AcpConfig, AcpHarnessKind, AcpProvider};
use foundation_ai::types::{
    Messages, ModelId, ModelInteraction, ModelOutput, ModelState, ToolDeclarations,
};
use foundation_ai_js_providers::{
    AnthropicJsConfig, GeminiJsConfig, JsProviderRuntime, MultiLayerRouterBuilder, OpenAiJsConfig,
    RuntimeConfig,
};
use foundation_context::Ctx;
use foundation_core::valtron::Stream;

async fn stream_multi_layer(
    anthropic_key: String,
    openai_key: String,
    gemini_key: String,
    a2a_token: String,
) -> Result<String, Box<dyn std::error::Error>> {
    let ctx = Ctx::host();
    let runtime = Arc::new(JsProviderRuntime::native(RuntimeConfig::default(), ctx.clone())?);

    let acp = AcpProvider::new(
        AcpConfig::new(AcpHarnessKind::Antigravity)
            .with_auth_mode(AcpAuthMode::HarnessManagedSubscription),
        ctx.clone(),
    );
    let a2a = A2aProvider::new(
        A2aConfig::new("https://agent.example.com")
            .with_auth_mode(A2aAuthMode::bearer_token(a2a_token)),
        ctx.clone(),
    );

    let built = MultiLayerRouterBuilder::full_three_layer()
        .with_anthropic_js_config(Arc::clone(&runtime), ctx.clone(), AnthropicJsConfig::api_key(anthropic_key))
        .with_openai_js_config(Arc::clone(&runtime), ctx.clone(), OpenAiJsConfig::api_key(openai_key))
        .with_gemini_js_config(runtime, ctx.clone(), GeminiJsConfig::api_key(gemini_key))
        .with_acp_provider(acp)
        .with_a2a_provider(a2a)
        .build()?;

    let model = built.router.get_model(&ModelId::from("gemini-4-neon"))?;
    let mut stream = model.stream(
        ModelInteraction {
            system_prompt: Some("Be concise.".to_string()),
            soul: None,
            tools_shed: ToolDeclarations::default(),
            messages: vec![Messages::user("Explain Valtron in one sentence.")],
            chat_template: None,
            tool_choice: None,
        },
        None,
    )?;

    let mut reply = String::new();
    loop {
        let item = poll_fn(|cx| match stream.next() {
            Some(Stream::Wait) => {
                let waker = cx.waker().clone();
                let _ = stream.wake_send(Box::new(move || waker.wake()));
                match stream.next() {
                    Some(Stream::Wait) => Poll::Pending,
                    other => Poll::Ready(other),
                }
            }
            other => Poll::Ready(other),
        })
        .await;

        match item {
            Some(Stream::Next(Messages::Assistant {
                content: ModelOutput::Text(chunk),
                ..
            })) => reply.push_str(&chunk.content),
            Some(Stream::Pending(ModelState::Finished)) | None => break,
            Some(Stream::Pending(ModelState::Error(err))) => return Err(err.into()),
            Some(_) => {}
        }
    }
    Ok(reply)
}
```

### Custom `ExecutionLimits` and Antigravity Remote Interactions

Set extended timeouts and an explicit interaction environment when calling `antigravity-preview-09-2026`.

```rust
use std::sync::Arc;

use foundation_ai_js_providers::{
    ExecutionLimits, GeminiJsConfig, JsProviderRuntime, MultiLayerRouterBuilder, RuntimeConfig,
};
use foundation_context::Ctx;

fn build_antigravity_router(
    gemini_api_key: String,
    ctx: Ctx,
) -> Result<foundation_ai_js_providers::BuiltMultiLayerRouter, Box<dyn std::error::Error>> {
    let limits = ExecutionLimits::default()
        .with_max_total_deadline_ms(600_000)
        .with_max_idle_chunk_timeout_ms(120_000)
        .with_total_deadline_ms(300_000)
        .with_idle_chunk_timeout_ms(120_000);

    let runtime = Arc::new(JsProviderRuntime::native(
        RuntimeConfig::default().with_default_limits(limits.clone()),
        ctx.clone(),
    )?);

    let config = GeminiJsConfig::api_key(gemini_api_key)
        .with_limits(limits)
        .with_interaction_environment("remote");

    Ok(MultiLayerRouterBuilder::official_cloud_sdks()
        .with_gemini_js_config(runtime, ctx, config)
        .with_primary_model("antigravity-preview-09-2026")
        .with_memory_model("gemini-4-neon")
        .build()?)
}
```

### `wasm32` and Cloudflare Workers Usage

Disable the default `native-deno` feature in `Cargo.toml` when targeting `wasm32-unknown-unknown`.

```toml
[dependencies]
foundation_ai_js_providers = { path = "../foundation_ai_js_providers", default-features = false }
```

On edge targets, pass `EdgeWorkerBackend` into `JsProviderRuntime::new(config, backend, ctx)` and call `generate_async()` or `stream()`.
Synchronous `generate()` fails on `wasm32` because single-threaded WebAssembly runtimes must park asynchronously.
See [examples/cloudflare_worker/README.md](examples/cloudflare_worker/README.md) for a Cloudflare Worker serving `/health` and `/v1/stream` with Cloudflare Access checks.
Read the [Cloudflare deployment guide](../foundation_sandbox/docs/guides/cloudflare/how-to-deploy-ai-js-providers-cloudflare.md) for live deployment steps.

## Examples, Development, and Testing

### Live Example (`chatgpt_and_gemini_live`)

Run `chatgpt_and_gemini_live` in `--mode live`, `--mode acp`, or `--mode hybrid`.
Omit `--prompt` to start an interactive multi-turn chat loop.

1. Run live OpenAI and Gemini JS SDKs:

```sh
OPENAI_API_KEY=... GEMINI_API_KEY=... cargo run -p foundation_ai_js_providers \
  --example chatgpt_and_gemini_live -- \
  --mode live --provider both --idle-timeout-ms 120000 --total-timeout-ms 300000 \
  --prompt "Explain Valtron in two sentences."
```

2. Run the Antigravity Interactions API over `@google/genai`:

```sh
GEMINI_API_KEY=... cargo run -p foundation_ai_js_providers \
  --example chatgpt_and_gemini_live -- \
  --mode live --provider antigravity-sdk --idle-timeout-ms 120000 --total-timeout-ms 300000 \
  --prompt "Explain Valtron in two sentences."
```

3. Run local ACP CLI harnesses (`antigravity`, `codex-app-server`, `both`, `gemini`, `claude`, `codex`, or `custom`):

```sh
cargo run -p foundation_ai_js_providers \
  --example chatgpt_and_gemini_live -- \
  --mode acp --acp-harness both \
  --prompt "Reply in one short sentence."
```

4. Run hybrid mode combining cloud JS SDKs and local Antigravity ACP in one router:

```sh
OPENAI_API_KEY=... GEMINI_API_KEY=... cargo run -p foundation_ai_js_providers \
  --example chatgpt_and_gemini_live -- \
  --mode hybrid --provider both --acp-harness antigravity \
  --prompt "Explain Valtron in two sentences."
```

### Rebuild the JS Bundle and Run Edge Tests

Run these commands from `backends/foundation_ai_js_providers/js` to type-check, bundle, and test `providers.bundle.mjs` in local `workerd`:

```sh
cd backends/foundation_ai_js_providers/js
npm run typecheck
npm run build
npm run test:miniflare
```

Run the Cloudflare Worker route and Access tests from the repository root:

```sh
node backends/foundation_ai_js_providers/examples/cloudflare_worker/test/worker.test.mjs
```

### Rust Native and `wasm32` Checks

Run the native test suite and verify WebAssembly compilation from the repository root:

```sh
cargo test -p foundation_ai_js_providers
cargo check -p foundation_ai_js_providers --no-default-features --target wasm32-unknown-unknown
```

## Related Documentation

- [Cloudflare Worker example README](examples/cloudflare_worker/README.md)
- [How to deploy AI JS providers to Cloudflare](../foundation_sandbox/docs/guides/cloudflare/how-to-deploy-ai-js-providers-cloudflare.md)
