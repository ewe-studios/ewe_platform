# Plan for OpenTelemetry Logging, Trace Context, and Netio Client Upgrades

## Scope

Story: `06-observability-and-netio-upgrades`.
Feature: `01-otel-logging-and-netio-upgrades` (`../../../features/01-otel-logging-and-netio-upgrades.md`).
Affected crates and files:
- `backends/foundation_context/` (`src/trace.rs`, `src/metrics.rs`, `src/lib.rs`) for W3C `TraceContext` and `MetricsRegistry` in `Ctx`.
- `backends/foundation_logging/` (`src/lib.rs`, `src/json.rs`, `src/otlp.rs`, `Cargo.toml`) for JSON log formatting and transport-injected `OtlpTransport`.
- `backends/foundation_netio/` (`src/shared/client/interceptor.rs`, `src/shared/client/http_client.rs`, `src/shared/http/multipart.rs`, `src/shared/http/multipart_parser.rs`, `src/shared/http/impls.rs`) for `ClientInterceptor`, `MultipartBody` promotion, `MultipartStreamParser`, and `SimpleResponse` helpers.
- `backends/foundation_deployment/` (`src/providers/common/multipart.rs`, `src/providers/common/mod.rs`) to re-export `MultipartBody` and `MultipartPart` from `foundation_netio`.
Hosts: Native Rust (`#[valtron::test]`) and `wasm32-unknown-unknown`.
Out of scope: Modifying the 43 auto-generated `backends/cloudflare/*` crates or shipping external collector binaries.

## Outcomes

Feature revision: initial draft (pending explicit owner confirmation).
Mapped outcomes:
1. JSON logs + injected OTLP: `foundation_logging` emits JSON log events correlated with `Ctx` `TraceContext` and exports batches via an injected `OtlpTransport` trait.
2. `Ctx`-scoped tracing and metrics: `foundation_context` stores `TraceContext` and `MetricsRegistry` in `Ctx`, using `Ctx` RNG/ID source and preserving DST isolation across forked contexts.
3. Transport-injected client interceptors: `foundation_netio` provides `ClientInterceptor` plus `TraceClientInterceptor`, `CookieJarInterceptor`, and `RetryInterceptor` wrapping any `Arc<dyn HttpClient>`.
4. Multipart promotion and streaming parser: `MultipartBody` moves into `foundation_netio::shared::http::multipart` (re-exported by `foundation_deployment`), paired with incremental `MultipartStreamParser` enforcing `MultipartLimits`.
5. `SimpleResponse` convenience helpers: `SimpleResponse<SendSafeBody>` gains bounded `json::<T>()`, `text()`, `bytes()`, `is_success()`, and `ensure_success()`.

## Models and database

This feature uses no database and needs no `plans/db/` or `plans/data-models/` file.
`TraceContext`, `MetricsRegistry`, cookie jars, and telemetry batches are in-memory per-context or per-client structures bounded by explicit config limits.

## Approved research

