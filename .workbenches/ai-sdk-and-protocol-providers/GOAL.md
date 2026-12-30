# Artificial Intelligence (AI) Software Development Kit (SDK) and protocol providers

## North star

`foundation_ai` runs compliant Anthropic, OpenAI, and Google Gemini models, external coding harnesses, and remote agents through three provider layers.

1. **Official JavaScript (JS) and TypeScript (TS) SDK layer (`foundation_ai_js_providers`)**: Run official provider SDKs on embedded `deno_runtime` (native) and Cloudflare Workers `wasm-bindgen`.
2. **Pure-Rust Agent Client Protocol (ACP) layer**: Drive subscription Command Line Interface (CLI) coding harnesses through standard input and output (`stdio`).
3. **Pure-Rust Agent2Agent (A2A) layer**: Discover and delegate tasks to remote agents over `foundation_connectrpc` and `foundation_http`.

## Context

- `foundation_ai` needs official provider parity for Anthropic, OpenAI, and Google Gemini without reimplementing each vendor protocol in Rust.
- Users also need compliant access to subscription CLI harnesses (Gemini CLI, Claude Code, and Codex) and remote A2A agents.
- Native hosts and Cloudflare Workers (`workerd`) share one TS provider codebase.

## What we want

- As a developer, I want an explicit `AuthMode` on every provider so authentication stays compliant with provider terms.
- As a developer, I want zero token extraction from local CLI credential stores so `foundation_ai` never scrapes private tokens.
- As a developer, I want one shared host-agnostic TS SDK package that runs on both native Deno and Cloudflare `workerd`.
- As a developer, I want native `#[op2]` operations and `wasm-bindgen` bindings to push stream chunks into Valtron `EventQueue` and `WakeableStream`.
- As a developer, I want `foundation_ai_js_providers` to check and patch the `aes` crate constraint in `deno_crypto` on `deno_runtime` `0.270.0` if builds fail.
- As a developer, I want a pure-Rust ACP provider over `stdio` to run Gemini CLI, Claude Code, and Codex uniformly.
- As a developer, I want a pure-Rust A2A provider on `foundation_connectrpc` and `foundation_http` to discover agents and delegate remote tasks.
- As a developer, I want `RouterPreset` helpers and preflight `AuthMode` checks to route requests safely across all three layers.

## Hard compliance rules

- Require explicit `AuthMode` configuration before any provider executes a request.
- Never read, copy, or extract session tokens from external CLI config files or keychain entries.
- Restrict embedded `deno_runtime` network and environment access with explicit `PermissionsContainer` profiles per provider.
- Keep `deno_runtime` out of WebAssembly (WASM) targets; use `wasm-bindgen` and `workerd` fetch bridges on `wasm32`.
