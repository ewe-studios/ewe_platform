//! Production example for `foundation_logging`:
//! - `LogConfig` with `LogFormat::Json` and `OtlpExportLayer` wired through `try_init_with_config`
//! - Custom `OtlpTransport` writing newline-delimited JSON OpenTelemetry Protocol (OTLP) records
//! - World Wide Web Consortium (W3C) `TraceContext::new_root(&ctx)` and `child_span(&ctx)`
//! - Real `tracing::info_span!` and `tracing::info!` events exported through the subscriber
//! - Context-scoped `MetricsRegistry` stored in `Ctx::host()`
//!
//! Run with:
//! `cargo run -p foundation_logging --example structured_json_and_otel`

use std::sync::Arc;

use foundation_context::sync::Mutex;
use foundation_context::Ctx;
use foundation_logging::{
    try_init_with_config, LogConfig, LogFormat, MetricBatch, MetricsConfig, MetricsRegistry,
    OtlpError, OtlpTransport, SpanBatch, TraceContext,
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
        let ctx = Ctx::host();
        let otlp = Arc::new(NdjsonOtlpTransport::new("https://otel.acme.example/v1"));

        let log_config = LogConfig::new()
            .with_format(LogFormat::Json)
            .with_filter("info")
            .with_target(true)
            .with_level(true)
            .with_service_name("orders-service")
            .with_clock(ctx.clock())
            .with_otlp_transport(Arc::clone(&otlp) as Arc<dyn OtlpTransport>);
        let transport = log_config
            .otlp_transport()
            .ok_or("OtlpTransport missing from LogConfig")?;
        try_init_with_config(&log_config)?;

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

        // Emit real tracing spans and JSON log events through the OTLP-wired subscriber.
        {
            let ingress_span = tracing::info_span!(
                target: "orders.ingress",
                "POST /v1/orders",
                trace_id = %root_trace.trace_id_hex(),
                span_id = %root_trace.span_id_hex(),
                http.status_code = 201u16,
            );
            let _ingress_guard = ingress_span.enter();
            tracing::info!(
                target: "orders.ingress",
                trace_id = %root_trace.trace_id_hex(),
                "accepted POST /v1/orders"
            );

            {
                let db_span = tracing::info_span!(
                    target: "orders.storage",
                    "db.commit_order",
                    trace_id = %downstream_trace.trace_id_hex(),
                    span_id = %downstream_trace.span_id_hex(),
                    db.system = "sqlite",
                );
                let _db_guard = db_span.enter();
                tracing::info!(
                    target: "orders.storage",
                    span_id = %downstream_trace.span_id_hex(),
                    "committed order transaction"
                );
            }
        }

        // Record counters, gauges, and histograms in the Ctx-scoped MetricsRegistry.
        let registry = MetricsRegistry::from_ctx(&ctx).ok_or("MetricsRegistry missing from Ctx")?;
        registry.counter(
            "http_server_requests_total",
            &[("method", "POST"), ("status", "201")],
            1,
        );
        registry.gauge("db_pool_active_connections", &[("pool", "primary")], 4.0);
        registry.histogram("order_commit_duration_ms", &[("region", "us-east")], 12.4);

        // Export point-in-time metrics through the injected OTLP port.
        transport
            .export_metrics(MetricBatch {
                service_name: "orders-service".to_string(),
                metrics: registry.snapshot(),
            })
            .await?;

        assert!(
            otlp.delivered_count() >= 3,
            "expected at least 2 exported spans plus 1 metric batch"
        );
        println!(
            "Exported {} OTLP batch payload(s) for traceparent={traceparent}",
            otlp.delivered_count()
        );
        Ok(())
    })
}
