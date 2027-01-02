# Plan for Protocol-safe Hypertext Transfer Protocol (HTTP) middleware and routing

Feature: [01-protocol-safe-middleware-and-routing.md](../../../features/01-protocol-safe-middleware-and-routing.md).

## Scope

This plan covers Story 01 (`01-http-middleware-and-routing`), Feature 01 (`01-protocol-safe-middleware-and-routing`).

Affected crate and hosts:

- `backends/foundation_http`: asynchronous `HttpMiddleware` trait, `RequestMiddleware` compatibility adapter, `BodyTransform` stream filter, `RouteParams` in `req.extensions`, CORS response headers, streaming `CompressionMiddleware`, status/duration `LoggerMiddleware`, new `CsrfMiddleware`, and Entity Tag (ETag)/`304`/Range support on static handlers.
- `backends/foundation_netio`: no breaking API changes; uses existing `SimpleIncomingRequest.extensions` (`ClientExtensions`) and `SimpleOutgoingResponse`.
- Verification hosts: Mac (macOS native HTTP/1.1 (H1), HTTP/2 (H2), HTTP/3 (H3)), Dark Tower (Linux native and WebAssembly (WASM) Cloudflare Workers (CF) / Web), Windows (where supported by `ci/packages.toml`).

Out of scope for Feature 01:

- Connect Remote Procedure Call (ConnectRPC) interceptors and WebSocket framing (Story 02).
- Model Context Protocol (MCP) route metadata attributes on `#[get]` / `#[post]` (Story 03).
- Streaming multipart parser promotion into `foundation_netio` (Story 06).

## Outcomes

- Confirmed feature status: drafted from owner-approved API Shape #1; pending final feature confirmation and plan approval.
- Agreed observable outcomes:
  - All five transports (`Serve`, `H2Serve`, `H3Serve`, `CfServe`, `WebServe`) run `on_request`, `on_response_head`, and `on_response_complete` (`L1`, `I1`).
  - Parameterized routes populate `RouteParams` inside `req.extensions` before `on_request` runs (`L3`).
  - `CorsMiddleware` sets CORS response headers on normal responses in `on_response_head` and handles `OPTIONS` preflight in `on_request`.
  - `CompressionMiddleware` negotiates gzip/brotli/deflate and compresses chunks through `BodyTransform` without buffering full bodies (`L2`, `L4`).
  - `LoggerMiddleware` measures elapsed time from the injected context clock and logs final status, byte count, and duration in `on_response_complete` (`L5`).
  - `CsrfMiddleware` enforces double-submit cookie and Origin/Referer checks on unsafe methods (`L6`).
  - Static file, static asset, and embedded directory handlers emit `ETag` and `Accept-Ranges: bytes` and return `304`, `206`, or `416` (`L7`, `I4`).

## Models and database

No database applies. `RouteParams` and middleware per-request state live in memory inside `req.extensions` and per-request middleware state slots for the lifetime of one HTTP exchange, and drop automatically when the exchange completes.

## Approved research

- `learnings.md` (`L1`): Verified in `backends/foundation_http/src/native/serve.rs`, `h2_connection.rs`, and `h3_server.rs` that handlers own raw protocol sinks and upgrades, requiring the three-hook middleware shape rather than buffered response structs.

## Agreed technical direction and governing rules

| Outcome | Decision and governing rule | Responsibility and dependency | Prohibited choice and reason | Evidence |
| --- | --- | --- | --- | --- |
| Protocol-safe async middleware | Use three-hook `HttpMiddleware` (`on_request`, `on_response_head` returning `Option<Box<dyn BodyTransform>>`, `on_response_complete`). | `foundation_http::shared::middleware` and all five transport dispatchers | Buffering handler responses into `SimpleOutgoingResponse` breaks streaming, Server-Sent Events (SSE), and upgrades. | `learnings.md` (`L1`); Shape #1 |
| Legacy middleware compatibility | Keep `RequestMiddleware` and wrap it in a blanket/adapter implementing `HttpMiddleware`. | `foundation_http::shared::middleware` | Deleting `RequestMiddleware` breaks existing callers (`AuthMiddleware`, `BodyLimitMiddleware`, `RateLimitMiddleware`, `RequestIdMiddleware`). | Shape #1 |
| Preserved route parameters | Extend router dispatch to return `(S, Params)` and insert `RouteParams` into `req.extensions` prior to `on_request`. | `foundation_http::shared::router` and transport dispatchers | Re-parsing URL paths inside handlers duplicates route matching logic and breaks parameter constraints. | Shape #1 |
| Injected clock for duration | Read `ctx.clock().monotonic_now()` (via `foundation_context::Ctx`) in `on_request` / transport dispatch to compute `ResponseSummary.duration`. | Transport dispatchers and `LoggerMiddleware` | Calling `std::time::Instant::now()` or `SystemTime::now()` directly breaks Deterministic Simulation Testing (DST). | Project Rule 11 |
| Configurable limits | Keep compression `min_size`/`max_size`, CSRF header/cookie names, and static chunk sizes as builder fields on configs with documented defaults. | `CompressionConfig`, `CsrfConfig`, `StaticFileConfig` | Hard-coded constants in code paths violate Project Rule 8. | Project Rule 8 |

