# Plan for 02-official-js-sdk-providers

## Scope

This plan specifies the official Anthropic, OpenAI, and Google Gemini JavaScript (JS) Software Development Kit (SDK) providers for Story 02 (`02-official-js-sdk-providers`) in [the official SDK feature](../../../features/02-official-js-sdk-providers.md).

- **Affected systems**: `backends/foundation_ai_js_providers/Cargo.toml`, `src/native_deno.rs`, `src/providers/`, `src/lib.rs`, `js/`, and `tests/sdk_*.rs`.
- **Shared TypeScript (TS) SDK package**: One host-agnostic package under `backends/foundation_ai_js_providers/js/` wrapping `@anthropic-ai/sdk`, `openai`, and `@google/genai/web` into `dist/providers.bundle.mjs`.
- **Native host**: Upgrades `src/native_deno.rs` with `tokio-rustls` + `webpki-roots` Transport Layer Security (TLS), incremental HTTP/1.1 streaming `ReadableStream` ops, and `.mjs` module execution.
- **Edge worker host**: Runs the same `dist/providers.bundle.mjs` inside Cloudflare `workerd` (`miniflare`) and executes parity acceptance scenarios over `EdgeWorkerBackend`.
- **Out of scope**: Changes to `backends/foundation_ai/`, Story 01 locked specifications, Command Line Interface (CLI) harnesses, and Agent2Agent (A2A) clients.

## Outcomes

The owner explicitly approved all remaining stories with quote `"just finish them all, dont wait for my approval, its all approved"`.

| Agreed outcome | Feature law | Scenarios covered | Observable result |
| --- | --- | --- | --- |
| Stream text, tool calls, usage, and completion via official vendor SDKs | Law L1 | Scenarios 1, 2, 4, 5, 7, 8 | All three official SDKs emit ordered text chunks, parsed tool calls, token usage, and completion |
| Map authentication and rate limit vendor errors consistently | Law L2 | Scenarios 3, 6, 9 | 401/403 map to `Authentication`; 429 maps to `RateLimit` with positive whole-millisecond `retry_after_ms` |
| Enforce strict per-provider host isolation | Law L3 | Scenario 10 | Cross-provider host calls fail with `PermissionDenial` before socket connection |
| Redact explicit secrets from provider failures and logs | Law L4 | Scenario 11 | Error messages and diagnostic logs never leak raw or encoded secrets |
| Maintain native host and edge worker parity | Law L5 | Scenario 12 | Native V8 and edge worker deliver matching event sequences and error categories |

## Models and database

All wire payloads, provider configurations, models, and error mappings follow [the Story 02 data models](../../data-models/02-official-js-sdk-providers.md).
Story 02 requires no database because all state lives per execution in memory.

## Approved research

All architectural decisions follow [the Story 02 architecture note](../../../research/01-sdk-architecture.md).

- **Official SDK versions**: `@anthropic-ai/sdk` `1.25.0`, `openai` `7.82.1`, and `@google/genai` `3.12.0` (`@google/genai/web`).
- **Single bundle**: `esbuild` bundles `js/src/index.ts` into `js/dist/providers.bundle.mjs` with zero Node.js built-ins.
- **Native TLS**: `tokio-rustls` `0.26` and `webpki-roots` `1` reuse existing `Cargo.lock` versions with zero duplicate crates.

## Design

```mermaid
flowchart LR
    ROUTER["foundation_ai::ProviderRouter"] --> PROV["AnthropicJsProvider / OpenAiJsProvider / GeminiJsProvider"]
    PROV --> MODEL["OfficialJsModel::stream"]
    MODEL --> WIRE["WireRequest JSON + Explicit AuthMode"]
    WIRE --> RT["JsProviderRuntime"]
    RT -->|"Native"| V8["NativeDenoBackend: V8 + Streaming Fetch + TLS"]
    RT -->|"Edge"| EDGE["EdgeWorkerBackend / Cloudflare workerd"]
    V8 --> BUNDLE["dist/providers.bundle.mjs (@anthropic-ai/sdk, openai, @google/genai)"]
    EDGE --> BUNDLE
    BUNDLE --> STREAM["JsExecutionStream -> ModelStreamBox"]
```

*`ProviderRouter` resolves an official JS provider model, serializes `WireRequest`, runs `dist/providers.bundle.mjs` in native V8 or an edge worker over guarded streaming fetch, and yields `ModelStreamBox`.*

### Module layout

