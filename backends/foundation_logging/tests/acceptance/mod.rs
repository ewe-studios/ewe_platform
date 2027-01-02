//! Acceptance tests for `foundation_logging` (Story 06).

use std::sync::Arc;

use foundation_logging::{
    format_json_event, InMemoryOtlpTransport, LogConfig, LogFormat, MetricBatch, MetricsRegistry,
    OtlpError, OtlpTransport, SpanBatch, SpanRecord, TraceContext, TraceContextError,
};

use crate::infra::seeded_ctx;

#[test]
fn json_logger_formats_event_with_trace_ids() {
    let ctx = seeded_ctx(42);
    let trace = TraceContext::new_root(&ctx)
        .with_tracestate("vendor=ok")
        .with_baggage("tenant=alpha");

    let line = format_json_event("INFO", "story06", "order accepted", Some(&trace));
    let parsed: serde_json::Value = serde_json::from_str(&line).expect("valid JSON log line");

    assert_eq!(parsed["level"], "INFO");
    assert_eq!(parsed["target"], "story06");
    assert_eq!(parsed["message"], "order accepted");
    assert_eq!(parsed["trace_id"], trace.trace_id_hex());
    assert_eq!(parsed["span_id"], trace.span_id_hex());
    assert_eq!(parsed["tracestate"], "vendor=ok");
    assert_eq!(parsed["baggage"], "tenant=alpha");
}

#[cfg(feature = "tracing")]
#[test]
fn json_subscriber_writes_structured_json_lines() {
    let writer = crate::infra::CaptureWriter::new();
    let config = LogConfig::new()
        .with_format(LogFormat::Json)
        .with_filter("info")
        .with_target(true);
    let subscriber = foundation_logging::build_subscriber_with_writer(&config, writer.clone())
        .expect("valid filter builds subscriber");

    tracing::subscriber::with_default(subscriber, || {
        tracing::info!(target: "story06_json", order_id = 7, "dispatched");
    });

    let output = writer.output();
    let first_line = output.lines().next().expect("at least one JSON line");
    let parsed: serde_json::Value =
        serde_json::from_str(first_line).expect("tracing_subscriber json output parses");
    assert_eq!(parsed["level"], "INFO");
    assert_eq!(parsed["target"], "story06_json");
    assert_eq!(parsed["fields"]["message"], "dispatched");
    assert_eq!(parsed["fields"]["order_id"], 7);
}

#[cfg(feature = "tracing")]
#[test]
fn otlp_export_layer_exports_tracing_spans_to_in_memory_transport() {
    let ctx = seeded_ctx(55);
    let trace = TraceContext::new_root(&ctx);
    let transport = Arc::new(InMemoryOtlpTransport::new());
    let writer = crate::infra::CaptureWriter::new();
    let config = LogConfig::new()
        .with_format(LogFormat::Json)
        .with_filter("info")
        .with_target(true)
        .with_service_name("orders-test")
        .with_clock(ctx.clock())
        .with_otlp_transport(Arc::clone(&transport) as Arc<dyn OtlpTransport>);

    let subscriber = foundation_logging::build_subscriber_with_writer(&config, writer.clone())
        .expect("valid config builds subscriber");

    tracing::subscriber::with_default(subscriber, || {
        let outer = tracing::info_span!(
            "http.request",
            trace_id = %trace.trace_id_hex(),
            span_id = %trace.span_id_hex(),
            http.method = "POST",
        );
        let _outer_guard = outer.enter();
        {
            let inner = tracing::info_span!("db.query", db.system = "sqlite");
            let _inner_guard = inner.enter();
            tracing::info!(target: "story06_otlp", "executed query");
        }
    });

    let batches = transport.exported_spans();
    assert_eq!(batches.len(), 2, "inner and outer spans must both export");
    assert_eq!(batches[0].service_name, "orders-test");
    assert_eq!(batches[1].service_name, "orders-test");

    let inner_span = &batches[0].spans[0];
    let outer_span = &batches[1].spans[0];

    assert_eq!(inner_span.name, "db.query");
    assert_eq!(inner_span.trace_id, trace.trace_id_hex());
    assert_eq!(
        inner_span.parent_span_id.as_deref(),
        Some(trace.span_id_hex().as_str())
    );
    assert!(inner_span.end_time_unix_nanos >= inner_span.start_time_unix_nanos);
    assert!(inner_span
        .attributes
        .iter()
        .any(|(k, v)| k == "db.system" && v == "sqlite"));

    assert_eq!(outer_span.name, "http.request");
    assert_eq!(outer_span.trace_id, trace.trace_id_hex());
    assert_eq!(outer_span.span_id, trace.span_id_hex());
    assert_eq!(outer_span.parent_span_id, None);
    assert!(outer_span
        .attributes
        .iter()
        .any(|(k, v)| k == "http.method" && v == "POST"));
}

#[cfg(feature = "tracing")]
#[test]
fn invalid_filter_directive_returns_typed_error() {
    let writer = crate::infra::CaptureWriter::new();
    let config = LogConfig::new().with_filter("[unclosed_span");

    let build_err = foundation_logging::build_subscriber_with_writer(&config, writer)
        .err()
        .expect("invalid filter must fail build_subscriber_with_writer");
    assert!(matches!(
        build_err,
        foundation_logging::LogInitError::InvalidFilter(_)
    ));

    let init_err = foundation_logging::try_init_with_config(&config)
        .expect_err("invalid filter must fail try_init_with_config");
    assert!(matches!(
        init_err,
        foundation_logging::LogInitError::InvalidFilter(_)
    ));
}