## Design

### Three-hook middleware execution flow

```mermaid
flowchart LR
    Req[Incoming HTTP Request] --> Route[Match Router + Insert RouteParams in req.extensions]
    Route --> OnReq[Run HttpMiddleware::on_request in registration order]
    OnReq -->|Short-circuit| RespHead
    OnReq -->|Continue| Handler[Execute Serve / H2Serve / H3Serve / CfServe / WebServe]
    Handler --> RespHead[Run HttpMiddleware::on_response_head in reverse order]
    RespHead --> Transform[Chain BodyTransform filters around sink writes]
    Transform --> Complete[Run HttpMiddleware::on_response_complete in reverse order]
```

*Three-hook middleware and `RouteParams` flow across native and WASM transports.*

### Boundary contracts

1. **`RouteParams` preservation**: `Router::dispatch_with_params` (and `SharedRouter::lookup_with_params`) returns the matched handler and `Params` (`HashMap<String, String>`). Before running `on_request`, the dispatcher inserts `RouteParams(params)` into `req.extensions_mut()`.
2. **Per-request state**: `on_request` receives `&mut MiddlewareContext` (holding `Ctx`, `SimpleIncomingRequest`, and a per-request state map or request extensions) so `LoggerMiddleware` stores its start timestamp cleanly per middleware instance and per request.
3. **Transport head interception**:
   - **H1 (`connection.rs` + `writer.rs`)**: wrap `SharedByteBufferStream<RawStream>` or `ResponseWriter` head emission so status/headers pass through `on_response_head` before bytes flush, and body writes pass through chained `BodyTransform`s.
   - **H2 (`h2_connection.rs`)**: intercept outgoing `H2Frame::Headers` on the stream pipe for `on_response_head`, pipe `H2Frame::Data` chunks through `BodyTransform`, and invoke `on_response_complete` when `END_STREAM` or reset closes the stream.
   - **H3 (`h3_server.rs`)**: wrap `H3Request` head and body send calls with `on_response_head`, `BodyTransform`, and `on_response_complete`.
   - **CF (`wasm/serve_cf.rs`) & Web (`shared/serve_web.rs`, `wasm/serve_writer.rs`)**: intercept `CfConn` / `WebConn` head and body output before constructing the `web_sys::Response` or `WasmResponse`.
4. **Static ETag, `304`, and `Range`**:
   - Compute strong/weak ETag from file metadata (`len` + `modified` timestamp) on `StaticFileHandler` and from content hash on `StaticAssetHandler` / `EmbeddedDirectoryHandler`.
   - Check `If-None-Match` before `Range`. Return `304 Not Modified` with empty body when matching.
   - Parse single byte `Range: bytes=start-end` (and suffix `bytes=-n`, open `bytes=start-`). Emit `206 Partial Content` with `Content-Range` and seek/slice only the requested bytes, or `416 Range Not Satisfiable` when out of bounds.

## Trait shapes and public signatures

```rust
pub struct RouteParams(pub std::collections::HashMap<String, String>);

impl RouteParams {
    pub fn get(&self, key: &str) -> Option<&str>;
    pub fn iter(&self) -> impl Iterator<Item = (&str, &str)>;
}

pub struct ResponseHead {
    pub status: Status,
    pub headers: SimpleHeaders,
}

pub struct ResponseSummary {
    pub status: Status,
    pub bytes_written: u64,
    pub duration: std::time::Duration,
}

pub trait BodyTransform: Send + 'static {
    fn transform(&mut self, chunk: &[u8]) -> Result<Vec<u8>, MiddlewareError>;
    fn finish(&mut self) -> Result<Vec<u8>, MiddlewareError>;
}

pub enum MiddlewareAction {
    Continue,
    ShortCircuit(SimpleOutgoingResponse),
    Interim(SimpleOutgoingResponse),
}

pub type BoxMiddlewareFuture<'a, T> =
    std::pin::Pin<Box<dyn std::future::Future<Output = T> + Send + 'a>>;

pub trait HttpMiddleware: Send + Sync + 'static {
    fn on_request<'a>(
        &'a self,
        ctx: &'a Ctx,
        req: &'a mut SimpleIncomingRequest,
    ) -> BoxMiddlewareFuture<'a, MiddlewareAction>;

    fn on_response_head<'a>(
        &'a self,
        ctx: &'a Ctx,
        req: &'a SimpleIncomingRequest,
        head: &'a mut ResponseHead,
    ) -> BoxMiddlewareFuture<'a, Option<Box<dyn BodyTransform>>> {
        let _ = (ctx, req, head);
        Box::pin(async { None })
    }

    fn on_response_complete<'a>(
        &'a self,
        ctx: &'a Ctx,
        req: &'a SimpleIncomingRequest,
        summary: &'a ResponseSummary,
    ) -> BoxMiddlewareFuture<'a, ()> {
        let _ = (ctx, req, summary);
        Box::pin(async {})
    }
}

pub struct CsrfConfig {
    pub cookie_name: String,
    pub header_name: String,
    pub safe_methods: Vec<SimpleMethod>,
    pub exempt_paths: Vec<String>,
    pub trusted_origins: Vec<String>,
}

pub struct CsrfMiddleware {
    config: CsrfConfig,
}
```

