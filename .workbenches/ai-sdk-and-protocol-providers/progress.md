# Progress

Updated: 2026-12-31

## Active unit

None — all five stories (`01` through `05`) and Task 01 (`01-map-the-feature-matrix`) are implemented, verified, and delivered on Pull Request (PR) #3063.

## Current step

Workbench complete and awaiting owner merge of Pull Request #3063 or `letsagent stop` closure.

## Done

- **Task 01 (`01-map-the-feature-matrix`)**: Verified and pushed (`a3e9319149`).
- **Story 01 (`01-js-provider-runtime`)**: Verified and pushed (`feb639eabd`, 168 tests).
- **Story 02 (`02-official-js-sdk-providers`)**: Verified and pushed (`12c1f04a74`, native DNS-pinned `tokio-rustls` TLS, incremental `ReadableStream` fetch, real `@anthropic-ai/sdk` `1.25.0`, `openai` `7.82.1`, `@google/genai` `3.12.0`, V8 + 10/10 real Cloudflare `miniflare` tests).
- **Story 03 (`03-acp-harness-provider`)**: Verified and pushed (`12c1f04a74`, pure-Rust Agent Client Protocol (ACP) JSON-RPC 2.0 `stdio` provider + real subprocess tests).
- **Story 04 (`04-a2a-remote-agent-provider`)**: Verified and pushed (`12c1f04a74`, pure-Rust Agent2Agent (A2A) provider on `foundation_netio` and `foundation_connectrpc` + real loopback HTTP/SSE tests).
- **Story 05 (`05-auth-compliance-and-router-presets`)**: Unified `AuthPreflightValidator`, `ProtocolRouterBuilder`, `MultiLayerRouterBuilder`, `JsRouterPreset`, and real three-layer end-to-end routing proof (`compliance_router_e2e`).
- **Final fresh verification (`workbench-final-verifier-2`)**: **PASS** across all 21 gates (`219` `foundation_ai_js_providers` tests twice, `137` `--no-default-features`, `40` `foundation_ai` ACP/A2A tests, `13` `--no-default-features` ACP/A2A unit tests, `10` real `miniflare` tests, `wasm32-unknown-unknown` on both crates, Clippy `-D warnings`, `02-docs`, `03-scenario-parity` across 5 feature files, `05-placement`, telemetry, zero sleeps, zero banned macros, all 5 research SHA-256 hashes verified).
- **Post-Story-05 Antigravity and live examples (`2026-12-31`)**:
  - This update adds `AcpHarnessKind::Antigravity` (`agy acp` over standard input and output `stdio`) with full real ACP wire handling. It handles `agent_thought_chunk`, `agent_message_chunk`, `usage_update` (with `_meta.antigravity.turnUsage`), informational metadata updates, `session/set_model`, and `result.usage`. It also forwards fixed non-secret operating system (OS) runtime locators under `env_clear()`.
  - The update adds Google `@google/genai` `3.12.0` Interactions Application Programming Interface (API) streaming (`ai.interactions.create`) for `antigravity-*` agents (`antigravity-preview-09-2026`) in `GeminiJsProvider`. It rebuilds `dist/providers.bundle.mjs` and passes `11/11` Miniflare `workerd` tests and embedded V8 integration tests.
  - It adds top flagship defaults (`gpt-6.3-astra`, `gemini-4-neon`, and `gemini-4-neon-high`) and `backends/foundation_ai_js_providers/examples/chatgpt_and_gemini_live.rs`. The example supports `--mode live`, `--mode acp`, and `--mode hybrid` with zero mock demo servers.
  - Checks verify live streaming against local `agy acp` (`acp:antigravity/gemini-4-neon-high`) with zero credential scraping.
- **Post-Story-05 hardening and shared JSON-RPC crate (`2026-12-31`)**:
  - Commit `1947fbe241` adds Antigravity Interactions environment configuration and remote-sandbox timeout limits, and checks verify live `antigravity-preview-09-2026` streaming.
  - Commit `9955da5b1c` updates `#[valtron]` to skip Valtron thread pool re-initialization when a pool already runs.
  - A new lean pure-Rust crate `backends/foundation_jsonrpc` extracts shared JavaScript Object Notation Remote Procedure Call (JSON-RPC) 2.0 types, dialect decoding, and incremental stream framing.
  - `foundation_ai` reuses `foundation_jsonrpc` across both ACP and A2A, and `foundation_connectrpc` re-exports it as `foundation_connectrpc::jsonrpc`.

## Next

- Owner reviews and merges Pull Request #3063 (or requests `letsagent stop` to close the workbench session).

## Blockers

- None.

## Last check report

- Check: workbench-final-verifier-2 (all 21 release gates across Stories 01–05)
- Result: PASS
- Evidence: `219/219` `foundation_ai_js_providers` tests (two consecutive runs), `137/137` `--no-default-features`, `40/40` `foundation_ai` ACP/A2A tests, `10/10` real Cloudflare `miniflare` tests, `wasm32-unknown-unknown` on both crates, `03-scenario-parity` (`5` feature files, `0` problems), zero sleeps, zero banned macros, all exit `0`.
