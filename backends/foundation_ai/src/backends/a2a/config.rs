//! Configuration, explicit authentication rules, and protocol preferences for the `Agent2Agent` (A2A) provider.

use foundation_auth::{AuthCredential, ConfidentialText};

use crate::types::base_types::AuthProvider;

use super::error::{A2aError, A2aRedactor};

/// Explicit authentication mode for a remote `Agent2Agent` (A2A) provider.
///
/// `None` is disallowed for remote task execution and is allowed for public discovery only
/// when [`A2aConfig::allow_unauthenticated_discovery`] is explicitly enabled.
#[derive(Clone, PartialEq, Eq)]
pub enum A2aAuthMode {
    /// Sends an explicit API key inside a named HTTP request header (for example `x-api-key`).
    ApiKeyHeader {
        /// HTTP header name.
        header: String,
        /// Secret API key value.
        key: ConfidentialText,
    },
    /// Sends an explicit `Authorization: Bearer <token>` header.
    BearerToken {
        /// Secret bearer token value.
        token: ConfidentialText,
    },
    /// Unauthenticated mode permitted only for public discovery when explicitly opted in.
    None,
}

impl std::fmt::Debug for A2aAuthMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ApiKeyHeader { header, .. } => f
                .debug_struct("ApiKeyHeader")
                .field("header", header)
                .field("key", &"<redacted>")
                .finish(),
            Self::BearerToken { .. } => f
                .debug_struct("BearerToken")
                .field("token", &"<redacted>")
                .finish(),
            Self::None => write!(f, "None"),
        }
    }
}

impl A2aAuthMode {
    /// Creates an [`A2aAuthMode::ApiKeyHeader`] authentication mode.
    #[must_use]
    pub fn api_key_header(header: impl Into<String>, key: impl Into<String>) -> Self {
        Self::ApiKeyHeader {
            header: header.into(),
            key: ConfidentialText::new(key.into()),
        }
    }

    /// Creates an [`A2aAuthMode::BearerToken`] authentication mode.
    #[must_use]
    pub fn bearer_token(token: impl Into<String>) -> Self {
        Self::BearerToken {
            token: ConfidentialText::new(token.into()),
        }
    }

    /// Validates that credential fields are well formed without deciding whether `None` is allowed.
    ///
    /// # Errors
    ///
    /// Returns [`A2aError::InvalidAuthentication`] when header, key, or token is empty or malformed.
    pub fn validate_fields(&self) -> Result<(), A2aError> {
        match self {
            Self::ApiKeyHeader { header, key } => {
                let h = header.trim();
                if h.is_empty() || h.contains('\r') || h.contains('\n') || h.contains(':') {
                    return Err(A2aError::InvalidAuthentication {
                        message: String::from("API key header name is empty or invalid"),
                    });
                }
                if key.expose().trim().is_empty() {
                    return Err(A2aError::InvalidAuthentication {
                        message: String::from("API key header value must not be empty"),
                    });
                }
                Ok(())
            }
            Self::BearerToken { token } => {
                let raw = token.expose();
                if raw.trim().is_empty() || raw.contains('\r') || raw.contains('\n') {
                    return Err(A2aError::InvalidAuthentication {
                        message: String::from("bearer token must not be empty or contain newlines"),
                    });
                }
                Ok(())
            }
            Self::None => Ok(()),
        }
    }
}

/// Wire transport protocol preference for A2A RPC calls.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum A2aProtocolPreference {
    /// Standard A2A HTTP JSON-RPC 2.0 plus Server-Sent Events (SSE) over `foundation_netio`.
    #[default]
    HttpJsonRpcSse,
    /// `ConnectRPC` JSON transport via `foundation_connectrpc` (`JsonCodec` and `Client`).
    ConnectRpc,
}