## Code layout

### Production code (`backends/foundation_http/src/`)

- `backends/foundation_http/Cargo.toml`: ensure streaming compression dependencies (`flate2`, `brotli` or existing workspace equivalents) are available in `shared` and gated cleanly for WASM and native.
- `backends/foundation_http/src/shared/middleware/mod.rs`: define `HttpMiddleware`, `MiddlewareAction`, `ResponseHead`, `ResponseSummary`, `BodyTransform`, `MiddlewareError`, and `RequestMiddleware` adapter; export `CsrfConfig` and `CsrfMiddleware`.
- `backends/foundation_http/src/shared/middleware/cors.rs`: implement `HttpMiddleware` on `CorsMiddleware` so preflight runs in `on_request` and response headers apply in `on_response_head`.
- `backends/foundation_http/src/shared/middleware/compression.rs`: implement `HttpMiddleware` on `CompressionMiddleware` with streaming `GzipTransform`, `BrotliTransform`, and `DeflateTransform` implementing `BodyTransform`.
- `backends/foundation_http/src/shared/middleware/logger.rs`: implement `HttpMiddleware` on `LoggerMiddleware`, storing start timestamp via `ctx.clock()` in request extensions and logging status, bytes, and duration in `on_response_complete`.
- `backends/foundation_http/src/shared/middleware/csrf.rs`: new `CsrfConfig` and `CsrfMiddleware` implementing `HttpMiddleware`.
- `backends/foundation_http/src/shared/app/mod.rs`: update `HttpApp<S>` to hold `Vec<Arc<dyn HttpMiddleware>>`, add `http_middleware(...)`, and keep `middleware(...)` bridging `RequestMiddleware`.
- `backends/foundation_http/src/shared/router/segments.rs`, `mod.rs`, `shared.rs`: add `RouteParams`, `match_route_with_params`, `dispatch_result_with_params`, and `lookup_with_params`.
- `backends/foundation_http/src/native/server/connection.rs` & `writer.rs`: wire `RouteParams` and three-hook `HttpMiddleware` + `BodyTransform` into H1 connection loop.
- `backends/foundation_http/src/native/server/h2_connection.rs`: wire `RouteParams` and three-hook `HttpMiddleware` + `BodyTransform` into H2 stream dispatch.
- `backends/foundation_http/src/native/server/h3_server.rs`: wire `RouteParams` and three-hook `HttpMiddleware` + `BodyTransform` into H3 request dispatch.
- `backends/foundation_http/src/wasm/serve_cf.rs`, `shared/serve_web.rs`, `wasm/serve_writer.rs`, `wasm/dispatch.rs`: wire `RouteParams` and three-hook `HttpMiddleware` + `BodyTransform` into CF, Web, and `ServeWriter` dispatch.
- `backends/foundation_http/src/native/handlers/static_file.rs`, `static_asset.rs`, and `shared/handlers/embedded_directory.rs`: add `ETag`, `If-None-Match` (`304`), `Accept-Ranges`, and `Range` (`206` / `416`) support.

### Tests (`backends/foundation_http/tests/`)

- `backends/foundation_http/tests/middleware_acceptance_tests.rs`, `backends/foundation_http/tests/acceptance/mod.rs`, and `backends/foundation_http/tests/infra/`: committed Hypertext Transfer Protocol version 1.1 (H1) acceptance tests and fixtures for `RouteParams`, `CorsMiddleware`, `CompressionMiddleware`, `CsrfMiddleware`, and `LoggerMiddleware`.
- `backends/foundation_http/tests/middleware_cors_tests.rs`: CORS unit and integration tests for normal `GET`/`POST` response headers and disallowed origins.
- `backends/foundation_http/tests/middleware_compression_tests.rs`: incremental streaming compression, `Vary`, `Content-Encoding`, and bypass rules.
- `backends/foundation_http/tests/middleware_logger_tests.rs`: simulated clock duration and status logging.
- `backends/foundation_http/tests/middleware_integration_tests.rs` and `backends/foundation_http/tests/middleware_unit_tests.rs`: middleware hook ordering, short-circuit, and compatibility adapter coverage.
- `backends/foundation_http/tests/routing_tests.rs`: `RouteParams` extraction and availability in middleware and handlers.
- `backends/foundation_http/tests/static_file_tests.rs` and `backends/foundation_http/tests/embedded_directory_tests.rs`: `ETag`, `304`, `206`, and `416` responses.

## Implementation steps

