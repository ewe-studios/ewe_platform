//! Acceptance tests for Story 06: Observability, Client Interceptors,
//! Multipart Streaming, and Bounded `SimpleResponse` Helpers.

use std::sync::Arc;
use std::time::Duration;

use foundation_core::valtron::valtron_test;
use foundation_logging::{
    format_json_event, InMemoryOtlpTransport, LogConfig, LogFormat, MetricBatch, MetricsRegistry,
    OtlpTransport, SpanBatch, SpanRecord, TraceContext, TraceContextError,
};
use foundation_netio::shared::client::body_reader::SimpleResponseError;
use foundation_netio::shared::client::http_client::HttpClient;
use foundation_netio::shared::client::interceptor::{
    CookieJarInterceptor, InterceptedHttpClient, RetryConfig, RetryInterceptor,
    TraceClientInterceptor,
};
use foundation_netio::shared::http::{SendSafeBody, SimpleHeaders, SimpleMethod, SimpleResponse, Status};
use foundation_netio::shared::multipart::{
    MultipartBody, MultipartEvent, MultipartLimits, MultipartParseError, MultipartPart,
    MultipartStreamParser,
};
use foundation_netio::PreparedRequestBuilder;

use crate::infra::{test_ctx_with_timer, StubHttpClient};

#[valtron_test]
fn json_logger_formats_event_with_trace_ids() {
    let (ctx, _) = test_ctx_with_timer(11, 1_700_000_000);
    let trace = TraceContext::new_root(&ctx);

    let json_line = format_json_event("INFO", "netio.test", "request completed", Some(&trace));
    let value: serde_json::Value =
        serde_json::from_str(&json_line).expect("formatted log event is valid JSON");

    assert_eq!(value["level"], "INFO");
    assert_eq!(value["message"], "request completed");
    assert_eq!(value["trace_id"], trace.trace_id_hex());
    assert_eq!(value["span_id"], trace.span_id_hex());
}

#[valtron_test]
async fn otlp_transport_receives_batched_records() {
    let (ctx, _) = test_ctx_with_timer(12, 1_700_000_000);
    let transport = Arc::new(InMemoryOtlpTransport::new());
    let config = LogConfig::new()
        .with_format(LogFormat::Json)
        .with_otlp_transport(Arc::clone(&transport) as Arc<dyn OtlpTransport>);

    let port = config.otlp_transport().expect("transport configured");
    let trace = TraceContext::new_root(&ctx);
    let metrics = MetricsRegistry::get_or_install(&ctx);
    metrics.counter("http_requests", &[("method", "GET")], 2);

    port.export_spans(SpanBatch {
        service_name: "netio-service".to_string(),
        spans: vec![SpanRecord {
            trace_id: trace.trace_id_hex(),
            span_id: trace.span_id_hex(),
            parent_span_id: None,
            name: "GET /items".to_string(),
            start_time_unix_nanos: 100,
            end_time_unix_nanos: 250,
            attributes: Vec::new(),
        }],
    })
    .await
    .expect("span batch export succeeds");

    port.export_metrics(MetricBatch {
        service_name: "netio-service".to_string(),
        metrics: metrics.snapshot(),
    })
    .await
    .expect("metric batch export succeeds");

    assert_eq!(transport.exported_spans().len(), 1);
    assert_eq!(transport.exported_metrics().len(), 1);
    assert_eq!(
        transport.exported_metrics()[0]
            .metrics
            .counter("http_requests", &[("method", "GET")]),
        Some(2)
    );
}

#[valtron_test]
fn trace_context_parses_and_derives_child_span() {
    let (ctx, _) = test_ctx_with_timer(13, 1_700_000_000);
    let raw = "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01";
    let parent = TraceContext::parse_traceparent(raw).expect("valid traceparent");
    let child = parent.child_span(&ctx);

    assert_eq!(child.trace_id, parent.trace_id);
    assert_ne!(child.span_id, parent.span_id);
    assert_eq!(parent.format_traceparent(), raw);
}

#[valtron_test]
fn malformed_traceparent_returns_typed_error() {
    let err = TraceContext::parse_traceparent("invalid-header").expect_err("must reject invalid");
    assert!(matches!(err, TraceContextError::InvalidFormat(_)));
}

