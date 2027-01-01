//! Request and response logger middleware.
//!
//! Logs incoming request arrival in [`HttpMiddleware::on_request`] and logs
//! final status, bytes written, and elapsed duration in
//! [`HttpMiddleware::on_response_complete`] via `tracing::info!`.

use foundation_netio::shared::http::SimpleIncomingRequest;

use crate::shared::client_ip::ClientIp;
use crate::shared::context::Ctx;
use crate::shared::middleware::{BoxFuture, HttpMiddleware, RequestAction, ResponseSummary};

/// Log level for request arrival logging.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogLevel {
    /// TRACE level — verbose details.
    Trace,
    /// DEBUG level — development details.
    Debug,
    /// INFO level — standard request logging (default).
    Info,
    /// WARN level — warnings and errors.
    Warn,
}

impl LogLevel {
    fn log(self, message: impl std::fmt::Display) {
        match self {
            LogLevel::Trace => tracing::trace!("{}", message),
            LogLevel::Debug => tracing::debug!("{}", message),
            LogLevel::Info => tracing::info!("{}", message),
            LogLevel::Warn => tracing::warn!("{}", message),
        }
    }
}

/// Configuration for [`LoggerMiddleware`].
#[allow(clippy::struct_excessive_bools)]
#[derive(Clone)]
pub struct LoggerConfig {
    /// Log level for incoming request arrival lines.
    pub level: LogLevel,
    /// Include client IP address in arrival logs.
    pub include_client_ip: bool,
    /// Include request headers in arrival logs.
    pub include_headers: bool,
    /// Include query parameters in arrival logs.
    pub include_query: bool,
    /// Log completion summary (status, bytes written, elapsed duration).
    pub log_response_time: bool,
}

impl LoggerConfig {
    /// Create a new logger configuration with sensible defaults.
    #[must_use]
    pub fn new() -> Self {
        Self {
            level: LogLevel::Info,
            include_client_ip: true,
            include_headers: false,
            include_query: true,
            log_response_time: true,
        }
    }

    /// Set the log level.
    #[must_use]
    pub fn with_level(mut self, level: LogLevel) -> Self {
        self.level = level;
        self
    }

    /// Include client IP in arrival logs.
    #[must_use]
    pub fn with_client_ip(mut self) -> Self {
        self.include_client_ip = true;
        self
    }

    /// Include request headers in arrival logs.
    #[must_use]
    pub fn with_headers(mut self) -> Self {
        self.include_headers = true;
        self
    }

    /// Include query parameters in arrival logs.
    #[must_use]
    pub fn with_query(mut self) -> Self {
        self.include_query = true;
        self
    }

    /// Log completion status, bytes written, and elapsed duration.
    #[must_use]
    pub fn with_response_time(mut self) -> Self {
        self.log_response_time = true;
        self
    }
}

impl Default for LoggerConfig {
    fn default() -> Self {
        Self::new()
    }
}

/// Logger middleware.
///
/// Logs request arrival in `on_request` and response completion in
/// `on_response_complete`.
pub struct LoggerMiddleware {
    config: LoggerConfig,
}

impl LoggerMiddleware {
    /// Create a new logger middleware with the given configuration.
    #[must_use]
    pub fn new(config: LoggerConfig) -> Self {
        Self { config }
    }

    /// Create a logger middleware with default configuration.
    #[must_use]
    pub fn defaults() -> Self {
        Self::new(LoggerConfig::default())
    }

    /// Create a logger middleware with `INFO` level.
    #[must_use]
    pub fn info() -> Self {
        Self::new(LoggerConfig::new().with_level(LogLevel::Info))
    }

    /// Create a logger middleware with `DEBUG` level.
    #[must_use]
    pub fn debug() -> Self {
        Self::new(LoggerConfig::new().with_level(LogLevel::Debug))
    }

    /// Return the configured arrival log level.
    #[must_use]
    pub fn level(&self) -> LogLevel {
        self.config.level
    }

    fn extract_client_ip(req: &SimpleIncomingRequest) -> Option<String> {
        req.extensions
            .as_ref()
            .and_then(|ext| ext.get::<ClientIp>())
            .map(|cip| cip.0.clone())
            .or_else(|| req.connection.peer_addr.map(|peer| peer.ip().to_string()))
    }
}

impl Default for LoggerMiddleware {
    fn default() -> Self {
        Self::new(LoggerConfig::default())
    }
}

impl HttpMiddleware for LoggerMiddleware {
    fn on_request<'a>(
        &'a self,
        _ctx: &'a Ctx,
        req: &'a mut SimpleIncomingRequest,
    ) -> BoxFuture<'a, RequestAction> {
        let method = format!("{}", req.method);
        let target = req.request_url.url.as_str();
        let path = target.split_once('?').map_or(target, |(path, _)| path);

        let mut parts = Vec::new();
        parts.push(format!("{method} {path}"));

        if self.config.include_client_ip {
            if let Some(ip) = Self::extract_client_ip(req) {
                parts.push(format!("client_ip={ip}"));
            }
        }

        if self.config.include_query {
            if let Some(ref query) = req.request_url.queries {
                let query_str: Vec<String> =
                    query.iter().map(|(k, v)| format!("{k}={v}")).collect();
                if !query_str.is_empty() {
                    parts.push(format!("query=?{}", query_str.join("&")));
                }
            }
        }

        if self.config.include_headers {
            let headers: Vec<String> = req
                .headers
                .iter()
                .map(|(k, v)| {
                    let values = v.join(", ");
                    format!("{k}: {values}")
                })
                .collect();
            if !headers.is_empty() {
                parts.push(format!("headers=[{}]", headers.join(", ")));
            }
        }

        self.config.level.log(parts.join(" | "));
        Box::pin(std::future::ready(RequestAction::Continue))
    }

    fn on_response_complete(&self, _ctx: &Ctx, summary: &ResponseSummary) {
        if !self.config.log_response_time {
            return;
        }
        if let Some(ref err) = summary.error {
            tracing::info!(
                status = %summary.status,
                bytes_written = summary.bytes_written,
                elapsed_ms = summary.elapsed_ms,
                error = %err,
                "HTTP response completed with error"
            );
        } else {
            tracing::info!(
                status = %summary.status,
                bytes_written = summary.bytes_written,
                elapsed_ms = summary.elapsed_ms,
                "HTTP response completed"
            );
        }
    }
}