/// Configuration for [`crate::backends::a2a::A2aProvider`].
///
/// Every timeout, payload cap, and queue capacity is configurable via builder methods with
/// documented defaults derived from nginx, Go `net/http`, and gRPC practice.
pub struct A2aConfig {
    /// Remote agent base Uniform Resource Locator (URL), for example `https://agent.example.com`.
    pub base_url: String,
    /// Primary well-known Agent Card discovery path (default `"/.well-known/agent.json"`).
    pub discovery_path: String,
    /// Fallback well-known Agent Card discovery path (default `"/.well-known/agent-card.json"`).
    pub fallback_discovery_path: String,
    /// Relative RPC endpoint path for task calls (default `"/"`).
    pub rpc_path: String,
    /// Explicit authentication mode required for remote task execution.
    pub auth_mode: Option<A2aAuthMode>,
    /// Explicit opt-in allowing [`A2aAuthMode::None`] during public Agent Card discovery only.
    pub allow_unauthenticated_discovery: bool,
    /// Optional `foundation_auth` credential exposed through [`AuthProvider`].
    pub auth_credential: Option<AuthCredential>,
    /// Wire transport protocol preference (`HttpJsonRpcSse` or `ConnectRpc`).
    pub protocol: A2aProtocolPreference,
    /// Request timeout for unary discovery and task calls in milliseconds.
    ///
    /// Default: `30_000` ms (30 seconds).
    pub request_timeout_ms: u64,
    /// Total streaming timeout for `tasks/sendSubscribe` in milliseconds.
    ///
    /// Default: `120_000` ms (2 minutes).
    pub stream_timeout_ms: u64,
    /// Maximum allowed Agent Card payload size in bytes.
    ///
    /// Default: `262_144` bytes (256 KiB).
    pub max_card_bytes: usize,
    /// Maximum allowed unary JSON-RPC response body size in bytes.
    ///
    /// Default: `4_194_304` bytes (4 MiB, matching gRPC default receive limit).
    pub max_response_bytes: usize,
    /// Maximum allowed single SSE event payload size in bytes.
    ///
    /// Default: `1_048_576` bytes (1 MiB).
    pub max_sse_event_bytes: usize,
    /// Maximum non-2xx HTTP error response bytes drained for diagnostics.
    ///
    /// Default: `65_536` bytes (64 KiB, matching Go `net/http` error drain cap).
    pub max_error_body_bytes: usize,
    /// Bounded Valtron `EventQueue` capacity for streaming A2A events.
    ///
    /// Default: `64` events.
    pub queue_capacity: usize,
    /// Minimum character length for secret value redaction.
    ///
    /// Default: `6` characters.
    pub min_redaction_secret_len: usize,
}

impl std::fmt::Debug for A2aConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("A2aConfig")
            .field("base_url", &self.base_url)
            .field("discovery_path", &self.discovery_path)
            .field("fallback_discovery_path", &self.fallback_discovery_path)
            .field("rpc_path", &self.rpc_path)
            .field("auth_mode", &self.auth_mode)
            .field(
                "allow_unauthenticated_discovery",
                &self.allow_unauthenticated_discovery,
            )
            .field("protocol", &self.protocol)
            .field("request_timeout_ms", &self.request_timeout_ms)
            .field("stream_timeout_ms", &self.stream_timeout_ms)
            .field("max_card_bytes", &self.max_card_bytes)
            .field("max_response_bytes", &self.max_response_bytes)
            .field("max_sse_event_bytes", &self.max_sse_event_bytes)
            .field("max_error_body_bytes", &self.max_error_body_bytes)
            .field("queue_capacity", &self.queue_capacity)
            .field("min_redaction_secret_len", &self.min_redaction_secret_len)
            .finish_non_exhaustive()
    }
}

impl Clone for A2aConfig {
    fn clone(&self) -> Self {
        let auth_credential = match &self.auth_mode {
            Some(A2aAuthMode::ApiKeyHeader { key, .. }) => {
                Some(AuthCredential::SecretOnly(key.clone()))
            }
            Some(A2aAuthMode::BearerToken { token }) => {
                Some(AuthCredential::SecretOnly(token.clone()))
            }
            Some(A2aAuthMode::None) | None => None,
        };
        Self {
            base_url: self.base_url.clone(),
            discovery_path: self.discovery_path.clone(),
            fallback_discovery_path: self.fallback_discovery_path.clone(),
            rpc_path: self.rpc_path.clone(),
            auth_mode: self.auth_mode.clone(),
            allow_unauthenticated_discovery: self.allow_unauthenticated_discovery,
            auth_credential,
            protocol: self.protocol,
            request_timeout_ms: self.request_timeout_ms,
            stream_timeout_ms: self.stream_timeout_ms,
            max_card_bytes: self.max_card_bytes,
            max_response_bytes: self.max_response_bytes,
            max_sse_event_bytes: self.max_sse_event_bytes,
            max_error_body_bytes: self.max_error_body_bytes,
            queue_capacity: self.queue_capacity,
            min_redaction_secret_len: self.min_redaction_secret_len,
        }
    }
}