#[valtron_test]
fn metrics_registry_isolates_per_ctx() {
    let (ctx_a, _) = test_ctx_with_timer(14, 1_700_000_000);
    let (ctx_b, _) = test_ctx_with_timer(15, 1_700_000_000);

    let reg_a = MetricsRegistry::get_or_install(&ctx_a);
    let reg_b = MetricsRegistry::get_or_install(&ctx_b);

    reg_a.increment_counter("calls", 4);
    reg_a.set_gauge("active", 3.0);
    reg_a.observe_histogram("dur_ms", 15.0);

    assert_eq!(reg_a.snapshot().counter("calls", &[]), Some(4));
    assert_eq!(reg_b.snapshot().counter("calls", &[]), None);
}

#[valtron_test]
async fn trace_client_interceptor_propagates_child_traceparent() {
    let (ctx, _) = test_ctx_with_timer(21, 1_700_000_000);
    let parent = TraceContext::new_root(&ctx)
        .with_tracestate("ewe=v1")
        .with_baggage("env=dst");
    parent.clone().store_in_ctx(&ctx);
    let metrics = MetricsRegistry::get_or_install(&ctx);

    let stub = Arc::new(StubHttpClient::new());
    stub.push_response(Status::OK, Vec::new(), b"ok".to_vec());

    let client = InterceptedHttpClient::new(Arc::clone(&stub) as Arc<dyn HttpClient>, ctx)
        .with_interceptor(Arc::new(TraceClientInterceptor::new()));

    let req = PreparedRequestBuilder::new(SimpleMethod::GET, "https://api.example.test/ping")
        .expect("valid request")
        .build();
    let resp = client.send_async(req).await.expect("request succeeds");
    assert!(resp.is_success());

    let recorded = stub.recorded();
    assert_eq!(recorded.len(), 1);
    let sent_tp = recorded[0]
        .header("traceparent")
        .expect("traceparent header injected");
    let parsed = TraceContext::parse_traceparent(sent_tp).expect("valid child traceparent");
    assert_eq!(parsed.trace_id, parent.trace_id);
    assert_ne!(parsed.span_id, parent.span_id);
    assert_eq!(recorded[0].header("tracestate"), Some("ewe=v1"));
    assert_eq!(recorded[0].header("baggage"), Some("env=dst"));

    assert_eq!(
        metrics
            .snapshot()
            .counter("http_client_requests_total", &[("method", "GET"), ("status", "200")]),
        Some(1)
    );
}

#[valtron_test]
async fn cookie_jar_interceptor_persists_and_attaches_cookies() {
    let (ctx, _) = test_ctx_with_timer(22, 1_700_000_000);
    let stub = Arc::new(StubHttpClient::new());
    stub.push_response(
        Status::OK,
        vec![("Set-Cookie", "session=xyz123; Path=/; HttpOnly")],
        b"logged in".to_vec(),
    );
    stub.push_response(Status::OK, Vec::new(), b"profile".to_vec());

    let cookie_interceptor = Arc::new(CookieJarInterceptor::new(ctx.clone()));
    let client = InterceptedHttpClient::new(Arc::clone(&stub) as Arc<dyn HttpClient>, ctx)
        .with_interceptor(cookie_interceptor);

    let login = PreparedRequestBuilder::new(SimpleMethod::POST, "https://app.example.test/login")
        .expect("valid login request")
        .build();
    let _ = client.send_async(login).await.expect("login succeeds");

    let profile = PreparedRequestBuilder::new(SimpleMethod::GET, "https://app.example.test/me")
        .expect("valid profile request")
        .build();
    let _ = client.send_async(profile).await.expect("profile succeeds");

    let recorded = stub.recorded();
    assert_eq!(recorded.len(), 2);
    assert_eq!(recorded[0].header("cookie"), None);
    assert_eq!(recorded[1].header("cookie"), Some("session=xyz123"));
}

#[valtron_test]
async fn retry_interceptor_retries_get_and_stops_on_post() {
    let (ctx, timer) = test_ctx_with_timer(23, 1_700_000_000);
    let stub = Arc::new(StubHttpClient::new());
    stub.push_response(
        Status::TooManyRequests,
        vec![("Retry-After", "2")],
        b"slow down".to_vec(),
    );
    stub.push_response(Status::OK, Vec::new(), b"recovered".to_vec());
    stub.push_response(Status::ServiceUnavailable, Vec::new(), b"busy".to_vec());

    let retry = RetryInterceptor::new(
        RetryConfig::default()
            .with_max_retries(2)
            .with_base_backoff(Duration::from_millis(50))
            .with_max_backoff(Duration::from_secs(5)),
    );
    let client = InterceptedHttpClient::new(Arc::clone(&stub) as Arc<dyn HttpClient>, ctx)
        .with_retry(retry);

    let get_req = PreparedRequestBuilder::new(SimpleMethod::GET, "https://api.example.test/data")
        .expect("valid GET")
        .build();
    let get_resp = client.send_async(get_req).await.expect("GET succeeds");
    assert_eq!(get_resp.get_status(), Status::OK);

    let post_req =
        PreparedRequestBuilder::new(SimpleMethod::POST, "https://api.example.test/orders")
            .expect("valid POST")
            .body(SendSafeBody::Text("{}".to_string()))
            .build();
    let post_resp = client
        .send_async(post_req)
        .await
        .expect("POST returns 503 without retrying");
    assert_eq!(post_resp.get_status(), Status::ServiceUnavailable);

    // 2 GET attempts + 1 POST attempt = 3 total.
    assert_eq!(stub.recorded().len(), 3);
    // Retry-After: 2 seconds was honored via Ctx timer.
    assert_eq!(timer.sleeps(), vec![Duration::from_secs(2)]);
}

