# Plan for 04-a2a-remote-agent-provider

## Scope

This plan specifies the pure-Rust Agent2Agent (A2A) remote agent provider under `backends/foundation_ai/src/backends/a2a/` for [the A2A feature](../../../features/04-a2a-remote-agent-provider.md).

- **Affected crate**: `backends/foundation_ai` (`src/backends/a2a/`, `src/backends/mod.rs`, `src/types/base_types.rs`, and `tests/a2a_*.rs`).
- **Cross-platform transport**: `FoundationNetioA2aTransport` runs on `foundation_netio::HttpClient` (`send_async`, `send_sse_async`, `send_sse`) and `foundation_connectrpc::{JsonCodec, H1Transport, ClientOptions}` across native and `wasm32`.

## Models and research

- Data models follow [the A2A data models](../../data-models/04-a2a-remote-agent-provider.md).
- Architecture decisions follow [the approved A2A research note](../../../research/01-a2a-architecture.md).

## Code layout

| File path | Responsibility |
| --- | --- |
| `backends/foundation_ai/src/backends/a2a/mod.rs` | Public module exports |
| `backends/foundation_ai/src/backends/a2a/error.rs` | `A2aError` categories and `A2aRedactor` secret scrubber |
| `backends/foundation_ai/src/backends/a2a/types.rs` | `AgentCard`, `A2aTask`, `A2aTaskState`, `A2aMessage`, `A2aPart`, `A2aArtifact`, `A2aStreamEvent`, ConnectRPC `JsonCodec` helpers |
| `backends/foundation_ai/src/backends/a2a/config.rs` | `A2aAuthMode`, `A2aProtocolPreference`, `A2aConfig`, discovery and execution validation |
| `backends/foundation_ai/src/backends/a2a/transport.rs` | `A2aTransport`, `A2aTaskStream`, `FoundationNetioA2aTransport` |
| `backends/foundation_ai/src/backends/a2a/provider.rs` | `A2aProvider`, `A2aModel`, `A2aModelStream` (`ModelProvider`, `Model`, `RoutableProvider`, `WakeableStream`) |
| `backends/foundation_ai/tests/a2a_acceptance.rs` | Executable specification for all 10 Story 04 scenarios |
| `backends/foundation_ai/tests/a2a_units.rs` | `proptest` Agent Card, SSE event, state machine, auth, and redaction unit tests |
| `backends/foundation_ai/tests/a2a_integration.rs` | Real loopback TCP HTTP/SSE mock A2A agent server end-to-end discovery, delegation, streaming, and router tests |

## Executable specification

```text
acceptance-source: backends/foundation_ai/tests/a2a_acceptance.rs
acceptance-package: foundation_ai
acceptance-target: a2a_acceptance
```

| Scenario | Rust test |
| --- | --- |
| Primary well-known path discovers a valid Agent Card | `a2a_host::primary_well_known_path_discovers_a_valid_agent_card` |
| Missing primary card falls back to secondary well-known path | `a2a_host::missing_primary_card_falls_back_to_secondary_well_known_path` |
| Oversized or malformed Agent Card rejects cleanly | `a2a_host::oversized_or_malformed_agent_card_rejects_cleanly` |
| Unauthenticated discovery requires explicit opt-in | `a2a_host::unauthenticated_discovery_requires_explicit_opt_in` |
| Remote task execution rejects missing or none authentication | `a2a_host::remote_task_execution_rejects_missing_or_none_authentication` |
| Remote errors redact bearer tokens and API key headers | `a2a_host::remote_errors_redact_bearer_tokens_and_api_key_headers` |
| Unary task send returns completed assistant message | `a2a_host::unary_task_send_returns_completed_assistant_message` |
| Streaming task delivers incremental status and artifact events into model stream | `a2a_host::streaming_task_delivers_incremental_status_and_artifact_events_into_model_stream` |
| Illegal backward task state transition fails the stream | `a2a_host::illegal_backward_task_state_transition_fails_the_stream` |
| Task get cancel and router integration work end to end | `a2a_host::task_get_cancel_and_router_integration_work_end_to_end` |

## Owner approval

- **Decision**: Approved by owner (`"just finish them all, dont wait for my approval, its all approved"`, session `bf40b5cc-a465-4b0e-be36-168790bad0d7`).
