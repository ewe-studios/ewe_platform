---
approved: true
approved-by: user
approval-quote: "Approved, just build the providers and test it properly"
session-id: bf40b5cc-a465-4b0e-be36-168790bad0d7
content-sha256: c62dc81eb115d75fdb4a5d20aaed0a4febc7420001e7a12c564a7a7816beb804
---

# Story 01 architecture and review notes

## Confirmed baseline revisions

The owner confirmed [Story 01](../STORY.md) and [the runtime feature](../features/01-js-provider-runtime.md) before technical planning.

| Document | Secure Hash Algorithm 256 (SHA-256) | Status |
| --- | --- | --- |
| [Story 01](../STORY.md) | `38d6bf29d0515a2aa5fea4d037c043912eeac4514831318890c9a35c9854d14f` | Confirmed |
| [Runtime feature](../features/01-js-provider-runtime.md) | `ac6704b035c53a317ddfc174f0355efcc6c58fd22277ac305231bf596710c1b5` | Confirmed |

## Adversarial review summary

Two adversarial reviews (`adversarial-story-01` and `adversarial-story-01-r2`) audited the story and feature specification before technical design.

- **Scope boundary**: The first review verified separation between the runtime contract and downstream vendor adapters, coding harnesses, and remote agents.
- **Security and isolation**: The reviews confirmed canonical host checks, connect-time Internet Protocol (IP) validation, redirect header stripping, and secret redaction across outputs.
- **Terminal state and streaming**: The second review verified atomic terminal arbitration, reserved terminal slots, backpressure pause behavior, and resource teardown checks.
- **Cross-environment parity**: Both reviews confirmed native preemption and edge cooperative abort behavior under platform Central Processing Unit (CPU) limits.

## Technical runtime decision

The native JavaScript (JS) runtime composes `deno_core` `0.414.0` with targeted Deno extensions instead of `deno_runtime` `0.270.0`.
This composition matches the proven pattern in `backends/foundation_testbed/Cargo.toml`.

| Crate | Version | Role in `foundation_ai_js_providers` |
| --- | --- | --- |
| `deno_core` | `0.414.0` | Runs isolated V8 isolates and `#[op2]` host operations |
| `deno_web` | `0.292.0` | Supplies `TextEncoder`, `TextDecoder`, timers, console, and Uniform Resource Locator (URL) primitives |
| `deno_webidl` | `0.261.0` | Supplies Web Interface Definition Language (WebIDL) bindings for `deno_web` |
| `deno_fetch` | `0.285.0` | Supplies Hypertext Transfer Protocol Secure (HTTPS) `fetch`, `Request`, `Response`, and `Headers` |
| `deno_net` | `0.253.0` | Supplies Transport Layer Security (TLS) and network modules for `deno_fetch` |
| `deno_permissions` | `0.120.0` | Enforces per-execution network `PermissionsContainer` checks |
| `foundation_compact` | `0.2.7` | Supplies injected entropy and clocks without `deno_crypto` |

### Why `deno_runtime` `0.270.0` is not used

- `deno_runtime` pulls `deno_crypto`, which pins `aes =0.8.3` in Cargo resolution.
- That pin conflicts with `turso`'s `aes ^0.8.4` requirement in `Cargo.lock`.
- Composing `deno_core` with `foundation_compact` avoids `deno_crypto` and keeps `Cargo.lock` conflict-free.
- Omitting `deno_fs`, `deno_process`, `deno_ffi`, and `deno_webstorage` removes filesystem, subprocess, Foreign Function Interface (FFI), and storage APIs by construction.
- The native dependency tree stays under `cfg(not(target_arch = "wasm32"))` so WebAssembly (WASM) builds never link V8.

## Database decision

Story 01 needs no database and omits `plans/db/`.
All execution state, permission snapshots, bounded event queues, and diagnostic logs stay in memory for one execution lifetime.
Teardown reclaims every execution state object immediately when the stream completes, fails, cancels, or times out.

## Questions and answers (Q&A)

| Question | Settled decision | Rationale |
| --- | --- | --- |
| Which native Deno stack runs Story 01? | Compose `deno_core` `0.414.0` and selected extensions with `foundation_compact`. | Avoids `deno_crypto` `aes` conflict and enforces deny-by-default isolation by construction. |
| How does the WASM target execute adapters? | Use a host-agnostic `edge_worker` bridge with `wasm-bindgen` bindings on `wasm32`. | Reuses the host V8 isolate and Web Fetch without embedding V8. |
| Does Story 01 require persistent storage or database migrations? | No database applies (`plans/db/` omitted). | All state lives per execution in memory and expires on termination. |
| Does Story 01 use Lean or Bend formal models? | No Lean or Bend model applies; use `proptest` and state-machine tests. | The crate is an input/output (I/O) isolate bridge rather than a consensus or storage protocol. |
