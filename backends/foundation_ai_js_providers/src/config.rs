//! Configurable execution limits, redaction settings, and request models.
//!
//! Every operational cap, timeout, buffer size, and redaction threshold lives
//! on a configuration struct with builder methods and documented defaults.

use serde::{Deserialize, Serialize};

use crate::auth::AuthMode;
use crate::error::StructuredError;
use crate::host::AdapterSource;

/// Policy applied when diagnostic log output exceeds `max_diagnostic_bytes`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum DiagnosticOverflowPolicy {
    /// Fail the execution with a `ResourceLimit` error when the log cap overflows.
    #[default]
    FailWithResourceLimit,
    /// Truncate incoming log lines to stay within `max_diagnostic_bytes`.
    Truncate,
}

/// Configurable bounds for one provider execution.
///
/// Default values follow established server practice in nginx and Go `net/http`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExecutionLimits {
    /// Maximum total execution duration in milliseconds (ms).
    /// Default: `120_000` ms (2 minutes, matching conservative proxy read timeouts).
    pub total_deadline_ms: u64,
    /// Maximum active wait time between stream chunks in ms.
    /// Default: `30_000` ms (30 seconds, matching nginx upstream read defaults).
    pub idle_chunk_timeout_ms: u64,
    /// Upper bound for `total_deadline_ms` in ms.
    /// Default: `600_000` ms (10 minutes).
    pub max_total_deadline_ms: u64,
    /// Upper bound for `idle_chunk_timeout_ms` in ms.
    /// Default: `120_000` ms (2 minutes).
    pub max_idle_chunk_timeout_ms: u64,
    /// Bounded stream event queue capacity.
    /// Default: `64` events.
    pub queue_capacity: usize,
    /// Upper bound for `queue_capacity`.
    /// Default: `1_024` events.
    pub max_queue_capacity: usize,
    /// Maximum request input payload size in bytes.
    /// Default: `4_194_304` bytes (4 mebibytes, matching conservative API gateways).
    pub max_payload_bytes: usize,
    /// Maximum single stream event payload size in bytes.
    /// Default: `1_048_576` bytes (1 mebibyte).
    pub max_event_bytes: usize,
    /// Maximum diagnostic log buffer size in bytes.
    /// Default: `65_536` bytes (64 kibibytes).
    pub max_diagnostic_bytes: usize,
    /// Maximum redirect hops followed during one fetch.
    /// Default: `5` hops (conservative bound below Go `net/http`'s 10-redirect default).
    pub max_redirect_hops: usize,
    /// Minimum character length for value-based secret redaction.
    /// Default: `6` characters.
    pub min_redaction_secret_len: usize,
    /// Behavior when diagnostic log writes exceed `max_diagnostic_bytes`.
    pub diagnostic_overflow_policy: DiagnosticOverflowPolicy,
    /// Optional validation error captured when a caller supplies a negative signed bound.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deferred_validation_error: Option<String>,
}

impl Default for ExecutionLimits {
    fn default() -> Self {
        Self {
            total_deadline_ms: 120_000,
            idle_chunk_timeout_ms: 30_000,
            max_total_deadline_ms: 600_000,
            max_idle_chunk_timeout_ms: 120_000,
            queue_capacity: 64,
            max_queue_capacity: 1_024,
            max_payload_bytes: 4_194_304,
            max_event_bytes: 1_048_576,
            max_diagnostic_bytes: 65_536,
            max_redirect_hops: 5,
            min_redaction_secret_len: 6,
            diagnostic_overflow_policy: DiagnosticOverflowPolicy::FailWithResourceLimit,
            deferred_validation_error: None,
        }
    }
}

impl ExecutionLimits {
    /// Creates a new `ExecutionLimits` initialized with documented defaults.
    #[must_use]
    pub fn builder() -> Self {
        Self::default()
    }

    /// Sets `total_deadline_ms`.
    #[must_use]
    pub const fn with_total_deadline_ms(mut self, total_deadline_ms: u64) -> Self {
        self.total_deadline_ms = total_deadline_ms;
        self
    }

    /// Sets `total_deadline_ms` from a signed value, recording a validation error when non-positive.
    #[must_use]
    pub fn with_signed_total_deadline_ms(mut self, total_deadline_ms: i64) -> Self {
        if total_deadline_ms <= 0 {
            self.total_deadline_ms = 0;
            self.deferred_validation_error = Some(format!(
                "total_deadline_ms must be positive, got {total_deadline_ms}"
            ));
        } else {
            self.total_deadline_ms = total_deadline_ms.unsigned_abs();
        }
        self
    }

