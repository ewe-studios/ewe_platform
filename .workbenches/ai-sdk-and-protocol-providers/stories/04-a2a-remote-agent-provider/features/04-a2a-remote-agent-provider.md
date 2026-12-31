# Feature: Delegate remote tasks with Agent2Agent protocol

## Context

`foundation_ai` discovers and delegates work to remote agents speaking the Agent2Agent (A2A) protocol.
The provider discovers Agent Cards from well-known paths with bounded payload limits, enforces explicit authentication before task execution, and streams Server-Sent Events (SSE) updates into Valtron wakeable streams.
The implementation compiles on both native hosts and WebAssembly (`wasm32`) targets using `foundation_netio` and `foundation_connectrpc`.

## Scenarios

```gherkin
Feature: Delegate remote tasks with Agent2Agent protocol

  Rule: Agent Card discovery supports fallback paths and enforces size and schema limits

    Scenario: Primary well-known path discovers a valid Agent Card
      Given a remote A2A agent publishes a valid Agent Card at the primary well-known path
      When the caller runs Agent Card discovery
      Then the provider returns the parsed Agent Card with its capabilities and skills

    Scenario: Missing primary card falls back to secondary well-known path
      Given a remote A2A agent returns not found on the primary path and serves a card on the fallback path
      When the caller runs Agent Card discovery
      Then the provider falls back to the secondary path and returns the parsed Agent Card

    Scenario: Oversized or malformed Agent Card rejects cleanly
      Given a remote A2A agent returns an oversized or malformed Agent Card payload
      When the caller runs Agent Card discovery
      Then the provider rejects the card with a card limit or invalid agent card error

  Rule: Explicit authentication gates discovery and task execution while redacting all secrets

    Scenario: Unauthenticated discovery requires explicit opt-in
      Given an A2A provider uses none auth mode without and with public discovery opt-in
      When the caller runs Agent Card discovery for both configurations
      Then discovery rejects without opt-in and succeeds with explicit public discovery opt-in

    Scenario: Remote task execution rejects missing or none authentication
      Given an A2A provider has missing or none authentication even with public discovery enabled
      When the caller submits a remote task or opens a model stream
      Then the provider rejects execution with a missing authentication error before network dispatch

    Scenario: Remote errors redact bearer tokens and API key headers
      Given an A2A provider holds an explicit bearer token or API key header credential
      When a remote error or debug output includes those secret values
      Then the provider redacts every configured secret and sensitive header value

  Rule: Remote tasks execute unary and streaming flows with monotonic states, cancellation, and routing

    Scenario: Unary task send returns completed assistant message
      Given an initialized authenticated A2A provider targets a conforming remote agent
      When the caller sends a unary task through the A2A model
      Then the model returns the completed assistant message stamped by the injected clock

    Scenario: Streaming task delivers incremental status and artifact events into model stream
      Given an initialized authenticated A2A provider streams a remote task over SSE
      When the remote agent emits working status, artifact chunks, and final completed status
      Then the model stream delivers ordered assistant messages before finishing cleanly

    Scenario: Illegal backward task state transition fails the stream
      Given an active A2A task stream has already reached a terminal completed state
      When the remote agent emits another state transition after completion
      Then the task state machine rejects the illegal transition with an invalid state transition error

    Scenario: Task get cancel and router integration work end to end
      Given an authenticated A2A provider is registered inside a provider router
      When the caller queries task status, cancels an active task, and resolves the agent through the router
      Then task status and cancellation return valid snapshots and the router resolves the A2A model
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| Discover Agent Card | Behaviour | Caller calls `discover_agent_card`. | Fetches primary or fallback well-known card within `max_card_bytes` and caches validated metadata. |
| Validate A2A auth | Entity | Caller initializes provider or starts any remote task. | Blocks `None` on tasks and requires opt-in for unauthenticated discovery. |
| Send task | Behaviour | Caller invokes `send_task` or `Model::generate_async`. | Dispatches JSON-RPC `tasks/send` via `foundation_connectrpc::JsonCodec` and `foundation_netio`. |
| Stream task | Behaviour | Caller invokes `stream_task` or `Model::stream`. | Opens incremental SSE `tasks/sendSubscribe`, validates monotonic states, and streams into `WakeableStream`. |
| Query or cancel task | Behaviour | Caller invokes `get_task` or `cancel_task`. | Dispatches `tasks/get` or `tasks/cancel` and returns the updated `A2aTask` snapshot. |

## Scope

### Inside

- `AgentCard`, `AgentCapabilities`, `AgentSkill`, `AgentAuthentication`, `A2aTask`, `A2aTaskState`, `A2aMessage`, `A2aPart`, `A2aArtifact`, and `A2aStreamEvent`.
- `A2aAuthMode` (`ApiKeyHeader`, `BearerToken`, `None` with explicit public discovery opt-in) and redacted `Debug` / error scrubbing.
- `A2aConfig` with builder-configured timeouts, byte caps, queue capacity, discovery paths, and `A2aProtocolPreference` (`HttpJsonRpcSse` or `ConnectRpc`).
- `A2aTransport` trait and `FoundationNetioA2aTransport` built on `foundation_netio::HttpClient` and `foundation_connectrpc::{JsonCodec, H1Transport, ClientOptions}`.
- `A2aProvider`, `A2aModel`, and `A2aModelStream` implementing `ModelProvider`, `Model`, `RoutableProvider`, and Valtron `WakeableStream`.

### Outside

- JavaScript provider runtime and official model SDK adapters.
- Local ACP `stdio` coding harnesses.
- Visual user interface (UI) elements.

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Ordering | Primary discovery checks `/.well-known/agent.json` first and falls back to `/.well-known/agent-card.json` only on HTTP 404. |
| L2 | Bound | Discovery and streaming enforce `max_card_bytes`, `max_response_bytes`, `max_sse_event_bytes`, and `max_error_body_bytes` without buffering unbounded bodies. |
| L3 | Bound | Remote task execution always requires an explicit non-`None` `A2aAuthMode`. |
| L4 | Monotone | `A2aTaskState` transitions follow the state machine and never leave terminal states (`Completed`, `Canceled`, `Failed`). |
| L5 | Bound | Every error message and `Debug` representation redacts configured bearer tokens, API keys, and sensitive headers. |
| L6 | Linkage | `A2aProvider` integrates cleanly with `ModelProvider`, `Model`, `ModelStreamBox`, and `ProviderRouter` on native and `wasm32`. |

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | Zero remote task network calls execute when `A2aAuthMode` is missing or `None`. |
| I2 | Agent Card reads stop at `max_card_bytes + 1` and reject oversized payloads cleanly. |
| I3 | No state transition succeeds out of `Completed`, `Canceled`, or `Failed`. |
| I4 | Configured credentials never appear in `Debug` output or `A2aError` text. |
