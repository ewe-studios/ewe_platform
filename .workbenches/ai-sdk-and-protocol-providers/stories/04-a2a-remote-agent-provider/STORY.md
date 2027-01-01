---
status: completed
completed: 2026-12-31
---

# Discover and delegate tasks to remote Agent2Agent agents

## Product goals

- [North star](../../GOAL.md#north-star)
- [What we want](../../GOAL.md#what-we-want)
- [Hard compliance rules](../../GOAL.md#hard-compliance-rules)

## Context

`foundation_ai` delegates specialized horizontal work to remote agents speaking the Agent2Agent (A2A) protocol.
Remote agents publish capability metadata as an Agent Card at `/.well-known/agent.json` (with fallback `/.well-known/agent-card.json`) and accept task methods `tasks/send`, `tasks/sendSubscribe`, `tasks/get`, and `tasks/cancel`.
The pure-Rust A2A provider builds on `foundation_netio::HttpClient` (`send_async`, `send_sse_async`, `send_sse`) and `foundation_connectrpc` (`JsonCodec`, `H1Transport`, `ClientOptions`), compiling on both native hosts and WebAssembly (`wasm32`) targets.
Story 04 has no visual user interface (UI) and requires no `design/` directory.

## Rust runtime

Valtron

## Owner's outcome

As an Artificial Intelligence (AI) platform developer, I want a pure-Rust A2A provider in `foundation_ai`.
I can then discover remote Agent Cards, enforce explicit authentication, delegate unary and streaming tasks through `Model` and `ProviderRouter`, and stream incremental Server-Sent Events (SSE) updates into `ModelStreamBox`.

## Start

A caller configures `A2aConfig` with a remote agent base Uniform Resource Locator (URL), explicit `A2aAuthMode`, bounded payload caps, and protocol transport preference (`HttpJsonRpcSse` or `ConnectRpc`).
The caller initializes `A2aProvider` with an injected `Ctx`.

## Behaviours

- B1: `discover_agent_card` fetches `/.well-known/agent.json`, falls back to `/.well-known/agent-card.json` on HTTP 404, enforces `max_card_bytes`, and validates the parsed `AgentCard`.
- B2: Unauthenticated `A2aAuthMode::None` fails discovery unless `allow_unauthenticated_discovery` is explicitly enabled.
- B3: Remote task operations (`send_task`, `stream_task`, `get_task`, `cancel_task`, `generate`, `generate_async`, `stream`) always require explicit `ApiKeyHeader` or `BearerToken` credentials.
- B4: `FoundationNetioA2aTransport` uses `foundation_netio::HttpClient` and `foundation_connectrpc::JsonCodec` so both native and `wasm32` targets share one implementation.
- B5: Streaming `tasks/sendSubscribe` parses incremental `StatusUpdate` and `ArtifactUpdate` events within `max_sse_event_bytes` and pushes them into Valtron `WakeableStream` (`ModelStreamBox`).
- B6: `A2aTaskState` validates monotonic lifecycle transitions (`Submitted`, `Working`, `InputRequired`, `Completed`, `Canceled`, `Failed`) and rejects backward or post-terminal transitions.
- B7: `Debug` output and structured errors redact bearer tokens, API keys, sensitive headers, and sensitive query parameters.
- B8: `A2aProvider` implements `ModelProvider` and `RoutableProvider` so `ProviderRouter` resolves remote A2A agents cleanly.

## Examples

### Example: Discover an agent card and stream a remote task

I configure `A2aConfig` with a remote URL and explicit `BearerToken` authentication.
I call `discover_agent_card` to verify streaming capabilities and skills.
I call `Model::stream` to delegate a task and consume incremental artifact chunks and completion through `ModelStreamBox`.

#### Narratives

1. I configure `A2aProvider` with an explicit `BearerToken` and bounded card and SSE limits.
2. I call `discover_agent_card` and inspect the agent's skills and streaming flag.
3. I resolve the model through `ProviderRouter` and call `stream`.
4. Incremental `ArtifactUpdate` and `StatusUpdate` events stream through `ModelStreamBox` until completion.

#### Activities

- Discover card: Fetch primary or fallback well-known Agent Card within `max_card_bytes`.
- Stream task: Receive incremental status and artifact chunks via `tasks/sendSubscribe`.

### Example: Enforce explicit authentication and redact secrets on failure

I attempt to execute a remote task with `A2aAuthMode::None` and receive `MissingAuthentication`.
When an authenticated remote call returns an HTTP or JSON-RPC error containing credentials, the provider redacts every secret before returning the error.

#### Narratives

1. I try `send_task` with `A2aAuthMode::None` and observe immediate rejection before network I/O.
2. I execute a task with `BearerToken` against an endpoint that echoes headers in an error body.
3. The returned `A2aError` contains `<redacted>` and zero secret tokens.

#### Activities

- Enforce auth: Block unauthenticated task execution before transport dispatch.
- Redact errors: Scrub secrets from HTTP and JSON-RPC error messages.

## Entities and aggregates

- **Agent Card**: Discovery document carrying name, URL, capabilities, skills, and authentication schemes.
- **A2A configuration**: Holds base URL, discovery paths, explicit `A2aAuthMode`, protocol preference, timeouts, and payload caps.
- **A2A task** (aggregate): Tracks task identifier, monotonic `A2aTaskState`, status message, and artifacts across `send`, `sendSubscribe`, `get`, and `cancel`.
- **A2A provider**: Implements `ModelProvider`, `RoutableProvider`, and direct A2A async methods over an injected `A2aTransport` and `Ctx`.

## End

Every remote A2A task ends in a validated terminal state (`Completed`, `Canceled`, or `Failed`), closes its stream cleanly, and never leaks authentication secrets.

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | research-approval | during-writing | Research note carries owner approval and matching body hash. |
| 02 | 02-docs | after-writing | Every local link resolves and every fence balances. |
| 03 | 03-scenario-parity | after-story | Every Gherkin scenario maps cleanly to `a2a_acceptance.rs`. |

## Authority and boundaries

- This story owns `backends/foundation_ai/src/backends/a2a/` and its acceptance, unit, and integration tests.
- This story does not own JavaScript provider runtimes, local ACP coding harnesses, or multi-layer router presets.
- Story 04 has no visual user interface (UI) and requires no `design/` directory.