#[test]
fn otlp_transport_receives_batched_records_without_global_network_state() {
    let transport = Arc::new(InMemoryOtlpTransport::new());
    let config = LogConfig::new()
        .with_format(LogFormat::Json)
        .with_otlp_transport(Arc::clone(&transport) as Arc<dyn OtlpTransport>);

    let injected = config
        .otlp_transport()
        .expect("transport must be retained on LogConfig");

    let ctx = seeded_ctx(9);
    let trace = TraceContext::new_root(&ctx);
    let registry = MetricsRegistry::get_or_install(&ctx);
    registry.counter("requests_total", &[("route", "/health")], 3);

    futures_lite::future::block_on(async {
        injected
            .export_spans(SpanBatch {
                service_name: "api".to_string(),
                spans: vec![SpanRecord {
                    trace_id: trace.trace_id_hex(),
                    span_id: trace.span_id_hex(),
                    parent_span_id: None,
                    name: "GET /health".to_string(),
                    start_time_unix_nanos: 1_000,
                    end_time_unix_nanos: 2_500,
                    attributes: vec![("http.status_code".to_string(), "200".to_string())],
                }],
            })
            .await
            .expect("span export succeeds");

        injected
            .export_metrics(MetricBatch {
                service_name: "api".to_string(),
                metrics: registry.snapshot(),
            })
            .await
            .expect("metric export succeeds");
    });

    assert_eq!(transport.exported_spans().len(), 1);
    assert_eq!(transport.exported_spans()[0].spans[0].name, "GET /health");
    assert_eq!(transport.exported_metrics().len(), 1);
    assert_eq!(
        transport.exported_metrics()[0]
            .metrics
            .counter("requests_total", &[("route", "/health")]),
        Some(3)
    );

    transport.fail_next_with("collector unavailable");
    let err = futures_lite::future::block_on(injected.export_spans(SpanBatch {
        service_name: "api".to_string(),
        spans: Vec::new(),
    }))
    .expect_err("programmed failure must surface");
    assert_eq!(
        err,
        OtlpError::TransportFailed("collector unavailable".to_string())
    );
}

#[test]
fn trace_context_parses_and_derives_child_span() {
    let header = "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01";
    let parent = TraceContext::parse_traceparent(header).expect("valid W3C traceparent");
    assert_eq!(parent.format_traceparent(), header);
    assert!(parent.is_sampled());

    let ctx_a = seeded_ctx(101);
    let ctx_b = seeded_ctx(101);
    let child_a = parent.child_span(&ctx_a);
    let child_b = parent.child_span(&ctx_b);

    assert_eq!(child_a.trace_id, parent.trace_id);
    assert_ne!(child_a.span_id, parent.span_id);
    assert_eq!(child_a.span_id, child_b.span_id);
}

#[test]
fn malformed_traceparent_returns_typed_error() {
    assert!(matches!(
        TraceContext::parse_traceparent("not-a-traceparent"),
        Err(TraceContextError::InvalidFormat(_))
    ));
    assert!(matches!(
        TraceContext::parse_traceparent("ff-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01"),
        Err(TraceContextError::UnsupportedVersion(0xff))
    ));
    assert!(matches!(
        TraceContext::parse_traceparent("00-00000000000000000000000000000000-00f067aa0ba902b7-01"),
        Err(TraceContextError::InvalidTraceId)
    ));
    assert!(matches!(
        TraceContext::parse_traceparent("00-4bf92f3577b34da6a3ce929d0e0e4736-0000000000000000-01"),
        Err(TraceContextError::InvalidSpanId)
    ));
}

#[test]
fn metrics_registry_isolates_per_ctx() {
    let ctx_a = seeded_ctx(1);
    let ctx_b = seeded_ctx(2);

    let reg_a = MetricsRegistry::get_or_install(&ctx_a);
    let reg_b = MetricsRegistry::get_or_install(&ctx_b);

    reg_a.counter("jobs", &[("queue", "fast")], 5);
    reg_a.gauge("inflight", &[], 2.0);
    reg_a.histogram("latency_ms", &[("op", "sync")], 12.5);
    reg_a.histogram("latency_ms", &[("op", "sync")], 27.5);

    reg_b.counter("jobs", &[("queue", "fast")], 1);

    let snap_a = reg_a.snapshot();
    let snap_b = reg_b.snapshot();

    assert_eq!(snap_a.counter("jobs", &[("queue", "fast")]), Some(5));
    assert_eq!(snap_a.gauge("inflight", &[]), Some(2.0));
    let hist = snap_a
        .histogram("latency_ms", &[("op", "sync")])
        .expect("histogram present");
    assert_eq!(hist.count, 2);
    assert_eq!(hist.min, 12.5);
    assert_eq!(hist.max, 27.5);
    assert!((hist.sum - 40.0).abs() < f64::EPSILON);

    assert_eq!(snap_b.counter("jobs", &[("queue", "fast")]), Some(1));
    assert_eq!(snap_b.gauge("inflight", &[]), None);
}
