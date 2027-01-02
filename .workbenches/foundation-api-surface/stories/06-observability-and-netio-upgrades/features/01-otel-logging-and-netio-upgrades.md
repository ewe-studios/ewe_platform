# Feature: OpenTelemetry Logging, Trace Context, and Netio Client Upgrades

## Context

`foundation_logging` formats structured logs and exports telemetry through an injected `OtlpTransport` port without creating global sockets or threads.
World Wide Web Consortium (W3C) `TraceContext` holds a 16-byte trace identifier, an 8-byte parent span identifier, trace flags, and optional `tracestate` entries inside `Ctx`.
`MetricsRegistry` holds `Ctx`-scoped counters, gauges, and histograms so Deterministic Simulation Testing (DST) tests never share global metric state.
`ClientInterceptor` wraps `foundation_netio::HttpClient` calls with composable request, response, and error hooks (`TraceClientInterceptor`, `CookieJarInterceptor`, `RetryInterceptor`).
`MultipartBody` constructs `multipart/form-data` requests in `foundation_netio`, and `MultipartStreamParser` parses incoming multipart byte streams incrementally within `MultipartLimits`.
`SimpleResponse` convenience helpers decode bounded Hypertext Transfer Protocol (HTTP) responses (`json`, `text`, `bytes`, `is_success`, `ensure_success`) using explicit byte caps.

## Scenarios

