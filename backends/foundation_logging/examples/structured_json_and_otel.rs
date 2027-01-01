//! Production example for `foundation_logging`:
//! - `LogConfig` with `LogFormat::Json`
//! - Custom `OtlpTransport` writing newline-delimited JSON OpenTelemetry Protocol (OTLP) records
//! - World Wide Web Consortium (W3C) `TraceContext::new_root(&ctx)` and `child_span(&ctx)`
//! - Context-scoped `MetricsRegistry` stored in `Ctx::host()`
//!
//! Run with:
//! `cargo run -p foundation_logging --example structured_json_and_otel`

use std::sync::Arc;

use foundation_context::sync::Mutex;
use foundation_context::Ctx;
use foundation_logging::{
    format_json_event, init_with_config, LogConfig, LogFormat, MetricBatch, MetricsConfig,
    MetricsRegistry, OtlpError, OtlpTransport, SpanBatch, SpanRecord, TraceContext,
};
use futures_lite::future::block_on;

/// Production-style `OtlpTransport` that serializes span and metric batches as
/// newline-delimited JSON (NDJSON) payloads for collector ingestion or log shipping.
struct NdjsonOtlpTransport {
    endpoint: String,
    delivered_lines: Mutex<Vec<String>>,
}

impl NdjsonOtlpTransport {
    fn new(endpoint: impl Into<String>) -> Self {
        Self {
            endpoint: endpoint.into(),
            delivered_lines: Mutex::new(Vec::new()),
        }
    }

    fn delivered_count(&self) -> usize {
        self.delivered_lines
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .len()
    }
}

#[async_trait::async_trait]
impl OtlpTransport for NdjsonOtlpTransport {
    async fn export_spans(&self, batch: SpanBatch) -> Result<(), OtlpError> {
        let payload = serde_json::to_string(&serde_json::json!({
            "kind": "otlp.spans",
            "endpoint": self.endpoint,
            "batch": batch,
        }))
        .map_err(|err| OtlpError::Serialization(err.to_string()))?;

        println!("{payload}");
        self.delivered_lines
            .lock()
            .map_err(|_| OtlpError::TransportFailed("lock poisoned".to_string()))?
            .push(payload);
        Ok(())
    }

    async fn export_metrics(&self, batch: MetricBatch) -> Result<(), OtlpError> {
        let payload = serde_json::to_string(&serde_json::json!({
            "kind": "otlp.metrics",
            "endpoint": self.endpoint,
            "batch": batch,
        }))
        .map_err(|err| OtlpError::Serialization(err.to_string()))?;

        println!("{payload}");
        self.delivered_lines
            .lock()
            .map_err(|_| OtlpError::TransportFailed("lock poisoned".to_string()))?
            .push(payload);
        Ok(())
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    block_on(async {
        let otlp = Arc::new(NdjsonOtlpTransport::new("https://otel.acme.example/v1"));

        let log_config = LogConfig::new()
            .with_format(LogFormat::Json)
            .with_filter("info")
            .with_target(true)
            .with_level(true)
            .with_otlp_transport(Arc::clone(&otlp) as Arc<dyn OtlpTransport>);
        let transport = log_config
            .otlp_transport()
            .ok_or("OtlpTransport missing from LogConfig")?;
        init_with_config(log_config);

        // Build a host Ctx with real clock and entropy, plus a bounded MetricsRegistry.
        let ctx = Ctx::host();
        let metrics_config = MetricsConfig::default()
            .with_max_series(512)
            .with_max_histogram_samples(1024);
        ctx.store(MetricsRegistry::with_config(metrics_config));

        // Create root and child W3C TraceContext spans using Ctx randomness.
        let root_trace = TraceContext::new_root(&ctx)
            .with_tracestate("ewe=prod")
            .with_baggage("tenant=acme");
        root_trace.clone().store_in_ctx(&ctx);

        let downstream_trace = root_trace.child_span(&ctx);
        let traceparent = downstream_trace.format_traceparent();
        let reparsed = TraceContext::parse_traceparent(&traceparent)?;
        assert_eq!(reparsed.trace_id, root_trace.trace_id);
        assert_ne!(reparsed.span_id, root_trace.span_id);

        // Emit structured JSON log lines enriched with trace and span identifiers.
        let ingress_log = format_json_event(
            "INFO",
            "orders.ingress",
            "accepted POST /v1/orders",
            Some(&root_trace),
        );
        let db_log = format_json_event(
            "INFO",
            "orders.storage",
            "committed order transaction",
            Some(&downstream_trace),
        );
        println!("{ingress_log}");
        println!("{db_log}");

        // Record counters, gauges, and histograms in the Ctx-scoped MetricsRegistry.
        let registry = MetricsRegistry::from_ctx(&ctx).ok_or("MetricsRegistry missing from Ctx")?;
        registry.counter(
            "http_server_requests_total",
            &[("method", "POST"), ("status", "201")],
            1,
        );
        registry.gauge("db_pool_active_connections", &[("pool", "primary")], 4.0);
        registry.histogram("order_commit_duration_ms", &[("region", "us-east")], 12.4);

        // Export completed spans and point-in-time metrics through the injected OTLP port.
        let now_nanos = ctx
            .clock()
            .wall_now()
            .duration_since(foundation_context::SystemTime::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos() as u64;

        transport
            .export_spans(SpanBatch {
                service_name: "orders-service".to_string(),
                spans: vec![
                    SpanRecord {
                        trace_id: root_trace.trace_id_hex(),
                        span_id: root_trace.span_id_hex(),
                        parent_span_id: None,
                        name: "POST /v1/orders".to_string(),
                        start_time_unix_nanos: now_nanos.saturating_sub(15_000_000),
                        end_time_unix_nanos: now_nanos,
                        attributes: vec![("http.status_code".to_string(), "201".to_string())],
                    },
                    SpanRecord {
                        trace_id: downstream_trace.trace_id_hex(),
                        span_id: downstream_trace.span_id_hex(),
                        parent_span_id: Some(root_trace.span_id_hex()),
                        name: "db.commit_order".to_string(),
                        start_time_unix_nanos: now_nanos.saturating_sub(12_400_000),
                        end_time_unix_nanos: now_nanos.saturating_sub(1_000_000),
                        attributes: vec![("db.system".to_string(), "sqlite".to_string())],
                    },
                ],
            })
            .await?;

        transport
            .export_metrics(MetricBatch {
                service_name: "orders-service".to_string(),
                metrics: registry.snapshot(),
            })
            .await?;

        println!(
            "Exported {} OTLP batch payload(s) for traceparent={traceparent}",
            otlp.delivered_count()
        );
        Ok(())
    })
}