    /// Sets `idle_chunk_timeout_ms`.
    #[must_use]
    pub const fn with_idle_chunk_timeout_ms(mut self, idle_chunk_timeout_ms: u64) -> Self {
        self.idle_chunk_timeout_ms = idle_chunk_timeout_ms;
        self
    }

    /// Sets `idle_chunk_timeout_ms` from a signed value, recording a validation error when non-positive.
    #[must_use]
    pub fn with_signed_idle_chunk_timeout_ms(mut self, idle_chunk_timeout_ms: i64) -> Self {
        if idle_chunk_timeout_ms <= 0 {
            self.idle_chunk_timeout_ms = 0;
            self.deferred_validation_error = Some(format!(
                "idle_chunk_timeout_ms must be positive, got {idle_chunk_timeout_ms}"
            ));
        } else {
            self.idle_chunk_timeout_ms = idle_chunk_timeout_ms.unsigned_abs();
        }
        self
    }

    /// Sets `max_total_deadline_ms`.
    #[must_use]
    pub const fn with_max_total_deadline_ms(mut self, max_total_deadline_ms: u64) -> Self {
        self.max_total_deadline_ms = max_total_deadline_ms;
        self
    }

    /// Sets `max_idle_chunk_timeout_ms`.
    #[must_use]
    pub const fn with_max_idle_chunk_timeout_ms(mut self, max_idle_chunk_timeout_ms: u64) -> Self {
        self.max_idle_chunk_timeout_ms = max_idle_chunk_timeout_ms;
        self
    }

    /// Sets `queue_capacity`.
    #[must_use]
    pub const fn with_queue_capacity(mut self, queue_capacity: usize) -> Self {
        self.queue_capacity = queue_capacity;
        self
    }

    /// Sets `max_queue_capacity`.
    #[must_use]
    pub const fn with_max_queue_capacity(mut self, max_queue_capacity: usize) -> Self {
        self.max_queue_capacity = max_queue_capacity;
        self
    }

    /// Sets `max_payload_bytes`.
    #[must_use]
    pub const fn with_max_payload_bytes(mut self, max_payload_bytes: usize) -> Self {
        self.max_payload_bytes = max_payload_bytes;
        self
    }

    /// Sets `max_event_bytes`.
    #[must_use]
    pub const fn with_max_event_bytes(mut self, max_event_bytes: usize) -> Self {
        self.max_event_bytes = max_event_bytes;
        self
    }

    /// Sets `max_diagnostic_bytes`.
    #[must_use]
    pub const fn with_max_diagnostic_bytes(mut self, max_diagnostic_bytes: usize) -> Self {
        self.max_diagnostic_bytes = max_diagnostic_bytes;
        self
    }

    /// Sets `max_redirect_hops`.
    #[must_use]
    pub const fn with_max_redirect_hops(mut self, max_redirect_hops: usize) -> Self {
        self.max_redirect_hops = max_redirect_hops;
        self
    }

    /// Sets `min_redaction_secret_len`.
    #[must_use]
    pub const fn with_min_redaction_secret_len(mut self, min_redaction_secret_len: usize) -> Self {
        self.min_redaction_secret_len = min_redaction_secret_len;
        self
    }

    /// Sets `diagnostic_overflow_policy`.
    #[must_use]
    pub const fn with_diagnostic_overflow_policy(
        mut self,
        policy: DiagnosticOverflowPolicy,
    ) -> Self {
        self.diagnostic_overflow_policy = policy;
        self
    }

