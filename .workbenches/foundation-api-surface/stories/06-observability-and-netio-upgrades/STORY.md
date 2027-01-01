---
status: completed
completed: 2027-01-01
---

# Upgrade Observability and Netio Client Ergonomics

## Product goals

- `../../GOAL.md#what-we-want`

## Context

`foundation_logging` writes application log records using structured tracing or console output.
JavaScript Object Notation (JSON) log formatting writes one machine-readable JSON object per log event, including active trace and span identifiers.
OpenTelemetry Protocol (OTLP) is the standard wire format for sending logs, traces, and metrics to an observability collector.
An injected `OtlpTransport` lets the host supply `foundation_netio::HttpClient` or a test stub without adding network globals inside `foundation_logging`.
World Wide Web Consortium (W3C) `TraceContext` carries `traceparent` and `tracestate` headers across service boundaries inside `Ctx`.
`MetricsRegistry` records counters, gauges, and histograms inside `Ctx` so tests isolate metrics per run.
`ClientInterceptor` hooks outgoing requests and incoming responses on `foundation_netio::HttpClient` without bypassing the transport.
`MultipartBody` builds `multipart/form-data` uploads, and `MultipartStreamParser` parses incoming multipart streams incrementally within byte limits.
`SimpleResponse` convenience helpers decode bounded JSON, text, bytes, and status checks directly from responses.

## Rust runtime

Valtron (`#[valtron::test]`).

## Owner's outcome

As an operator and service author, I want structured JSON logging, transport-injected OTLP export, W3C trace propagation, `Ctx`-injected metrics, `HttpClient` interceptors, streaming multipart parsing, and ergonomic `SimpleResponse` helpers.

## Start

`foundation_logging` only formats plain text logs via `tracing_subscriber::fmt()` or `println!`, `foundation_netio::HttpClient` has no interceptor chain, `MultipartBody` lives inside `foundation_deployment`, and `SimpleResponse<SendSafeBody>` lacks high-level `json`, `text`, and `ensure_success` helpers.

## Behaviours

- B1: `foundation_logging` emits structured JSON log lines with `Ctx` trace and span identifiers when configured for JSON output.
- B2: `foundation_logging` batches and exports telemetry through an injected `OtlpTransport` without owning global network sockets.
- B3: `Ctx` stores and forks W3C `TraceContext` (`traceparent`, `tracestate`) and `MetricsRegistry` per execution tree.
- B4: `ClientInterceptor` runs `TraceClientInterceptor`, `CookieJarInterceptor`, and `RetryInterceptor` cleanly around `foundation_netio::HttpClient` calls.
- B5: `MultipartBody` lives in `foundation_netio` for all callers, and `MultipartStreamParser` streams incoming multipart parts incrementally under configured limits.
- B6: `SimpleResponse<SendSafeBody>` provides bounded async and sync convenience helpers (`json`, `text`, `bytes`, `is_success`, `ensure_success`).
- B7: Oversized multipart parts, malformed `traceparent` headers, and failing HTTP statuses return typed errors without panicking or buffering unbounded bodies.

## Examples

### Example: Trace context flows from incoming request through HttpClient and JSON logs

A service receives an HTTP request carrying a W3C `traceparent` header.
The server parses `TraceContext` into `Ctx`, writes a JSON log line containing the trace identifier, increments a counter in `MetricsRegistry`, and calls a downstream service through `HttpClient` with `TraceClientInterceptor`.
The downstream request carries the child `traceparent` header, and `OtlpTransport` exports the recorded span and log batch.

#### Narratives

1. An incoming request enters the service with a W3C `traceparent` header.
2. The service parses `TraceContext` into `Ctx` and emits a JSON log entry with the trace and span identifiers.
3. The handler increments a request counter in `Ctx`'s `MetricsRegistry`.
4. The handler sends a downstream request through `HttpClient` wrapped with `TraceClientInterceptor`.
5. `TraceClientInterceptor` derives a child span using `Ctx` randomness and injects `traceparent` into the outgoing request.
6. The downstream response arrives and the handler reads typed JSON using `SimpleResponse::json()`.

