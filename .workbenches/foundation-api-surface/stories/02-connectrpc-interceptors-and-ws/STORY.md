---
status: completed
completed: 2027-01-01
---

# Connect Remote Procedure Call (ConnectRPC) interceptors, WebSockets, and pooling

## Product goals

- `../../GOAL.md`

## Context

`foundation_connectrpc` implements the Connect Remote Procedure Call (ConnectRPC) protocol, gRPC, and gRPC-Web across HTTP version 1.1 (H1), HTTP version 2 (H2), HTTP version 3 (H3), WebSocket (WS), and WebAssembly (WASM).
Several gaps currently break symmetry across client, server, and transport layers.
Client interceptors execute on `POST` unary, server-streaming, and client-streaming calls, while idempotent `GET` unary calls and synchronous `bidi_stream` skip interceptors.
Lifecycle `CallHooks` and `Interceptor` sit apart without a bridge, while `TypedMiddleware` and `FrameMiddleware` remain internal to `MessageSink` and `MessageSource` and receive empty headers on the frame hook.
On WebSockets, `WsTransport` does not speak Connect framing cleanly and no `ConnectRpcServeWs` server adapter exists for `0x04` metadata envelopes or Durable Object (DO) hibernation attachments (`ConnectWsAttachment`).
`ErrorDetail` lacks typed serialization helpers, H2 and H3 transports lack multiplexed connection pools, `generate!` ignores unknown artifact filters, and `ConnectRpcServeH3` is missing from crate-root re-exports.

## Rust runtime

Valtron (`#[valtron::test]`)

## Owner's outcome

As an RPC author, I want complete client and server interceptors across GET and async `bidi_stream`, a `HooksInterceptor` bridge, exposed `TypedMiddleware` and `FrameMiddleware` with real headers, full-duplex ConnectRPC over WebSocket (`WsTransport`, `ConnectRpcServeWs`, `0x04` metadata, DO hibernation), typed `ErrorDetail`, multiplexed H2 and H3 pools, a strict `generate!` filter, and crate-root `ConnectRpcServeH3` export.

## Start

A ConnectRPC service and client communicate over H1, H2, H3, or WebSocket with configured interceptors, procedure middleware, codecs, and pools.

## Behaviours

- B1: Client idempotent `GET` unary calls run through `InterceptorChain::wrap_unary` and fall back cleanly to `POST` when required.
- B2: Client `bidi_stream` is asynchronous and opens through `InterceptorChain::wrap_streaming_client`, matching `server_stream` and `client_stream`.
- B3: `HooksInterceptor` adapts server and client lifecycle hooks into the `Interceptor` chain without duplicating dispatch logic.
- B4: `TypedMiddleware<T>` and `FrameMiddleware` are publicly configurable on `HandlerOptions` and `ClientOptions`, and `FrameMiddleware` receives real request and response headers.
- B5: `WsTransport` and `ConnectRpcServeWs` exchange Connect unary and streaming messages over WebSocket using `0x04` metadata envelopes for headers and end-stream trailers.
- B6: `ConnectWsAttachment` serializes and restores WebSocket procedure route, protocol, codec, compression, and headers across Durable Object hibernation wakeups.
- B7: `ErrorDetail` exposes typed encode and decode helpers alongside raw and structured error trace construction.
- B8: `H2Pool` and `H3Pool` multiplex concurrent RPC streams over shared H2 and H3 connections under configurable stream and idle limits.
- B9: `generate!` validates `{ server, client, common }` artifact names, rejects unknown names at compile time, and emits only requested arms.
- B10: `foundation_connectrpc` re-exports `ConnectRpcServeH3`, `ConnectRpcServeWs`, `HooksInterceptor`, `TypedMiddleware`, `FrameMiddleware`, `H2Pool`, and `H3Pool` at the crate root.

## Examples

### Example: Run interceptors, typed middleware, and multiplexed H2 calls end to end

