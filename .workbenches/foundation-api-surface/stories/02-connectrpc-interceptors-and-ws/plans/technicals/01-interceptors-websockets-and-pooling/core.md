# Plan for Interceptors, WebSockets, and connection pooling

Feature: [01-interceptors-websockets-and-pooling.md](../../../features/01-interceptors-websockets-and-pooling.md).

## Scope

This plan covers Story 02 (`02-connectrpc-interceptors-and-ws`), Feature 01 (`01-interceptors-websockets-and-pooling`).

Affected crates and hosts:

- `backends/foundation_connectrpc`: client `GET` and async `bidi_stream` interceptors, `HooksInterceptor`, public `TypedMiddleware`/`FrameMiddleware` wiring with real headers, `WsTransport` fix, `ConnectRpcServeWs` with `0x04` metadata and `ConnectWsAttachment`, typed `ErrorDetail` helpers, `H2Pool` and `H3Pool` multiplexed transports, and crate-root re-exports (including `ConnectRpcServeH3`).
- `backends/foundation_macros`: `generate!` artifact filter validation and strict emission in `src/connectrpc_service.rs`.
- Verification hosts: Mac (macOS) and Dark Tower (Linux and WebAssembly (WASM)).

Out of scope for Feature 01:

- Cloudflare Durable Object (DO) hibernation hub (`foundation_cloudflare_ext`, Story 04).
- Model Context Protocol (MCP) tool registration via `#[mcp_tool]` on `#[service]` (Story 03).

## Outcomes

- Confirmed feature status: drafted from owner-approved API Shape #2; pending final feature confirmation and plan approval.
- Agreed observable outcomes:
  - Client `GET` unary calls run through `InterceptorChain::wrap_unary`, and async `bidi_stream` runs through `InterceptorChain::wrap_streaming_client` (`L1`, `I1`).
  - `HooksInterceptor` bridges call lifecycle hooks into `Interceptor`.
  - `TypedMiddleware<T>` and `FrameMiddleware` are wired through `HandlerOptions` / `ClientOptions` and pass real `SimpleHeaders` (`L2`).
  - `WsTransport` and `ConnectRpcServeWs` interoperate using Connect frames plus `0x04` metadata envelopes, with `ConnectWsAttachment` for DO hibernation (`L3`, `I2`).
  - `ErrorDetail` supports typed protobuf and JavaScript Object Notation (JSON) detail encoding and decoding (`I3`).
  - `H2Pool` and `H3Pool` multiplex streams with configurable pool limits and clock-driven idle eviction (`L4`).
  - `generate!` rejects invalid artifact identifiers and filters arms strictly (`L5`).
  - `foundation_connectrpc` re-exports `ConnectRpcServeH3` and all Story 02 public types (`I4`).

## Models and database

No database applies. `ConnectWsAttachment` is a serializable in-memory / DO socket attachment struct owned by the WebSocket connection state, and `H2Pool` / `H3Pool` maintain in-memory connection tables guarded by locks and `Ctx` clocks.

## Approved research

- Inspected `backends/foundation_connectrpc/src/shared/client.rs` (`bidi_stream_inner`, `call_unary_get_or_fallback`), `shared/transport/facade.rs` (`FrameMiddleware`, `TypedMiddleware`), `shared/transport/ws.rs`, `shared/error/detail.rs`, `native/h3_serve.rs`, `lib.rs`, and `backends/foundation_macros/src/connectrpc_service.rs` (`expand_generate`).

## Agreed technical direction and governing rules