impl A2aConfig {
    /// Creates an A2A configuration targeting `base_url` with documented defaults.
    #[must_use]
    pub fn new(base_url: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into(),
            discovery_path: String::from("/.well-known/agent.json"),
            fallback_discovery_path: String::from("/.well-known/agent-card.json"),
            rpc_path: String::from("/"),
            auth_mode: None,
            allow_unauthenticated_discovery: false,
            auth_credential: None,
            protocol: A2aProtocolPreference::HttpJsonRpcSse,
            request_timeout_ms: 30_000,
            stream_timeout_ms: 120_000,
            max_card_bytes: 256 * 1024,
            max_response_bytes: 4 * 1024 * 1024,
            max_sse_event_bytes: 1024 * 1024,
            max_error_body_bytes: 64 * 1024,
            queue_capacity: 64,
            min_redaction_secret_len: 6,
        }
    }

    /// Sets the primary Agent Card discovery path.
    #[must_use]
    pub fn with_discovery_path(mut self, path: impl Into<String>) -> Self {
        self.discovery_path = path.into();
        self
    }

    /// Sets the fallback Agent Card discovery path.
    #[must_use]
    pub fn with_fallback_discovery_path(mut self, path: impl Into<String>) -> Self {
        self.fallback_discovery_path = path.into();
        self
    }

    /// Sets the RPC endpoint path appended to `base_url`.
    #[must_use]
    pub fn with_rpc_path(mut self, path: impl Into<String>) -> Self {
        self.rpc_path = path.into();
        self
    }

    /// Sets the explicit [`A2aAuthMode`].
    #[must_use]
    pub fn with_auth_mode(mut self, mode: A2aAuthMode) -> Self {
        match &mode {
            A2aAuthMode::ApiKeyHeader { key, .. } => {
                self.auth_credential = Some(AuthCredential::SecretOnly(key.clone()));
            }
            A2aAuthMode::BearerToken { token } => {
                self.auth_credential = Some(AuthCredential::SecretOnly(token.clone()));
            }
            A2aAuthMode::None => {
                self.auth_credential = None;
            }
        }
        self.auth_mode = Some(mode);
        self
    }

    /// Explicitly opts in to public unauthenticated Agent Card discovery.
    #[must_use]
    pub fn with_allow_unauthenticated_discovery(mut self, allow: bool) -> Self {
        self.allow_unauthenticated_discovery = allow;
        self
    }

    /// Sets the wire protocol preference (`HttpJsonRpcSse` or `ConnectRpc`).
    #[must_use]
    pub fn with_protocol(mut self, protocol: A2aProtocolPreference) -> Self {
        self.protocol = protocol;
        self
    }

    /// Sets the unary request timeout in milliseconds.
    #[must_use]
    pub fn with_request_timeout_ms(mut self, timeout_ms: u64) -> Self {
        self.request_timeout_ms = timeout_ms;
        self
    }

    /// Sets the SSE streaming timeout in milliseconds.
    #[must_use]
    pub fn with_stream_timeout_ms(mut self, timeout_ms: u64) -> Self {
        self.stream_timeout_ms = timeout_ms;
        self
    }

    /// Sets the maximum Agent Card size in bytes.
    #[must_use]
    pub fn with_max_card_bytes(mut self, bytes: usize) -> Self {
        self.max_card_bytes = bytes;
        self
    }

    /// Sets the maximum unary JSON-RPC response size in bytes.
    #[must_use]
    pub fn with_max_response_bytes(mut self, bytes: usize) -> Self {
        self.max_response_bytes = bytes;
        self
    }

    /// Sets the maximum single SSE event payload size in bytes.
    #[must_use]
    pub fn with_max_sse_event_bytes(mut self, bytes: usize) -> Self {
        self.max_sse_event_bytes = bytes;
        self
    }

    /// Sets the maximum error body bytes read on non-2xx HTTP responses.
    #[must_use]
    pub fn with_max_error_body_bytes(mut self, bytes: usize) -> Self {
        self.max_error_body_bytes = bytes;
        self
    }

    /// Sets the bounded Valtron `EventQueue` capacity.
    #[must_use]
    pub fn with_queue_capacity(mut self, capacity: usize) -> Self {
        self.queue_capacity = capacity;
        self
    }

    /// Sets the minimum character length for secret value redaction.
    #[must_use]
    pub fn with_min_redaction_secret_len(mut self, len: usize) -> Self {
        self.min_redaction_secret_len = len;
        self
    }

    /// Builds a full URL by joining `base_url` with `path`.
    #[must_use]
    pub fn build_url(&self, path: &str) -> String {
        let base = self.base_url.trim_end_matches('/');
        if path.is_empty() || path == "/" {
            format!("{base}/")
        } else if path.starts_with('/') {
            format!("{base}{path}")
        } else {
            format!("{base}/{path}")
        }
    }

    /// Builds an [`A2aRedactor`] seeded with the configured authentication secret.
    #[must_use]
    pub fn build_redactor(&self) -> A2aRedactor {
        let mut redactor = A2aRedactor::new(self.min_redaction_secret_len);
        match &self.auth_mode {
            Some(A2aAuthMode::ApiKeyHeader { key, .. }) => redactor.add_secret(key.expose()),
            Some(A2aAuthMode::BearerToken { token }) => redactor.add_secret(token.expose()),
            Some(A2aAuthMode::None) | None => {}
        }
        redactor
    }

    /// Validates base URL and numeric limit invariants.
    ///
    /// # Errors
    ///
    /// Returns [`A2aError::InvalidConfig`] when any URL or numeric bound is invalid.
    pub fn validate_limits(&self) -> Result<(), A2aError> {
        let base = self.base_url.trim();
        if base.is_empty() || !(base.starts_with("http://") || base.starts_with("https://")) {
            return Err(A2aError::InvalidConfig {
                message: format!("base_url must start with http:// or https://, got '{base}'"),
            });
        }
        if self.request_timeout_ms == 0 {
            return Err(A2aError::InvalidConfig {
                message: String::from("request_timeout_ms must be greater than zero"),
            });
        }
        if self.stream_timeout_ms == 0 {
            return Err(A2aError::InvalidConfig {
                message: String::from("stream_timeout_ms must be greater than zero"),
            });
        }
        if self.max_card_bytes == 0 {
            return Err(A2aError::InvalidConfig {
                message: String::from("max_card_bytes must be greater than zero"),
            });
        }
        if self.max_response_bytes == 0 {
            return Err(A2aError::InvalidConfig {
                message: String::from("max_response_bytes must be greater than zero"),
            });
        }
        if self.max_sse_event_bytes == 0 {
            return Err(A2aError::InvalidConfig {
                message: String::from("max_sse_event_bytes must be greater than zero"),
            });
        }
        if self.max_error_body_bytes == 0 {
            return Err(A2aError::InvalidConfig {
                message: String::from("max_error_body_bytes must be greater than zero"),
            });
        }
        if self.queue_capacity == 0 {
            return Err(A2aError::InvalidConfig {
                message: String::from("queue_capacity must be greater than zero"),
            });
        }
        if self.min_redaction_secret_len == 0 {
            return Err(A2aError::InvalidConfig {
                message: String::from("min_redaction_secret_len must be greater than zero"),
            });
        }
        Ok(())
    }

    /// Validates configuration for public or authenticated Agent Card discovery.
    ///
    /// # Errors
    ///
    /// Returns [`A2aError::MissingAuthentication`] when `auth_mode` is missing or `None`
    /// without [`Self::allow_unauthenticated_discovery`], or [`A2aError::InvalidAuthentication`]
    /// when credential fields are invalid.
    pub fn validate_for_discovery(&self) -> Result<(), A2aError> {
        self.validate_limits()?;
        match &self.auth_mode {
            Some(A2aAuthMode::None) if self.allow_unauthenticated_discovery => Ok(()),
            Some(A2aAuthMode::None) => Err(A2aError::MissingAuthentication {
                message: String::from(
                    "A2aAuthMode::None requires explicit allow_unauthenticated_discovery opt-in",
                ),
            }),
            None => Err(A2aError::MissingAuthentication {
                message: String::from("explicit A2aAuthMode is required before A2A discovery"),
            }),
            Some(mode) => mode.validate_fields(),
        }
    }

    /// Validates configuration before executing any remote A2A task operation.
    ///
    /// Remote task execution always requires an explicit non-`None` [`A2aAuthMode`].
    ///
    /// # Errors
    ///
    /// Returns [`A2aError::MissingAuthentication`] or [`A2aError::InvalidAuthentication`]
    /// when explicit credentials are absent or malformed.
    pub fn validate_for_execution(&self) -> Result<(), A2aError> {
        self.validate_limits()?;
        match &self.auth_mode {
            None | Some(A2aAuthMode::None) => Err(A2aError::MissingAuthentication {
                message: String::from(
                    "explicit ApiKeyHeader or BearerToken A2aAuthMode is required before executing remote A2A tasks",
                ),
            }),
            Some(mode) => mode.validate_fields(),
        }
    }
}

impl AuthProvider for A2aConfig {
    fn auth(&self) -> Option<&AuthCredential> {
        self.auth_credential.as_ref()
    }
}
