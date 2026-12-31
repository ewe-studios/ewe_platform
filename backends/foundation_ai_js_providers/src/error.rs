//! Structured error categories for the JavaScript (JS) provider runtime.
//!
//! Every runtime, validation, sandbox, and upstream failure maps to one of
//! eleven closed categories. Terminal errors do not consume stream sequence
//! numbers.

use derive_more::{Debug, Display, Error};
use serde::{Deserialize, Serialize};

/// Closed set of eleven structured failure categories.
#[derive(Debug, Display, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCategory {
    /// Request limits, provider identifier, or payload failed validation.
    #[display("invalid_request")]
    InvalidRequest,
    /// Provider identifier is not registered in the provider registry.
    #[display("unknown_provider")]
    UnknownProvider,
    /// Caller authentication is missing, disallowed, malformed, or rejected.
    #[display("authentication")]
    Authentication,
    /// Sandbox blocked a forbidden host, address, redirect, variable, or capability.
    #[display("permission_denial")]
    PermissionDenial,
    /// Upstream provider throttled the request.
    #[display("rate_limit")]
    RateLimit,
    /// Transport, socket, Transport Layer Security (TLS), or redirect limit failed.
    #[display("network_transport")]
    NetworkTransport,
    /// Upstream provider returned a server or service error.
    #[display("upstream_provider")]
    UpstreamProvider,
    /// Adapter broke the stream protocol, sent an invalid event, or rejected unhandled work.
    #[display("adapter_runtime")]
    AdapterRuntime,
    /// Execution exceeded memory, diagnostic log, or concurrency resource limits.
    #[display("resource_limit")]
    ResourceLimit,
    /// Total execution deadline or active idle-chunk timeout expired.
    #[display("timeout")]
    Timeout,
    /// Caller cancelled the execution or dropped the stream consumer.
    #[display("cancellation")]
    Cancellation,
}

impl ErrorCategory {
    /// Returns `true` when a router can safely retry this error category.
    #[must_use]
    pub const fn is_retryable(self) -> bool {
        matches!(
            self,
            Self::RateLimit | Self::NetworkTransport | Self::UpstreamProvider | Self::Timeout
        )
    }

    /// Returns the canonical snake-case string code for this category.
    #[must_use]
    pub const fn as_code(self) -> &'static str {
        match self {
            Self::InvalidRequest => "invalid_request",
            Self::UnknownProvider => "unknown_provider",
            Self::Authentication => "authentication",
            Self::PermissionDenial => "permission_denial",
            Self::RateLimit => "rate_limit",
            Self::NetworkTransport => "network_transport",
            Self::UpstreamProvider => "upstream_provider",
            Self::AdapterRuntime => "adapter_runtime",
            Self::ResourceLimit => "resource_limit",
            Self::Timeout => "timeout",
            Self::Cancellation => "cancellation",
        }
    }

    /// Parses a snake-case category string and falls back to `AdapterRuntime`.
    #[must_use]
    pub fn from_code(code: &str) -> Self {
        match code.trim().to_ascii_lowercase().as_str() {
            "invalid_request" => Self::InvalidRequest,
            "unknown_provider" => Self::UnknownProvider,
            "authentication" => Self::Authentication,
            "permission_denial" => Self::PermissionDenial,
            "rate_limit" => Self::RateLimit,
            "network_transport" => Self::NetworkTransport,
            "upstream_provider" => Self::UpstreamProvider,
            "resource_limit" => Self::ResourceLimit,
            "timeout" => Self::Timeout,
            "cancellation" => Self::Cancellation,
            _ => Self::AdapterRuntime,
        }
    }
}

/// Sanitized structured error emitted on validation or execution failure.
#[derive(Debug, Display, Error, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[display("{category}: {message}")]
pub struct StructuredError {
    /// Closed failure classification.
    pub category: ErrorCategory,
    /// Optional positive retry delay in whole milliseconds (ms) for rate limits.
    pub retry_after_ms: Option<u64>,
    /// Indicates whether the failure is safe to retry.
    pub retryable: bool,
    /// Sanitized human-readable failure summary.
    pub message: String,
}

impl StructuredError {
    /// Creates a structured error for the given category and message.
    #[must_use]
    pub fn new(category: ErrorCategory, message: impl Into<String>) -> Self {
        Self {
            category,
            retry_after_ms: None,
            retryable: category.is_retryable(),
            message: message.into(),
        }
    }