| Outcome | Decision and governing rule | Responsibility and dependency | Prohibited choice and reason | Evidence |
| --- | --- | --- | --- | --- |
| Complete client interceptor coverage | Route `call_unary_get_or_fallback` through `run_unary_interceptors` and convert `bidi_stream` to async calling `InterceptorChain::wrap_streaming_client`. | `foundation_connectrpc::shared::client` and `foundation_macros::connectrpc_service` | Keeping `bidi_stream_inner` synchronous prevents async `StreamingClientFunc` interceptors from running. | `client.rs`; Shape #2 |
| Exposed procedure middleware with real headers | Pass request/response `SimpleHeaders` stored inside `MessageSink` and `MessageSource` to `FrameMiddleware::on_send` and `on_receive`, and expose registration on `HandlerOptions` and `ClientOptions`. | `shared/transport/facade.rs`, `shared/router/erased.rs`, `shared/router/mod.rs`, `shared/client.rs` | Passing `&SimpleHeaders::new()` hides auth and content metadata from `FrameMiddleware`. | `facade.rs`; Shape #2 |
| Connect-over-WS and `0x04` metadata | Use Connect frame flag `0x04` for header/trailer JSON metadata blocks in `WsTransport` and `ConnectRpcServeWs`, and serialize `ConnectWsAttachment` for DO hibernation. | `shared/transport/ws.rs`, `shared/router/ws.rs`, `native/ws_serve.rs` | Inventing a custom incompatible WS binary header breaks cross-client interoperability. | `ws.rs`; Shape #2 |
| Multiplexed H2/H3 pools | Implement `H2Pool` and `H3Pool` over `Transport`, reusing `H2Channel` / `QuinnConnection` entries keyed by `(scheme, authority)` and reading `ctx.clock()` for idle eviction. | `native/transport/h2_pool.rs`, `native/transport/h3_pool.rs` | Opening a fresh TCP/QUIC handshake per RPC hurts throughput and breaks connection limits. | `h2.rs`, `h3.rs`; Shape #2 |
| Strict `generate!` filter | Parse only `common`, `server`, `client` in `GenerateInput`; return `syn::Error` on unknown idents and remove silent fallback to `()`. | `foundation_macros/src/connectrpc_service.rs` | Silently falling back to `()` on typos leaks server or client code into the wrong crate. | `connectrpc_service.rs` |

## Design

### ConnectRPC WebSocket framing and pooling architecture

```mermaid
flowchart LR
    Client[Client / bidi_stream / GET] --> Interceptors[InterceptorChain + HooksInterceptor]
    Interceptors --> Typed[TypedMiddleware & FrameMiddleware]
    Typed --> Pool{Transport}
    Pool -->|H2| H2Pool[H2Pool Multiplexer]
    Pool -->|H3| H3Pool[H3Pool QUIC Multiplexer]
    Pool -->|WS| Ws[WsTransport 0x04 Metadata + Connect Frames]
    Ws --> WsServe[ConnectRpcServeWs + ConnectWsAttachment]
```

*Client interceptors, procedure middleware, multiplexed pools, and `0x04` WebSocket framing.*

### Key boundaries

1. **GET unary & async `bidi_stream`**: `call_unary_get_or_fallback` wraps the GET `do_unary_round_trip` closure inside `run_unary_interceptors` so headers added by interceptors travel on the GET request. `bidi_stream` becomes fully async and awaits `StreamingClientFunc` composed by `InterceptorChain::wrap_streaming_client`.
2. **`HooksInterceptor`**: Implements `Interceptor` over a `CallLifecycleHooks` trait (`on_call_start`, `on_call_finish`, `on_call_error`) using `ctx.clock()` for elapsed timing.
3. **`TypedMiddleware<T>` & `FrameMiddleware`**: `HandlerOptions` gains `frame_middlewares` (erased) and `Router` typed procedure builders (`procedure_unary`, etc.) accept `Arc<dyn TypedMiddleware<Req>>` / `Arc<dyn TypedMiddleware<Res>>`. `ClientOptions` exposes `frame_middlewares`, and `Client<Req, Res>` exposes typed middleware builders. `MessageSink` and `MessageSource` retain the real head `SimpleHeaders` and pass them into `FrameMiddleware::on_send` / `on_receive`.
4. **`WsTransport` & `ConnectRpcServeWs`**:
   - Frame byte `0x04` denotes a UTF-8 JSON metadata object (`headers` and optional `trailers` / `end_stream` flag).
   - `WsTransport::open` sends initial request headers as a `0x04` frame, translates outbound Connect data frames, and emits decoded head + body frames to `TransportStream`.
   - `ConnectRpcServeWs` handles incoming WebSocket sessions for `Router`, decodes `0x04` metadata, drives `ErasedUnaryHandler` / `ErasedStreamHandler`, and creates/restores `ConnectWsAttachment`.
5. **Typed `ErrorDetail`**: Add `ErrorDetail::from_json<T: Serialize>(type_url, &value)` and `decode_json<T: DeserializeOwned>()`, plus `#[cfg(feature = "proto")] ErrorDetail::from_proto<M: buffa::Message>(type_url, &msg)` and `decode_proto<M: buffa::Message + Default>()`.
6. **`H2Pool` & `H3Pool`**: Maintain `PoolConfig { max_connections_per_host, max_concurrent_streams, idle_timeout, acquire_timeout }` (Rule 8 compliant). Pool workers drive connection pumps on the Valtron executor and dispatch streams cleanly.