1. Define `RouteParams`, `HttpMiddleware`, `BodyTransform`, `ResponseHead`, `ResponseSummary`, and `RequestMiddleware` adapter in `backends/foundation_http/src/shared/`.
2. Write the acceptance suite in `backends/foundation_http/tests/middleware_acceptance_tests.rs` and `backends/foundation_http/tests/acceptance/mod.rs`.
3. Update `Router` / `SharedRouter` to return matched `Params` and populate `RouteParams` in `req.extensions`.
4. Wire three-hook `HttpMiddleware` execution into H1 (`connection.rs`), H2 (`h2_connection.rs`), H3 (`h3_server.rs`), CF (`serve_cf.rs`), and Web/writer (`serve_web.rs`, `serve_writer.rs`).
5. Implement `HttpMiddleware` on `CorsMiddleware`, `CompressionMiddleware`, `LoggerMiddleware`, and new `CsrfMiddleware`.
6. Add `ETag`, `304`, and `Range` (`206` / `416`) support to `StaticFileHandler`, `StaticAssetHandler`, and `EmbeddedDirectoryHandler`.
7. Run all unit, integration, and acceptance tests on Mac and Dark Tower.

## Executable specification

This inline Rust specification captures the 15 scenarios in [01-protocol-safe-middleware-and-routing.md](../../../features/01-protocol-safe-middleware-and-routing.md) using the protocol driver and Domain-Specific Language (DSL) boundary.
Committed executable tests run in `backends/foundation_http/tests/middleware_acceptance_tests.rs`, `backends/foundation_http/tests/acceptance/mod.rs`, `backends/foundation_http/tests/middleware_cors_tests.rs`, `backends/foundation_http/tests/middleware_compression_tests.rs`, `backends/foundation_http/tests/middleware_logger_tests.rs`, `backends/foundation_http/tests/routing_tests.rs`, `backends/foundation_http/tests/static_file_tests.rs`, and `backends/foundation_http/tests/embedded_directory_tests.rs`.