    /// Validates every limit invariant before creating an active execution.
    ///
    /// # Errors
    ///
    /// Returns an `InvalidRequest` error when any bound is zero, negative, or out of range.
    pub fn validate(&self) -> Result<(), StructuredError> {
        if let Some(error) = &self.deferred_validation_error {
            return Err(StructuredError::invalid_request(error.clone()));
        }
        if self.max_total_deadline_ms == 0 {
            return Err(StructuredError::invalid_request(
                "max_total_deadline_ms must be greater than zero",
            ));
        }
        if self.max_idle_chunk_timeout_ms == 0 {
            return Err(StructuredError::invalid_request(
                "max_idle_chunk_timeout_ms must be greater than zero",
            ));
        }
        if self.total_deadline_ms == 0 || self.total_deadline_ms > self.max_total_deadline_ms {
            return Err(StructuredError::invalid_request(format!(
                "total_deadline_ms {} must be in 1..={}",
                self.total_deadline_ms, self.max_total_deadline_ms
            )));
        }
        if self.idle_chunk_timeout_ms == 0
            || self.idle_chunk_timeout_ms > self.max_idle_chunk_timeout_ms
            || self.idle_chunk_timeout_ms > self.total_deadline_ms
        {
            return Err(StructuredError::invalid_request(format!(
                "idle_chunk_timeout_ms {} must be positive and at most both max_idle_chunk_timeout_ms ({}) and total_deadline_ms ({})",
                self.idle_chunk_timeout_ms,
                self.max_idle_chunk_timeout_ms,
                self.total_deadline_ms
            )));
        }
        if self.max_queue_capacity == 0 {
            return Err(StructuredError::invalid_request(
                "max_queue_capacity must be greater than zero",
            ));
        }
        if self.queue_capacity == 0 || self.queue_capacity > self.max_queue_capacity {
            return Err(StructuredError::invalid_request(format!(
                "queue_capacity {} must be in 1..={}",
                self.queue_capacity, self.max_queue_capacity
            )));
        }
        if self.max_payload_bytes == 0 {
            return Err(StructuredError::invalid_request(
                "max_payload_bytes must be greater than zero",
            ));
        }
        if self.max_event_bytes == 0 {
            return Err(StructuredError::invalid_request(
                "max_event_bytes must be greater than zero",
            ));
        }
        if self.max_diagnostic_bytes == 0 {
            return Err(StructuredError::invalid_request(
                "max_diagnostic_bytes must be greater than zero",
            ));
        }
        if self.min_redaction_secret_len == 0 {
            return Err(StructuredError::invalid_request(
                "min_redaction_secret_len must be at least 1",
            ));
        }
        Ok(())
    }
}

/// Configuration for secret, header, and query parameter redaction.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RedactionConfig {
    /// Minimum character length for secret value matching.
    /// Default: `6` characters.
    pub min_secret_len: usize,
    /// Lowercase sensitive Hypertext Transfer Protocol (HTTP) header names.
    pub sensitive_headers: Vec<String>,
    /// Lowercase sensitive Uniform Resource Locator (URL) query parameter names.
    pub sensitive_query_params: Vec<String>,
    /// Replacement placeholder inserted in place of redacted values.
    pub replacement: String,
}

impl Default for RedactionConfig {
    fn default() -> Self {
        Self {
            min_secret_len: 6,
            sensitive_headers: vec![
                "authorization".to_string(),
                "proxy-authorization".to_string(),
                "cookie".to_string(),
                "x-api-key".to_string(),
                "api-key".to_string(),
            ],
            sensitive_query_params: vec![
                "key".to_string(),
                "api_key".to_string(),
                "apikey".to_string(),
                "token".to_string(),
                "access_token".to_string(),
                "secret".to_string(),
                "auth".to_string(),
                "password".to_string(),
            ],
            replacement: "<redacted>".to_string(),
        }
    }
}

impl RedactionConfig {
    /// Sets `min_secret_len`.
    #[must_use]
    pub const fn with_min_secret_len(mut self, min_secret_len: usize) -> Self {
        self.min_secret_len = min_secret_len;
        self
    }

    /// Adds a sensitive HTTP header name (stored lowercase).
    #[must_use]
    pub fn with_sensitive_header(mut self, header: impl Into<String>) -> Self {
        let lower = header.into().to_ascii_lowercase();
        if !self.sensitive_headers.contains(&lower) {
            self.sensitive_headers.push(lower);
        }
        self
    }

    /// Adds a sensitive query parameter name (stored lowercase).
    #[must_use]
    pub fn with_sensitive_query_param(mut self, param: impl Into<String>) -> Self {
        let lower = param.into().to_ascii_lowercase();
        if !self.sensitive_query_params.contains(&lower) {
            self.sensitive_query_params.push(lower);
        }
        self
    }

    /// Sets the replacement placeholder text.
    #[must_use]
    pub fn with_replacement(mut self, replacement: impl Into<String>) -> Self {
        self.replacement = replacement.into();
        self
    }
}

/// Top-level runtime configuration shared across executions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuntimeConfig {
    /// Default execution limits applied when a request does not override them.
    pub default_limits: ExecutionLimits,
    /// Secret redaction settings.
    pub redaction: RedactionConfig,
    /// Maximum V8 heap size per native isolate in bytes.
    /// Default: `67_108_864` bytes (64 mebibytes, matching edge worker isolate budgets).
    pub max_v8_heap_bytes: usize,
    /// Maximum simultaneous active executions allowed on one runtime instance.
    /// Default: `64` concurrent executions.
    pub max_concurrent_executions: usize,
    /// Watchdog polling interval in ms for deadline and idle checks.
    /// Default: `5` ms.
    pub watchdog_poll_interval_ms: u64,
    /// Backpressure wait interval in ms when awaiting queue vacancy.
    /// Default: `2` ms.
    pub backpressure_poll_interval_ms: u64,
}

