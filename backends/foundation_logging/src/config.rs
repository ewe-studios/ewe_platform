//! Logging format configuration and subscriber initialization.
//!
//! Supports human-readable text output and structured JSON output via
//! `tracing_subscriber::fmt().json()`, plus an optional injected
//! [`OtlpTransport`] handle.

use std::sync::Arc;

use derive_more::{Display, Error};
use foundation_context::Clock;
use serde_json::json;

#[cfg(feature = "tracing")]
use crate::otlp::OtlpExportLayer;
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
    /// The configured filter directive is invalid.
    #[display("invalid log filter directive: {_0}")]
    InvalidFilter(#[error(not(source))] String),
}

/// Visibility flags for optional fields on formatted log events.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LogFieldVisibility {
    flags: u8,
}

impl LogFieldVisibility {
    const TARGET: u8 = 1 << 0;
    const THREAD_IDS: u8 = 1 << 1;
    const THREAD_NAMES: u8 = 1 << 2;
    const LEVEL: u8 = 1 << 3;

    /// Return whether log lines include the event target.
    #[must_use]
    pub const fn include_target(self) -> bool {
        (self.flags & Self::TARGET) != 0
    }

    /// Return whether log lines include thread identifiers.
    #[must_use]
    pub const fn include_thread_ids(self) -> bool {
        (self.flags & Self::THREAD_IDS) != 0
    }

    /// Return whether log lines include thread names.
    #[must_use]
    pub const fn include_thread_names(self) -> bool {
        (self.flags & Self::THREAD_NAMES) != 0
    }

    /// Return whether log lines include the log level.
    #[must_use]
    pub const fn include_level(self) -> bool {
        (self.flags & Self::LEVEL) != 0
    }

    const fn set_flag(&mut self, bit: u8, enabled: bool) {
        if enabled {
            self.flags |= bit;
        } else {
            self.flags &= !bit;
        }
    }
}

impl Default for LogFieldVisibility {
    fn default() -> Self {
        Self { flags: Self::LEVEL }
    }
}

/// Configuration for [`init_with_config`] and [`try_init_with_config`].
#[derive(Clone)]
pub struct LogConfig {
    /// Output format (`Text` or `Json`).
    pub format: LogFormat,
    /// Optional `EnvFilter` directive string (for example `"info,my_crate=debug"`).
    pub filter: Option<String>,
    /// Visibility flags for optional log event fields.
    pub fields: LogFieldVisibility,
    /// Optional transport-injected OTLP exporter.
    pub otlp_transport: Option<Arc<dyn OtlpTransport>>,
    /// Optional logical service name attached to exported OTLP span batches.
    pub service_name: Option<String>,
    /// Optional clock injected into the OTLP span export layer.
    pub clock: Option<Arc<dyn Clock>>,
}

impl core::fmt::Debug for LogConfig {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("LogConfig")
            .field("format", &self.format)
            .field("filter", &self.filter)
            .field("include_target", &self.fields.include_target())
            .field("include_thread_ids", &self.fields.include_thread_ids())
            .field("include_thread_names", &self.fields.include_thread_names())
            .field("include_level", &self.fields.include_level())
            .field("has_otlp_transport", &self.otlp_transport.is_some())
            .field("service_name", &self.service_name)
            .field("has_clock", &self.clock.is_some())
            .finish()
    }
}