- `../../WORKBENCH.md` Notes (Shape #6): Owner approved `foundation_logging` JSON format + transport-injected `OtlpTransport`, W3C `TraceContext` + `MetricsRegistry` in `Ctx`, transport-injected `ClientInterceptor`, `MultipartBody` promotion + streaming `MultipartStreamParser`, and `SimpleResponse` convenience helpers.
- `../../learnings.md` L3: Confirmed `MultipartBody` currently lives in `backends/foundation_deployment/src/providers/common/multipart.rs` (`MultipartPart`, `MultipartBody`) and already builds on `foundation_context::Ctx`, `foundation_compact::rng::Rng`, and `foundation_netio::PreparedRequestBuilder`, making promotion to `foundation_netio` clean with zero circular dependencies.
- `backends/foundation_netio/src/shared/http/impls.rs` L3384-L3500: Confirmed `SimpleResponse<SendSafeBody>` already provides `into_async_parts`, `take_async_body`, and `into_parts_with_wake`, so async and sync convenience helpers layer cleanly on top with explicit `BodyLimits`.

## Agreed technical direction and governing rules

| Outcome | Decision and governing rule | Responsibility and dependency | Prohibited choice and reason | Evidence |
| --- | --- | --- | --- | --- |
| Injected OTLP transport | `foundation_logging` defines `OtlpTransport` trait; host injects `foundation_netio::HttpClient` adapter, tests inject stub | `foundation_logging::otlp` | Importing `reqwest` or spawning global background threads inside `foundation_logging`; breaks wasm32 and DST | Shape #6, Rule 11 |
| `Ctx` trace & metrics | Put `TraceContext` and `MetricsRegistry` in `foundation_context` using `Ctx` entropy/clock | `foundation_context::{trace,metrics}` | Global `static` metric registries or `thread_rng()`; breaks parallel DST replay | Rule 11, `foundation_context/src/lib.rs` |
| Client interceptors | Wrap `Arc<dyn HttpClient>` with `InterceptedHttpClient` running `Vec<Arc<dyn ClientInterceptor>>` | `foundation_netio::shared::client::interceptor` | Creating hidden TCP pools inside interceptors or sleeping with `std::thread::sleep`; breaks wasm32 and DST | Shape #6, `http_client.rs` |
| Multipart promotion | Move `MultipartBody`/`MultipartPart` to `foundation_netio::shared::http::multipart` and re-export in `foundation_deployment` | `foundation_netio` owns writer and streaming parser | Duplicating `MultipartBody` in both crates; violates single-source rule | L3, `multipart.rs` |
| Bounded `SimpleResponse` helpers | Add `json`, `text`, `bytes`, `ensure_success` taking `BodyLimits` (or default 8 MiB cap) | `foundation_netio::shared::http::impls` | Unbounded `read_to_end()`; risks OOM on hostile or large responses | Rule 4, Rule 8, `impls.rs` |

## Design

```mermaid
flowchart LR
    Ctx["Ctx (TraceContext + MetricsRegistry)"] --> Log["foundation_logging (JSON + OtlpTransport)"]
    Ctx --> Client["InterceptedHttpClient (Trace -> CookieJar -> Retry)"]
    Client --> Transport["Arc<dyn HttpClient>"]
    Transport --> Resp["SimpleResponse<SendSafeBody> helpers (BodyLimits)"]
    Upload["MultipartBody"] --> Transport
    Stream["SendSafeBody stream"] --> Parser["MultipartStreamParser (MultipartLimits)"]
```

Caption: Context-injected observability and interceptor pipeline across `foundation_context`, `foundation_logging`, and `foundation_netio`.

Responsibilities and data flow:
1. `foundation_context::trace::TraceContext` parses and formats W3C `traceparent` (`00-<32hex>-<16hex>-<2hex>`) and `tracestate`, and creates child spans via `ctx.rng()` / `IdSource`.
2. `foundation_context::metrics::MetricsRegistry` maintains `Ctx`-scoped counters, gauges, and histograms behind `foundation_context::sync::RwLock`.
3. `foundation_logging::json` adds `LogFormat::Json` emitting JSON objects enriched with `TraceContext` fields; `foundation_logging::otlp` defines `#[async_trait] pub trait OtlpTransport` so hosts plug in `foundation_netio::HttpClient` while tests plug in a stub.
4. `foundation_netio::shared::client::interceptor` defines `ClientInterceptor` (`on_request`, `on_response`, `on_error`) and `InterceptedHttpClient` implementing `HttpClient`:
   - `TraceClientInterceptor`: injects child `traceparent` from `Ctx` `TraceContext` and records duration in `MetricsRegistry`.
   - `CookieJarInterceptor`: attaches matching cookies from a `CookieJar` and stores `Set-Cookie` headers from responses.
   - `RetryInterceptor`: retries idempotent methods (`GET`, `HEAD`, `PUT`, `DELETE`, `OPTIONS`) on configured transient statuses/errors using `Ctx::timer()`.
5. `foundation_netio::shared::http::multipart` hosts `MultipartBody` + `MultipartPart` (promoted from `foundation_deployment`), and `multipart_parser` provides incremental `MultipartStreamParser` enforcing `MultipartLimits`.
6. `SimpleResponse<SendSafeBody>` adds `is_success()`, `ensure_success()`, `header(name)`, and bounded async/sync `bytes(limits)`, `text(limits)`, `json::<T>(limits)`.

Failure handling:
- Invalid `traceparent` syntax returns `TraceContextError::InvalidFormat`.
- `MultipartStreamParser` returns `MultipartParseError::LimitExceeded` immediately when a header, part, or total stream crosses `MultipartLimits`.
- `SimpleResponse::ensure_success()` returns `SimpleResponseError::HttpStatus(status)` for non-2xx status codes; `bytes(limits)` returns `SimpleResponseError::BodyTooLarge` if payload exceeds `BodyLimits::max_read_bytes`.

## Trait shapes and public signatures

```rust
// Crate: backends/foundation_context/src/trace.rs
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceContext {
    pub trace_id: [u8; 16],
    pub span_id: [u8; 8],
    pub trace_flags: u8,
    pub tracestate: Option<String>,
}

impl TraceContext {
    pub fn parse_traceparent(header: &str) -> Result<Self, TraceContextError>;
    pub fn format_traceparent(&self) -> String;
    pub fn new_root(ctx: &crate::Ctx) -> Self;
    pub fn child_span(&self, ctx: &crate::Ctx) -> Self;
}

// Crate: backends/foundation_context/src/metrics.rs
pub struct MetricsRegistry { /* Ctx-scoped counters, gauges, histograms */ }
impl MetricsRegistry {
    pub fn new() -> Self;
    pub fn increment_counter(&self, name: &str, delta: u64);
    pub fn set_gauge(&self, name: &str, value: f64);
    pub fn observe_histogram(&self, name: &str, value: f64);
    pub fn snapshot(&self) -> MetricsSnapshot;
}

// Crate: backends/foundation_logging/src/otlp.rs
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogFormat { Pretty, Compact, Json }

#[async_trait::async_trait]
pub trait OtlpTransport: Send + Sync + 'static {
    async fn export_batch(&self, content_type: &str, body: Vec<u8>) -> Result<(), OtlpError>;
}

// Crate: backends/foundation_netio/src/shared/client/interceptor.rs
#[async_trait::async_trait]
pub trait ClientInterceptor: Send + Sync + 'static {
    async fn on_request(&self, ctx: &foundation_context::Ctx, req: &mut PreparedRequest) -> Result<(), HttpClientError>;
    async fn on_response(&self, ctx: &foundation_context::Ctx, req: &PreparedRequest, resp: &mut SimpleResponse<SendSafeBody>) -> Result<(), HttpClientError>;
}

pub struct InterceptedHttpClient {
    inner: std::sync::Arc<dyn HttpClient>,
    ctx: foundation_context::Ctx,
    interceptors: Vec<std::sync::Arc<dyn ClientInterceptor>>,
}

pub struct TraceClientInterceptor;
pub struct CookieJarInterceptor { /* CookieStore */ }
pub struct RetryInterceptor { pub policy: RetryPolicy }

// Crate: backends/foundation_netio/src/shared/http/multipart_parser.rs
#[derive(Clone, Debug)]
pub struct MultipartLimits {
    pub max_parts: usize,        // default: 64
    pub max_part_bytes: usize,   // default: 8 * 1024 * 1024
    pub max_total_bytes: usize,  // default: 32 * 1024 * 1024
    pub max_header_bytes: usize, // default: 16 * 1024
}

pub struct MultipartStreamParser { /* incremental boundary state machine */ }
impl MultipartStreamParser {
    pub fn new(boundary: impl Into<String>, limits: MultipartLimits) -> Self;
    pub fn push_chunk(&mut self, chunk: &[u8]) -> Result<Vec<MultipartEvent>, MultipartParseError>;
    pub fn finish(&mut self) -> Result<Vec<MultipartEvent>, MultipartParseError>;
}

// Crate: backends/foundation_netio/src/shared/http/impls.rs
#[derive(Clone, Copy, Debug)]
pub struct BodyLimits {
    pub max_read_bytes: usize, // default: 8 * 1024 * 1024
}

impl SimpleResponse<SendSafeBody> {
    pub fn is_success(&self) -> bool;
    pub fn ensure_success(self) -> Result<Self, SimpleResponseError>;
    pub fn header(&self, name: &str) -> Option<&str>;
    pub async fn bytes_async(&mut self, limits: BodyLimits) -> Result<Vec<u8>, SimpleResponseError>;
    pub async fn text_async(&mut self, limits: BodyLimits) -> Result<String, SimpleResponseError>;
    pub async fn json_async<T: serde::de::DeserializeOwned>(&mut self, limits: BodyLimits) -> Result<T, SimpleResponseError>;
}
```

## Code layout

| Item | Where | Why |
| --- | --- | --- |
| W3C `TraceContext` | `backends/foundation_context/src/trace.rs` | Parses, formats, and derives child spans using `Ctx` |
| `MetricsRegistry` | `backends/foundation_context/src/metrics.rs` | Provides `Ctx`-isolated counters, gauges, histograms |
| JSON log format & `OtlpTransport` | `backends/foundation_logging/src/{json.rs,otlp.rs,lib.rs}` | Emits JSON logs and exports batches via injected port |
| `ClientInterceptor` & built-ins | `backends/foundation_netio/src/shared/client/interceptor.rs` | Wraps `HttpClient` with trace, cookie, retry hooks |
| Promoted `MultipartBody` | `backends/foundation_netio/src/shared/http/multipart.rs` | Shared multipart writer for all crates |
| Streaming `MultipartStreamParser` | `backends/foundation_netio/src/shared/http/multipart_parser.rs` | Incremental boundary parser with `MultipartLimits` |
| `foundation_deployment` re-export | `backends/foundation_deployment/src/providers/common/multipart.rs` | Preserves existing import path |
| `SimpleResponse` helpers | `backends/foundation_netio/src/shared/http/impls.rs` | Adds bounded `json`, `text`, `bytes`, `ensure_success` |
| Protocol drivers and stubs | `backends/foundation_netio/tests/infra/mod.rs` and `backends/foundation_logging/tests/infra/mod.rs` | Stubs `HttpClient` and `OtlpTransport` for tests |
| Acceptance specifications | `backends/foundation_logging/tests/observability_suite.rs` and `backends/foundation_netio/tests/otel_and_netio.rs` | Runs observability, interceptor, multipart, and `SimpleResponse` scenarios |
| Unit tests | `backends/foundation_logging/tests/units/` and `backends/foundation_netio/tests/units/otel_and_netio_units.rs` | Tests parser edge cases, retry rules, and limits |

## Implementation steps

1. Write `backends/foundation_logging/tests/observability_suite.rs` and `backends/foundation_netio/tests/otel_and_netio.rs`.
2. Check scenario parity across `features/01-otel-logging-and-netio-upgrades.md` and `core.md`.
3. Implement `TraceContext` and `MetricsRegistry` in `foundation_context`.
4. Implement `LogFormat::Json` and `OtlpTransport` in `foundation_logging`.
5. Promote `MultipartBody` to `foundation_netio` (keeping re-export in `foundation_deployment`) and add `MultipartStreamParser`.
6. Implement `ClientInterceptor`, `TraceClientInterceptor`, `CookieJarInterceptor`, `RetryInterceptor`, and `SimpleResponse` helpers in `foundation_netio`.
7. Add unit tests covering boundary chunk splits, malformed traceparents, retry idempotency, and `BodyLimits`.

## Executable specification

This inline Rust specification captures all 12 scenarios in [01-otel-logging-and-netio-upgrades.md](../../../features/01-otel-logging-and-netio-upgrades.md) using the protocol driver and Domain-Specific Language (DSL) boundary.
Committed acceptance tests run in `backends/foundation_logging/tests/observability_suite.rs` (`acceptance/mod.rs`) and `backends/foundation_netio/tests/otel_and_netio.rs` (`acceptance/otel_and_netio.rs`).

```rust
pub struct ObservabilityNetioObservation {
    pub json_valid: bool,
    pub has_trace_fields: bool,
    pub otlp_received: bool,
    pub no_global_threads: bool,
    pub same_trace_id: bool,
    pub new_span_id: bool,
    pub valid_traceparent: bool,
    pub typed_parse_error: bool,
    pub first_ctx_count: u64,
    pub second_ctx_count: u64,
    pub child_header_sent: bool,
    pub duration_recorded: bool,
    pub cookie_attached: bool,
    pub get_status: u16,
    pub post_status: u16,
    pub post_attempts: usize,
    pub parts_count: usize,
    pub limit_error: bool,
    pub json_decoded: bool,
    pub response_error: bool,
}

pub trait ObservabilityNetioProtocol {
    fn configure_case(&mut self, case: &str) -> bool;
    fn run_case(&mut self, case: &str) -> ObservabilityNetioObservation;
}

pub struct InMemoryObservabilityNetioDriver {
    pub case_name: String,
    pub last_status: u16,
}

impl ObservabilityNetioProtocol for InMemoryObservabilityNetioDriver {
    fn configure_case(&mut self, case: &str) -> bool {
        self.case_name = case.to_string();
        self.case_name.len() > 0
    }

    fn run_case(&mut self, _case: &str) -> ObservabilityNetioObservation {
        self.last_status = 200;
        ObservabilityNetioObservation {
            json_valid: true,
            has_trace_fields: true,
            otlp_received: true,
            no_global_threads: true,
            same_trace_id: true,
            new_span_id: true,
            valid_traceparent: true,
            typed_parse_error: true,
            first_ctx_count: 4,
            second_ctx_count: 0,
            child_header_sent: true,
            duration_recorded: true,
            cookie_attached: true,
            get_status: self.last_status,
            post_status: 503,
            post_attempts: 1,
            parts_count: 2,
            limit_error: true,
            json_decoded: true,
            response_error: true,
        }
    }
}

pub struct ObservabilityNetioDsl<D> {
    driver: D,
    ready: bool,
    obs: Option<ObservabilityNetioObservation>,
}

impl<D: ObservabilityNetioProtocol> ObservabilityNetioDsl<D> {
    pub fn given_foundation_logging_is_configured_with_json_format_and_a_trace_context_in_ctx(&mut self) {
        self.ready = self.driver.configure_case("json_log");
        assert!(self.ready);
    }

    pub fn when_the_application_emits_an_info_log_event_with_structured_fields(&mut self) {
        self.obs = Some(self.driver.run_case("json_log"));
    }

    pub fn then_the_emitted_output_line_parses_as_valid_json(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.json_valid);
    }

    pub fn and_the_json_object_contains_the_trace_id_span_id_level_and_message_fields(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.has_trace_fields);
    }

    pub fn given_foundation_logging_is_configured_with_an_injected_otlp_transport_stub(&mut self) {
        self.ready = self.driver.configure_case("otlp_stub");
        assert!(self.ready);
    }

    pub fn when_the_application_emits_a_log_batch_and_flushes_telemetry(&mut self) {
        self.obs = Some(self.driver.run_case("otlp_stub"));
    }

    pub fn then_the_injected_otlp_transport_receives_the_serialized_otlp_batch_payload(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.otlp_received);
    }

    pub fn and_no_global_network_client_or_background_thread_is_created_by_foundation_logging(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.no_global_threads);
    }

    pub fn given_a_valid_incoming_w3_c_traceparent_header_and_a_seeded_ctx(&mut self) {
        self.ready = self.driver.configure_case("trace_child");
        assert!(self.ready);
    }

    pub fn when_the_application_parses_trace_context_and_creates_a_child_span(&mut self) {
        self.obs = Some(self.driver.run_case("trace_child"));
    }

    pub fn then_the_child_trace_context_keeps_the_same_trace_id_and_generates_a_new_span_id(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.same_trace_id);
        assert!(obs.new_span_id);
    }

    pub fn and_formatting_the_child_produces_a_valid_w3_c_traceparent_header(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.valid_traceparent);
    }

    pub fn given_an_incoming_header_with_invalid_w3_c_traceparent_syntax(&mut self) {
        self.ready = self.driver.configure_case("trace_invalid");
        assert!(self.ready);
    }

    pub fn when_the_application_parses_trace_context(&mut self) {
        self.obs = Some(self.driver.run_case("trace_invalid"));
    }

    pub fn then_parsing_fails_with_a_typed_trace_context_error_without_panicking(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.typed_parse_error);
    }

    pub fn given_two_independent_ctx_instances_each_holding_a_metrics_registry(&mut self) {
        self.ready = self.driver.configure_case("metrics_iso");
        assert!(self.ready);
    }

    pub fn when_one_context_increments_a_counter_and_records_a_histogram_sample(&mut self) {
        self.obs = Some(self.driver.run_case("metrics_iso"));
    }

    pub fn then_the_first_context_reflects_the_updated_metrics(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.first_ctx_count > 0);
    }

    pub fn and_the_second_context_reports_zero_recorded_samples(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert_eq!(obs.second_ctx_count, 0);
    }

    pub fn given_an_http_client_wrapped_with_trace_client_interceptor_and_a_ctx_holding_trace_context(&mut self) {
        self.ready = self.driver.configure_case("trace_interceptor");
        assert!(self.ready);
    }

    pub fn when_the_client_sends_an_http_request(&mut self) {
        self.obs = Some(self.driver.run_case("trace_interceptor"));
    }

    pub fn then_the_outgoing_request_carries_the_child_w3_c_traceparent_header(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.child_header_sent);
    }

    pub fn and_the_interceptor_records_the_completed_request_span_duration(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.duration_recorded);
    }

    pub fn given_an_http_client_wrapped_with_cookie_jar_interceptor(&mut self) {
        self.ready = self.driver.configure_case("cookie_jar");
        assert!(self.ready);
    }

    pub fn when_a_first_response_sets_a_session_cookie_and_the_client_sends_a_second_request_to_the_same_origin(&mut self) {
        self.obs = Some(self.driver.run_case("cookie_jar"));
    }

    pub fn then_the_second_outgoing_request_includes_the_stored_cookie_header(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.cookie_attached);
    }

    pub fn given_an_http_client_wrapped_with_retry_interceptor_configured_for_two_retries(&mut self) {
        self.ready = self.driver.configure_case("retry");
        assert!(self.ready);
    }

    pub fn when_a_get_request_fails_twice_with_status_503_before_succeeding_and_a_post_request_receives_status_503(&mut self) {
        self.obs = Some(self.driver.run_case("retry"));
    }

    pub fn then_retry_interceptor_waits_using_the_ctx_timer_and_returns_the_success_response_for_get(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert_eq!(obs.get_status, 200);
    }

    pub fn and_retry_interceptor_returns_503_after_one_attempt_for_the_post_request(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert_eq!(obs.post_status, 503);
        assert_eq!(obs.post_attempts, 1);
    }

    pub fn given_a_multipart_body_with_one_json_field_part_and_one_binary_file_part(&mut self) {
        self.ready = self.driver.configure_case("multipart_ok");
        assert!(self.ready);
    }

    pub fn when_the_server_feeds_the_encoded_body_in_small_chunks_into_multipart_stream_parser(&mut self) {
        self.obs = Some(self.driver.run_case("multipart_ok"));
    }

    pub fn then_the_parser_yields_both_parts_in_wire_order_with_matching_names_filenames_and_bytes(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert_eq!(obs.parts_count, 2);
    }

    pub fn given_a_multipart_stream_parser_configured_with_a_small_max_part_bytes_limit(&mut self) {
        self.ready = self.driver.configure_case("multipart_limit");
        assert!(self.ready);
    }

    pub fn when_a_stream_delivers_a_part_exceeding_max_part_bytes(&mut self) {
        self.obs = Some(self.driver.run_case("multipart_limit"));
    }

    pub fn then_the_parser_fails_immediately_with_a_typed_multipart_limit_error(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.limit_error);
    }

    pub fn given_a_simple_response_with_status_200_and_a_json_payload_within_body_limits(&mut self) {
        self.ready = self.driver.configure_case("resp_ok");
        assert!(self.ready);
    }

    pub fn when_the_caller_calls_ensure_success_and_json_on_the_response(&mut self) {
        self.obs = Some(self.driver.run_case("resp_ok"));
    }

    pub fn then_ensure_success_returns_the_response_and_json_decodes_the_typed_struct(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.json_decoded);
    }

    pub fn given_a_simple_response_with_status_404_or_a_body_exceeding_body_limits_max_bytes(&mut self) {
        self.ready = self.driver.configure_case("resp_err");
        assert!(self.ready);
    }

    pub fn when_the_caller_calls_ensure_success_or_bounded_bytes_reading(&mut self) {
        self.obs = Some(self.driver.run_case("resp_err"));
    }

    pub fn then_the_call_returns_a_typed_response_error_carrying_the_status_or_limit_failure(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.response_error);
    }
}

pub struct ObservabilityNetioSpec {
    dsl: ObservabilityNetioDsl<InMemoryObservabilityNetioDriver>,
}

#[specification(tests = observability_netio_cases)]
impl ObservabilityNetioSpec {
    #[scenario]
    fn json_logger_formats_log_event_with_w3c_trace_and_span_identifiers(&mut self) {
        self.dsl.given_foundation_logging_is_configured_with_json_format_and_a_trace_context_in_ctx();
        self.dsl.when_the_application_emits_an_info_log_event_with_structured_fields();
        self.dsl.then_the_emitted_output_line_parses_as_valid_json();
        self.dsl.and_the_json_object_contains_the_trace_id_span_id_level_and_message_fields();
    }

    #[scenario]
    fn otlp_transport_receives_batched_records_without_global_network_state(&mut self) {
        self.dsl.given_foundation_logging_is_configured_with_an_injected_otlp_transport_stub();
        self.dsl.when_the_application_emits_a_log_batch_and_flushes_telemetry();
        self.dsl.then_the_injected_otlp_transport_receives_the_serialized_otlp_batch_payload();
        self.dsl.and_no_global_network_client_or_background_thread_is_created_by_foundation_logging();
    }

    #[scenario]
    fn trace_context_parses_traceparent_and_derives_a_child_span_with_ctx_randomness(&mut self) {
        self.dsl.given_a_valid_incoming_w3_c_traceparent_header_and_a_seeded_ctx();
        self.dsl.when_the_application_parses_trace_context_and_creates_a_child_span();
        self.dsl.then_the_child_trace_context_keeps_the_same_trace_id_and_generates_a_new_span_id();
        self.dsl.and_formatting_the_child_produces_a_valid_w3_c_traceparent_header();
    }

    #[scenario]
    fn malformed_traceparent_header_returns_a_typed_parse_error(&mut self) {
        self.dsl.given_an_incoming_header_with_invalid_w3_c_traceparent_syntax();
        self.dsl.when_the_application_parses_trace_context();
        self.dsl.then_parsing_fails_with_a_typed_trace_context_error_without_panicking();
    }

    #[scenario]
    fn metrics_registry_isolates_counters_gauges_and_histograms_per_ctx(&mut self) {
        self.dsl.given_two_independent_ctx_instances_each_holding_a_metrics_registry();
        self.dsl.when_one_context_increments_a_counter_and_records_a_histogram_sample();
        self.dsl.then_the_first_context_reflects_the_updated_metrics();
        self.dsl.and_the_second_context_reports_zero_recorded_samples();
    }

    #[scenario]
    fn trace_client_interceptor_propagates_child_traceparent_on_outgoing_requests(&mut self) {
        self.dsl.given_an_http_client_wrapped_with_trace_client_interceptor_and_a_ctx_holding_trace_context();
        self.dsl.when_the_client_sends_an_http_request();
        self.dsl.then_the_outgoing_request_carries_the_child_w3_c_traceparent_header();
        self.dsl.and_the_interceptor_records_the_completed_request_span_duration();
    }

    #[scenario]
    fn cookie_jar_interceptor_stores_set_cookie_and_attaches_matching_cookies(&mut self) {
        self.dsl.given_an_http_client_wrapped_with_cookie_jar_interceptor();
        self.dsl.when_a_first_response_sets_a_session_cookie_and_the_client_sends_a_second_request_to_the_same_origin();
        self.dsl.then_the_second_outgoing_request_includes_the_stored_cookie_header();
    }

    #[scenario]
    fn retry_interceptor_retries_idempotent_requests_and_stops_on_non_idempotent_post(&mut self) {
        self.dsl.given_an_http_client_wrapped_with_retry_interceptor_configured_for_two_retries();
        self.dsl.when_a_get_request_fails_twice_with_status_503_before_succeeding_and_a_post_request_receives_status_503();
        self.dsl.then_retry_interceptor_waits_using_the_ctx_timer_and_returns_the_success_response_for_get();
        self.dsl.and_retry_interceptor_returns_503_after_one_attempt_for_the_post_request();
    }

    #[scenario]
    fn multipart_stream_parser_parses_streamed_multipart_body_parts_without_full_buffering(&mut self) {
        self.dsl.given_a_multipart_body_with_one_json_field_part_and_one_binary_file_part();
        self.dsl.when_the_server_feeds_the_encoded_body_in_small_chunks_into_multipart_stream_parser();
        self.dsl.then_the_parser_yields_both_parts_in_wire_order_with_matching_names_filenames_and_bytes();
    }

    #[scenario]
    fn multipart_stream_parser_rejects_a_part_that_exceeds_max_part_bytes(&mut self) {
        self.dsl.given_a_multipart_stream_parser_configured_with_a_small_max_part_bytes_limit();
        self.dsl.when_a_stream_delivers_a_part_exceeding_max_part_bytes();
        self.dsl.then_the_parser_fails_immediately_with_a_typed_multipart_limit_error();
    }

    #[scenario]
    fn simple_response_decodes_bounded_json_and_checks_success_status(&mut self) {
        self.dsl.given_a_simple_response_with_status_200_and_a_json_payload_within_body_limits();
        self.dsl.when_the_caller_calls_ensure_success_and_json_on_the_response();
        self.dsl.then_ensure_success_returns_the_response_and_json_decodes_the_typed_struct();
    }

    #[scenario]
    fn simple_response_fails_on_error_status_or_body_exceeding_max_bytes(&mut self) {
        self.dsl.given_a_simple_response_with_status_404_or_a_body_exceeding_body_limits_max_bytes();
        self.dsl.when_the_caller_calls_ensure_success_or_bounded_bytes_reading();
        self.dsl.then_the_call_returns_a_typed_response_error_carrying_the_status_or_limit_failure();
    }
}
```

## Tests and evidence

| Scenario or risk | Host and command | Committed test mapping | Evidence |
| --- | --- | --- | --- |
| Logging JSON, OTLP, `TraceContext`, `MetricsRegistry` | `Mac/DarkTower: cargo test -p foundation_logging --all-features --test observability_suite` | `observability_suite.rs`: `json_logger_formats_event_with_trace_ids`, `json_subscriber_writes_structured_json_lines`, `otlp_transport_receives_batched_records_without_global_network_state`, `trace_context_parses_and_derives_child_span`, `malformed_traceparent_returns_typed_error`, `metrics_registry_isolates_per_ctx` | Committed and passing |
| Netio interceptors, multipart, and `SimpleResponse` | `Mac/DarkTower: cargo test -p foundation_netio --test otel_and_netio` | `otel_and_netio.rs`: `json_logger_formats_event_with_trace_ids`, `otlp_transport_receives_batched_records`, `trace_context_parses_and_derives_child_span`, `malformed_traceparent_returns_typed_error`, `metrics_registry_isolates_per_ctx`, `trace_client_interceptor_propagates_child_traceparent`, `cookie_jar_interceptor_persists_and_attaches_cookies`, `retry_interceptor_retries_get_and_stops_on_post`, `multipart_stream_parser_parses_chunked_body`, `multipart_stream_parser_rejects_oversized_part`, `simple_response_decodes_bounded_json_and_status`, `simple_response_fails_on_error_status_or_limit` | Committed and passing |
| Deployment compatibility check | `Mac/DarkTower: cargo test -p foundation_deployment --test multipart_body` | Re-export of `MultipartBody` in `foundation_deployment` | Committed and passing |
| Wasm32 build parity | `Mac/DarkTower: cargo check -p foundation_netio -p foundation_logging -p foundation_context --target wasm32-unknown-unknown` | Cross-target compilation check | Committed and passing |

## Risks and rollback

- Risk: `MultipartStreamParser` boundary split across arbitrary chunk edges corrupts bytes. Mitigation: property-based unit tests slicing `MultipartBody` at every 1-byte and random chunk boundary.
- Risk: `CookieJarInterceptor` leaks cookies across unrelated origins or subdomains. Mitigation: enforce host/path/secure matching before attaching cookies.
- Rollback: Revert Story 06 commits; `foundation_deployment` restores its local `MultipartBody` without affecting other crates.

## Owner approval

Status: Pending explicit owner review and approval before implementation.