```gherkin
Feature: OpenTelemetry logging, trace context, and netio client upgrades

  Rule: Structured JSON logging includes active trace context and exports through injected OtlpTransport

    Scenario: JSON logger formats log event with W3C trace and span identifiers
      Given foundation_logging is configured with JSON format and a TraceContext in Ctx
      When the application emits an info log event with structured fields
      Then the emitted output line parses as valid JSON
      And the JSON object contains the trace_id, span_id, level, and message fields

    Scenario: OtlpTransport receives batched records without global network state
      Given foundation_logging is configured with an injected OtlpTransport stub
      When the application emits a log batch and flushes telemetry
      Then the injected OtlpTransport receives the serialized OTLP batch payload
      And no global network client or background thread is created by foundation_logging

  Rule: W3C TraceContext and MetricsRegistry live inside Ctx

    Scenario: TraceContext parses traceparent and derives a child span with Ctx randomness
      Given a valid incoming W3C traceparent header and a seeded Ctx
      When the application parses TraceContext and creates a child span
      Then the child TraceContext keeps the same trace_id and generates a new span_id
      And formatting the child produces a valid W3C traceparent header

    Scenario: Malformed traceparent header returns a typed parse error
      Given an incoming header with invalid W3C traceparent syntax
      When the application parses TraceContext
      Then parsing fails with a typed TraceContextError without panicking

    Scenario: MetricsRegistry isolates counters, gauges, and histograms per Ctx
      Given two independent Ctx instances each holding a MetricsRegistry
      When one context increments a counter and records a histogram sample
      Then the first context reflects the updated metrics
      And the second context reports zero recorded samples

  Rule: ClientInterceptor decorates HttpClient without bypassing transport or Ctx timing

    Scenario: TraceClientInterceptor propagates child traceparent on outgoing requests
      Given an HttpClient wrapped with TraceClientInterceptor and a Ctx holding TraceContext
      When the client sends an HTTP request
      Then the outgoing request carries the child W3C traceparent header
      And the interceptor records the completed request span duration

    Scenario: CookieJarInterceptor stores Set-Cookie and attaches matching cookies
      Given an HttpClient wrapped with CookieJarInterceptor
      When a first response sets a session cookie and the client sends a second request to the same origin
      Then the second outgoing request includes the stored cookie header

    Scenario: RetryInterceptor retries idempotent requests and stops on non-idempotent POST
      Given an HttpClient wrapped with RetryInterceptor configured for two retries
      When a GET request fails twice with status 503 before succeeding and a POST request receives status 503
      Then RetryInterceptor waits using the Ctx timer and returns the success response for GET
      And RetryInterceptor returns 503 after one attempt for the POST request

  Rule: MultipartBody and MultipartStreamParser stream multipart data within configured limits

    Scenario: MultipartStreamParser parses streamed MultipartBody parts without full buffering
      Given a MultipartBody with one JSON field part and one binary file part
      When the server feeds the encoded body in small chunks into MultipartStreamParser
      Then the parser yields both parts in wire order with matching names, filenames, and bytes

    Scenario: MultipartStreamParser rejects a part that exceeds max_part_bytes
      Given a MultipartStreamParser configured with a small max_part_bytes limit
      When a stream delivers a part exceeding max_part_bytes
      Then the parser fails immediately with a typed MultipartLimitError

  Rule: SimpleResponse helpers decode bounded bodies and check HTTP status

    Scenario: SimpleResponse decodes bounded JSON and checks success status
      Given a SimpleResponse with status 200 and a JSON payload within BodyLimits
      When the caller calls ensure_success and json on the response
      Then ensure_success returns the response and json decodes the typed struct

    Scenario: SimpleResponse fails on error status or body exceeding max_bytes
      Given a SimpleResponse with status 404 or a body exceeding BodyLimits max_bytes
      When the caller calls ensure_success or bounded bytes reading
      Then the call returns a typed response error carrying the status or limit failure
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| Format JSON log | Entity | Caller logs an event while `LogFormat::Json` is active. | Emits one JSON line with level, message, fields, and `TraceContext` IDs. |
| Export OTLP batch | Behaviour | Logger flushes buffered telemetry records. | Delivers the batch through the injected `OtlpTransport`. |
| Propagate `TraceContext` | Behaviour | Request enters server or exits `HttpClient`. | Parses `traceparent`/`tracestate`, derives child span, and updates `Ctx`. |
| Record metric | Entity | Code updates a counter, gauge, or histogram. | Mutates only the `MetricsRegistry` inside the current `Ctx`. |
| Intercept HTTP client | Behaviour | Caller sends a request via intercepted `HttpClient`. | Runs `on_request`, transport send, and `on_response` / `on_error` hooks. |
| Parse multipart stream | Behaviour | Server reads a `multipart/form-data` request body. | Yields `MultipartPartStream` items incrementally within `MultipartLimits`. |
| Decode `SimpleResponse` | Entity | Caller calls `json`, `text`, `bytes`, or `ensure_success`. | Validates status and byte limits and decodes the response body. |

## Scope

Inside:
- `foundation_logging` JSON formatter and `OtlpTransport` trait.
- `foundation_context` `TraceContext` and `MetricsRegistry`.
- `foundation_netio` `ClientInterceptor` (`TraceClientInterceptor`, `CookieJarInterceptor`, `RetryInterceptor`), `MultipartBody` promotion, `MultipartStreamParser`, and `SimpleResponse` convenience helpers.
- Backward-compatible `MultipartBody` re-export in `foundation_deployment`.

Outside:
- Global static Prometheus/OTLP background exporters (forbidden by `Ctx` injection rules).
- Full browser DevTools or external OTLP collector binaries.

### Data models

| Model | Data and rules | Who controls it |
| --- | --- | --- |
| `LogConfig` | Holds `format` (`Pretty`, `Compact`, `Json`), `filter`, and optional `OtlpExportConfig` (`batch_size`, `flush_interval`). | Application host |
| `TraceContext` | Holds `trace_id` (16 bytes), `span_id` (8 bytes), `trace_flags` (1 byte), and `tracestate`. | `foundation_context` |
| `MetricsRegistry` | Holds thread-safe `Ctx`-scoped counters, gauges, and histograms keyed by metric name and labels. | `foundation_context` |
| `RetryPolicy` | Holds `max_retries` (default 2), `base_backoff`, `max_backoff`, and `retry_statuses` (default 429, 502, 503, 504). | Caller / `RetryInterceptor` |
| `MultipartLimits` | Holds `max_parts` (default 64), `max_part_bytes` (default 8 MiB), `max_total_bytes` (default 32 MiB), and `max_header_bytes` (default 16 KiB). | `MultipartStreamParser` |
| `BodyLimits` | Holds `max_read_bytes` (default 8 MiB) for `SimpleResponse` bounded body helpers. | `SimpleResponse` caller |

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Linkage | Every child `TraceContext` preserves the parent `trace_id` and produces a distinct non-zero `span_id`. |
| L2 | Conservation | Isolated `Ctx` instances never leak `MetricsRegistry` updates or `TraceContext` state to each other. |
| L3 | Bound | `OtlpTransport` sends batches strictly through the injected port and never opens hidden global sockets. |
| L4 | Ordering | `ClientInterceptor::on_request` runs in registration order before send, and `on_response` runs in reverse order after send. |
| L5 | Idempotence | `RetryInterceptor` never retries non-idempotent methods unless the caller explicitly marks the request idempotent. |
| L6 | Bound | `MultipartStreamParser` stops immediately with a limit error if any part or total stream exceeds `MultipartLimits`. |
| L7 | Bound | `SimpleResponse` body helpers never allocate or read past `BodyLimits::max_read_bytes`. |

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | `foundation_logging` creates zero global HTTP clients or hidden threads. |
| I2 | All timers and randomness in `TraceContext` and `RetryInterceptor` come from `Ctx`. |
| I3 | `MultipartBody` remains importable from `foundation_deployment` via re-export so existing deployment crates compile unchanged. |
