//! Structured errors and secret redaction for the `Agent2Agent` (A2A) remote agent provider.

use derive_more::{Display, Error};

use crate::backends::acp::AcpRedactor;
use crate::errors::{GenerationError, ModelProviderErrors};

use super::types::A2aTaskState;

/// Structured error categories for the `Agent2Agent` (A2A) remote agent provider.
#[derive(Debug, Clone, PartialEq, Eq, Display, Error)]
pub enum A2aError {
    /// Configuration failed preflight validation.
    #[display("invalid A2A configuration: {message}")]
    InvalidConfig { message: String },

    /// Explicit authentication mode is required before executing a remote A2A operation.
    #[display("missing A2A authentication: {message}")]
    MissingAuthentication { message: String },

    /// Supplied authentication header, API key, or bearer token is empty or malformed.
    #[display("invalid A2A authentication: {message}")]
    InvalidAuthentication { message: String },

    /// Remote Agent Card discovery failed on primary and fallback paths.
    #[display("A2A agent discovery failed: {message}")]
    DiscoveryFailed { message: String },

    /// Remote Agent Card payload exceeded the configured byte limit.
    #[display("A2A agent card size exceeds limit {limit} bytes")]
    CardTooLarge { limit: usize },

    /// Remote Agent Card payload failed schema validation.
    #[display("invalid A2A agent card: {message}")]
    InvalidAgentCard { message: String },

    /// Remote agent violated the A2A protocol contract.
    #[display("A2A protocol violation: {message}")]
    ProtocolViolation { message: String },

    /// Remote agent emitted an illegal task state transition.
    #[display("invalid A2A task state transition from {from:?} to {to:?}")]
    InvalidStateTransition {
        /// Prior task state.
        from: A2aTaskState,
        /// Rejected next task state.
        to: A2aTaskState,
    },

    /// One Server-Sent Events (SSE) event payload exceeded the configured byte limit.
    #[display("A2A SSE event size {actual} bytes exceeds limit {limit} bytes")]
    SseEventTooLarge { actual: usize, limit: usize },

    /// Underlying HTTP or `ConnectRPC` transport failed.
    #[display("A2A transport error: {message}")]
    Transport { message: String },

    /// Remote agent returned a JavaScript Object Notation Remote Procedure Call (JSON-RPC) 2.0 error.
    #[display("A2A JSON-RPC error {code}: {message}")]
    JsonRpc { code: i64, message: String },

    /// Remote agent returned a non-success HTTP status code.
    #[display("A2A HTTP error {status}: {body}")]
    HttpStatus { status: u16, body: String },

    /// Operation exceeded its configured timeout.
    #[display("A2A {operation} timed out after {timeout_ms} ms")]
    Timeout { operation: String, timeout_ms: u64 },

    /// Task or stream was cancelled by caller.
    #[display("A2A task cancelled: {message}")]
    Cancelled { message: String },
}

impl From<A2aError> for GenerationError {
    fn from(error: A2aError) -> Self {
        GenerationError::Backend(error.to_string())
    }
}

impl From<A2aError> for ModelProviderErrors {
    fn from(error: A2aError) -> Self {
        ModelProviderErrors::FailedFetching(Box::new(error))
    }
}

/// Scrubs A2A authentication secrets, sensitive headers, and sensitive query parameters.
#[derive(Debug, Clone)]
pub struct A2aRedactor {
    inner: AcpRedactor,
}

impl A2aRedactor {
    /// Creates a new A2A redactor with the configured minimum secret length threshold.
    #[must_use]
    pub fn new(min_secret_len: usize) -> Self {
        Self {
            inner: AcpRedactor::new(min_secret_len),
        }
    }

    /// Registers a secret string and its encoded variants for redaction.
    pub fn add_secret(&mut self, secret: &str) {
        self.inner.add_secret(secret);
    }

    /// Redacts configured secrets, sensitive headers, and query parameters from `input`.
    #[must_use]
    pub fn redact(&self, input: &str) -> String {
        self.inner.redact(input)
    }

    /// Redacts secrets from any human-readable message inside an [`A2aError`].
    #[must_use]
    pub fn redact_error(&self, error: A2aError) -> A2aError {
        match error {
            A2aError::InvalidConfig { message } => A2aError::InvalidConfig {
                message: self.redact(&message),
            },
            A2aError::MissingAuthentication { message } => A2aError::MissingAuthentication {
                message: self.redact(&message),
            },
            A2aError::InvalidAuthentication { message } => A2aError::InvalidAuthentication {
                message: self.redact(&message),
            },
            A2aError::DiscoveryFailed { message } => A2aError::DiscoveryFailed {
                message: self.redact(&message),
            },
            A2aError::CardTooLarge { limit } => A2aError::CardTooLarge { limit },
            A2aError::InvalidAgentCard { message } => A2aError::InvalidAgentCard {
                message: self.redact(&message),
            },
            A2aError::ProtocolViolation { message } => A2aError::ProtocolViolation {
                message: self.redact(&message),
            },
            A2aError::InvalidStateTransition { from, to } => {
                A2aError::InvalidStateTransition { from, to }
            }
            A2aError::SseEventTooLarge { actual, limit } => {
                A2aError::SseEventTooLarge { actual, limit }
            }
            A2aError::Transport { message } => A2aError::Transport {
                message: self.redact(&message),
            },
            A2aError::JsonRpc { code, message } => A2aError::JsonRpc {
                code,
                message: self.redact(&message),
            },
            A2aError::HttpStatus { status, body } => A2aError::HttpStatus {
                status,
                body: self.redact(&body),
            },
            A2aError::Timeout {
                operation,
                timeout_ms,
            } => A2aError::Timeout {
                operation,
                timeout_ms,
            },
            A2aError::Cancelled { message } => A2aError::Cancelled {
                message: self.redact(&message),
            },
        }
    }
}
