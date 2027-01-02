//! Transport-injected OpenTelemetry Protocol (OTLP) export port.
//!
//! Callers inject an `Arc<dyn OtlpTransport>` rather than hardcoding an HTTP
//! collector endpoint inside `foundation_logging`. Hosts wire an HTTP client
//! adapter; deterministic simulation tests (DST) inject [`InMemoryOtlpTransport`].

#[cfg(feature = "tracing")]
use std::sync::atomic::{AtomicU64, Ordering};
#[cfg(feature = "tracing")]
use std::sync::Arc;

use derive_more::{Display, Error};
#[cfg(feature = "tracing")]
use foundation_context::{Clock, MonotonicClock, SystemTime};
use foundation_context::sync::Mutex;
use serde::{Deserialize, Serialize};

use crate::metrics::MetricsSnapshot;

/// Errors returned by an [`OtlpTransport`] export call.
#[derive(Clone, Debug, PartialEq, Eq, Display, Error)]
pub enum OtlpError {
    /// The injected transport failed to deliver the batch.
    #[display("OTLP transport failed: {_0}")]
    TransportFailed(#[error(not(source))] String),
    /// The batch could not be serialized.
    #[display("OTLP serialization failed: {_0}")]
    Serialization(#[error(not(source))] String),
    /// The collector rejected the batch.
    #[display("OTLP collector rejected batch: {_0}")]
    ExportRejected(#[error(not(source))] String),
}

/// One completed trace span ready for OTLP export.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpanRecord {
    /// 32-character lowercase hex trace identifier.
    pub trace_id: String,
    /// 16-character lowercase hex span identifier.
    pub span_id: String,
    /// Optional 16-character lowercase hex parent span identifier.
    pub parent_span_id: Option<String>,
    /// Span operation name.
    pub name: String,
    /// Start timestamp in Unix nanoseconds.
    pub start_time_unix_nanos: u64,
    /// End timestamp in Unix nanoseconds.
    pub end_time_unix_nanos: u64,
    /// Key-value span attributes.
    pub attributes: Vec<(String, String)>,
}

/// Batch of trace spans sent to an [`OtlpTransport`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpanBatch {
    /// Logical service name producing these spans.
    pub service_name: String,
    /// Spans included in this export batch.
    pub spans: Vec<SpanRecord>,
}

/// Batch of metrics sent to an [`OtlpTransport`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MetricBatch {
    /// Logical service name producing these metrics.
    pub service_name: String,
    /// Point-in-time metrics snapshot.
    pub metrics: MetricsSnapshot,
}

/// Transport-injected port for exporting OTLP span and metric batches.
#[async_trait::async_trait]
pub trait OtlpTransport: Send + Sync + 'static {
    /// Export one batch of trace spans.
    async fn export_spans(&self, batch: SpanBatch) -> Result<(), OtlpError>;

    /// Export one batch of metric snapshots.
    async fn export_metrics(&self, batch: MetricBatch) -> Result<(), OtlpError>;
}

#[derive(Default)]
struct InMemoryState {
    spans: Vec<SpanBatch>,
    metrics: Vec<MetricBatch>,
    fail_next: Option<String>,
}

/// In-memory [`OtlpTransport`] for deterministic simulation tests (DST).
#[derive(Default)]
pub struct InMemoryOtlpTransport {
    state: Mutex<InMemoryState>,
}

impl core::fmt::Debug for InMemoryOtlpTransport {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("InMemoryOtlpTransport")
            .finish_non_exhaustive()
    }
}

impl InMemoryOtlpTransport {
    /// Create an empty in-memory transport.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Program the next export call to fail with `message`.
    ///
    /// # Panics
    ///
    /// Panics if the internal lock is poisoned.
    pub fn fail_next_with(&self, message: impl Into<String>) {
        let mut state = self
            .state
            .lock()
            .expect("InMemoryOtlpTransport lock poisoned");
        state.fail_next = Some(message.into());
    }

    /// Return all exported span batches recorded so far.
    ///
    /// # Panics
    ///
    /// Panics if the internal lock is poisoned.
    #[must_use]
    pub fn exported_spans(&self) -> Vec<SpanBatch> {
        self.state
            .lock()
            .expect("InMemoryOtlpTransport lock poisoned")
            .spans
            .clone()
    }

    /// Return all exported metric batches recorded so far.
    ///
    /// # Panics
    ///
    /// Panics if the internal lock is poisoned.
    #[must_use]
    pub fn exported_metrics(&self) -> Vec<MetricBatch> {
        self.state
            .lock()
            .expect("InMemoryOtlpTransport lock poisoned")
            .metrics
            .clone()
    }

    /// Clear all recorded span and metric batches.
    ///
    /// # Panics
    ///
    /// Panics if the internal lock is poisoned.
    pub fn clear(&self) {
        let mut state = self
            .state
            .lock()
            .expect("InMemoryOtlpTransport lock poisoned");
        state.spans.clear();
        state.metrics.clear();
        state.fail_next = None;
    }
}