impl Default for RuntimeConfig {
    fn default() -> Self {
        Self {
            default_limits: ExecutionLimits::default(),
            redaction: RedactionConfig::default(),
            max_v8_heap_bytes: 64 * 1024 * 1024,
            max_concurrent_executions: 64,
            watchdog_poll_interval_ms: 5,
            backpressure_poll_interval_ms: 2,
        }
    }
}

impl RuntimeConfig {
    /// Sets `default_limits`.
    #[must_use]
    pub fn with_default_limits(mut self, default_limits: ExecutionLimits) -> Self {
        self.default_limits = default_limits;
        self
    }

    /// Sets `redaction`.
    #[must_use]
    pub fn with_redaction(mut self, redaction: RedactionConfig) -> Self {
        self.redaction = redaction;
        self
    }

    /// Sets `max_v8_heap_bytes`.
    #[must_use]
    pub const fn with_max_v8_heap_bytes(mut self, max_v8_heap_bytes: usize) -> Self {
        self.max_v8_heap_bytes = max_v8_heap_bytes;
        self
    }

    /// Sets `max_concurrent_executions`.
    #[must_use]
    pub const fn with_max_concurrent_executions(
        mut self,
        max_concurrent_executions: usize,
    ) -> Self {
        self.max_concurrent_executions = max_concurrent_executions;
        self
    }

    /// Sets `watchdog_poll_interval_ms`.
    #[must_use]
    pub const fn with_watchdog_poll_interval_ms(mut self, watchdog_poll_interval_ms: u64) -> Self {
        self.watchdog_poll_interval_ms = watchdog_poll_interval_ms;
        self
    }

    /// Sets `backpressure_poll_interval_ms`.
    #[must_use]
    pub const fn with_backpressure_poll_interval_ms(
        mut self,
        backpressure_poll_interval_ms: u64,
    ) -> Self {
        self.backpressure_poll_interval_ms = backpressure_poll_interval_ms;
        self
    }

    /// Validates top-level runtime bounds.
    ///
    /// # Errors
    ///
    /// Returns an `InvalidRequest` error when any runtime bound is zero or invalid.
    pub fn validate(&self) -> Result<(), StructuredError> {
        self.default_limits.validate()?;
        if self.redaction.min_secret_len == 0 {
            return Err(StructuredError::invalid_request(
                "redaction.min_secret_len must be at least 1",
            ));
        }
        if self.max_v8_heap_bytes == 0 {
            return Err(StructuredError::invalid_request(
                "max_v8_heap_bytes must be greater than zero",
            ));
        }
        if self.max_concurrent_executions == 0 {
            return Err(StructuredError::invalid_request(
                "max_concurrent_executions must be greater than zero",
            ));
        }
        if self.watchdog_poll_interval_ms == 0 {
            return Err(StructuredError::invalid_request(
                "watchdog_poll_interval_ms must be greater than zero",
            ));
        }
        if self.backpressure_poll_interval_ms == 0 {
            return Err(StructuredError::invalid_request(
                "backpressure_poll_interval_ms must be greater than zero",
            ));
        }
        Ok(())
    }
}

/// Caller request that binds one provider, credential, payload, and limit set.
#[derive(Debug, Clone)]
pub struct ExecutionRequest {
    /// Registered provider identifier.
    pub provider_id: String,
    /// Explicit authentication mode supplied by the caller.
    pub auth_mode: Option<AuthMode>,
    /// Opaque input payload bytes (typically JavaScript Object Notation (JSON)).
    pub payload: Vec<u8>,
    /// Optional execution limits; runtime defaults apply when omitted.
    pub limits: Option<ExecutionLimits>,
    /// Optional adapter source override for this execution.
    pub adapter_source: Option<AdapterSource>,
}

impl ExecutionRequest {
    /// Creates an execution request with a provider identifier and input payload.
    #[must_use]
    pub fn new(provider_id: impl Into<String>, payload: impl Into<Vec<u8>>) -> Self {
        Self {
            provider_id: provider_id.into(),
            auth_mode: None,
            payload: payload.into(),
            limits: None,
            adapter_source: None,
        }
    }

    /// Attaches an explicit caller authentication mode.
    #[must_use]
    pub fn with_auth_mode(mut self, auth_mode: AuthMode) -> Self {
        self.auth_mode = Some(auth_mode);
        self
    }

    /// Attaches explicit execution limits.
    #[must_use]
    pub fn with_limits(mut self, limits: ExecutionLimits) -> Self {
        self.limits = Some(limits);
        self
    }

    /// Attaches an explicit adapter source for this request.
    #[must_use]
    pub fn with_adapter_source(mut self, adapter_source: AdapterSource) -> Self {
        self.adapter_source = Some(adapter_source);
        self
    }
}