impl Default for LogConfig {
    fn default() -> Self {
        Self {
            format: LogFormat::Text,
            filter: None,
            fields: LogFieldVisibility::default(),
            otlp_transport: None,
            service_name: None,
            clock: None,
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
        self.fields.set_flag(LogFieldVisibility::TARGET, include);
        self
    }

    /// Control whether log lines include thread identifiers.
    #[must_use]
    pub fn with_thread_ids(mut self, include: bool) -> Self {
        self.fields.set_flag(LogFieldVisibility::THREAD_IDS, include);
        self
    }

    /// Control whether log lines include thread names.
    #[must_use]
    pub fn with_thread_names(mut self, include: bool) -> Self {
        self.fields
            .set_flag(LogFieldVisibility::THREAD_NAMES, include);
        self
    }

    /// Control whether log lines include the log level.
    #[must_use]
    pub fn with_level(mut self, include: bool) -> Self {
        self.fields.set_flag(LogFieldVisibility::LEVEL, include);
        self
    }

    /// Inject an [`OtlpTransport`] implementation for span and metric export.
    #[must_use]
    pub fn with_otlp_transport(mut self, transport: Arc<dyn OtlpTransport>) -> Self {
        self.otlp_transport = Some(transport);
        self
    }

    /// Set the logical service name used by the OTLP span export layer.
    #[must_use]
    pub fn with_service_name(mut self, service_name: impl Into<String>) -> Self {
        self.service_name = Some(service_name.into());
        self
    }

    /// Inject a [`Clock`] for span timestamps in the OTLP export layer.
    #[must_use]
    pub fn with_clock(mut self, clock: Arc<dyn Clock>) -> Self {
        self.clock = Some(clock);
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

#[cfg(feature = "tracing")]
fn build_env_filter(config: &LogConfig) -> Result<tracing_subscriber::EnvFilter, LogInitError> {
    use tracing_subscriber::EnvFilter;

    match config.filter.as_deref() {
        Some(directive) => EnvFilter::try_new(directive)
            .map_err(|err| LogInitError::InvalidFilter(err.to_string())),
        None => Ok(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"))),
    }
}

#[cfg(feature = "tracing")]
fn build_otlp_layer(config: &LogConfig) -> Option<OtlpExportLayer> {
    config.otlp_transport.as_ref().map(|transport| {
        let mut layer = OtlpExportLayer::new(Arc::clone(transport));
        if let Some(ref service_name) = config.service_name {
            layer = layer.with_service_name(service_name.clone());
        }
        if let Some(ref clock) = config.clock {
            layer = layer.with_clock(Arc::clone(clock));
        }
        layer
    })
}

/// Initialize the global logging subscriber using `config`.
///
/// Ignores an error when a global subscriber is already installed.
pub fn init_with_config(config: &LogConfig) {
    let _ = try_init_with_config(config);
}

/// Initialize the global logging subscriber using `config`, returning an error
/// if a subscriber is already installed or the filter directive is invalid.
///
/// # Errors
///
/// Returns [`LogInitError::InvalidFilter`] when `config.filter` cannot be
/// parsed, or [`LogInitError::SubscriberAlreadySet`] when a global subscriber
/// is already active.
pub fn try_init_with_config(config: &LogConfig) -> Result<(), LogInitError> {
    #[cfg(feature = "tracing")]
    {
        use tracing_subscriber::layer::SubscriberExt;
        use tracing_subscriber::util::SubscriberInitExt;

        let filter = build_env_filter(config)?;
        let otlp_layer = build_otlp_layer(config);

        let result = match config.format {
            LogFormat::Text => tracing_subscriber::registry()
                .with(filter)
                .with(otlp_layer)
                .with(
                    tracing_subscriber::fmt::layer()
                        .with_target(config.fields.include_target())
                        .with_thread_ids(config.fields.include_thread_ids())
                        .with_thread_names(config.fields.include_thread_names())
                        .with_level(config.fields.include_level()),
                )
                .try_init(),
            LogFormat::Json => tracing_subscriber::registry()
                .with(filter)
                .with(otlp_layer)
                .with(
                    tracing_subscriber::fmt::layer()
                        .json()
                        .with_target(config.fields.include_target())
                        .with_thread_ids(config.fields.include_thread_ids())
                        .with_thread_names(config.fields.include_thread_names())
                        .with_level(config.fields.include_level()),
                )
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
///
/// # Errors
///
/// Returns [`LogInitError::InvalidFilter`] when `config.filter` cannot be parsed.
#[cfg(feature = "tracing")]
pub fn build_subscriber_with_writer<W>(
    config: &LogConfig,
    writer: W,
) -> Result<Box<dyn tracing::Subscriber + Send + Sync>, LogInitError>
where
    W: for<'writer> tracing_subscriber::fmt::MakeWriter<'writer> + Send + Sync + 'static,
{
    use tracing_subscriber::layer::SubscriberExt;

    let filter = build_env_filter(config)?;
    let otlp_layer = build_otlp_layer(config);

    let subscriber: Box<dyn tracing::Subscriber + Send + Sync> = match config.format {
        LogFormat::Text => Box::new(
            tracing_subscriber::registry()
                .with(filter)
                .with(otlp_layer)
                .with(
                    tracing_subscriber::fmt::layer()
                        .with_ansi(false)
                        .with_target(config.fields.include_target())
                        .with_thread_ids(config.fields.include_thread_ids())
                        .with_thread_names(config.fields.include_thread_names())
                        .with_level(config.fields.include_level())
                        .with_writer(writer),
                ),
        ),
        LogFormat::Json => Box::new(
            tracing_subscriber::registry()
                .with(filter)
                .with(otlp_layer)
                .with(
                    tracing_subscriber::fmt::layer()
                        .json()
                        .with_ansi(false)
                        .with_target(config.fields.include_target())
                        .with_thread_ids(config.fields.include_thread_ids())
                        .with_thread_names(config.fields.include_thread_names())
                        .with_level(config.fields.include_level())
                        .with_writer(writer),
                ),
        ),
    };

    Ok(subscriber)
}
