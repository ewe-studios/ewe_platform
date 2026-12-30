# Progress

Updated: 2026-12-30

## Active unit

Committing verified Stories 02, 03, and 04 to branch `ai-sdk-and-protocol-providers`, then implementing Story 05 (`05-auth-compliance-and-router-presets`).

## Current step

Commit Stories 02, 03, and 04 to Pull Request (PR) #3063 and launch `story-05-compliance-router-builder` for unified `AuthMode` preflight validation, `RouterPreset` helpers, and cross-layer end-to-end verification across all three provider layers.

## Done

- **Story 01 (`01-js-provider-runtime`)**: Verified and pushed (`feb639eabd`, 168 tests).
- **Story 02 (`02-official-js-sdk-providers`)**: Implemented DNS-pinned `tokio-rustls` + `webpki-roots` native TLS, incremental `ReadableStream` fetch ops, shared host-agnostic TypeScript (TS) bundle with real `@anthropic-ai/sdk` `1.25.0`, `openai` `7.82.1`, and `@google/genai` `3.12.0`, Rust providers (`AnthropicJsProvider`, `OpenAiJsProvider`, `GeminiJsProvider`), and `JsProviderRouterExt`. Passed `204/204` Rust tests (`123/123` `--no-default-features`), `10/10` real Cloudflare `miniflare` (`workerd`) tests, `tsc --noEmit`, Clippy `-D warnings`, and `wasm32-unknown-unknown` check.
- **Story 03 (`03-acp-harness-provider`)**: Implemented pure-Rust Agent Client Protocol (ACP) JSON-RPC 2.0 `stdio` provider in `foundation_ai::backends::acp` (`22/22` tests passing, including 5 real child-process `stdio` integration tests).
- **Story 04 (`04-a2a-remote-agent-provider`)**: Implemented pure-Rust Agent2Agent (A2A) remote agent provider in `foundation_ai::backends::a2a` on `foundation_netio` and `foundation_connectrpc` (`18/18` tests passing, including real loopback HTTP/SSE integration tests).
- **Scenario parity**: `03-scenario-parity/check.py` passes across all 4 feature files (`checked 4 feature files; 0 problems`).

## Next

- Commit and push Stories 02, 03, and 04 to `origin/ai-sdk-and-protocol-providers` (PR #3063).
- Build Story 05 (`05-auth-compliance-and-router-presets`) with unified `AuthMode` preflight validation, `RouterPreset` helpers, and cross-layer end-to-end verification.
- Run fresh independent verification across all five stories before final commit and push.

## Blockers

- None.

## Last check report

- Check: Stories 01–04 build, parity, V8, `miniflare`, ACP, A2A, and `wasm32`
- Result: pass
- Evidence: `204` `foundation_ai_js_providers` tests + `10` `miniflare` tests + `40` `foundation_ai` ACP/A2A tests pass (`0 failed`); `03-scenario-parity` reports `checked 4 feature files; 0 problems`.
