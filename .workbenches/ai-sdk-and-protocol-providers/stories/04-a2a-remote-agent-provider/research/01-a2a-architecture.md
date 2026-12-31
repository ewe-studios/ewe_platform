---
approved: true
approved-by: user
approval-quote: "just finish them all, dont wait for my approval, its all approved"
session-id: bf40b5cc-a465-4b0e-be36-168790bad0d7
content-sha256: 198ebe3754810b96cc0415f210eacfd48b45764ef845215094c102322051da9d
---

# Story 04 Agent2Agent (A2A) architecture notes

## Owner decision

The owner approved Story 04 for direct implementation with quote `"just finish them all, dont wait for my approval, its all approved"` in session `bf40b5cc-a465-4b0e-be36-168790bad0d7`.
This note records the settled pure-Rust A2A design inside `backends/foundation_ai/src/backends/a2a/`.

## Transport and protocol alignment

- **Cross-platform outbound HTTP and SSE**: As recorded in workbench learning `L5`, outbound HTTP and Server-Sent Events (SSE) live in `foundation_netio::HttpClient` (`send_async`, `send_sse_async`, `send_sse`), not `foundation_http`.
- **ConnectRPC interop**: `foundation_connectrpc` (`JsonCodec`, `CodecFor`, `H1Transport`, `ClientOptions`, `ProcedureCodecs`, `ProtocolSelection`) serializes and deserializes A2A payloads and exposes ConnectRPC transport configuration on both native and `wasm32` (`wasm-fetch`).
- **Streaming without buffering**: Response status is checked before touching any body; discovery and unary calls bound reads with `collect_bytes_bounded(body, limit + 1)`; streaming calls consume incremental SSE events via `BoxedSseFutureStream` and `BoxedSseIterator` into `WakeableStream`.

## Authentication, state machine, and redaction

- **Explicit authentication**: `A2aAuthMode::None` is allowed solely for `discover_agent_card` when `allow_unauthenticated_discovery` is `true`. All task operations (`send_task`, `stream_task`, `get_task`, `cancel_task`, `Model::generate`, `Model::generate_async`, `Model::stream`) strictly require `ApiKeyHeader` or `BearerToken`.
- **Monotonic task states**: `A2aTaskState::validate_transition` enforces forward progress across `Submitted`, `Working`, `InputRequired`, and permanent terminal states (`Completed`, `Canceled`, `Failed`).
- **Secret redaction**: `A2aRedactor` scrubs raw, URL-encoded, Base64-encoded, and JSON-escaped credentials plus sensitive headers from all error surfaces, and `A2aAuthMode` redacts secrets in `Debug`.

## Database decision

Story 04 requires no database persistence (`plans/db/` omitted).
Cached Agent Cards and active task streams live in memory for the provider lifetime.
