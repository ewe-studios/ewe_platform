# Runtime and protocol architecture summary

## Overview

`foundation_ai` integrates official model Software Development Kits (SDKs), subscription coding harnesses, and remote agents through three independent provider layers.

```mermaid
flowchart LR
    FAI["foundation_ai Router"] --> L1["JavaScript and TypeScript Layer"]
    FAI --> L2["Agent Client Protocol Provider"]
    FAI --> L3["Agent2Agent Provider"]
    L1 --> DENO["Native: deno_runtime 0.270.0 + #[op2]"]
    L1 --> WORKERD["Cloudflare Workers: wasm-bindgen"]
    DENO --> TS["Shared TypeScript SDK Adapters"]
    WORKERD --> TS
    DENO --> VAL["Valtron EventQueue + WakeableStream"]
    WORKERD --> VAL
```

*Three provider layers connect `foundation_ai` to official TypeScript SDKs, local coding harnesses, and remote agents.*

## Why Deno and TypeScript (TS) replace RustPython and PyO3

- PyO3 requires a host Python installation, creates packaging friction, and does not compile to WebAssembly (WASM) targets.
- RustPython does not support native C extensions that Python Artificial Intelligence (AI) SDKs frequently require.
- Official TS SDKs (`@anthropic-ai/sdk`, `openai`, and `@google/genai`) rely on standard Web Fetch and standard streams with zero native C code.
- Embedded Deno runs TS inside the Rust process and isolates each provider behind explicit `PermissionsContainer` rules.

## Why embedded `deno_runtime` `0.270.0` and `wasm-bindgen` share one TS layer

- Native targets embed `deno_runtime` `0.270.0` (checking and patching the `aes` constraint of `deno_crypto` if Cargo resolution requires it).
- Cloudflare Workers (`workerd`) already provide a JavaScript (JS) isolate and Web Fetch, so `wasm32` builds use `wasm-bindgen` without Deno.
- Both runtimes execute the same host-agnostic TS adapter package against the official vendor SDKs.
- Only the thin host bridge differs between `#[op2]` on native Deno and `wasm-bindgen` on Cloudflare Workers.

## How `#[op2]` and `wasm-bindgen` stream into Valtron `EventQueue`

- The TS adapter invokes one host emit callback for every text delta, tool call, usage event, or mapped rate-limit error.
- On native hosts, a `deno_core` `#[op2]` operation pushes each decoded event into a Valtron `EventQueue`.
- On `wasm32` hosts, a `wasm-bindgen` callback pushes each decoded event into the same `EventQueue` interface.
- Callers consume events through Valtron `WakeableStream` without busy-polling or buffering whole response bodies in memory.

## How Agent Client Protocol (ACP) handles CLI subscriptions

- Subscription Command Line Interface (CLI) tools (Gemini CLI, Claude Code, and Codex) authenticate and meter usage inside their own processes.
- Reading or extracting local session tokens from CLI credential files violates provider compliance rules.
- A pure-Rust ACP provider communicates over standard input and output (`stdio`) with JavaScript Object Notation Remote Procedure Call (JSON-RPC) 2.0.
- `foundation_ai` spawns the CLI tool, forwards prompts, and streams tool and text events without JS or Python runtimes.

## How Agent2Agent (A2A) handles horizontal agent delegation

- Remote agents publish capability metadata as Agent Cards and accept tasks over Hypertext Transfer Protocol (HTTP) and Remote Procedure Call (RPC) transports.
- A pure-Rust A2A provider builds on `foundation_connectrpc` and `foundation_http` to discover agents, start remote tasks, and stream updates.
- This layer separates remote multi-agent delegation from local model SDKs and local CLI harnesses.

## Settled constraints

| Concern | Choice | Reason |
| --- | --- | --- |
| Model SDK runtime (native) | `deno_runtime` `0.270.0` | Runs official TS SDKs with `PermissionsContainer` isolation. |
| Model SDK runtime (`wasm32`) | `wasm-bindgen` (`workerd`) | Reuses the host V8 isolate and shared TS adapters. |
| Streaming bridge | Valtron `EventQueue` + `WakeableStream` | Avoids buffering and busy-waiting across native and WASM. |
| Coding harness protocol | Pure-Rust ACP over `stdio` | Uses legitimate CLI subscriptions without token scraping. |
| Remote agent protocol | Pure-Rust A2A over `foundation_connectrpc` | Reuses existing HTTP and RPC stacks for agent delegation. |
