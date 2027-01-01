//! Transport-injected OpenTelemetry Protocol (OTLP) export port.
//!
//! Callers inject an `Arc<dyn OtlpTransport>` rather than hardcoding an HTTP
//! collector endpoint inside `foundation_logging`. Hosts wire an HTTP client
//! adapter; deterministic simulation tests (DST) inject [`InMemoryOtlpTransport`].

use derive_more::{Display, Error};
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