    /// Creates an invalid request error.
    #[must_use]
    pub fn invalid_request(message: impl Into<String>) -> Self {
        Self::new(ErrorCategory::InvalidRequest, message)
    }

    /// Creates an unknown provider error.
    #[must_use]
    pub fn unknown_provider(message: impl Into<String>) -> Self {
        Self::new(ErrorCategory::UnknownProvider, message)
    }

    /// Creates an authentication error.
    #[must_use]
    pub fn authentication(message: impl Into<String>) -> Self {
        Self::new(ErrorCategory::Authentication, message)
    }

    /// Creates a permission denial error.
    #[must_use]
    pub fn permission_denial(message: impl Into<String>) -> Self {
        Self::new(ErrorCategory::PermissionDenial, message)
    }

    /// Creates a rate limit error with an optional positive whole-millisecond delay.
    #[must_use]
    pub fn rate_limit(message: impl Into<String>, retry_after_ms: Option<u64>) -> Self {
        let normalized_delay = retry_after_ms.filter(|delay| *delay > 0);
        Self {
            category: ErrorCategory::RateLimit,
            retry_after_ms: normalized_delay,
            retryable: true,
            message: message.into(),
        }
    }

    /// Creates a network transport error.
    #[must_use]
    pub fn network_transport(message: impl Into<String>) -> Self {
        Self::new(ErrorCategory::NetworkTransport, message)
    }

    /// Creates an upstream provider error.
    #[must_use]
    pub fn upstream_provider(message: impl Into<String>) -> Self {
        Self::new(ErrorCategory::UpstreamProvider, message)
    }

    /// Creates an adapter runtime error.
    #[must_use]
    pub fn adapter_runtime(message: impl Into<String>) -> Self {
        Self::new(ErrorCategory::AdapterRuntime, message)
    }

    /// Creates a resource limit error.
    #[must_use]
    pub fn resource_limit(message: impl Into<String>) -> Self {
        Self::new(ErrorCategory::ResourceLimit, message)
    }

    /// Creates a timeout error.
    #[must_use]
    pub fn timeout(message: impl Into<String>) -> Self {
        Self::new(ErrorCategory::Timeout, message)
    }

    /// Creates a cancellation error.
    #[must_use]
    pub fn cancellation(message: impl Into<String>) -> Self {
        Self::new(ErrorCategory::Cancellation, message)
    }

    /// Maps an upstream Hypertext Transfer Protocol (HTTP) status code to a structured error.
    #[must_use]
    pub fn from_http_status(
        status: u16,
        retry_after_header: Option<&str>,
        message: impl Into<String>,
    ) -> Self {
        let text = message.into();
        match status {
            401 | 403 => Self::authentication(text),
            429 => {
                let delay = retry_after_header.and_then(parse_retry_after_header_ms);
                Self::rate_limit(text, delay)
            }
            _ => Self::upstream_provider(text),
        }
    }
}

/// Parses a positive integer delay in milliseconds from a signed value.
///
/// Negative values and zero return `None`.
#[must_use]
pub const fn parse_retry_after_ms_i64(value: i64) -> Option<u64> {
    if value <= 0 {
        None
    } else {
        Some(value.unsigned_abs())
    }
}

/// Parses a positive whole-millisecond delay from an optional text value.
///
/// Supports integer seconds (standard `Retry-After`) or explicit `ms` suffix.
/// Rejects zero, negative, non-finite, or malformed values by returning `None`.
#[must_use]
pub fn parse_retry_after_header_ms(raw: &str) -> Option<u64> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(ms_part) = trimmed.strip_suffix("ms") {
        let parsed = ms_part.trim().parse::<i64>().ok()?;
        return parse_retry_after_ms_i64(parsed);
    }
    if let Some(sec_part) = trimmed.strip_suffix('s') {
        let parsed = sec_part.trim().parse::<i64>().ok()?;
        return parse_retry_after_ms_i64(parsed).and_then(|secs| secs.checked_mul(1_000));
    }
    let parsed = trimmed.parse::<i64>().ok()?;
    parse_retry_after_ms_i64(parsed).and_then(|secs| secs.checked_mul(1_000))
}

/// Parses a positive whole-millisecond delay directly from a millisecond string.
///
/// Rejects zero, negative, fractional, or malformed strings.
#[must_use]
pub fn parse_retry_after_ms_str(raw: &str) -> Option<u64> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let parsed = trimmed.parse::<i64>().ok()?;
    parse_retry_after_ms_i64(parsed)
}