#[async_trait::async_trait]
impl OtlpTransport for InMemoryOtlpTransport {
    async fn export_spans(&self, batch: SpanBatch) -> Result<(), OtlpError> {
        let mut state = self
            .state
            .lock()
            .map_err(|_| OtlpError::TransportFailed("lock poisoned".to_string()))?;
        if let Some(reason) = state.fail_next.take() {
            return Err(OtlpError::TransportFailed(reason));
        }
        state.spans.push(batch);
        Ok(())
    }

    async fn export_metrics(&self, batch: MetricBatch) -> Result<(), OtlpError> {
        let mut state = self
            .state
            .lock()
            .map_err(|_| OtlpError::TransportFailed("lock poisoned".to_string()))?;
        if let Some(reason) = state.fail_next.take() {
            return Err(OtlpError::TransportFailed(reason));
        }
        state.metrics.push(batch);
        Ok(())
    }
}

#[cfg(feature = "tracing")]
mod export_layer {
    use super::{
        Arc, AtomicU64, Clock, MonotonicClock, Mutex, Ordering, OtlpTransport, SpanBatch,
        SpanRecord, SystemTime,
    };
    use tracing::field::{Field, Visit};
    use tracing::span::{Attributes, Id, Record};
    use tracing::Subscriber;
    use tracing_subscriber::layer::Context;
    use tracing_subscriber::registry::LookupSpan;
    use tracing_subscriber::Layer;

    struct SpanFieldVisitor {
        trace_id: Option<String>,
        span_id: Option<String>,
        attributes: Vec<(String, String)>,
    }

    impl SpanFieldVisitor {
        fn new() -> Self {
            Self {
                trace_id: None,
                span_id: None,
                attributes: Vec::new(),
            }
        }

        fn push_field(&mut self, name: &str, value: String) {
            if name == "trace_id" {
                self.trace_id = Some(value.clone());
            } else if name == "span_id" {
                self.span_id = Some(value.clone());
            }
            if let Some(existing) = self.attributes.iter_mut().find(|(k, _)| k == name) {
                existing.1 = value;
            } else {
                self.attributes.push((name.to_string(), value));
            }
        }
    }

    impl Visit for SpanFieldVisitor {
        fn record_str(&mut self, field: &Field, value: &str) {
            self.push_field(field.name(), value.to_string());
        }

        fn record_bool(&mut self, field: &Field, value: bool) {
            self.push_field(field.name(), value.to_string());
        }

        fn record_i64(&mut self, field: &Field, value: i64) {
            self.push_field(field.name(), value.to_string());
        }

        fn record_u64(&mut self, field: &Field, value: u64) {
            self.push_field(field.name(), value.to_string());
        }

        fn record_i128(&mut self, field: &Field, value: i128) {
            self.push_field(field.name(), value.to_string());
        }

        fn record_u128(&mut self, field: &Field, value: u128) {
            self.push_field(field.name(), value.to_string());
        }

        fn record_f64(&mut self, field: &Field, value: f64) {
            self.push_field(field.name(), value.to_string());
        }

        fn record_debug(&mut self, field: &Field, value: &dyn core::fmt::Debug) {
            self.push_field(field.name(), format!("{value:?}"));
        }
    }

    struct OtlpSpanData {
        trace_id: String,
        span_id: String,
        parent_span_id: Option<String>,
        name: String,
        start_time_unix_nanos: u64,
        attributes: Vec<(String, String)>,
    }

    /// `tracing_subscriber::Layer` that records completed spans and exports
    /// [`SpanBatch`] payloads through an injected [`OtlpTransport`].
    pub struct OtlpExportLayer {
        transport: Arc<dyn OtlpTransport>,
        service_name: String,
        clock: Arc<dyn Clock>,
        batch_size: usize,
        pending: Mutex<Vec<SpanRecord>>,
        next_span_seq: AtomicU64,
    }