| File path | Responsibility |
| --- | --- |
| `backends/foundation_ai_js_providers/js/src/protocol.ts` | Shared wire contract, `Retry-After` parser, tracked fetch wrapper, and structured SDK error mapper |
| `backends/foundation_ai_js_providers/js/src/anthropic.ts` | Real `@anthropic-ai/sdk` streaming adapter |
| `backends/foundation_ai_js_providers/js/src/openai.ts` | Real `openai` streaming adapter |
| `backends/foundation_ai_js_providers/js/src/gemini.ts` | Real `@google/genai/web` streaming adapter |
| `backends/foundation_ai_js_providers/js/src/index.ts` | Host-agnostic `runProviderRequest` and native V8 `runFromGlobalBridge` entry point |
| `backends/foundation_ai_js_providers/js/dist/providers.bundle.mjs` | Compiled zero-Node-builtin ESM bundle embedded by Rust and loaded by `workerd` |
| `backends/foundation_ai_js_providers/js/test/miniflare.test.mjs` | Real Cloudflare `workerd` integration tests for all three official SDKs |
| `backends/foundation_ai_js_providers/src/native_deno.rs` | DNS-pinned `tokio-rustls` TLS, incremental HTTP/1.1 streaming `ReadableStream`, and `.mjs` module support |
| `backends/foundation_ai_js_providers/src/providers/mod.rs` | Shared wire request builder, error converters, bundle embedding, and `JsProviderRouterExt` helpers |
| `backends/foundation_ai_js_providers/src/providers/anthropic.rs` | `AnthropicJsConfig`, `AnthropicJsProvider`, `AnthropicJsModel` |
| `backends/foundation_ai_js_providers/src/providers/openai.rs` | `OpenAiJsConfig`, `OpenAiJsProvider`, `OpenAiJsModel` |
| `backends/foundation_ai_js_providers/src/providers/gemini.rs` | `GeminiJsConfig`, `GeminiJsProvider`, `GeminiJsModel` |
| `backends/foundation_ai_js_providers/tests/sdk_acceptance.rs` | Executable specification for Story 02 across `native_host` and `edge_worker` |
| `backends/foundation_ai_js_providers/tests/sdk_integration.rs` | End-to-end `Model::stream` and `ProviderRouter` tests against real loopback SSE mock servers |
| `backends/foundation_ai_js_providers/tests/sdk_units.rs` | Unit and property tests for configs, permissions, wire serialization, error mapping, and router helpers |

## Executable specification

```text
acceptance-source: backends/foundation_ai_js_providers/tests/sdk_acceptance.rs
acceptance-package: foundation_ai_js_providers
acceptance-target: sdk_acceptance
```

| Scenario | Rust test |
| --- | --- |
| Anthropic provider streams text chunks and usage updates | `native_host::anthropic_provider_streams_text_chunks_and_usage_updates` |
| Anthropic provider streams text chunks and usage updates | `edge_worker::anthropic_provider_streams_text_chunks_and_usage_updates` |
| Anthropic provider emits tool call events from streaming output | `native_host::anthropic_provider_emits_tool_call_events_from_streaming_output` |
| Anthropic provider emits tool call events from streaming output | `edge_worker::anthropic_provider_emits_tool_call_events_from_streaming_output` |
| Anthropic provider maps authentication error and rate limit with retry delay | `native_host::anthropic_provider_maps_authentication_error_and_rate_limit_with_retry_delay` |
| Anthropic provider maps authentication error and rate limit with retry delay | `edge_worker::anthropic_provider_maps_authentication_error_and_rate_limit_with_retry_delay` |
| OpenAI provider streams text chunks and usage updates | `native_host::open_ai_provider_streams_text_chunks_and_usage_updates` |
| OpenAI provider streams text chunks and usage updates | `edge_worker::open_ai_provider_streams_text_chunks_and_usage_updates` |
| OpenAI provider emits tool call events from streaming output | `native_host::open_ai_provider_emits_tool_call_events_from_streaming_output` |
| OpenAI provider emits tool call events from streaming output | `edge_worker::open_ai_provider_emits_tool_call_events_from_streaming_output` |
| OpenAI provider maps authentication error and rate limit with retry delay | `native_host::open_ai_provider_maps_authentication_error_and_rate_limit_with_retry_delay` |
| OpenAI provider maps authentication error and rate limit with retry delay | `edge_worker::open_ai_provider_maps_authentication_error_and_rate_limit_with_retry_delay` |
| Gemini provider streams text chunks and usage updates | `native_host::gemini_provider_streams_text_chunks_and_usage_updates` |
| Gemini provider streams text chunks and usage updates | `edge_worker::gemini_provider_streams_text_chunks_and_usage_updates` |
| Gemini provider emits tool call events from streaming output | `native_host::gemini_provider_emits_tool_call_events_from_streaming_output` |
| Gemini provider emits tool call events from streaming output | `edge_worker::gemini_provider_emits_tool_call_events_from_streaming_output` |
| Gemini provider maps authentication error and rate limit with retry delay | `native_host::gemini_provider_maps_authentication_error_and_rate_limit_with_retry_delay` |
| Gemini provider maps authentication error and rate limit with retry delay | `edge_worker::gemini_provider_maps_authentication_error_and_rate_limit_with_retry_delay` |
| Each provider isolates outbound access to its declared host | `native_host::each_provider_isolates_outbound_access_to_its_declared_host` |
| Each provider isolates outbound access to its declared host | `edge_worker::each_provider_isolates_outbound_access_to_its_declared_host` |
| Official provider failures redact explicit secrets from errors and logs | `native_host::official_provider_failures_redact_explicit_secrets_from_errors_and_logs` |
| Official provider failures redact explicit secrets from errors and logs | `edge_worker::official_provider_failures_redact_explicit_secrets_from_errors_and_logs` |
| Native host and edge worker deliver matching official provider outcomes | `native_host::native_host_and_edge_worker_deliver_matching_official_provider_outcomes` |
| Native host and edge worker deliver matching official provider outcomes | `edge_worker::native_host_and_edge_worker_deliver_matching_official_provider_outcomes` |