#[valtron_test]
fn multipart_stream_parser_parses_chunked_body() {
    let body = MultipartBody::new()
        .with_boundary("ewe-boundary-42")
        .with_part(
            MultipartPart::new("metadata", br#"{"ok":true}"#.to_vec())
                .with_content_type("application/json"),
        )
        .with_part(
            MultipartPart::new("script", b"export default 1;".to_vec())
                .with_filename("index.js")
                .with_content_type("application/javascript"),
        );

    let (content_type, wire) = body.encode().expect("encode multipart body");
    let mut parser = MultipartStreamParser::from_content_type(&content_type, MultipartLimits::default())
        .expect("parser created from content-type");

    type ParsedMultipartPart = (String, Option<String>, Option<String>, Vec<u8>);

    let mut parts: Vec<ParsedMultipartPart> = Vec::new();
    let mut current: Option<ParsedMultipartPart> = None;

    for chunk in wire.chunks(7) {
        for event in parser.push_chunk(chunk).expect("chunk parses") {
            match event {
                MultipartEvent::PartStart(hdr) => {
                    current = Some((hdr.name, hdr.filename, hdr.content_type, Vec::new()));
                }
                MultipartEvent::PartChunk(data) => {
                    if let Some((_, _, _, ref mut buf)) = current {
                        buf.extend_from_slice(&data);
                    }
                }
                MultipartEvent::PartEnd => {
                    parts.push(current.take().expect("part started"));
                }
            }
        }
    }
    parser.finish().expect("closing boundary seen");

    assert_eq!(parts.len(), 2);
    assert_eq!(parts[0].0, "metadata");
    assert_eq!(parts[0].2.as_deref(), Some("application/json"));
    assert_eq!(parts[0].3, br#"{"ok":true}"#);
    assert_eq!(parts[1].0, "script");
    assert_eq!(parts[1].1.as_deref(), Some("index.js"));
    assert_eq!(parts[1].3, b"export default 1;");
}

#[valtron_test]
fn multipart_stream_parser_rejects_oversized_part() {
    let body = MultipartBody::new()
        .with_boundary("ewe-limit-test")
        .with_part(MultipartPart::new("blob", vec![b'x'; 128]));
    let (_, wire) = body.encode().expect("encode multipart body");

    let limits = MultipartLimits::default().with_max_field_bytes(32);
    let mut parser = MultipartStreamParser::new("ewe-limit-test", limits).expect("valid boundary");

    let mut saw_limit_error = false;
    for chunk in wire.chunks(16) {
        match parser.push_chunk(chunk) {
            Ok(_) => {}
            Err(MultipartParseError::MaxFieldBytesExceeded { max: 32 }) => {
                saw_limit_error = true;
                break;
            }
            Err(other) => panic!("unexpected error: {other}"),
        }
    }
    assert!(saw_limit_error, "expected MaxFieldBytesExceeded");
}

#[valtron_test]
async fn simple_response_decodes_bounded_json_and_status() {
    #[derive(Debug, PartialEq, serde::Deserialize)]
    struct Payload {
        id: u64,
        name: String,
    }

    let resp = SimpleResponse::new(
        Status::OK,
        SimpleHeaders::new(),
        SendSafeBody::Text(r#"{"id":7,"name":"ewe"}"#.to_string()),
    );
    let ok_resp = resp.ensure_success().expect("200 is success");
    let decoded: Payload = ok_resp
        .into_json_bounded(1024)
        .await
        .expect("bounded JSON decode succeeds");
    assert_eq!(
        decoded,
        Payload {
            id: 7,
            name: "ewe".to_string(),
        }
    );
}

#[valtron_test]
async fn simple_response_fails_on_error_status_or_limit() {
    let err_resp = SimpleResponse::new(
        Status::NotFound,
        SimpleHeaders::new(),
        SendSafeBody::Text("missing".to_string()),
    );
    assert!(!err_resp.is_success());
    let status_err = err_resp
        .ensure_success()
        .expect_err("404 fails ensure_success");
    assert!(matches!(
        status_err,
        SimpleResponseError::HttpStatus { code: 404, .. }
    ));

    let large_resp = SimpleResponse::new(
        Status::OK,
        SimpleHeaders::new(),
        SendSafeBody::Bytes(vec![b'a'; 64]),
    );
    let limit_err = large_resp
        .into_bytes_bounded(16)
        .await
        .expect_err("body exceeding 16 bytes must fail");
    assert!(matches!(
        limit_err,
        SimpleResponseError::BodyTooLarge { limit: 16 }
    ));
}

#[valtron_test]
async fn trace_client_interceptor_returns_error_when_rng_missing() {
    use foundation_context::{Ctx, MinimumElement};
    use foundation_core::valtron::TaskStatus;
    use foundation_netio::shared::client::request_task::HttpExchange;
    use foundation_netio::shared::http::HttpClientError;

    let clock = Arc::new(crate::infra::FixedWallClock::at_unix_secs(1_700_000_000));
    let ctx = Ctx::incomplete_for_test(clock, MinimumElement::Rng);
    let parent = TraceContext::parse_traceparent(
        "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01",
    )
    .expect("valid traceparent");
    parent.store_in_ctx(&ctx);

    let stub = Arc::new(StubHttpClient::new());
    let client = InterceptedHttpClient::new(Arc::clone(&stub) as Arc<dyn HttpClient>, ctx.clone())
        .with_interceptor(Arc::new(TraceClientInterceptor::new()));

    let req = PreparedRequestBuilder::new(SimpleMethod::GET, "https://api.example.test/no-rng")
        .expect("valid request")
        .build();
    let err = client
        .send_async(req)
        .await
        .expect_err("missing RNG must return typed error instead of panicking");
    assert!(matches!(err, HttpClientError::FailedWith(_)));
    assert!(stub.recorded().is_empty());

    let exchange_req =
        PreparedRequestBuilder::new(SimpleMethod::GET, "https://api.example.test/no-rng-exchange")
            .expect("valid request")
            .build();
    let mut task = client.open_exchange(exchange_req);
    let first = task.next_status(ctx.clone());
    assert!(matches!(
        first,
        Some(TaskStatus::Ready(HttpExchange::Failed(_)))
    ));
    assert!(task.next_status(ctx).is_none());
}

#[valtron_test]
async fn retry_interceptor_returns_error_when_timer_unavailable() {
    use foundation_context::{Ctx, MinimumElement};
    use foundation_netio::shared::http::HttpClientError;

    let clock = Arc::new(crate::infra::FixedWallClock::at_unix_secs(1_700_000_000));
    let ctx = Ctx::incomplete_for_test(clock, MinimumElement::Clock);

    let stub = Arc::new(StubHttpClient::new());
    stub.push_response(Status::ServiceUnavailable, Vec::new(), b"busy".to_vec());
    stub.push_response(Status::OK, Vec::new(), b"ok".to_vec());

    let retry = RetryInterceptor::new(
        RetryConfig::default()
            .with_max_retries(2)
            .with_base_backoff(Duration::from_millis(25)),
    );
    let client = InterceptedHttpClient::new(Arc::clone(&stub) as Arc<dyn HttpClient>, ctx)
        .with_retry(retry);

    let req = PreparedRequestBuilder::new(SimpleMethod::GET, "https://api.example.test/retry")
        .expect("valid request")
        .build();
    let err = client
        .send_async(req)
        .await
        .expect_err("missing clock/timer must fail backoff instead of silently skipping");
    assert!(matches!(
        err,
        HttpClientError::Reason(_) | HttpClientError::FailedWith(_)
    ));
    assert_eq!(stub.recorded().len(), 1);
}

#[cfg(not(target_arch = "wasm32"))]
#[valtron_test]
async fn live_loopback_http_client_runs_trace_cookie_and_retry_interceptors() {
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use foundation_context::Ctx;
    use foundation_netio::HttpClientBuilder;

    let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback listener");
    let addr = listener.local_addr().expect("listener local addr");
    let items_attempts = Arc::new(AtomicUsize::new(0));
    let server_attempts = Arc::clone(&items_attempts);

    let server_thread = std::thread::spawn(move || {
        // Expect 3 requests: /login (200 + Set-Cookie), /items (503), /items (200).
        for _ in 0..3 {
            let Ok((stream, _)) = listener.accept() else {
                break;
            };
            let mut reader = BufReader::new(stream);
            let mut request_line = String::new();
            if reader.read_line(&mut request_line).is_err() {
                continue;
            }
            let path = request_line
                .split_whitespace()
                .nth(1)
                .unwrap_or("/")
                .to_string();

            let mut traceparent = String::new();
            let mut cookie = String::new();
            loop {
                let mut line = String::new();
                if reader.read_line(&mut line).is_err() {
                    break;
                }
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    break;
                }
                if let Some((name, value)) = trimmed.split_once(':') {
                    let val = value.trim();
                    if name.eq_ignore_ascii_case("traceparent") {
                        traceparent = val.to_string();
                    } else if name.eq_ignore_ascii_case("cookie") {
                        cookie = val.to_string();
                    }
                }
            }

            let mut stream = reader.into_inner();
            let response = match path.as_str() {
                "/login" => {
                    let body = serde_json::json!({ "traceparent": traceparent }).to_string();
                    format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nSet-Cookie: sid=live-99; Path=/; HttpOnly\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                        body.len(),
                        body
                    )
                }
                "/items" => {
                    let attempt = server_attempts.fetch_add(1, Ordering::SeqCst);
                    if attempt == 0 {
                        let body = r#"{"status":"retry"}"#;
                        format!(
                            "HTTP/1.1 503 Service Unavailable\r\nRetry-After: 0\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                            body.len(),
                            body
                        )
                    } else {
                        let body = serde_json::json!({
                            "cookie": cookie,
                            "traceparent": traceparent,
                        })
                        .to_string();
                        format!(
                            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                            body.len(),
                            body
                        )
                    }
                }
                _ => "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                    .to_string(),
            };
            let _ = stream.write_all(response.as_bytes());
            let _ = stream.flush();
        }
    });

    let ctx = Ctx::host();
    let root_trace = TraceContext::new_root(&ctx);
    root_trace.clone().store_in_ctx(&ctx);
    let metrics = MetricsRegistry::get_or_install(&ctx);

    let retry = RetryInterceptor::new(
        RetryConfig::default()
            .with_max_retries(2)
            .with_base_backoff(Duration::from_millis(5))
            .with_max_backoff(Duration::from_millis(50)),
    );

    let client = HttpClientBuilder::new()
        .with_ctx(ctx.clone())
        .with_interceptor(Arc::new(TraceClientInterceptor::new()))
        .with_interceptor(Arc::new(CookieJarInterceptor::new(ctx)))
        .with_retry_interceptor(retry)
        .connect_timeout(Duration::from_secs(5))
        .read_timeout(Duration::from_secs(5))
        .build();

    let login_req = PreparedRequestBuilder::new(SimpleMethod::GET, &format!("http://{addr}/login"))
        .expect("valid login URL")
        .build();
    let login_resp = client
        .send_async(login_req)
        .await
        .expect("login request succeeds")
        .ensure_success()
        .expect("login status 200");
    let login_json: serde_json::Value = login_resp
        .into_json_bounded(4096)
        .await
        .expect("login JSON decodes");
    let login_tp = TraceContext::parse_traceparent(
        login_json["traceparent"]
            .as_str()
            .expect("traceparent echoed on login"),
    )
    .expect("valid traceparent");
    assert_eq!(login_tp.trace_id, root_trace.trace_id);
    assert_ne!(login_tp.span_id, root_trace.span_id);

    let items_req = PreparedRequestBuilder::new(SimpleMethod::GET, &format!("http://{addr}/items"))
        .expect("valid items URL")
        .build();
    let items_resp = client
        .send_async(items_req)
        .await
        .expect("items request succeeds after retry")
        .ensure_success()
        .expect("items status 200");
    let items_json: serde_json::Value = items_resp
        .into_json_bounded(4096)
        .await
        .expect("items JSON decodes");
    assert_eq!(items_json["cookie"], "sid=live-99");
    let items_tp = TraceContext::parse_traceparent(
        items_json["traceparent"]
            .as_str()
            .expect("traceparent echoed on items"),
    )
    .expect("valid traceparent");
    assert_eq!(items_tp.trace_id, root_trace.trace_id);
    assert_ne!(items_tp.span_id, root_trace.span_id);
    assert_eq!(items_attempts.load(Ordering::SeqCst), 2);
    assert_eq!(
        metrics
            .snapshot()
            .counter("http_client_requests_total", &[("method", "GET"), ("status", "200")]),
        Some(2)
    );

    let _ = server_thread.join();
}