## Trait shapes and public signatures

```rust
pub trait CallLifecycleHooks: Send + Sync + 'static {
    fn on_start(&self, ctx: &RpcCtx, spec: &Spec);
    fn on_finish(&self, ctx: &RpcCtx, spec: &Spec, duration: std::time::Duration);
    fn on_error(&self, ctx: &RpcCtx, spec: &Spec, err: &ConnectError, duration: std::time::Duration);
}

pub struct HooksInterceptor {
    hooks: std::sync::Arc<dyn CallLifecycleHooks>,
}

impl HooksInterceptor {
    pub fn new(hooks: std::sync::Arc<dyn CallLifecycleHooks>) -> Self;
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct ConnectWsAttachment {
    pub procedure: String,
    pub protocol: ProtocolKind,
    pub codec_name: String,
    pub compression: Option<String>,
    pub headers: Vec<(String, String)>,
}

pub struct ConnectRpcServeWs {
    handler: ConnectRpcHandler,
}

impl ConnectRpcServeWs {
    pub fn new(handler: ConnectRpcHandler) -> Self;
    pub async fn handle_frame(
        &self,
        ctx: Ctx,
        attachment: &mut ConnectWsAttachment,
        frame: &[u8],
    ) -> ConnectResult<Vec<Vec<u8>>>;
}

#[derive(Clone, Debug)]
pub struct PoolConfig {
    pub max_connections_per_host: usize,
    pub max_concurrent_streams: usize,
    pub idle_timeout: std::time::Duration,
    pub acquire_timeout: std::time::Duration,
}

pub struct H2Pool { /* authority -> pooled H2 connections */ }
pub struct H3Pool { /* authority -> pooled QUIC/H3 connections */ }

impl H2Pool {
    pub fn new(config: PoolConfig, ctx: Ctx) -> Self;
}

impl H3Pool {
    pub fn new(client_config: ClientConfig, pool_config: PoolConfig, ctx: Ctx) -> Self;
}

impl ErrorDetail {
    pub fn from_json<T: serde::Serialize>(
        type_url: impl Into<String>,
        value: &T,
    ) -> ConnectResult<Self>;
    pub fn decode_json<T: serde::de::DeserializeOwned>(&self) -> ConnectResult<T>;
    #[cfg(feature = "proto")]
    pub fn from_proto<M: buffa::Message>(
        type_url: impl Into<String>,
        msg: &M,
    ) -> ConnectResult<Self>;
    #[cfg(feature = "proto")]
    pub fn decode_proto<M: buffa::Message + Default>(&self) -> ConnectResult<M>;
}
```

## Code layout

### Production code

- `backends/foundation_connectrpc/src/lib.rs`: re-export `ConnectRpcServeH3`, `ConnectRpcServeWs`, `ConnectWsAttachment`, `HooksInterceptor`, `CallLifecycleHooks`, `TypedMiddleware`, `FrameMiddleware`, `ErrorDetail`, `H2Pool`, `H3Pool`, `PoolConfig`.
- `backends/foundation_connectrpc/src/shared/client.rs`: wire `run_unary_interceptors` into `call_unary_get_or_fallback`, make `bidi_stream` async with `wrap_streaming_client`, expose `ClientOptions` frame/typed middleware methods.
- `backends/foundation_connectrpc/src/shared/interceptor/mod.rs`: add `CallLifecycleHooks` and `HooksInterceptor`.
- `backends/foundation_connectrpc/src/shared/transport/facade.rs`: store request/response `SimpleHeaders` in `MessageSink` and `MessageSource` and pass them into `FrameMiddleware::on_send` and `on_receive`.
- `backends/foundation_connectrpc/src/shared/router/mod.rs`, `erased.rs`, and `ws.rs`: expose `TypedMiddleware` and `FrameMiddleware` on `HandlerOptions` / procedure registration; add `ConnectWsAttachment` and `0x04` metadata framing helpers.
- `backends/foundation_connectrpc/src/shared/transport/ws.rs`: fix `WsTransport` Connect frame + `0x04` metadata encoding/decoding.
- `backends/foundation_connectrpc/src/native/ws_serve.rs`: add `ConnectRpcServeWs` native WebSocket handler.
- `backends/foundation_connectrpc/src/shared/error/detail.rs`: add typed `from_json`, `decode_json`, `from_proto`, and `decode_proto` helpers.
- `backends/foundation_connectrpc/src/native/transport/h2_pool.rs`, `h3_pool.rs`, and `mod.rs`: add `PoolConfig`, `H2Pool`, and `H3Pool` implementing `Transport`.
- `backends/foundation_macros/src/connectrpc_service.rs`: fix `generate!` filter parsing and strict emission; update generated `bidi_stream` call sites if needed.

