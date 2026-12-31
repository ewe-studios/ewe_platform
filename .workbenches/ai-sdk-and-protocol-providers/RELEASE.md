# Releases

Release grouping, estimates, and deadlines remain open for owner agreement.

## Candidate stories in order

1. **Story 01 (`01-js-provider-runtime`)**: Create the `foundation_ai_js_providers` crate with embedded `deno_runtime` `0.270.0` and a `deno_crypto` `aes` patch if needed.
   Add the native `#[op2]` bridge, the Cloudflare Workers `wasm-bindgen` bridge, `PermissionsContainer` profiles, Valtron `WakeableStream` delivery, and structured error mapping.
2. **Story 02 (`02-official-js-sdk-providers`)**: Build host-agnostic TypeScript (TS) adapters for `@anthropic-ai/sdk`, `openai`, and `@google/genai` that run on native Deno and Cloudflare Workers.
3. **Story 03 (`03-acp-harness-provider`)**: Build a pure-Rust Agent Client Protocol (ACP) JavaScript Object Notation Remote Procedure Call (JSON-RPC) 2.0 standard input and output (`stdio`) provider.
   Drive subscription Command Line Interface (CLI) harnesses (Gemini CLI, Claude Code, and Codex) through one uniform interface.
4. **Story 04 (`04-a2a-remote-agent-provider`)**: Build a pure-Rust Agent2Agent (A2A) provider on `foundation_connectrpc` and `foundation_http` for agent discovery and remote task delegation.
5. **Story 05 (`05-auth-compliance-and-router-presets`)**: Add `AuthMode` preflight validation, `RouterPreset` routing helpers, and end-to-end verification across all three provider layers.