#### Activities

- Correlate context: parse W3C `TraceContext` into `Ctx` and emit JSON logs with trace fields.
- Instrument client: run `TraceClientInterceptor`, `CookieJarInterceptor`, and `RetryInterceptor` on `HttpClient`.
- Read response: decode bounded JSON from `SimpleResponse`.

### Example: Streaming multipart parser enforces part limits without buffering whole upload

A client uploads a multi-part form using `MultipartBody` from `foundation_netio`.
The server feeds body chunks into `MultipartStreamParser` and processes each part stream as it arrives.
When a part exceeds the configured `max_part_bytes` limit, the parser stops immediately with a typed limit error.

#### Narratives

1. A client constructs a `MultipartBody` with metadata and file parts and sends it through `HttpClient`.
2. The server feeds incoming `SendSafeBody` chunks into `MultipartStreamParser`.
3. The parser yields each part header and incremental chunk without buffering the full upload.
4. When a second upload exceeds `max_part_bytes`, the parser rejects the upload immediately.

#### Activities

- Build upload: create `MultipartBody` in `foundation_netio`.
- Stream parse: consume chunks through `MultipartStreamParser` and enforce `MultipartLimits`.

### Example: Negative case — RetryInterceptor stops on non-idempotent POST or exhausted budget

A client sends a `POST` request that returns status `503` while `RetryInterceptor` is active.
Because `POST` is not idempotent by default, `RetryInterceptor` does not retry the request and returns the `503` response.
For an idempotent `GET` request, `RetryInterceptor` retries up to `max_retries` using the `Ctx` timer and stops when the budget ends.

#### Narratives

1. `RetryInterceptor` wraps an `HttpClient` returning status `503`.
2. For a `POST` request without explicit idempotency opt-in, `RetryInterceptor` sends the request once.
3. For a `GET` request, `RetryInterceptor` waits via the injected `Ctx` timer and stops at `max_retries`.

#### Activities

- Guard idempotency: skip retry on unsafe methods.
- Bound retries: stop after `max_retries` using `Ctx` timer.

## Entities and aggregates

| Entity or aggregate | Role |
| --- | --- |
| `LogFormat` and `OtlpTransport` | Controls JSON log formatting and transport-injected OTLP batch delivery. |
| `TraceContext` | Represents W3C `traceparent` and `tracestate` headers and creates child spans from `Ctx`. |
| `MetricsRegistry` | Stores `Ctx`-scoped counters, gauges, and histograms. |
| `ClientInterceptor` | Hooks `HttpClient` requests, responses, and errors without creating hidden transports. |
| `MultipartBody` and `MultipartStreamParser` | Builds outbound multipart bodies and parses inbound multipart streams incrementally. |
| `SimpleResponse` helpers | Reads bounded JSON, text, bytes, and checked status results from `SimpleResponse<SendSafeBody>`. |

## End

Services across native and WebAssembly (WASM) share structured JSON logs, injected OTLP export, W3C tracing, `Ctx` metrics, composable `HttpClient` interceptors, streaming multipart I/O, and concise `SimpleResponse` decoders.

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | research-approval | during-writing | Every research note has the owner's approval. |
| 02 | 01-otel-logging-and-netio-upgrades | after-feature | Proves JSON logs, `OtlpTransport`, `TraceContext`, `MetricsRegistry`, `ClientInterceptor` stack, `MultipartStreamParser`, and `SimpleResponse` helpers. |
| 03 | 10-stack-rust | after-story | Confirms Rust build, tests, and workspace lints pass. |

## Authority and boundaries

- `foundation_logging` owns `LogFormat::Json` and the `OtlpTransport` port trait.
- `foundation_context` owns `TraceContext` and `MetricsRegistry` stored in `Ctx`.
- `foundation_netio` owns `ClientInterceptor`, `TraceClientInterceptor`, `CookieJarInterceptor`, `RetryInterceptor`, `MultipartBody`, `MultipartStreamParser`, and `SimpleResponse` helpers.
- `foundation_deployment` keeps a backward-compatible re-export of `MultipartBody` from `foundation_netio`.
