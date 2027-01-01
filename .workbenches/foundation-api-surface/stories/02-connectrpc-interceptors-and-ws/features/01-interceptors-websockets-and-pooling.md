# Feature: Interceptors, WebSockets, and connection pooling

## Context

`foundation_connectrpc` separates byte-level cross-cutting interceptors from procedure-level message middleware and underlying transports.
Every client call kind (`POST` unary, `GET` unary, server streaming, client streaming, and bidirectional streaming) must invoke registered interceptors consistently.
Every procedure must allow authors to attach `TypedMiddleware` and `FrameMiddleware` with access to actual request and response headers.
Over WebSocket (WS), Connect Remote Procedure Call (ConnectRPC) frames use standard Connect envelope flags plus a `0x04` metadata flag for headers and end-stream trailers so full-duplex streaming works over native sockets and Cloudflare Durable Object (DO) hibernation.
Over HTTP version 2 (H2) and HTTP version 3 (H3), multiplexed connection pools (`H2Pool` and `H3Pool`) share connections across concurrent requests instead of opening one Transmission Control Protocol (TCP) or Quick User Datagram Protocol Internet Connections (QUIC) connection per call.

## Scenarios

```gherkin
Feature: ConnectRPC interceptors, WebSockets, and connection pooling

  Rule: Client interceptors wrap idempotent GET unary calls and async bidirectional streaming calls

    Scenario: Idempotent GET unary call invokes client interceptors before transport open
      Given a ConnectRPC client configured with HTTP GET enabled and a recording Interceptor
      When the client invokes an idempotent NoSideEffects unary procedure
      Then the client sends an HTTP GET request
      And the Interceptor receives the UnaryCall headers and returns modified headers visible to the server

    Scenario: Async bidi_stream invokes streaming client interceptors
      Given a ConnectRPC client configured with a streaming Interceptor
      When the client awaits bidi_stream for a bidirectional procedure
      Then wrap_streaming_client runs before opening the transport stream
      And messages flow in both directions through the wrapped client connection

  Rule: HooksInterceptor and procedure middleware expose full lifecycle hooks and real headers

    Scenario: HooksInterceptor triggers start and completion hooks across unary and streaming calls
      Given a ConnectRPC router or client configured with HooksInterceptor
      When a unary call succeeds and a second call fails with a Connect error
      Then HooksInterceptor records call start, response metadata, and error code for each call

    Scenario: TypedMiddleware and FrameMiddleware execute with real headers on server and client
      Given a procedure registered with a TypedMiddleware and a FrameMiddleware
      When a client sends a request carrying custom request headers
      Then TypedMiddleware inspects and transforms the decoded message
      And FrameMiddleware receives the non-empty request headers on inbound frames and response headers on outbound frames

  Rule: ConnectRPC over WebSocket exchanges envelopes and 0x04 metadata with DO hibernation support

    Scenario: WsTransport and ConnectRpcServeWs complete unary and bidirectional streaming with 0x04 metadata frames
      Given a ConnectRPC router served through ConnectRpcServeWs and a client using WsTransport
      When the client opens a bidirectional stream sending request headers and multiple messages
      Then WsTransport encodes initial headers in a 0x04 metadata frame followed by data envelopes
      And ConnectRpcServeWs dispatches the messages and returns response headers, message frames, and a 0x04 end-stream trailer frame

    Scenario: ConnectWsAttachment survives Durable Object hibernation round-trip
      Given an active ConnectRPC WebSocket session represented by ConnectWsAttachment
      When the attachment serializes before hibernation and restores upon a new WebSocket message
      Then the restored session preserves procedure path, protocol kind, codec name, compression setting, and headers

  Rule: ErrorDetail supports typed encoding and decoding round-trips

    Scenario: Structured ErrorDetail encodes and decodes with type URL preservation
      Given a typed error detail payload with a protobuf or JSON schema type URL
      When the server attaches the ErrorDetail to a ConnectError and sends it to a client
      Then the client receives the ConnectError and decodes the typed detail payload without loss

  Rule: Multiplexed H2Pool and H3Pool share connections across concurrent RPC streams

    Scenario: H2Pool reuses one H2 connection for concurrent streams up to the configured limit
      Given an H2Pool configured with max concurrent streams per connection equal to 4
      When a client issues 4 concurrent RPC calls to the same authority
      Then all 4 streams multiplex over 1 underlying TCP connection
      And a 5th concurrent call opens a second pooled connection or waits according to pool policy

    Scenario: H3Pool reuses one QUIC connection for concurrent streams and evicts expired idle connections
      Given an H3Pool using the injected context clock and a configured idle timeout
      When a client issues concurrent RPC calls to the same authority
      Then streams multiplex over one QUIC connection
      And advancing the simulated clock past the idle timeout closes the idle connection cleanly

  Rule: Macro artifact filtering and crate-root exports match documented public surface

    Scenario: generate! rejects invalid artifact names and filters server and client arms strictly
      Given a ConnectRPC descriptor macro from a service definition crate
      When a downstream crate invokes generate! with only server, only client, or an invalid artifact identifier
      Then server emits only common and server items, client emits only common and client items, and invalid identifiers fail compilation with a clear error

    Scenario: ConnectRpcServeH3 and new public types import directly from foundation_connectrpc root
      Given a binary crate depending only on foundation_connectrpc
      When the crate imports ConnectRpcServeH3, ConnectRpcServeWs, HooksInterceptor, TypedMiddleware, FrameMiddleware, H2Pool, and H3Pool from the crate root
      Then the crate compiles without deep internal module paths
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| Wrap GET unary call | Behaviour | A client invokes a `NoSideEffects` unary method with `GET` enabled. | Passes `UnaryCall` through `InterceptorChain::wrap_unary` and appends query-encoded payload and interceptor headers before transport open. |
| Wrap async bidi call | Behaviour | A client awaits `bidi_stream`. | Invokes `InterceptorChain::wrap_streaming_client` asynchronously to open and wrap the `ClientConn` before returning `BidiStream`. |
| Bridge lifecycle hooks | Behaviour | An RPC starts or finishes through `HooksInterceptor`. | Runs `on_start`, `on_success`, or `on_error` callbacks around unary and streaming calls. |
| Filter typed and frame layers | Entity | A message enters or exits `MessageSink` or `MessageSource`. | Runs `TypedMiddleware` on decoded `T` and `FrameMiddleware` on encoded bytes together with actual `SimpleHeaders`. |
| Frame Connect WebSocket | Behaviour | `WsTransport` or `ConnectRpcServeWs` sends headers, messages, or trailers. | Encodes and decodes `0x04` metadata frames alongside Connect `0x00`/`0x01`/`0x02` frames. |
| Checkpoint WS session | Entity | A WebSocket session hibernates on a Durable Object. | Serializes and restores `ConnectWsAttachment` holding procedure metadata and headers. |
| Multiplex pooled transport | Entity | A client opens an H2 or H3 stream through `H2Pool` or `H3Pool`. | Leases a stream slot on an existing live connection for the authority or creates a new connection if needed. |

## Scope

This feature covers `foundation_connectrpc` client/server interceptors, `HooksInterceptor`, `TypedMiddleware`/`FrameMiddleware` exposure with real headers, `WsTransport`, `ConnectRpcServeWs`, `ConnectWsAttachment`, typed `ErrorDetail`, `H2Pool`, `H3Pool`, crate-root re-exports, and the `generate!` filter fix in `foundation_macros`.
Cloudflare Worker DO host adapters (`foundation_cloudflare_ext`) and MCP tool registration (`foundation_mcp`) belong to later stories.

### Data models

| Model | Data and rules | Who controls it |
| --- | --- | --- |
| WsFrameHeader | Connect-over-WS envelope header (`flags` byte including `0x04` metadata flag + 4-byte big-endian length). | `foundation_connectrpc` WS codec |
| ConnectWsAttachment | Serializable record of `procedure`, `protocol`, `codec_name`, `compression`, and `headers`. | `ConnectRpcServeWs` |
| PoolConfig | Configurable `max_connections_per_host`, `max_concurrent_streams`, `idle_timeout`, and `acquire_timeout`. | `H2Pool` / `H3Pool` |

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Authority | Every client RPC call path (`POST` unary, `GET` unary, `server_stream`, `client_stream`, `bidi_stream`) runs the configured `InterceptorChain` before opening a transport stream. |
| L2 | Linkage | `FrameMiddleware::on_send` and `on_receive` always receive the call's actual `SimpleHeaders` rather than an empty header map. |
| L3 | Linkage | WebSocket `0x04` metadata frames carry JSON or binary encoded key-value headers and trailers cleanly separated from `0x00`/`0x01`/`0x02` message envelopes. |
| L4 | Bound | `H2Pool` and `H3Pool` never exceed `max_concurrent_streams` on a single connection or `max_connections_per_host` per authority, and expire idle connections using the injected context clock. |
| L5 | Authority | `generate!` accepts only `common`, `server`, and `client` artifact selectors and fails compilation on any unknown token. |

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | `bidi_stream` is `async fn` and composes with `InterceptorChain::wrap_streaming_client` on both native and WASM clients. |
| I2 | `WsTransport` and `ConnectRpcServeWs` interoperate bidirectionally across unary and streaming procedures. |
| I3 | `ErrorDetail` round-trips raw bytes, protobuf messages (under `proto`), and JSON error details without losing `type_url`. |
| I4 | `ConnectRpcServeH3` and all new Story 02 types are reachable directly from `foundation_connectrpc::*`. |