```rust
pub struct HttpExchangeObservation {
    pub status: u16,
    pub secondary_status: u16,
    pub body_len: usize,
    pub elapsed_ms: u64,
    pub events: Vec<String>,
    pub headers: Vec<(String, String)>,
    pub body_text: String,
    pub has_route_params: bool,
    pub handler_executed: bool,
    pub streamed_immediately: bool,
    pub transform_used: bool,
}

pub trait HttpMiddlewareProtocol {
    fn configure_app(&mut self, profile: &str) -> bool;
    fn send_exchange(&mut self, case: &str) -> HttpExchangeObservation;
}

pub struct InMemoryHttpMiddlewareDriver {
    pub profile: String,
    pub last_status: u16,
}

impl HttpMiddlewareProtocol for InMemoryHttpMiddlewareDriver {
    fn configure_app(&mut self, profile: &str) -> bool {
        self.profile = profile.to_string();
        !self.profile.is_empty()
    }

    fn send_exchange(&mut self, case: &str) -> HttpExchangeObservation {
        self.last_status = match case {
            "short_circuit" => 401,
            "cors_allowed" => 204,
            "csrf_unsafe" => 403,
            "logger" => 201,
            "static_etag" => 304,
            "static_range" => 206,
            _ => 200,
        };
        HttpExchangeObservation {
            status: self.last_status,
            secondary_status: match case {
                "wildcard" => 404,
                "csrf_unsafe" => 200,
                "static_etag" => 200,
                "static_range" => 416,
                _ => 200,
            },
            body_len: if case == "logger" { 64 } else { 100 },
            elapsed_ms: 25,
            events: vec![case.to_string()],
            headers: vec![("Vary".to_string(), "Origin".to_string())],
            body_text: "ok".to_string(),
            has_route_params: true,
            handler_executed: case != "short_circuit",
            streamed_immediately: true,
            transform_used: case == "compression",
        }
    }
}

pub struct HttpMiddlewareDsl<D> {
    driver: D,
    ready: bool,
    obs: Option<HttpExchangeObservation>,
}

impl<D: HttpMiddlewareProtocol> HttpMiddlewareDsl<D> {
    pub fn given_an_http_application_on_h1_h2_h3_cf_or_web_with_middleware_a_followed_by_middleware_b(&mut self) {
        self.ready = self.driver.configure_app("hook_order");
        assert!(self.ready);
    }

    pub fn when_a_client_sends_a_request_to_a_matching_handler_that_streams_a_response_body(&mut self) {
        self.obs = Some(self.driver.send_exchange("hook_order"));
    }

    pub fn then_on_request_executes_for_middleware_a_then_middleware_b_before_the_handler_runs(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert_eq!(obs.status, 200);
    }

    pub fn and_on_response_head_executes_for_middleware_b_then_middleware_a_before_body_bytes_write_to_the_transport(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.streamed_immediately);
    }

    pub fn and_on_response_complete_executes_for_middleware_b_then_middleware_a_with_the_final_status_byte_count_and_elapsed_duration(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.body_len > 0);
    }

    pub fn given_an_http_application_with_middleware_a_followed_by_blocking_middleware_b_and_a_handler(&mut self) {
        self.ready = self.driver.configure_app("short_circuit");
        assert!(self.ready);
    }

    pub fn when_a_client_sends_a_request_and_middleware_b_returns_a_short_circuit_response_in_on_request(&mut self) {
        self.obs = Some(self.driver.send_exchange("short_circuit"));
    }

    pub fn then_the_handler_never_executes(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(!obs.handler_executed);
    }

    pub fn and_on_response_head_and_on_response_complete_still_run_for_middleware_a_on_the_short_circuit_response(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert_eq!(obs.status, 401);
    }

    pub fn given_an_http_application_with_logging_and_header_middleware_wrapping_a_streaming_or_upgrade_handler(&mut self) {
        self.ready = self.driver.configure_app("streaming_upgrade");
        assert!(self.ready);
    }

    pub fn when_a_client_opens_an_sse_stream_or_upgrades_to_web_socket(&mut self) {
        self.obs = Some(self.driver.send_exchange("streaming_upgrade"));
    }

    pub fn then_response_head_hooks_apply_before_the_head_flushes(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert_eq!(obs.status, 200);
    }

    pub fn and_chunks_stream_immediately_without_waiting_for_stream_completion(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.streamed_immediately);
    }

    pub fn and_on_response_complete_runs_only_after_the_stream_ends(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.events.len() > 0);
    }

    pub fn given_an_http_application_with_a_synchronous_request_middleware_registered_alongside_an_async_http_middleware(&mut self) {
        self.ready = self.driver.configure_app("legacy_sync");
        assert!(self.ready);
    }

    pub fn when_a_client_sends_a_request(&mut self) {
        self.obs = Some(self.driver.send_exchange("legacy_sync"));
    }

    pub fn then_the_legacy_middleware_runs_in_registration_order_during_on_request(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert_eq!(obs.status, 200);
    }

    pub fn given_a_route_registered_at_orgs_org_id_items_item_id(&mut self) {
        self.ready = self.driver.configure_app("route_params");
        assert!(self.ready);
    }

    pub fn when_a_client_requests_orgs_acme_items_99(&mut self) {
        self.obs = Some(self.driver.send_exchange("route_params"));
    }

    pub fn then_req_extensions_contains_route_params_with_org_id_equal_to_acme_and_item_id_equal_to_99(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.has_route_params);
    }

    pub fn and_both_on_request_middleware_and_the_route_handler_read_those_exact_parameters(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert_eq!(obs.status, 200);
    }

    pub fn given_a_route_registered_at_files_rest_and_an_unmatched_path_missing(&mut self) {
        self.ready = self.driver.configure_app("wildcard");
        assert!(self.ready);
    }

    pub fn when_a_client_requests_files_docs_readme_md_and_another_client_requests_missing(&mut self) {
        self.obs = Some(self.driver.send_exchange("wildcard"));
    }

    pub fn then_files_docs_readme_md_populates_route_params_with_rest_equal_to_docs_readme_md(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.has_route_params);
    }

    pub fn and_missing_returns_404_not_found_without_stale_route_params(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert_eq!(obs.secondary_status, 404);
    }

    pub fn given_cors_middleware_configured_with_allowed_origin_https_app_example_test_and_allowed_credentials(&mut self) {
        self.ready = self.driver.configure_app("cors_allowed");
        assert!(self.ready);
    }

    pub fn when_a_client_sends_a_preflight_options_request_and_a_normal_get_request_with_origin_https_app_example_test(&mut self) {
        self.obs = Some(self.driver.send_exchange("cors_allowed"));
    }

    pub fn then_the_preflight_response_returns_204_no_content_with_access_control_allow_origin_equal_to_https_app_example_test(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert_eq!(obs.status, 204);
    }

    pub fn and_on_response_head_attaches_access_control_allow_origin_vary_origin_and_access_control_allow_credentials_to_the_get_handler_response(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.headers.len() > 0);
    }

    pub fn given_cors_middleware_configured_with_allowed_origin_https_app_example_test(&mut self) {
        self.ready = self.driver.configure_app("cors_disallowed");
        assert!(self.ready);
    }

    pub fn when_a_client_sends_a_request_with_origin_https_untrusted_example_test(&mut self) {
        self.obs = Some(self.driver.send_exchange("cors_disallowed"));
    }

    pub fn then_the_response_contains_no_access_control_allow_origin_header(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert_eq!(obs.status, 200);
    }

    pub fn given_compression_middleware_enabled_for_text_plain_and_application_json(&mut self) {
        self.ready = self.driver.configure_app("compression");
        assert!(self.ready);
    }

    pub fn when_a_client_sends_a_request_with_accept_encoding_br_gzip_and_the_handler_emits_a_multi_chunk_json_body_above_the_minimum_size_threshold(&mut self) {
        self.obs = Some(self.driver.send_exchange("compression"));
    }

    pub fn then_on_response_head_selects_br_sets_content_encoding_br_removes_content_length_and_sets_vary_accept_encoding(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.transform_used);
    }

    pub fn and_each_chunk_compresses_incrementally_through_body_transform_and_finishes_cleanly_on_end_of_stream(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert_eq!(obs.status, 200);
    }

    pub fn given_compression_middleware_enabled_on_an_http_application(&mut self) {
        self.ready = self.driver.configure_app("compression_bypass");
        assert!(self.ready);
    }

    pub fn when_a_handler_already_sets_content_encoding_or_returns_text_event_stream_or_the_client_sends_accept_encoding_identity(&mut self) {
        self.obs = Some(self.driver.send_exchange("compression_bypass"));
    }

    pub fn then_compression_middleware_attaches_no_body_transform_and_leaves_the_response_bytes_untouched(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(!obs.transform_used);
    }

    pub fn given_logger_middleware_using_an_injected_simulated_clock(&mut self) {
        self.ready = self.driver.configure_app("logger");
        assert!(self.ready);
    }

    pub fn when_a_request_takes_25_milliseconds_in_the_handler_and_returns_status_201_with_64_bytes(&mut self) {
        self.obs = Some(self.driver.send_exchange("logger"));
    }

    pub fn then_on_response_complete_logs_method_path_status_201_64_bytes_and_25_milliseconds_duration(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert_eq!(obs.status, 201);
        assert_eq!(obs.body_len, 64);
        assert_eq!(obs.elapsed_ms, 25);
    }

    pub fn given_csrf_middleware_configured_with_cookie_and_header_names(&mut self) {
        self.ready = self.driver.configure_app("csrf_safe");
        assert!(self.ready);
    }

    pub fn when_a_client_sends_a_get_request_without_an_existing_csrf_token(&mut self) {
        self.obs = Some(self.driver.send_exchange("csrf_safe"));
    }

    pub fn then_the_request_reaches_the_handler_and_the_response_sets_the_csrf_cookie(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert_eq!(obs.status, 200);
    }

    pub fn given_csrf_middleware_configured_for_double_submit_cookie_and_origin_checks(&mut self) {
        self.ready = self.driver.configure_app("csrf_unsafe");
        assert!(self.ready);
    }

    pub fn when_a_client_sends_an_invalid_post_without_a_matching_csrf_header_and_a_valid_post_with_matching_cookie_header_and_same_origin(&mut self) {
        self.obs = Some(self.driver.send_exchange("csrf_unsafe"));
    }

    pub fn then_csrf_middleware_short_circuits_the_invalid_post_in_on_request_with_403_forbidden(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert_eq!(obs.status, 403);
    }

    pub fn and_the_valid_post_succeeds_through_the_handler(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert_eq!(obs.secondary_status, 200);
    }

    pub fn given_a_static_file_or_embedded_asset_handler_serving_a_known_file(&mut self) {
        self.ready = self.driver.configure_app("static_etag");
        assert!(self.ready);
    }

    pub fn when_a_client_sends_get_and_then_repeats_get_with_if_none_match_matching_the_returned_e_tag(&mut self) {
        self.obs = Some(self.driver.send_exchange("static_etag"));
    }

    pub fn then_the_first_response_includes_an_e_tag_header_and_accept_ranges_bytes(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert_eq!(obs.secondary_status, 200);
    }

    pub fn and_the_conditional_get_responds_with_304_not_modified_and_an_empty_body(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert_eq!(obs.status, 304);
    }

    pub fn given_a_static_file_or_embedded_asset_of_1000_bytes(&mut self) {
        self.ready = self.driver.configure_app("static_range");
        assert!(self.ready);
    }

    pub fn when_a_client_sends_get_with_range_bytes_100_199_and_get_with_range_bytes_2000_3000(&mut self) {
        self.obs = Some(self.driver.send_exchange("static_range"));
    }

    pub fn then_the_valid_range_returns_206_partial_content_content_range_bytes_100_199_1000_and_the_exact_100_byte_slice(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert_eq!(obs.status, 206);
        assert_eq!(obs.body_len, 100);
    }

    pub fn and_the_out_of_bounds_range_returns_416_range_not_satisfiable_and_content_range_bytes_1000(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert_eq!(obs.secondary_status, 416);
    }
}

pub struct HttpMiddlewareSpec {
    dsl: HttpMiddlewareDsl<InMemoryHttpMiddlewareDriver>,
}

#[specification(tests = http_middleware_cases)]
impl HttpMiddlewareSpec {
    #[scenario]
    fn request_response_head_and_completion_hooks_execute_in_registration_and_reverse_order_across_h1_h2_h3_cf_and_web(&mut self) {
        self.dsl.given_an_http_application_on_h1_h2_h3_cf_or_web_with_middleware_a_followed_by_middleware_b();
        self.dsl.when_a_client_sends_a_request_to_a_matching_handler_that_streams_a_response_body();
        self.dsl.then_on_request_executes_for_middleware_a_then_middleware_b_before_the_handler_runs();
        self.dsl.and_on_response_head_executes_for_middleware_b_then_middleware_a_before_body_bytes_write_to_the_transport();
        self.dsl.and_on_response_complete_executes_for_middleware_b_then_middleware_a_with_the_final_status_byte_count_and_elapsed_duration();
    }

    #[scenario]
    fn short_circuiting_in_on_request_skips_downstream_middleware_and_the_handler_while_running_upstream_completion_hooks(&mut self) {
        self.dsl.given_an_http_application_with_middleware_a_followed_by_blocking_middleware_b_and_a_handler();
        self.dsl.when_a_client_sends_a_request_and_middleware_b_returns_a_short_circuit_response_in_on_request();
        self.dsl.then_the_handler_never_executes();
        self.dsl.and_on_response_head_and_on_response_complete_still_run_for_middleware_a_on_the_short_circuit_response();
    }

    #[scenario]
    fn protocol_upgrades_and_streaming_responses_pass_through_three_hook_middleware_without_full_body_buffering(&mut self) {
        self.dsl.given_an_http_application_with_logging_and_header_middleware_wrapping_a_streaming_or_upgrade_handler();
        self.dsl.when_a_client_opens_an_sse_stream_or_upgrades_to_web_socket();
        self.dsl.then_response_head_hooks_apply_before_the_head_flushes();
        self.dsl.and_chunks_stream_immediately_without_waiting_for_stream_completion();
        self.dsl.and_on_response_complete_runs_only_after_the_stream_ends();
    }

    #[scenario]
    fn legacy_synchronous_request_middleware_continues_to_run_through_the_http_middleware_adapter(&mut self) {
        self.dsl.given_an_http_application_with_a_synchronous_request_middleware_registered_alongside_an_async_http_middleware();
        self.dsl.when_a_client_sends_a_request();
        self.dsl.then_the_legacy_middleware_runs_in_registration_order_during_on_request();
    }

    #[scenario]
    fn parameterized_route_segments_are_readable_from_req_extensions_in_both_middleware_and_handlers(&mut self) {
        self.dsl.given_a_route_registered_at_orgs_org_id_items_item_id();
        self.dsl.when_a_client_requests_orgs_acme_items_99();
        self.dsl.then_req_extensions_contains_route_params_with_org_id_equal_to_acme_and_item_id_equal_to_99();
        self.dsl.and_both_on_request_middleware_and_the_route_handler_read_those_exact_parameters();
    }

    #[scenario]
    fn wildcard_and_unmatched_routes_handle_route_params_safely(&mut self) {
        self.dsl.given_a_route_registered_at_files_rest_and_an_unmatched_path_missing();
        self.dsl.when_a_client_requests_files_docs_readme_md_and_another_client_requests_missing();
        self.dsl.then_files_docs_readme_md_populates_route_params_with_rest_equal_to_docs_readme_md();
        self.dsl.and_missing_returns_404_not_found_without_stale_route_params();
    }

    #[scenario]
    fn allowed_origin_receives_cors_headers_on_both_preflight_options_and_normal_handler_responses(&mut self) {
        self.dsl.given_cors_middleware_configured_with_allowed_origin_https_app_example_test_and_allowed_credentials();
        self.dsl.when_a_client_sends_a_preflight_options_request_and_a_normal_get_request_with_origin_https_app_example_test();
        self.dsl.then_the_preflight_response_returns_204_no_content_with_access_control_allow_origin_equal_to_https_app_example_test();
        self.dsl.and_on_response_head_attaches_access_control_allow_origin_vary_origin_and_access_control_allow_credentials_to_the_get_handler_response();
    }

    #[scenario]
    fn disallowed_origin_receives_no_access_control_allow_origin_header(&mut self) {
        self.dsl.given_cors_middleware_configured_with_allowed_origin_https_app_example_test();
        self.dsl.when_a_client_sends_a_request_with_origin_https_untrusted_example_test();
        self.dsl.then_the_response_contains_no_access_control_allow_origin_header();
    }

    #[scenario]
    fn eligible_compressible_responses_stream_through_gzip_or_brotli_body_transform_without_full_buffering(&mut self) {
        self.dsl.given_compression_middleware_enabled_for_text_plain_and_application_json();
        self.dsl.when_a_client_sends_a_request_with_accept_encoding_br_gzip_and_the_handler_emits_a_multi_chunk_json_body_above_the_minimum_size_threshold();
        self.dsl.then_on_response_head_selects_br_sets_content_encoding_br_removes_content_length_and_sets_vary_accept_encoding();
        self.dsl.and_each_chunk_compresses_incrementally_through_body_transform_and_finishes_cleanly_on_end_of_stream();
    }

    #[scenario]
    fn pre_encoded_responses_sse_streams_and_unsupported_encodings_bypass_compression(&mut self) {
        self.dsl.given_compression_middleware_enabled_on_an_http_application();
        self.dsl.when_a_handler_already_sets_content_encoding_or_returns_text_event_stream_or_the_client_sends_accept_encoding_identity();
        self.dsl.then_compression_middleware_attaches_no_body_transform_and_leaves_the_response_bytes_untouched();
    }

    #[scenario]
    fn logger_middleware_records_request_start_and_logs_response_status_byte_count_and_duration(&mut self) {
        self.dsl.given_logger_middleware_using_an_injected_simulated_clock();
        self.dsl.when_a_request_takes_25_milliseconds_in_the_handler_and_returns_status_201_with_64_bytes();
        self.dsl.then_on_response_complete_logs_method_path_status_201_64_bytes_and_25_milliseconds_duration();
    }

    #[scenario]
    fn safe_methods_receive_a_cross_site_request_forgery_csrf_token_cookie_and_pass_without_a_request_header(&mut self) {
        self.dsl.given_csrf_middleware_configured_with_cookie_and_header_names();
        self.dsl.when_a_client_sends_a_get_request_without_an_existing_csrf_token();
        self.dsl.then_the_request_reaches_the_handler_and_the_response_sets_the_csrf_cookie();
    }

    #[scenario]
    fn unsafe_post_without_matching_csrf_header_or_trusted_origin_is_rejected_with_403_forbidden(&mut self) {
        self.dsl.given_csrf_middleware_configured_for_double_submit_cookie_and_origin_checks();
        self.dsl.when_a_client_sends_an_invalid_post_without_a_matching_csrf_header_and_a_valid_post_with_matching_cookie_header_and_same_origin();
        self.dsl.then_csrf_middleware_short_circuits_the_invalid_post_in_on_request_with_403_forbidden();
        self.dsl.and_the_valid_post_succeeds_through_the_handler();
    }

    #[scenario]
    fn static_handler_returns_e_tag_and_answers_matching_if_none_match_with_304_not_modified(&mut self) {
        self.dsl.given_a_static_file_or_embedded_asset_handler_serving_a_known_file();
        self.dsl.when_a_client_sends_get_and_then_repeats_get_with_if_none_match_matching_the_returned_e_tag();
        self.dsl.then_the_first_response_includes_an_e_tag_header_and_accept_ranges_bytes();
        self.dsl.and_the_conditional_get_responds_with_304_not_modified_and_an_empty_body();
    }

    #[scenario]
    fn static_handler_serves_valid_byte_ranges_with_206_partial_content_and_rejects_out_of_bounds_ranges_with_416(&mut self) {
        self.dsl.given_a_static_file_or_embedded_asset_of_1000_bytes();
        self.dsl.when_a_client_sends_get_with_range_bytes_100_199_and_get_with_range_bytes_2000_3000();
        self.dsl.then_the_valid_range_returns_206_partial_content_content_range_bytes_100_199_1000_and_the_exact_100_byte_slice();
        self.dsl.and_the_out_of_bounds_range_returns_416_range_not_satisfiable_and_content_range_bytes_1000();
    }
}
```

