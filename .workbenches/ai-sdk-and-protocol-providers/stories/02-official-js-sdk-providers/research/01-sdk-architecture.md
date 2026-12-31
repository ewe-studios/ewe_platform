---
approved: true
approved-by: user
approval-quote: "just finish them all, dont wait for my approval, its all approved"
session-id: bf40b5cc-a465-4b0e-be36-168790bad0d7
content-sha256: 59972545abe2e7cc5d7dc2441b601c9131148578dc1b43b99f64ecfe8cbcd71f
---

# Story 02 official SDK architecture notes

## Problem statement

`foundation_ai_js_providers` must run official Anthropic, OpenAI, and Google Gemini JavaScript (JS) Software Development Kits (SDKs) across both native embedded V8 (`deno_core`) and Cloudflare Workers (`workerd`).
The solution must stream Server-Sent Events (SSE) incrementally, support real Transport Layer Security (TLS) connections pinned to Domain Name System (DNS)-validated Internet Protocol (IP) addresses, and add zero duplicate crates to `Cargo.lock`.

## Evidence from official SDK packages

Installing and testing the current stable packages confirmed exact runtime requirements for each vendor SDK.

| Package | Version | Streaming entry point | Browser and Worker compatibility |
| --- | --- | --- | --- |
| `@anthropic-ai/sdk` | `1.25.0` | `client.messages.create({ stream: true })` | Supports custom `fetch`, `baseURL`, `maxRetries: 0`, and `dangerouslyAllowBrowser: true` |
| `openai` | `7.82.1` | `client.chat.completions.create({ stream: true, stream_options: { include_usage: true } })` | Supports custom `fetch`, `baseURL`, `maxRetries: 0`, and `dangerouslyAllowBrowser: true` |
| `@google/genai` | `3.12.0` | `ai.models.generateContentStream(...)` | Exposes `@google/genai/web` with zero Node.js built-ins and supports `httpOptions.fetch`, `httpOptions.baseUrl`, and `httpOptions.retryOptions: { attempts: 1 }` |

### Key findings verified by experiment

1. **Zero Node.js built-ins**: Bundling `src/index.ts` with `esbuild` under `platform: "browser"` and `conditions: ["browser", "worker", "import", "module"]` produces a single self-contained `dist/providers.bundle.mjs` module with zero `node:*` imports.
2. **Header capture for rate limits**: `@google/genai`'s `ApiError` carries HTTP status and message text without response headers. Wrapping `host.fetch` in `wrapTrackedFetch` captures `Retry-After` and `retry-after-ms` headers uniformly across all three SDKs.
3. **Anthropic `1.25.0` auth header**: `@anthropic-ai/sdk` `1.25.0` sends `Authorization: Bearer <key>` for both `apiKey` and `authToken` modes. Mock servers accept both `x-api-key` and `Authorization` for forward and backward compatibility.
4. **Cloudflare `workerd` verification**: Running `dist/providers.bundle.mjs` inside `miniflare` (`workerd`) passes all 10 integration tests covering Anthropic, OpenAI, and Gemini streaming text, tool calls, usage updates, 401 errors, 429 rate limits with `Retry-After`, and host isolation.

## Native TLS and streaming fetch decision

`Cargo.lock` already includes `rustls 0.23.48`, `tokio-rustls 0.26.4`, and `webpki-roots 1.0.12`.
Adding `tokio-rustls = { version = "0.26", default-features = false, features = ["tls12"] }` and `webpki-roots = "1"` under the `native-deno` feature introduces zero duplicate crates in `Cargo.lock`.

- **DNS-pinned TLS**: `NativeHttpTransport` connects a Transmission Control Protocol (TCP) socket to the DNS-validated IP address first, then performs the `tokio-rustls` handshake with Server Name Indication (SNI) set to the canonical hostname.
- **Incremental streaming**: `op_provider_fetch_start`, `op_provider_fetch_read`, and `op_provider_fetch_cancel` stream HTTP/1.1 `Content-Length`, `Transfer-Encoding: chunked`, and close-delimited SSE bodies directly into a standard `ReadableStream` inside `Response`.
- **Single bundle execution**: `NativeDenoBackend` loads `.mjs` adapters with `load_main_es_module_from_code` while `DenyModuleLoader` continues to block every external `import` specifier.

## Database and UI decision

Story 02 needs no database and no visual user interface (UI).
All provider configurations, permission snapshots, and execution streams stay in memory for one execution lifetime.

## Settled decisions

| Decision | Choice | Reason |
| --- | --- | --- |
| Shared JS bundle format | Single ESM bundle `js/dist/providers.bundle.mjs` | Runs verbatim in both Cloudflare `workerd` and embedded `deno_core` |
| Native HTTPS transport | `tokio-rustls` `0.26` + `webpki-roots` `1` | Reuses existing `Cargo.lock` versions with zero duplicate crates |
| Streaming body bridge | Incremental `#[op2]` stream ops feeding WHATWG `ReadableStream` | Streams vendor SSE chunks incrementally without buffering full responses |
| Vendor SDK retries | Disable internal SDK retries (`maxRetries: 0`, `attempts: 1`) | Keeps error mapping and router retry policy deterministic in Rust |