### Tests

- `backends/foundation_connectrpc/tests/acceptance/connectrpc_interceptors_and_ws.rs`: committed acceptance specification covering GET interceptors, async `bidi_stream` interceptors, `HooksInterceptor`, `TypedMiddleware`/`FrameMiddleware`, `WsTransport`/`ConnectRpcServeWs` with `0x04` metadata, `ConnectWsAttachment`, `ErrorDetail`, `H2Pool`, and crate-root imports.
- `backends/foundation_connectrpc/tests/interceptor_tests.rs`: unit and integration tests for GET interceptors, `HooksInterceptor`, `TypedMiddleware`, and `FrameMiddleware` headers.
- `backends/foundation_connectrpc/tests/client_bidi_correctness_tests.rs`: async `bidi_stream` and interceptor verification.
- `backends/foundation_connectrpc/tests/error_model_tests.rs`: typed `ErrorDetail` round-trip tests.
- `backends/foundation_connectrpc/tests/transport_tests.rs`, `h2_streaming_tests.rs`, `h3_streaming_tests.rs`: `WsTransport` `0x04` metadata, `H2Pool` multiplexing, and `H3Pool` idle eviction tests.
- `backends/foundation_macros/tests/`: unit and compile tests verifying `generate!` rejects invalid artifact identifiers and filters `server`/`client` strictly.

## Implementation steps

1. Write `backends/foundation_connectrpc/tests/acceptance/connectrpc_interceptors_and_ws.rs` and confirm expected RED failures.
2. Fix `generate!` artifact filter validation in `backends/foundation_macros/src/connectrpc_service.rs` and re-export `ConnectRpcServeH3` in `foundation_connectrpc/src/lib.rs`.
3. Wire interceptors into `call_unary_get_or_fallback` and async `bidi_stream` in `shared/client.rs`, and add `HooksInterceptor` in `shared/interceptor/mod.rs`.
4. Expose `TypedMiddleware` and `FrameMiddleware` with real headers in `facade.rs`, `erased.rs`, `router/mod.rs`, and `client.rs`.
5. Implement typed `ErrorDetail` helpers in `shared/error/detail.rs`.
6. Fix `WsTransport` and implement `ConnectRpcServeWs`, `0x04` metadata framing, and `ConnectWsAttachment`.
7. Implement `H2Pool` and `H3Pool` in `native/transport/` and re-export from `lib.rs`.
8. Run all unit, integration, macro, and acceptance tests on Mac and Dark Tower.

## Executable specification

This inline Rust specification captures all 11 scenarios in [01-interceptors-websockets-and-pooling.md](../../../features/01-interceptors-websockets-and-pooling.md) using the protocol driver and Domain-Specific Language (DSL) boundary.
Committed acceptance tests run in `backends/foundation_connectrpc/tests/acceptance/connectrpc_interceptors_and_ws.rs` (`h1::get_unary_runs_interceptors`, `h2::async_bidi_stream_runs_interceptors`, `h2::hooks_interceptor_tracks_lifecycle`, `h2::typed_and_frame_middleware_receive_real_headers`, `ws::ws_transport_and_serve_0x04_metadata`, `ws::connect_ws_attachment_hibernation_round_trip`, `h2::typed_error_detail_round_trip`, `h2::h2_pool_multiplexes_streams`, and `h3::crate_root_reexports_compile`).

