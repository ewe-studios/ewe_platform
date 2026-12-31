# `foundation_durables`

`foundation_durables` provides authoritative servers, remote transports, native hosts, and Cloudflare Worker hosts for durable promises, durable tasks, and Durable Streams.

## Glossary

| Short Form | Full Term |
| --- | --- |
| API | Application Programming Interface |
| CAS | Content-Addressable Storage |
| DLQ | Dead-Letter Queue |
| DO | Durable Object |
| HTTP | Hypertext Transfer Protocol |
| JSON | JavaScript Object Notation |
| RPC | Remote Procedure Call |
| SQL | Structured Query Language |
| SSE | Server-Sent Events |
| TCP | Transmission Control Protocol |
| UDP | User Datagram Protocol |
| VFS | Virtual File System |
| VPS | Virtual Private Server |
| Wasm | WebAssembly |
| WS | WebSocket |

## Overview

This crate builds on the runtime-neutral protocol cores in `foundation_core::durable`.
It separates work into two top-level modules:

- `foundation_durables::promises`: Authoritative `PromiseServer`, `ConnectRPC` and HTTP/JSON routers, server hooks, authorization guards, native hosts, and Cloudflare Worker hosts.
- `foundation_durables::streams`: Unified `StreamClientBuilder`, shared HTTP/SSE/WS adapters, `NativeStreamServer`, `StreamWorkerHost`, `DurableStreamDo`, and `StreamEdgeRouter`.

```mermaid
flowchart LR
    Client["Client (Native or Wasm)"] -->|"HTTP, SSE, WS, ConnectRPC"| Edge["Host Layer (Native or Cloudflare Worker)"]
    Edge --> Promises["PromiseServer (Hooks, Auth, Schedules)"]
    Edge --> Streams["DurableService (Durable Streams)"]
    Promises --> PStore["PromiseStore (Memory or SQL)"]
    Promises --> EventStreams["DurableEventStreams (audit, quarantine, approval-requests)"]
    Streams --> Vfs["DurableStreamVfs (Memory, File, SqlVfs, S3Vfs, R2Vfs)"]
```

*Architecture of `foundation_durables` across native hosts, Cloudflare Workers, durable promises, and Durable Streams.*

## Feature Flags

Enable only the features that your target platform needs.

| Feature | Default | Purpose |
| --- | --- | --- |
| `multi` | Yes | Enables multi-threaded native servers for HTTP/1.1, HTTP/2, `ConnectRPC`, and Valtron hook drivers. |
| `h3` | No | Enables HTTP/3 over UDP with Transport Layer Security (TLS) on native servers. |
| `native-file-vfs` | No | Enables `FileVfs` local disk storage for `NativeStreamServer`. |
| `native-object-vfs` | No | Enables `S3Vfs` and `R2Vfs` object storage for `NativeStreamServer`. |
| `wasm-client` | No | Enables browser and Worker Fetch transports (`WasmFetchStreamTransport`) for WebAssembly clients. |
| `worker` | No | Enables Cloudflare Worker hosts (`PromiseServerDo`, `PromiseWorkerDo`, `PromiseEdgeRouter`, `DurableStreamDo`, `StreamWorkerHost`, `StreamEdgeRouter`). |
| `worker-r2` | No | Enables Cloudflare R2 cold-tier `R2BlockStore` integration on `DurableStreamDo`. |
| `testing` | No | Enables deterministic test clock and `ConnectRPC` test helpers. |

## Documentation Guides

Read the guides in order for a complete production walkthrough:

| Guide | Topics |
| --- | --- |
| [01 — Concepts, Promises, and Durable Tasks](docs/01-concepts-and-promises.md) | Signers, promises versus tasks, `#[valtron::durable_task]`, `DurableTaskClient`, `ActionRoutingTable`, scopes, ancestry checkpoints, cron schedules, holiday calendars, retries, adaptive quarantine, external triggers, operational DLQ metrics, and opt-in CAS attachments. |
| [02 — Hooks, Authorization, and Approvals](docs/02-hooks-auth-and-approvals.md) | `ScopeAuthorizer` and `CedarAuthorizer`, fail-closed guard audits, `AuthorizationDenied` probing alerts, `ServerHook` and `StreamEventHook` with Valtron `EventQueue`, standard and prefix streams, per-stream `DurableStreamVfs` overrides, `PromiseServerHandle` streaming, and human approval workflows. |
| [03 — Durable Streams and Cloudflare Workers](docs/03-durable-streams-and-cloudflare.md) | `DurableService`, `DurableLimits`, `StreamSeq`, `ReadLimit`, `NativeStreamServer`, `StreamClientBuilder`, Cloudflare Durable Object SQLite tiered to R2, and direct Cloudflare Worker to R2 streaming with live clients. |
| [04 — Production Signers and Deployment](docs/04-production-signers-and-deployment.md) | `Ed25519ActorSigner` key management and rotation, deploying workers on Cloudflare, Google Cloud Run, and VPS hosts, and scaling scope-segregated worker pools. |
| [05 — Authorization Policies and Capabilities](docs/05-authorization-policies-and-capabilities.md) | Layered authorization mental model, Cedar and scope policy patterns for multi-tenant isolation, audience boundaries, human approvals, `forbid` guardrails, and non-escalating agent capabilities. |

## Runnable Examples

Run the native examples from the repository root.

1. Run the `PromiseServer` authorization, hooks, and approval example:

```sh
cargo run -p foundation_durables --features h3 --example promise_server_hooks_and_auth
```

2. Run the native Durable Streams server and client example:

```sh
cargo run -p foundation_durables --features h3 --example stream_server_native
```

3. Run the core durable promises and tasks walkthrough in `foundation_core`:

```sh
cargo run -p foundation_core --features valtron --example durable_promises_full
```

4. Run the local filesystem Content-Addressable Storage (CAS) example in `foundation_storage_cas`:

```sh
cargo run -p foundation_storage_cas --example cas_local_store
```

5. Run the durable `agentic_v2` example in `foundation_ai` (requires `OPENROUTER_API_KEY` or `OPENAI_API_KEY`):

```sh
OPENROUTER_API_KEY=sk-or-... cargo run -p foundation_ai --no-default-features --features multi --example agentic_v2_durable
```

6. Build and run the Cloudflare Worker durable promises example in `examples/cf-promise`:

```sh
cd backends/foundation_durables/examples/cf-promise && npx wrangler dev
```
