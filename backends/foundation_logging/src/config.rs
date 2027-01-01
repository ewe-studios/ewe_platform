//! Logging format configuration and subscriber initialization.
//!
//! Supports human-readable text output and structured JSON output via
//! `tracing_subscriber::fmt().json()`, plus an optional injected
//! [`OtlpTransport`] handle.

use std::sync::Arc;

use derive_more::{Display, Error};
use serde_json::json;

use crate::otlp::OtlpTransport;
use crate::trace::TraceContext;

/// Output format for structured logs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LogFormat {
    /// Human-readable text log lines.
    #[default]
    Text,
    /// Structured JSON log objects (one JSON object per line).
    Json,
}

/// Errors from initializing the global logging subscriber.
#[derive(Clone, Debug, PartialEq, Eq, Display, Error)]
pub enum LogInitError {
    /// A global tracing subscriber is already installed.
    #[display("failed to initialize tracing subscriber: {_0}")]
    SubscriberAlreadySet(#[error(not(source))] String),
}

/// Configuration for [`init_with_config`] and [`try_init_with_config`].
#[derive(Clone)]
pub struct LogConfig {
    /// Output format (`Text` or `Json`).
    pub format: LogFormat,
    /// Optional `EnvFilter` directive string (for example `"info,my_crate=debug"`).
    pub filter: Option<String>,
    /// Include the event target in log output.
    pub include_target: bool,
    /// Include thread identifiers in log output.
    pub include_thread_ids: bool,
    /// Include thread names in log output.
    pub include_thread_names: bool,
    /// Include log levels in log output.
    pub include_level: bool,
    /// Optional transport-injected OTLP exporter.
    pub otlp_transport: Option<Arc<dyn OtlpTransport>>,
}

impl core::fmt::Debug for LogConfig {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("LogConfig")
            .field("format", &self.format)
            .field("filter", &self.filter)
            .field("include_target", &self.include_target)
            .field("include_thread_ids", &self.include_thread_ids)
            .field("include_thread_names", &self.include_thread_names)
            .field("include_level", &self.include_level)
            .field("has_otlp_transport", &self.otlp_transport.is_some())
            .finish()
    }
}

impl Default for LogConfig {
    fn default() -> Self {
        Self {
            format: LogFormat::Text,
            filter: None,
            include_target: false,
            include_thread_ids: false,
            include_thread_names: false,
            include_level: true,
            otlp_transport: None,
        }
    }
}

impl LogConfig {
    /// Create a default logging configuration.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Select the output format (`Text` or `Json`).
    #[must_use]
    pub fn with_format(mut self, format: LogFormat) -> Self {
        self.format = format;
        self
    }

    /// Set an explicit `EnvFilter` directive string.
    #[must_use]
    pub fn with_filter(mut self, filter: impl Into<String>) -> Self {
        self.filter = Some(filter.into());
        self
    }

    /// Control whether log lines include the event target.
    #[must_use]
    pub fn with_target(mut self, include: bool) -> Self {
        self.include_target = include;
        self
    }

    /// Control whether log lines include thread identifiers.
    #[must_use]
    pub fn with_thread_ids(mut self, include: bool) -> Self {
        self.include_thread_ids = include;
        self
    }

    /// Control whether log lines include thread names.
    #[must_use]
    pub fn with_thread_names(mut self, include: bool) -> Self {
        self.include_thread_names = include;
        self
    }

    /// Control whether log lines include the log level.
    #[must_use]
    pub fn with_level(mut self, include: bool) -> Self {
        self.include_level = include;
        self
    }

    /// Inject an [`OtlpTransport`] implementation for span and metric export.
    #[must_use]
    pub fn with_otlp_transport(mut self, transport: Arc<dyn OtlpTransport>) -> Self {
        self.otlp_transport = Some(transport);
        self
    }

    /// Return the injected [`OtlpTransport`], if one was configured.
    #[must_use]
    pub fn otlp_transport(&self) -> Option<Arc<dyn OtlpTransport>> {
        self.otlp_transport.clone()
    }
}