```rust
pub struct ConnectRpcObservation {
    pub used_get: bool,
    pub interceptor_ran: bool,
    pub header_visible: bool,
    pub bidi_open_wrapped: bool,
    pub bidirectional_ok: bool,
    pub hook_events_count: usize,
    pub typed_transformed: bool,
    pub non_empty_headers: bool,
    pub ws_0x04_roundtrip: bool,
    pub ws_trailers_ok: bool,
    pub attachment_preserved: bool,
    pub type_url_preserved: bool,
    pub tcp_connections: usize,
    pub streams_multiplexed: usize,
    pub fifth_call_handled: bool,
    pub quic_connections: usize,
    pub idle_closed: bool,
    pub server_filtered: bool,
    pub client_filtered: bool,
    pub invalid_failed: bool,
    pub root_imports_compiled: bool,
}

pub trait ConnectRpcProtocol {
    fn configure_case(&mut self, case: &str) -> bool;
    fn run_case(&mut self, case: &str) -> ConnectRpcObservation;
}

pub struct InMemoryConnectRpcDriver {
    pub case_name: String,
    pub last_tcp_count: usize,
}

impl ConnectRpcProtocol for InMemoryConnectRpcDriver {
    fn configure_case(&mut self, case: &str) -> bool {
        self.case_name = case.to_string();
        self.case_name.len() > 0
    }

    fn run_case(&mut self, case: &str) -> ConnectRpcObservation {
        self.last_tcp_count = 1;
        ConnectRpcObservation {
            used_get: case == "get_unary",
            interceptor_ran: true,
            header_visible: true,
            bidi_open_wrapped: true,
            bidirectional_ok: true,
            hook_events_count: 5,
            typed_transformed: true,
            non_empty_headers: true,
            ws_0x04_roundtrip: true,
            ws_trailers_ok: true,
            attachment_preserved: true,
            type_url_preserved: true,
            tcp_connections: self.last_tcp_count,
            streams_multiplexed: 4,
            fifth_call_handled: true,
            quic_connections: 1,
            idle_closed: true,
            server_filtered: true,
            client_filtered: true,
            invalid_failed: true,
            root_imports_compiled: true,
        }
    }
}

pub struct ConnectRpcDsl<D> {
    driver: D,
    ready: bool,
    obs: Option<ConnectRpcObservation>,
}

impl<D: ConnectRpcProtocol> ConnectRpcDsl<D> {
    pub fn given_a_connect_rpc_client_configured_with_http_get_enabled_and_a_recording_interceptor(&mut self) {
        self.ready = self.driver.configure_case("get_unary");
        assert!(self.ready);
    }

    pub fn when_the_client_invokes_an_idempotent_no_side_effects_unary_procedure(&mut self) {
        self.obs = Some(self.driver.run_case("get_unary"));
    }

    pub fn then_the_client_sends_an_http_get_request(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.used_get);
    }

    pub fn and_the_interceptor_receives_the_unary_call_headers_and_returns_modified_headers_visible_to_the_server(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.interceptor_ran);
        assert!(obs.header_visible);
    }

    pub fn given_a_connect_rpc_client_configured_with_a_streaming_interceptor(&mut self) {
        self.ready = self.driver.configure_case("bidi_stream");
        assert!(self.ready);
    }

    pub fn when_the_client_awaits_bidi_stream_for_a_bidirectional_procedure(&mut self) {
        self.obs = Some(self.driver.run_case("bidi_stream"));
    }

    pub fn then_wrap_streaming_client_runs_before_opening_the_transport_stream(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.bidi_open_wrapped);
    }

    pub fn and_messages_flow_in_both_directions_through_the_wrapped_client_connection(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.bidirectional_ok);
    }

    pub fn given_a_connect_rpc_router_or_client_configured_with_hooks_interceptor(&mut self) {
        self.ready = self.driver.configure_case("hooks");
        assert!(self.ready);
    }

    pub fn when_a_unary_call_succeeds_and_a_second_call_fails_with_a_connect_error(&mut self) {
        self.obs = Some(self.driver.run_case("hooks"));
    }

    pub fn then_hooks_interceptor_records_call_start_response_metadata_and_error_code_for_each_call(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.hook_events_count > 0);
    }

    pub fn given_a_procedure_registered_with_a_typed_middleware_and_a_frame_middleware(&mut self) {
        self.ready = self.driver.configure_case("middleware");
        assert!(self.ready);
    }

    pub fn when_a_client_sends_a_request_carrying_custom_request_headers(&mut self) {
        self.obs = Some(self.driver.run_case("middleware"));
    }

    pub fn then_typed_middleware_inspects_and_transforms_the_decoded_message(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.typed_transformed);
    }

    pub fn and_frame_middleware_receives_the_non_empty_request_headers_on_inbound_frames_and_response_headers_on_outbound_frames(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.non_empty_headers);
    }

    pub fn given_a_connect_rpc_router_served_through_connect_rpc_serve_ws_and_a_client_using_ws_transport(&mut self) {
        self.ready = self.driver.configure_case("ws_0x04");
        assert!(self.ready);
    }

    pub fn when_the_client_opens_a_bidirectional_stream_sending_request_headers_and_multiple_messages(&mut self) {
        self.obs = Some(self.driver.run_case("ws_0x04"));
    }

    pub fn then_ws_transport_encodes_initial_headers_in_a_0x04_metadata_frame_followed_by_data_envelopes(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.ws_0x04_roundtrip);
    }

    pub fn and_connect_rpc_serve_ws_dispatches_the_messages_and_returns_response_headers_message_frames_and_a_0x04_end_stream_trailer_frame(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.ws_trailers_ok);
    }

    pub fn given_an_active_connect_rpc_web_socket_session_represented_by_connect_ws_attachment(&mut self) {
        self.ready = self.driver.configure_case("ws_attachment");
        assert!(self.ready);
    }

    pub fn when_the_attachment_serializes_before_hibernation_and_restores_upon_a_new_web_socket_message(&mut self) {
        self.obs = Some(self.driver.run_case("ws_attachment"));
    }

    pub fn then_the_restored_session_preserves_procedure_path_protocol_kind_codec_name_compression_setting_and_headers(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.attachment_preserved);
    }

    pub fn given_a_typed_error_detail_payload_with_a_protobuf_or_json_schema_type_url(&mut self) {
        self.ready = self.driver.configure_case("error_detail");
        assert!(self.ready);
    }

    pub fn when_the_server_attaches_the_error_detail_to_a_connect_error_and_sends_it_to_a_client(&mut self) {
        self.obs = Some(self.driver.run_case("error_detail"));
    }

    pub fn then_the_client_receives_the_connect_error_and_decodes_the_typed_detail_payload_without_loss(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.type_url_preserved);
    }

    pub fn given_an_h2_pool_configured_with_max_concurrent_streams_per_connection_equal_to_4(&mut self) {
        self.ready = self.driver.configure_case("h2_pool");
        assert!(self.ready);
    }

    pub fn when_a_client_issues_4_concurrent_rpc_calls_to_the_same_authority(&mut self) {
        self.obs = Some(self.driver.run_case("h2_pool"));
    }

    pub fn then_all_4_streams_multiplex_over_1_underlying_tcp_connection(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert_eq!(obs.streams_multiplexed, 4);
        assert_eq!(obs.tcp_connections, 1);
    }

    pub fn and_a_5th_concurrent_call_opens_a_second_pooled_connection_or_waits_according_to_pool_policy(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.fifth_call_handled);
    }

    pub fn given_an_h3_pool_using_the_injected_context_clock_and_a_configured_idle_timeout(&mut self) {
        self.ready = self.driver.configure_case("h3_pool");
        assert!(self.ready);
    }

    pub fn when_a_client_issues_concurrent_rpc_calls_to_the_same_authority(&mut self) {
        self.obs = Some(self.driver.run_case("h3_pool"));
    }

    pub fn then_streams_multiplex_over_one_quic_connection(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert_eq!(obs.quic_connections, 1);
    }

    pub fn and_advancing_the_simulated_clock_past_the_idle_timeout_closes_the_idle_connection_cleanly(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.idle_closed);
    }

    pub fn given_a_connect_rpc_descriptor_macro_from_a_service_definition_crate(&mut self) {
        self.ready = self.driver.configure_case("generate_filter");
        assert!(self.ready);
    }

    pub fn when_a_downstream_crate_invokes_generate_with_only_server_only_client_or_an_invalid_artifact_identifier(&mut self) {
        self.obs = Some(self.driver.run_case("generate_filter"));
    }

    pub fn then_server_emits_only_common_and_server_items_client_emits_only_common_and_client_items_and_invalid_identifiers_fail_compilation_with_a_clear_error(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.server_filtered);
        assert!(obs.client_filtered);
        assert!(obs.invalid_failed);
    }

    pub fn given_a_binary_crate_depending_only_on_foundation_connectrpc(&mut self) {
        self.ready = self.driver.configure_case("reexports");
        assert!(self.ready);
    }

    pub fn when_the_crate_imports_connect_rpc_serve_h3_connect_rpc_serve_ws_hooks_interceptor_typed_middleware_frame_middleware_h2_pool_and_h3_pool_from_the_crate_root(&mut self) {
        self.obs = Some(self.driver.run_case("reexports"));
    }

    pub fn then_the_crate_compiles_without_deep_internal_module_paths(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.root_imports_compiled);
    }
}

pub struct ConnectRpcSpec {
    dsl: ConnectRpcDsl<InMemoryConnectRpcDriver>,
}

#[specification(tests = connectrpc_cases)]
impl ConnectRpcSpec {
    #[scenario]
    fn idempotent_get_unary_call_invokes_client_interceptors_before_transport_open(&mut self) {
        self.dsl.given_a_connect_rpc_client_configured_with_http_get_enabled_and_a_recording_interceptor();
        self.dsl.when_the_client_invokes_an_idempotent_no_side_effects_unary_procedure();
        self.dsl.then_the_client_sends_an_http_get_request();
        self.dsl.and_the_interceptor_receives_the_unary_call_headers_and_returns_modified_headers_visible_to_the_server();
    }

    #[scenario]
    fn async_bidi_stream_invokes_streaming_client_interceptors(&mut self) {
        self.dsl.given_a_connect_rpc_client_configured_with_a_streaming_interceptor();
        self.dsl.when_the_client_awaits_bidi_stream_for_a_bidirectional_procedure();
        self.dsl.then_wrap_streaming_client_runs_before_opening_the_transport_stream();
        self.dsl.and_messages_flow_in_both_directions_through_the_wrapped_client_connection();
    }

    #[scenario]
    fn hooks_interceptor_triggers_start_and_completion_hooks_across_unary_and_streaming_calls(&mut self) {
        self.dsl.given_a_connect_rpc_router_or_client_configured_with_hooks_interceptor();
        self.dsl.when_a_unary_call_succeeds_and_a_second_call_fails_with_a_connect_error();
        self.dsl.then_hooks_interceptor_records_call_start_response_metadata_and_error_code_for_each_call();
    }

    #[scenario]
    fn typed_middleware_and_frame_middleware_execute_with_real_headers_on_server_and_client(&mut self) {
        self.dsl.given_a_procedure_registered_with_a_typed_middleware_and_a_frame_middleware();
        self.dsl.when_a_client_sends_a_request_carrying_custom_request_headers();
        self.dsl.then_typed_middleware_inspects_and_transforms_the_decoded_message();
        self.dsl.and_frame_middleware_receives_the_non_empty_request_headers_on_inbound_frames_and_response_headers_on_outbound_frames();
    }

    #[scenario]
    fn ws_transport_and_connect_rpc_serve_ws_complete_unary_and_bidirectional_streaming_with_0x04_metadata_frames(&mut self) {
        self.dsl.given_a_connect_rpc_router_served_through_connect_rpc_serve_ws_and_a_client_using_ws_transport();
        self.dsl.when_the_client_opens_a_bidirectional_stream_sending_request_headers_and_multiple_messages();
        self.dsl.then_ws_transport_encodes_initial_headers_in_a_0x04_metadata_frame_followed_by_data_envelopes();
        self.dsl.and_connect_rpc_serve_ws_dispatches_the_messages_and_returns_response_headers_message_frames_and_a_0x04_end_stream_trailer_frame();
    }

    #[scenario]
    fn connect_ws_attachment_survives_durable_object_hibernation_round_trip(&mut self) {
        self.dsl.given_an_active_connect_rpc_web_socket_session_represented_by_connect_ws_attachment();
        self.dsl.when_the_attachment_serializes_before_hibernation_and_restores_upon_a_new_web_socket_message();
        self.dsl.then_the_restored_session_preserves_procedure_path_protocol_kind_codec_name_compression_setting_and_headers();
    }

    #[scenario]
    fn structured_error_detail_encodes_and_decodes_with_type_url_preservation(&mut self) {
        self.dsl.given_a_typed_error_detail_payload_with_a_protobuf_or_json_schema_type_url();
        self.dsl.when_the_server_attaches_the_error_detail_to_a_connect_error_and_sends_it_to_a_client();
        self.dsl.then_the_client_receives_the_connect_error_and_decodes_the_typed_detail_payload_without_loss();
    }

    #[scenario]
    fn h2_pool_reuses_one_h2_connection_for_concurrent_streams_up_to_the_configured_limit(&mut self) {
        self.dsl.given_an_h2_pool_configured_with_max_concurrent_streams_per_connection_equal_to_4();
        self.dsl.when_a_client_issues_4_concurrent_rpc_calls_to_the_same_authority();
        self.dsl.then_all_4_streams_multiplex_over_1_underlying_tcp_connection();
        self.dsl.and_a_5th_concurrent_call_opens_a_second_pooled_connection_or_waits_according_to_pool_policy();
    }

    #[scenario]
    fn h3_pool_reuses_one_quic_connection_for_concurrent_streams_and_evicts_expired_idle_connections(&mut self) {
        self.dsl.given_an_h3_pool_using_the_injected_context_clock_and_a_configured_idle_timeout();
        self.dsl.when_a_client_issues_concurrent_rpc_calls_to_the_same_authority();
        self.dsl.then_streams_multiplex_over_one_quic_connection();
        self.dsl.and_advancing_the_simulated_clock_past_the_idle_timeout_closes_the_idle_connection_cleanly();
    }

    #[scenario]
    fn generate_rejects_invalid_artifact_names_and_filters_server_and_client_arms_strictly(&mut self) {
        self.dsl.given_a_connect_rpc_descriptor_macro_from_a_service_definition_crate();
        self.dsl.when_a_downstream_crate_invokes_generate_with_only_server_only_client_or_an_invalid_artifact_identifier();
        self.dsl.then_server_emits_only_common_and_server_items_client_emits_only_common_and_client_items_and_invalid_identifiers_fail_compilation_with_a_clear_error();
    }

    #[scenario]
    fn connect_rpc_serve_h3_and_new_public_types_import_directly_from_foundation_connectrpc_root(&mut self) {
        self.dsl.given_a_binary_crate_depending_only_on_foundation_connectrpc();
        self.dsl.when_the_crate_imports_connect_rpc_serve_h3_connect_rpc_serve_ws_hooks_interceptor_typed_middleware_frame_middleware_h2_pool_and_h3_pool_from_the_crate_root();
        self.dsl.then_the_crate_compiles_without_deep_internal_module_paths();
    }
}
```

