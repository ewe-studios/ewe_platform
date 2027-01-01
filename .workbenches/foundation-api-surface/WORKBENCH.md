---
workbench: foundation-api-surface
created: 2027-01-01
status: completed
stack: [rust]
---

# Workbench: foundation-api-surface

## Purpose

Upgrade the `ewe_platform` Hypertext Transfer Protocol (HTTP), Remote Procedure Call (RPC), schema, Model Context Protocol (MCP), Cloudflare, code generation, and observability surfaces to match and exceed oRPC developer ergonomics while keeping native Rust, WebAssembly (WASM), and Deterministic Simulation Testing (DST) guarantees. See [GOAL.md](GOAL.md).

## Order

| Step | Unit | Kind | Depends on | Checks |
| --- | --- | --- | --- | --- |
| 01 | Map the feature matrix | task | - | 01-feature-map |
| 02 | [01-http-middleware-and-routing](stories/01-http-middleware-and-routing/STORY.md) | story | 01 | 10-stack-rust, story checks |
| 03 | [02-connectrpc-interceptors-and-ws](stories/02-connectrpc-interceptors-and-ws/STORY.md) | story | 02 | 10-stack-rust, story checks |
| 04 | [03-jsonschema-validatable-and-mcp](stories/03-jsonschema-validatable-and-mcp/STORY.md) | story | 02, 03 | 10-stack-rust, story checks |
| 05 | [04-cloudflare-ext-consolidation](stories/04-cloudflare-ext-consolidation/STORY.md) | story | 02, 03 | 10-stack-rust, story checks |
| 06 | [05-codegen-openapi-docs-and-clients](stories/05-codegen-openapi-docs-and-clients/STORY.md) | story | 02, 03, 04 | 10-stack-rust, story checks |
| 07 | [06-observability-and-netio-upgrades](stories/06-observability-and-netio-upgrades/STORY.md) | story | 02, 03 | 10-stack-rust, story checks |

Update this table when the order changes. The coordinator runs the first unit whose prerequisites are complete.

## Skills

| Skill | Path | Use when |
| --- | --- | --- |
| lets-begin | `.agents/ewe-skills/skills/letsbegin/SKILL.md` | Start or resume a workbench. |
| letsagent | `.agents/ewe-skills/skills/letsagent/SKILL.md` | Manage agent sessions and checkpoints. |
| lets-begin-story | `.agents/ewe-skills/skills/letsbegin/story/SKILL.md` | Discuss and write a story. |
| spec-by-example | `.agents/ewe-skills/skills/letsbegin/story/spec-by-example/SKILL.md` | Write a story and its features. |
| lets-begin-task | `.agents/ewe-skills/skills/letsbegin/tasks/SKILL.md` | Run a task outside a story. |
| Rust Clean Code | `.agents/ewe-skills/skills/rust/SKILL.md` | Start Rust work. |
| Rust Clean Implementation | `.agents/ewe-skills/skills/rust/implementation/SKILL.md` | Write Rust code. |
| Rust Testing Excellence | `.agents/ewe-skills/skills/rust/testing/SKILL.md` | Write Rust tests. |
| Rust Valtron | `.agents/ewe-skills/skills/rust/valtron/SKILL.md` | Use or extend Valtron. |
| Rust Valtron Usage | `.agents/ewe-skills/skills/rust/valtron/usage/SKILL.md` | Use Valtron in sync or async code. |
| Code Verification | `.agents/ewe-skills/skills/systemic-verification/code-verification/SKILL.md` | Verify a change before a commit. |
| Git Workflow | `.agents/ewe-skills/skills/git-workflow/SKILL.md` | Commit and push. |

## Rust runtime

Valtron (`#[valtron::test]`).

## Gates

- A task check passes before a dependent story starts.
- A research note has approval metadata and a matching user quote before it is recorded.
- The owner agrees the story, features, and scenarios before technical discussion.
- The owner settles the technical decisions that the plan needs. Approved research records the decisions and their reasons.
- Keep all feature technical plans in their story's `plans/` directory. Link them to the relevant features.
- The owner explicitly approves the feature plans and their design assets before implementation.
- A feature check passes after the feature.
- A story check passes after the story.
- A fresh agent runs every check.

## Current focus

Initial workbench setup complete. Waiting for the owner to choose the first story.

## Notes

All six high-level Application Programming Interface (API) shapes received owner approval during pre-workbench code-coloring:
1. `foundation_http`: Three-hook protocol-safe async `HttpMiddleware` (`on_request`, `on_response_head` returning `BodyTransform`, `on_response_complete`) across HTTP/1.1, HTTP/2, HTTP/3, Cloudflare Workers, and browser WASM, plus `RouteParams` in `req.extensions`.
2. `foundation_connectrpc`: Interceptors on GET and async streaming (`bidi_stream`), `HooksInterceptor`, exposed `TypedMiddleware` and `FrameMiddleware`, ConnectRPC over WebSocket (`WsTransport`, `ConnectRpcServeWs`, `0x04` metadata, `ConnectWsAttachment` Durable Object (DO) hibernation), typed `ErrorDetail`, H2/H3 pools, and `generate!` filter fix.
3. `foundation_jsonschema` and `foundation_mcp`: `ConstSchema` (with `items: Option<&'static ConstSchema>` and `prefix_items: &'static [ConstSchema]`), `Validatable` trait, rich `#[derive(JsonSchema)]`, `foundation_mcp` crate (`mcp = { ... }` on `foundation_http` route macros, `#[mcp_tool]` on `#[service]`, standalone `#[foundation_mcp::tool]`, auto-registration into `McpServiceScope`, Durable Actions alignment, and JSON-RPC batching).
4. `foundation_cloudflare_ext`: Consolidate hand-written DOs behind feature flags (`hibernation`, `d1-sessions`, `ai`, `sandbox`, `secrets`, `durables`, `signalr`), formalize `HibernatingWsHub<A>` with socket attachments and auto-response, and wire `D1SessionMiddleware` plus `D1DatabaseSession::batch`. Keep the 43 auto-generated `backends/cloudflare/*` crates untouched.
5. `foundation_codegen` and `foundation_codegentools`: Unified `ServiceSurfaceIr` emitting OpenAPI 3.1/3.2, interactive Scalar and Swagger User Interface (UI) docs on all `HttpApp` kinds, TypeScript and pure JavaScript + JSDoc clients, and Rust clients.
6. Observability and `foundation_netio`: `foundation_logging` JSON format with transport-injected `OtlpTransport`, World Wide Web Consortium (W3C) `TraceContext` and `MetricsRegistry` in `Ctx`, transport-injected `ClientInterceptor`, streaming `MultipartStreamParser` with `MultipartBody` promotion, and `SimpleResponse` convenience helpers.