A client enables HTTP `GET` for an idempotent procedure and opens a bidirectional stream with an authentication interceptor attached.
Both the `GET` unary call and the asynchronous `bidi_stream` call invoke the interceptor and attach authorization headers.
On the server, `HooksInterceptor` observes call start and finish, `TypedMiddleware` validates the decoded request message, and `FrameMiddleware` inspects the real request headers beside the encoded frame bytes.
Multiple concurrent RPCs reuse one `H2Pool` connection up to the configured stream limit.

#### Narratives

1. A client configures an authentication interceptor and calls an idempotent procedure via `GET`.
2. The `GET` call passes through `wrap_unary` and attaches the authentication header.
3. The client opens an async `bidi_stream` call, which passes through `wrap_streaming_client`.
4. The server runs `HooksInterceptor`, `FrameMiddleware` with real headers, and `TypedMiddleware` around the handler.
5. Concurrent client calls share one underlying H2 connection managed by `H2Pool`.

#### Activities

- Enforce client interceptor coverage: run unary `GET` and async `bidi_stream` through `InterceptorChain`.
- Expose procedure middleware: wire `TypedMiddleware` and `FrameMiddleware` with real headers into handlers and clients.
- Multiplex connections: reuse active H2 and H3 connections through `H2Pool` and `H3Pool`.

### Example: Stream bidirectional ConnectRPC over WebSocket with Durable Object hibernation

A client connects over `WsTransport` and sends an initial `0x04` metadata frame carrying procedure headers and codec selection, followed by Connect message envelopes.
`ConnectRpcServeWs` routes the WebSocket session, decodes `0x04` metadata, dispatches bidirectional frames, and persists `ConnectWsAttachment` on the hibernating socket.
When the Durable Object wakes from hibernation on a later WebSocket message, `ConnectWsAttachment` restores procedure context and streams the reply and final `0x04` end-stream trailers.

#### Narratives

1. `WsTransport` opens a WebSocket stream and transmits a `0x04` metadata frame plus Connect message envelopes.
2. `ConnectRpcServeWs` decodes the metadata frame and dispatches to the registered streaming handler.
3. The socket stores `ConnectWsAttachment` and enters hibernation between client messages.
4. On wakeup, the server restores context from `ConnectWsAttachment` and sends response frames and a `0x04` trailer frame.

#### Activities

- Speak Connect over WebSocket: exchange Connect frames and `0x04` metadata envelopes via `WsTransport` and `ConnectRpcServeWs`.
- Survive DO hibernation: save and restore `ConnectWsAttachment` state without dropping active procedure metadata.

## Entities and aggregates

- **InterceptorChain**: Ordered unary and streaming interceptor wrapper applied once at registration or client call setup.
- **HooksInterceptor**: `Interceptor` implementation bridging lifecycle start, finish, and error hooks.
- **ConnectWsAttachment**: Serializable WebSocket session attachment preserving procedure path, protocol, codec, and headers across DO hibernation.
- **H2Pool / H3Pool**: Multiplexed connection pool transports managing active stream counts and idle eviction.

## End

Every ConnectRPC call path honors interceptors, typed and frame middleware with real headers, and typed error details.
WebSocket ConnectRPC supports full-duplex framing with `0x04` metadata and DO hibernation, while `H2Pool`, `H3Pool`, `generate!`, and crate-root exports work seamlessly.

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | 01-interceptors-websockets-and-pooling | after-feature | Executable specification, unit tests, and transport tests pass for Feature 01. |
| 02 | 02-story-verification | after-story | Full story checks pass on required hosts. |

## Authority and boundaries

This story owns ConnectRPC client and server interceptor parity, `HooksInterceptor`, `TypedMiddleware`/`FrameMiddleware` exposure, `WsTransport`, `ConnectRpcServeWs`, `0x04` metadata, `ConnectWsAttachment`, typed `ErrorDetail`, `H2Pool`/`H3Pool`, `generate!` filter validation, and crate-root `ConnectRpcServeH3` re-export.
It leaves Cloudflare Durable Object host bindings (`HibernatingWsHub`) to Story 04 and MCP tool annotations (`#[mcp_tool]`) to Story 03.