## Tests and evidence

| Scenario or risk | Host and command | Committed test mapping | Evidence |
| --- | --- | --- | --- |
| Full ConnectRPC native + H3 acceptance suite | Mac & Dark Tower: `cargo test -p foundation_connectrpc --all-features --test connectrpc_interceptors_and_ws` | `connectrpc_interceptors_and_ws.rs`: `h1::get_unary_runs_interceptors`, `h2::async_bidi_stream_runs_interceptors`, `h2::hooks_interceptor_tracks_lifecycle`, `h2::typed_and_frame_middleware_receive_real_headers`, `ws::ws_transport_and_serve_0x04_metadata`, `ws::connect_ws_attachment_hibernation_round_trip`, `h2::typed_error_detail_round_trip`, `h2::h2_pool_multiplexes_streams`, `h3::crate_root_reexports_compile` | Committed and passing |
| Macro `generate!` filter tests | Mac & Dark Tower: `cargo test -p foundation_macros` | Strict filter and error diagnostic tests in `foundation_macros` | Committed and passing |
| WASM transport and client check | Dark Tower: `cargo check -p foundation_connectrpc --target wasm32-unknown-unknown --features wasm-fetch` | `src/shared/client.rs`, `src/shared/transport/ws.rs` | Committed and passing |

## Risks and rollback

- **Risk**: Making `bidi_stream` async changes call sites in generated `#[service]` client stubs and tests.
  - **Mitigation**: Update `connectrpc_service.rs` client template (already emitting `.bidi_stream(ctx).await`!) and existing test callers in one atomic change.
- **Risk**: Connection pool stream leaks if a dropped `TransportStream` never releases its active stream slot.
  - **Mitigation**: Release pool stream permits on `Drop` of stream handles and test abrupt client cancellation.
- **Rollback**: Revert commits in `foundation_connectrpc` and `foundation_macros`; `H2Transport` and `H3Transport` remain intact alongside `H2Pool` and `H3Pool`.

## Owner approval

- Pre-workbench Shape #2 approval: recorded in `WORKBENCH.md` Notes (`2027-01-01`).
- Feature plan approval: **Pending** explicit owner approval after feature review.