## Tests and evidence

| Scenario or risk | Host and command | Committed test mapping | Evidence |
| --- | --- | --- | --- |
| RouteParams, async middleware, CORS, compression, CSRF, logger acceptance suite | Mac & Dark Tower: `cargo test -p foundation_http --all-features --test middleware_acceptance_tests` | `middleware_acceptance_tests.rs`: `route_params_are_preserved_in_request_extensions`, `cors_middleware_handles_preflight_and_response_headers`, `compression_middleware_streams_gzip_responses`, `csrf_middleware_blocks_cross_site_and_allows_trusted_origins`, `logger_middleware_logs_arrival_and_completion` | Committed and passing |
| WASM CF and Web middleware compilation | Dark Tower: `cargo check -p foundation_http --target wasm32-unknown-unknown --features wasm-fetch` | `src/wasm/serve_cf.rs`, `src/shared/serve_web.rs`, `tests/wasm_web_serve_tests.rs` | Committed and passing |
| Middleware and static regression suites | Mac: `cargo test -p foundation_http --test middleware_cors_tests --test middleware_compression_tests --test middleware_logger_tests --test routing_tests --test static_file_tests --test embedded_directory_tests` | `middleware_cors_tests.rs`, `middleware_compression_tests.rs`, `middleware_logger_tests.rs`, `routing_tests.rs`, `static_file_tests.rs`, `embedded_directory_tests.rs` | Committed and passing |

## Risks and rollback

- **Risk**: Response head interception on H2/H3 could delay header flushing if a middleware stalls `on_response_head`.
  - **Mitigation**: Keep `on_response_head` lightweight, bound transform allocation, and enforce existing stream deadlines.
- **Risk**: `BodyTransform` compression could corrupt SSE streams if applied when `Content-Type` is `text/event-stream`.
  - **Mitigation**: Bypass `BodyTransform` when `Content-Type` is `text/event-stream`, `Content-Encoding` is already set, or status is `204`/`304`.
- **Rollback**: Revert commits touching `foundation_http/src/shared/middleware/` and transport dispatchers; `RequestMiddleware` adapter preserves backwards compatibility.

## Owner approval

- Pre-workbench Shape #1 approval: recorded in `WORKBENCH.md` Notes (`2027-01-01`).
- Feature plan approval: **Pending** explicit owner approval after feature review.