/// Format a structured JSON log event enriched with optional [`TraceContext`] fields.
#[must_use]
pub fn format_json_event(
    level: &str,
    target: &str,
    message: &str,
    trace_ctx: Option<&TraceContext>,
) -> String {
    let mut obj = serde_json::Map::new();
    obj.insert("level".to_string(), json!(level));
    obj.insert("target".to_string(), json!(target));
    obj.insert("message".to_string(), json!(message));
    if let Some(tc) = trace_ctx {
        obj.insert("trace_id".to_string(), json!(tc.trace_id_hex()));
        obj.insert("span_id".to_string(), json!(tc.span_id_hex()));
        obj.insert(
            "trace_flags".to_string(),
            json!(format!("{:02x}", tc.trace_flags)),
        );
        if let Some(ref ts) = tc.tracestate {
            obj.insert("tracestate".to_string(), json!(ts));
        }
        if let Some(ref bg) = tc.baggage {
            obj.insert("baggage".to_string(), json!(bg));
        }
    }
    serde_json::Value::Object(obj).to_string()
}

/// Initialize the global logging subscriber using `config`.
///
/// Ignores an error when a global subscriber is already installed.
pub fn init_with_config(config: LogConfig) {
    let _ = try_init_with_config(config);
}

/// Initialize the global logging subscriber using `config`, returning an error
/// if a subscriber is already installed.
///
/// # Errors
///
/// Returns [`LogInitError::SubscriberAlreadySet`] when a global subscriber is
/// already active.
pub fn try_init_with_config(config: LogConfig) -> Result<(), LogInitError> {
    #[cfg(feature = "tracing")]
    {
        use tracing_subscriber::EnvFilter;

        let filter = config.filter.as_deref().map_or_else(
            || EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
            |directive| EnvFilter::try_new(directive).unwrap_or_else(|_| EnvFilter::new("info")),
        );

        let result = match config.format {
            LogFormat::Text => tracing_subscriber::fmt()
                .with_target(config.include_target)
                .with_thread_ids(config.include_thread_ids)
                .with_thread_names(config.include_thread_names)
                .with_level(config.include_level)
                .with_env_filter(filter)
                .try_init(),
            LogFormat::Json => tracing_subscriber::fmt()
                .json()
                .with_target(config.include_target)
                .with_thread_ids(config.include_thread_ids)
                .with_thread_names(config.include_thread_names)
                .with_level(config.include_level)
                .with_env_filter(filter)
                .try_init(),
        };

        result.map_err(|err| LogInitError::SubscriberAlreadySet(err.to_string()))
    }

    #[cfg(not(feature = "tracing"))]
    {
        let _ = config;
        Ok(())
    }
}

/// Build a scoped `tracing::Subscriber` using `config` and `writer` for testing
/// or isolated dispatch without modifying the process-wide subscriber.
#[cfg(feature = "tracing")]
pub fn build_subscriber_with_writer<W>(
    config: &LogConfig,
    writer: W,
) -> Box<dyn tracing::Subscriber + Send + Sync>
where
    W: for<'writer> tracing_subscriber::fmt::MakeWriter<'writer> + Send + Sync + 'static,
{
    use tracing_subscriber::EnvFilter;

    let filter = config.filter.as_deref().map_or_else(
        || EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        |directive| EnvFilter::try_new(directive).unwrap_or_else(|_| EnvFilter::new("info")),
    );

    match config.format {
        LogFormat::Text => Box::new(
            tracing_subscriber::fmt()
                .with_ansi(false)
                .with_target(config.include_target)
                .with_thread_ids(config.include_thread_ids)
                .with_thread_names(config.include_thread_names)
                .with_level(config.include_level)
                .with_env_filter(filter)
                .with_writer(writer)
                .finish(),
        ),
        LogFormat::Json => Box::new(
            tracing_subscriber::fmt()
                .json()
                .with_target(config.include_target)
                .with_thread_ids(config.include_thread_ids)
                .with_thread_names(config.include_thread_names)
                .with_level(config.include_level)
                .with_env_filter(filter)
                .with_writer(writer)
                .finish(),
        ),
    }
}