    impl core::fmt::Debug for OtlpExportLayer {
        fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
            f.debug_struct("OtlpExportLayer")
                .field("service_name", &self.service_name)
                .field("batch_size", &self.batch_size)
                .finish_non_exhaustive()
        }
    }

    impl OtlpExportLayer {
        /// Create a layer that exports completed spans to `transport`.
        #[must_use]
        pub fn new(transport: Arc<dyn OtlpTransport>) -> Self {
            Self {
                transport,
                service_name: "foundation".to_string(),
                clock: Arc::new(MonotonicClock::new()),
                batch_size: 1,
                pending: Mutex::new(Vec::new()),
                next_span_seq: AtomicU64::new(1),
            }
        }

        /// Set the logical service name attached to exported [`SpanBatch`] values.
        #[must_use]
        pub fn with_service_name(mut self, service_name: impl Into<String>) -> Self {
            self.service_name = service_name.into();
            self
        }

        /// Inject the [`Clock`] used for span start and end timestamps.
        #[must_use]
        pub fn with_clock(mut self, clock: Arc<dyn Clock>) -> Self {
            self.clock = clock;
            self
        }

        /// Set how many completed spans accumulate before exporting a batch.
        ///
        /// Values below `1` clamp to `1` so spans export immediately on close.
        #[must_use]
        pub fn with_batch_size(mut self, batch_size: usize) -> Self {
            self.batch_size = batch_size.max(1);
            self
        }

        /// Export all buffered spans immediately.
        pub fn flush(&self) {
            let spans = {
                let Ok(mut guard) = self.pending.lock() else {
                    return;
                };
                if guard.is_empty() {
                    return;
                }
                core::mem::take(&mut *guard)
            };
            self.export_batch(spans);
        }

        fn now_unix_nanos(&self) -> u64 {
            let duration = self
                .clock
                .wall_now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap_or_default();
            u64::try_from(duration.as_nanos()).unwrap_or(u64::MAX)
        }

        fn export_batch(&self, spans: Vec<SpanRecord>) {
            if spans.is_empty() {
                return;
            }
            let batch = SpanBatch {
                service_name: self.service_name.clone(),
                spans,
            };
            let _ = futures_lite::future::block_on(self.transport.export_spans(batch));
        }
    }

    impl Drop for OtlpExportLayer {
        fn drop(&mut self) {
            self.flush();
        }
    }

    impl<S> Layer<S> for OtlpExportLayer
    where
        S: Subscriber + for<'lookup> LookupSpan<'lookup>,
    {
        fn on_new_span(&self, attrs: &Attributes<'_>, id: &Id, ctx: Context<'_, S>) {
            let Some(span) = ctx.span(id) else {
                return;
            };

            let mut visitor = SpanFieldVisitor::new();
            attrs.record(&mut visitor);

            let (parent_trace_id, parent_span_id) = span
                .parent()
                .and_then(|parent| {
                    parent
                        .extensions()
                        .get::<OtlpSpanData>()
                        .map(|data| (Some(data.trace_id.clone()), Some(data.span_id.clone())))
                })
                .unwrap_or((None, None));

            let seq = self.next_span_seq.fetch_add(1, Ordering::Relaxed);
            let trace_id = visitor
                .trace_id
                .or(parent_trace_id)
                .unwrap_or_else(|| format!("{seq:032x}"));
            let span_id = visitor
                .span_id
                .unwrap_or_else(|| format!("{seq:016x}"));

            let data = OtlpSpanData {
                trace_id,
                span_id,
                parent_span_id,
                name: attrs.metadata().name().to_string(),
                start_time_unix_nanos: self.now_unix_nanos(),
                attributes: visitor.attributes,
            };

            span.extensions_mut().insert(data);
        }

        fn on_record(&self, id: &Id, values: &Record<'_>, ctx: Context<'_, S>) {
            let Some(span) = ctx.span(id) else {
                return;
            };

            let mut visitor = SpanFieldVisitor::new();
            values.record(&mut visitor);

            let mut extensions = span.extensions_mut();
            if let Some(data) = extensions.get_mut::<OtlpSpanData>() {
                if let Some(trace_id) = visitor.trace_id {
                    data.trace_id = trace_id;
                }
                if let Some(span_id) = visitor.span_id {
                    data.span_id = span_id;
                }
                for (key, value) in visitor.attributes {
                    if let Some(existing) = data.attributes.iter_mut().find(|(k, _)| k == &key) {
                        existing.1 = value;
                    } else {
                        data.attributes.push((key, value));
                    }
                }
            }
        }

        fn on_close(&self, id: Id, ctx: Context<'_, S>) {
            let Some(span) = ctx.span(&id) else {
                return;
            };

            let data = span.extensions_mut().remove::<OtlpSpanData>();
            let Some(data) = data else {
                return;
            };

            let end_time_unix_nanos = self.now_unix_nanos().max(data.start_time_unix_nanos);
            let record = SpanRecord {
                trace_id: data.trace_id,
                span_id: data.span_id,
                parent_span_id: data.parent_span_id,
                name: data.name,
                start_time_unix_nanos: data.start_time_unix_nanos,
                end_time_unix_nanos,
                attributes: data.attributes,
            };

            let to_export = {
                let Ok(mut guard) = self.pending.lock() else {
                    return;
                };
                guard.push(record);
                if guard.len() >= self.batch_size {
                    Some(core::mem::take(&mut *guard))
                } else {
                    None
                }
            };

            if let Some(spans) = to_export {
                self.export_batch(spans);
            }
        }
    }
}

#[cfg(feature = "tracing")]
pub use export_layer::OtlpExportLayer;
