//! Unified authentication compliance preflight validation and fail-closed protocol routing.
//!
//! This module enforces explicit authentication across all three provider layers:
//! 1. Official JavaScript (JS) Software Development Kit (SDK) providers (`ProviderLayer::JsSdk`)
//! 2. Pure-Rust Agent Client Protocol (ACP) harnesses (`ProviderLayer::AcpHarness`)
//! 3. Pure-Rust `Agent2Agent` (A2A) remote agents (`ProviderLayer::A2aRemoteAgent`)
//!
//! Every validation check rejects local Command Line Interface (CLI) credential store scraping,
//! operating system (OS) keychain paths, empty secrets, missing authentication, and layer
//! mismatches before execution or router registration. All error types omit secret material.

use std::collections::BTreeSet;
use std::fmt;

use derive_more::{Debug, Display, Error};
use serde::{Deserialize, Serialize};

use crate::backends::a2a::{A2aAuthMode, A2aConfig, A2aProvider};
use crate::backends::acp::{AcpAuthMode, AcpConfig, AcpProvider};
use crate::harness::RouterPreset;
use crate::types::{ModelId, ModelProvider, ProviderRouter, RoutableProvider, RoutingRule};

/// Architectural provider layer governed by compliance preflight rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProviderLayer {
    /// Official vendor JavaScript (JS) Software Development Kit (SDK) layer.
    JsSdk,
    /// Pure-Rust Agent Client Protocol (ACP) Command Line Interface (CLI) harness layer.
    AcpHarness,
    /// Pure-Rust `Agent2Agent` (A2A) remote agent layer.
    A2aRemoteAgent,
}

impl fmt::Display for ProviderLayer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::JsSdk => f.write_str("js_sdk"),
            Self::AcpHarness => f.write_str("acp_harness"),
            Self::A2aRemoteAgent => f.write_str("a2a_remote_agent"),
        }
    }
}

/// Non-secret authentication mode classification across all three provider layers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ComplianceAuthKind {
    /// Authentication mode is missing or unset.
    Missing,
    /// Explicit Application Programming Interface (API) key for the JS SDK layer.
    JsApiKey,
    /// Explicit bearer token for the JS SDK layer.
    JsBearerToken,
    /// Explicit cloud credentials for the JS SDK layer.
    JsCloudCredentials,
    /// External ACP CLI harness manages its own authenticated subscription.
    AcpHarnessManagedSubscription,
    /// Explicit API key bound to one named environment variable for an ACP harness.
    AcpExplicitApiKey,
    /// Explicit API key header for a remote A2A agent.
    A2aApiKeyHeader,
    /// Explicit bearer token for a remote A2A agent.
    A2aBearerToken,
    /// Unauthenticated A2A mode permitted for public Agent Card discovery only.
    A2aPublicDiscoveryOnly,
}

impl ComplianceAuthKind {
    /// Returns the canonical non-secret label for audit logs and verdicts.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Missing => "missing",
            Self::JsApiKey => "js_api_key",
            Self::JsBearerToken => "js_bearer_token",
            Self::JsCloudCredentials => "js_cloud_credentials",
            Self::AcpHarnessManagedSubscription => "acp_harness_managed_subscription",
            Self::AcpExplicitApiKey => "acp_explicit_api_key",
            Self::A2aApiKeyHeader => "a2a_api_key_header",
            Self::A2aBearerToken => "a2a_bearer_token",
            Self::A2aPublicDiscoveryOnly => "a2a_public_discovery_only",
        }
    }

    /// Reports whether this authentication kind belongs to `layer`.
    #[must_use]
    pub const fn matches_layer(self, layer: ProviderLayer) -> bool {
        matches!(
            (layer, self),
            (
                ProviderLayer::JsSdk,
                Self::JsApiKey | Self::JsBearerToken | Self::JsCloudCredentials
            ) | (
                ProviderLayer::AcpHarness,
                Self::AcpHarnessManagedSubscription | Self::AcpExplicitApiKey
            ) | (
                ProviderLayer::A2aRemoteAgent,
                Self::A2aApiKeyHeader | Self::A2aBearerToken | Self::A2aPublicDiscoveryOnly
            )
        )
    }

    /// Reports whether this authentication kind carries a caller-supplied secret.
    #[must_use]
    pub const fn requires_secret(self) -> bool {
        matches!(
            self,
            Self::JsApiKey
                | Self::JsBearerToken
                | Self::JsCloudCredentials
                | Self::AcpExplicitApiKey
                | Self::A2aApiKeyHeader
                | Self::A2aBearerToken
        )
    }
}

impl fmt::Display for ComplianceAuthKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

/// Configurable authentication compliance policy with documented defaults.
///
/// Every bound, forbidden credential marker, and mode flag lives on this struct
/// so callers tune limits explicitly instead of relying on hidden constants.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompliancePolicy {
    /// Case-insensitive substrings forbidden in credential origins, headers,
    /// environment variable names, harness arguments, and inspected secret paths.
    ///
    /// Default includes `.claude`, `.codex`, `.gemini`, `keychain`,
    /// `credentials.json`, `oauth_creds.json`, `auth.json`,
    /// `security find-generic-password`, `cli_token_extract`, `secret-tool`,
    /// `kwallet`, and `credential-manager`.
    pub forbidden_origin_markers: Vec<String>,
    /// Minimum trimmed byte length required for secret-bearing credentials.
    ///
    /// Default: `1` byte (rejects empty or whitespace-only secrets while allowing
    /// short test keys unless tightened by the caller).
    pub min_credential_length: usize,
    /// Maximum allowed byte length for a registered provider name.
    ///
    /// Default: `128` bytes (matching common identifier limits in Go `net/http` services).
    pub max_provider_name_len: usize,
    /// Maximum number of providers allowed in one routed compliance audit.
    ///
    /// Default: `64` providers (matching typical router fan-out caps).
    pub max_registered_providers: usize,
    /// Permits `AcpAuthMode::HarnessManagedSubscription` for local ACP harnesses.
    ///
    /// Default: `true`.
    pub allow_acp_subscription_harness: bool,
    /// Permits `A2aAuthMode::None` for public Agent Card discovery only when opted in.
    ///
    /// Default: `true`. Remote A2A task execution and router registration always forbid `None`.
    pub allow_a2a_public_discovery: bool,
    /// Requires every provider descriptor to carry a non-empty provider name.
    ///
    /// Default: `true`.
    pub require_non_empty_provider_name: bool,
    /// Minimum character length for secret redaction helpers.
    ///
    /// Default: `6` characters (matching `AcpConfig` and `A2aConfig` redaction defaults).
    pub min_redaction_secret_len: usize,
}

impl Default for CompliancePolicy {
    fn default() -> Self {
        Self {
            forbidden_origin_markers: vec![
                String::from(".claude"),
                String::from(".codex"),
                String::from(".gemini"),
                String::from("keychain"),
                String::from("credentials.json"),
                String::from("oauth_creds.json"),
                String::from("auth.json"),
                String::from("security find-generic-password"),
                String::from("cli_token_extract"),
                String::from("secret-tool"),
                String::from("kwallet"),
                String::from("credential-manager"),
            ],
            min_credential_length: 1,
            max_provider_name_len: 128,
            max_registered_providers: 64,
            allow_acp_subscription_harness: true,
            allow_a2a_public_discovery: true,
            require_non_empty_provider_name: true,
            min_redaction_secret_len: 6,
        }
    }
}

impl CompliancePolicy {
    /// Creates a policy with documented defaults.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Appends one case-insensitive forbidden credential origin marker.
    #[must_use]
    pub fn with_forbidden_origin_marker(mut self, marker: impl Into<String>) -> Self {
        self.forbidden_origin_markers.push(marker.into());
        self
    }

    /// Replaces the forbidden credential origin marker list.
    #[must_use]
    pub fn with_forbidden_origin_markers(mut self, markers: Vec<String>) -> Self {
        self.forbidden_origin_markers = markers;
        self
    }

    /// Sets the minimum trimmed credential length required for secret-bearing modes.
    #[must_use]
    pub const fn with_min_credential_length(mut self, min_len: usize) -> Self {
        self.min_credential_length = min_len;
        self
    }

    /// Sets the maximum provider name length in bytes.
    #[must_use]
    pub const fn with_max_provider_name_len(mut self, max_len: usize) -> Self {
        self.max_provider_name_len = max_len;
        self
    }

    /// Sets the maximum number of providers allowed in one router audit.
    #[must_use]
    pub const fn with_max_registered_providers(mut self, max_providers: usize) -> Self {
        self.max_registered_providers = max_providers;
        self
    }

    /// Controls whether ACP harnesses may use `HarnessManagedSubscription`.
    #[must_use]
    pub const fn with_allow_acp_subscription_harness(mut self, allow: bool) -> Self {
        self.allow_acp_subscription_harness = allow;
        self
    }

    /// Controls whether public unauthenticated A2A Agent Card discovery is permitted.
    #[must_use]
    pub const fn with_allow_a2a_public_discovery(mut self, allow: bool) -> Self {
        self.allow_a2a_public_discovery = allow;
        self
    }

    /// Controls whether non-empty provider names are enforced.
    #[must_use]
    pub const fn with_require_non_empty_provider_name(mut self, required: bool) -> Self {
        self.require_non_empty_provider_name = required;
        self
    }

    /// Sets the minimum secret length threshold for redaction helpers.
    #[must_use]
    pub const fn with_min_redaction_secret_len(mut self, min_len: usize) -> Self {
        self.min_redaction_secret_len = min_len;
        self
    }

    /// Validates that all configured policy bounds are non-zero and well formed.
    ///
    /// # Errors
    ///
    /// Returns [`ComplianceError::InvalidPolicy`] when any bound is zero or a marker is empty.
    pub fn validate(&self) -> Result<(), ComplianceError> {
        if self.min_credential_length == 0 {
            return Err(ComplianceError::InvalidPolicy {
                reason: String::from("min_credential_length must be greater than zero"),
            });
        }
        if self.max_provider_name_len == 0 {
            return Err(ComplianceError::InvalidPolicy {
                reason: String::from("max_provider_name_len must be greater than zero"),
            });
        }
        if self.max_registered_providers == 0 {
            return Err(ComplianceError::InvalidPolicy {
                reason: String::from("max_registered_providers must be greater than zero"),
            });
        }
        if self.min_redaction_secret_len == 0 {
            return Err(ComplianceError::InvalidPolicy {
                reason: String::from("min_redaction_secret_len must be greater than zero"),
            });
        }
        if self.forbidden_origin_markers.is_empty() {
            return Err(ComplianceError::InvalidPolicy {
                reason: String::from("forbidden_origin_markers must not be empty"),
            });
        }
        if self
            .forbidden_origin_markers
            .iter()
            .any(|m| m.trim().is_empty())
        {
            return Err(ComplianceError::InvalidPolicy {
                reason: String::from("forbidden_origin_markers must not contain blank entries"),
            });
        }
        Ok(())
    }

    /// Checks `candidate` against all configured forbidden credential store markers.
    ///
    /// Returns the first matched policy marker so callers can report the violation
    /// without echoing raw user or secret input.
    #[must_use]
    pub fn find_forbidden_marker<'a>(&'a self, candidate: &str) -> Option<&'a str> {
        let lower = candidate.to_ascii_lowercase();
        for marker in &self.forbidden_origin_markers {
            let marker_lower = marker.to_ascii_lowercase();
            if !marker_lower.is_empty() && lower.contains(&marker_lower) {
                return Some(marker.as_str());
            }
        }
        None
    }
}

/// Non-secret authentication descriptor evaluated by [`AuthPreflightValidator`].
///
/// This struct intentionally stores zero secret values. Helpers that inspect
/// raw credentials compute length and forbidden-origin flags immediately and
/// discard the secret text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ComplianceAuthDescriptor {
    /// Registered provider name used in routing and audit logs.
    pub provider_name: String,
    /// Target architectural provider layer.
    pub layer: ProviderLayer,
    /// Non-secret authentication mode category.
    pub auth_kind: ComplianceAuthKind,
    /// Indicates whether a non-empty secret value is present when required.
    pub has_non_empty_secret: bool,
    /// Trimmed byte length of the secret value (`0` when absent or not applicable).
    pub secret_length: usize,
    /// Non-secret label describing the credential origin (for example `explicit_caller_config`).
    pub credential_origin: Option<String>,
    /// Non-secret HTTP header name or environment variable name bound to the credential.
    pub header_or_env_name: Option<String>,
    /// First forbidden CLI credential store or keychain marker detected during raw inspection.
    pub detected_forbidden_marker: Option<String>,
    /// Indicates whether the A2A configuration explicitly opted into public discovery.
    pub allow_unauthenticated_discovery: bool,
    /// Indicates whether this preflight check evaluates public discovery rather than execution.
    pub for_discovery_only: bool,
}

impl ComplianceAuthDescriptor {
    /// Creates a non-secret descriptor for `provider_name`, `layer`, and `auth_kind`.
    #[must_use]
    pub fn new(
        provider_name: impl Into<String>,
        layer: ProviderLayer,
        auth_kind: ComplianceAuthKind,
    ) -> Self {
        Self {
            provider_name: provider_name.into(),
            layer,
            auth_kind,
            has_non_empty_secret: false,
            secret_length: 0,
            credential_origin: None,
            header_or_env_name: None,
            detected_forbidden_marker: None,
            allow_unauthenticated_discovery: false,
            for_discovery_only: false,
        }
    }

    /// Marks whether a non-empty secret is present.
    #[must_use]
    pub const fn with_non_empty_secret(mut self, present: bool) -> Self {
        self.has_non_empty_secret = present;
        if present && self.secret_length == 0 {
            self.secret_length = 1;
        }
        if !present {
            self.secret_length = 0;
        }
        self
    }

    /// Sets the inspected trimmed secret length without storing secret bytes.
    #[must_use]
    pub const fn with_secret_length(mut self, len: usize) -> Self {
        self.secret_length = len;
        self.has_non_empty_secret = len > 0;
        self
    }

    /// Inspects a raw secret string for emptiness, length, and forbidden CLI paths
    /// under `policy`, then discards the secret text immediately.
    #[must_use]
    pub fn with_secret_inspection(mut self, raw_secret: &str, policy: &CompliancePolicy) -> Self {
        let trimmed = raw_secret.trim();
        self.has_non_empty_secret = !trimmed.is_empty();
        self.secret_length = trimmed.len();
        if self.detected_forbidden_marker.is_none() {
            if let Some(marker) = policy.find_forbidden_marker(raw_secret) {
                self.detected_forbidden_marker = Some(marker.to_string());
            }
        }
        self
    }

    /// Inspects multiple raw secret strings (for example cloud credential fields)
    /// without retaining any secret bytes.
    #[must_use]
    pub fn with_multi_secret_inspection(
        mut self,
        raw_secrets: &[&str],
        policy: &CompliancePolicy,
    ) -> Self {
        let mut min_non_empty_len: Option<usize> = None;
        for raw in raw_secrets {
            let trimmed = raw.trim();
            if !trimmed.is_empty() {
                min_non_empty_len = Some(match min_non_empty_len {
                    Some(prev) => prev.min(trimmed.len()),
                    None => trimmed.len(),
                });
            }
            if self.detected_forbidden_marker.is_none() {
                if let Some(marker) = policy.find_forbidden_marker(raw) {
                    self.detected_forbidden_marker = Some(marker.to_string());
                }
            }
        }
        if let Some(len) = min_non_empty_len {
            self.has_non_empty_secret = true;
            self.secret_length = len;
        } else {
            self.has_non_empty_secret = false;
            self.secret_length = 0;
        }
        self
    }

    /// Records a non-secret credential origin label for preflight inspection.
    #[must_use]
    pub fn with_credential_origin(mut self, origin: impl Into<String>) -> Self {
        self.credential_origin = Some(origin.into());
        self
    }

    /// Records a non-secret header name or environment variable binding name.
    #[must_use]
    pub fn with_header_or_env_name(mut self, name: impl Into<String>) -> Self {
        self.header_or_env_name = Some(name.into());
        self
    }

    /// Sets the A2A public discovery opt-in flag.
    #[must_use]
    pub const fn with_allow_unauthenticated_discovery(mut self, allow: bool) -> Self {
        self.allow_unauthenticated_discovery = allow;
        self
    }

    /// Marks whether this descriptor targets discovery-only preflight.
    #[must_use]
    pub const fn with_discovery_only(mut self, discovery_only: bool) -> Self {
        self.for_discovery_only = discovery_only;
        self
    }

    /// Builds a non-secret compliance descriptor from an [`AcpConfig`].
    #[must_use]
    pub fn from_acp_config(config: &AcpConfig, policy: &CompliancePolicy) -> Self {
        let provider_name = format!("acp:{}", config.harness.name());
        let mut descriptor = match &config.auth_mode {
            None => Self::new(
                provider_name,
                ProviderLayer::AcpHarness,
                ComplianceAuthKind::Missing,
            ),
            Some(AcpAuthMode::HarnessManagedSubscription) => Self::new(
                provider_name,
                ProviderLayer::AcpHarness,
                ComplianceAuthKind::AcpHarnessManagedSubscription,
            )
            .with_credential_origin("acp_harness_managed_subscription"),
            Some(AcpAuthMode::ExplicitApiKey { env_var, key }) => Self::new(
                provider_name,
                ProviderLayer::AcpHarness,
                ComplianceAuthKind::AcpExplicitApiKey,
            )
            .with_header_or_env_name(env_var.clone())
            .with_credential_origin("explicit_acp_api_key")
            .with_secret_inspection(key.expose(), policy),
        };

        for (env_key, env_val) in &config.env_allowlist {
            if descriptor.detected_forbidden_marker.is_none() {
                if let Some(marker) = policy
                    .find_forbidden_marker(env_key)
                    .or_else(|| policy.find_forbidden_marker(env_val))
                {
                    descriptor.detected_forbidden_marker = Some(marker.to_string());
                }
            }
        }
        for arg in config.resolved_args() {
            if descriptor.detected_forbidden_marker.is_none() {
                if let Some(marker) = policy.find_forbidden_marker(&arg) {
                    descriptor.detected_forbidden_marker = Some(marker.to_string());
                }
            }
        }
        descriptor
    }

    /// Builds a non-secret compliance descriptor from an [`A2aConfig`].
    #[must_use]
    pub fn from_a2a_config(
        provider_name: impl Into<String>,
        config: &A2aConfig,
        policy: &CompliancePolicy,
    ) -> Self {
        let name = provider_name.into();
        let base = match &config.auth_mode {
            None => Self::new(
                name,
                ProviderLayer::A2aRemoteAgent,
                ComplianceAuthKind::Missing,
            ),
            Some(A2aAuthMode::None) => Self::new(
                name,
                ProviderLayer::A2aRemoteAgent,
                ComplianceAuthKind::A2aPublicDiscoveryOnly,
            )
            .with_credential_origin("a2a_public_discovery_only"),
            Some(A2aAuthMode::ApiKeyHeader { header, key }) => Self::new(
                name,
                ProviderLayer::A2aRemoteAgent,
                ComplianceAuthKind::A2aApiKeyHeader,
            )
            .with_header_or_env_name(header.clone())
            .with_credential_origin("explicit_a2a_api_key_header")
            .with_secret_inspection(key.expose(), policy),
            Some(A2aAuthMode::BearerToken { token }) => Self::new(
                name,
                ProviderLayer::A2aRemoteAgent,
                ComplianceAuthKind::A2aBearerToken,
            )
            .with_header_or_env_name("authorization")
            .with_credential_origin("explicit_a2a_bearer_token")
            .with_secret_inspection(token.expose(), policy),
        };
        base.with_allow_unauthenticated_discovery(config.allow_unauthenticated_discovery)
    }

    /// Builds a non-secret compliance descriptor from an [`A2aProvider`].
    #[must_use]
    pub fn from_a2a_provider(provider: &A2aProvider, policy: &CompliancePolicy) -> Self {
        let name = a2a_provider_audit_name(provider);
        Self::from_a2a_config(name, provider.config(), policy)
    }
}

/// Returns a safe, non-secret audit name for an [`A2aProvider`].
#[must_use]
pub fn a2a_provider_audit_name(provider: &A2aProvider) -> String {
    if let Some(card) = provider.cached_agent_card() {
        let trimmed = card.name.trim();
        if !trimmed.is_empty() {
            return format!("a2a:{trimmed}");
        }
    }
    let host_label = extract_safe_host_label(&provider.config().base_url);
    if host_label.is_empty() {
        String::from("a2a:remote-agent")
    } else {
        format!("a2a:{host_label}")
    }
}

fn extract_safe_host_label(base_url: &str) -> String {
    let without_scheme = base_url
        .trim()
        .strip_prefix("https://")
        .or_else(|| base_url.trim().strip_prefix("http://"))
        .unwrap_or(base_url.trim());
    let authority = without_scheme.split(['/', '?', '#']).next().unwrap_or("");
    let host_port = authority
        .rsplit_once('@')
        .map_or(authority, |(_, right)| right);
    host_port.trim().to_string()
}

/// Structured compliance error carrying zero secret values.
#[derive(Debug, Display, Error, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ComplianceError {
    /// Configured [`CompliancePolicy`] violates an invariant.
    #[display("invalid compliance policy: {reason}")]
    InvalidPolicy {
        /// Plain description of the invalid policy field.
        reason: String,
    },
    /// Provider descriptor metadata is invalid or exceeds configured bounds.
    #[display("invalid compliance descriptor for provider '{provider_name}': {reason}")]
    InvalidDescriptor {
        /// Provider name (truncated/sanitized).
        provider_name: String,
        /// Plain description of the descriptor violation.
        reason: String,
    },
    /// Required explicit authentication mode is missing.
    #[display("missing explicit authentication for {layer} provider '{provider_name}': {reason}")]
    MissingAuthentication {
        /// Provider architectural layer.
        layer: ProviderLayer,
        /// Registered provider name.
        provider_name: String,
        /// Plain reason describing the missing authentication.
        reason: String,
    },
    /// Secret-bearing authentication mode has an empty or too-short secret.
    #[display(
        "empty or insufficient credential for {layer} provider '{provider_name}' ({auth_kind})"
    )]
    EmptyCredential {
        /// Provider architectural layer.
        layer: ProviderLayer,
        /// Registered provider name.
        provider_name: String,
        /// Non-secret authentication mode category.
        auth_kind: ComplianceAuthKind,
    },
    /// Authentication mode category does not match the target provider layer.
    #[display(
        "authentication mode '{auth_kind}' is invalid for {layer} provider '{provider_name}'"
    )]
    LayerAuthMismatch {
        /// Provider architectural layer.
        layer: ProviderLayer,
        /// Registered provider name.
        provider_name: String,
        /// Mismatched authentication mode category.
        auth_kind: ComplianceAuthKind,
    },
    /// Credential origin, variable, or path matches a forbidden local CLI store or keychain marker.
    #[display("forbidden local CLI credential store or keychain marker '{matched_marker}' rejected for {layer} provider '{provider_name}'")]
    ForbiddenCredentialOrigin {
        /// Provider architectural layer.
        layer: ProviderLayer,
        /// Registered provider name.
        provider_name: String,
        /// Matched policy marker (never a raw secret).
        matched_marker: String,
    },
    /// Unauthenticated or subscription mode is disallowed for this operation or policy.
    #[display("disallowed authentication mode for {layer} provider '{provider_name}': {reason}")]
    DisallowedUnauthenticatedExecution {
        /// Provider architectural layer.
        layer: ProviderLayer,
        /// Registered provider name.
        provider_name: String,
        /// Plain explanation of why the mode is rejected.
        reason: String,
    },
    /// Router registration exceeds `CompliancePolicy::max_registered_providers`.
    #[display("provider count {count} exceeds configured limit {max_providers}")]
    ProviderLimitExceeded {
        /// Attempted provider count.
        count: usize,
        /// Configured upper bound.
        max_providers: usize,
    },
    /// Two providers in the same router builder declare the same audit name.
    #[display("duplicate provider registration '{provider_name}'")]
    DuplicateProvider {
        /// Colliding provider name.
        provider_name: String,
    },
    /// Router preset requires a provider layer that is missing from the builder.
    #[display("router preset '{preset}' requires provider layer '{required_layer}'")]
    PresetRequirementUnmet {
        /// Preset label.
        preset: String,
        /// Missing architectural layer.
        required_layer: ProviderLayer,
    },
    /// Router builder contains zero registered providers.
    #[display("router requires at least one validated provider: {reason}")]
    EmptyRouter {
        /// Plain reason.
        reason: String,
    },
    /// Underlying provider initialization failed during fail-closed router build.
    #[display("failed to initialize provider '{provider_name}': {reason}")]
    ProviderInitialization {
        /// Registered provider name.
        provider_name: String,
        /// Sanitized initialization error text.
        reason: String,
    },
}

/// Sanitizes free-form diagnostic text by scrubbing common inline secret tokens.
#[must_use]
pub fn sanitize_compliance_message(raw: &str, secrets: &[&str], min_secret_len: usize) -> String {
    let mut sanitized = raw.to_string();
    let threshold = min_secret_len.max(1);
    for secret in secrets {
        let trimmed = secret.trim();
        if trimmed.len() >= threshold {
            sanitized = sanitized.replace(trimmed, "<redacted>");
        }
    }
    scrub_bearer_patterns(&sanitized)
}

fn scrub_bearer_patterns(input: &str) -> String {
    let mut output = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(idx) = find_ascii_case_insensitive(rest, "bearer ") {
        output.push_str(&rest[..idx]);
        output.push_str("Bearer <redacted>");
        let after = &rest[idx + 7..];
        let token_len = after
            .find(|c: char| c.is_whitespace() || matches!(c, '"' | '\'' | ',' | ';' | '}' | ')'))
            .unwrap_or(after.len());
        rest = &after[token_len..];
    }
    output.push_str(rest);
    output
}

fn find_ascii_case_insensitive(haystack: &str, needle: &str) -> Option<usize> {
    let h_bytes = haystack.as_bytes();
    let n_bytes = needle.as_bytes();
    if n_bytes.is_empty() || h_bytes.len() < n_bytes.len() {
        return None;
    }
    for i in 0..=h_bytes.len() - n_bytes.len() {
        if h_bytes[i..i + n_bytes.len()].eq_ignore_ascii_case(n_bytes) {
            return Some(i);
        }
    }
    None
}

/// Non-secret preflight verdict returned when one provider passes compliance checks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PreflightVerdict {
    /// Provider passed every compliance, origin, and authentication check.
    Approved {
        /// Validated provider architectural layer.
        layer: ProviderLayer,
        /// Registered provider name.
        provider_name: String,
        /// Non-secret authentication mode label.
        auth_label: String,
    },
}

impl PreflightVerdict {
    /// Returns the approved provider layer.
    #[must_use]
    pub const fn layer(&self) -> ProviderLayer {
        match self {
            Self::Approved { layer, .. } => *layer,
        }
    }

    /// Returns the approved provider name.
    #[must_use]
    pub fn provider_name(&self) -> &str {
        match self {
            Self::Approved { provider_name, .. } => provider_name.as_str(),
        }
    }

    /// Returns the approved non-secret authentication label.
    #[must_use]
    pub fn auth_label(&self) -> &str {
        match self {
            Self::Approved { auth_label, .. } => auth_label.as_str(),
        }
    }
}

/// Aggregate compliance audit report returned by preflight checks and router builds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ComplianceAuditReport {
    /// Ordered per-provider approval verdicts.
    pub verdicts: Vec<PreflightVerdict>,
    /// Confirms every registered provider passed zero-CLI-token-extraction checks.
    pub zero_cli_token_extraction_verified: bool,
}

impl ComplianceAuditReport {
    /// Returns the number of approved providers.
    #[must_use]
    pub fn provider_count(&self) -> usize {
        self.verdicts.len()
    }

    /// Reports whether the audit approved at least one provider with zero CLI scraping.
    #[must_use]
    pub fn is_approved(&self) -> bool {
        !self.verdicts.is_empty() && self.zero_cli_token_extraction_verified
    }

    /// Reports whether `layer` is covered by at least one approved verdict.
    #[must_use]
    pub fn has_layer(&self, layer: ProviderLayer) -> bool {
        self.verdicts.iter().any(|v| v.layer() == layer)
    }

    /// Returns the sorted distinct set of approved provider layers.
    #[must_use]
    pub fn layers_covered(&self) -> Vec<ProviderLayer> {
        let mut set = BTreeSet::new();
        for verdict in &self.verdicts {
            set.insert(verdict.layer());
        }
        set.into_iter().collect()
    }
}

/// Enforces authentication compliance across all three provider layers before execution or routing.
#[derive(Debug, Clone, Default)]
pub struct AuthPreflightValidator {
    policy: CompliancePolicy,
}

impl AuthPreflightValidator {
    /// Creates a validator backed by `policy`.
    #[must_use]
    pub const fn new(policy: CompliancePolicy) -> Self {
        Self { policy }
    }

    /// Returns the active [`CompliancePolicy`].
    #[must_use]
    pub const fn policy(&self) -> &CompliancePolicy {
        &self.policy
    }

    /// Validates one [`ComplianceAuthDescriptor`] fail-closed before execution or registration.
    ///
    /// # Errors
    ///
    /// Returns [`ComplianceError`] when the policy, provider name, credential origin,
    /// layer pairing, or non-empty secret check fails.
    #[tracing::instrument(
        skip(self, descriptor),
        fields(
            layer = %descriptor.layer,
            provider = %descriptor.provider_name,
            auth_kind = %descriptor.auth_kind
        )
    )]
    pub fn validate(
        &self,
        descriptor: &ComplianceAuthDescriptor,
    ) -> Result<PreflightVerdict, ComplianceError> {
        self.policy.validate()?;

        let provider_name = descriptor.provider_name.trim();
        if self.policy.require_non_empty_provider_name && provider_name.is_empty() {
            tracing::warn!(
                layer = %descriptor.layer,
                "compliance preflight rejected empty provider name"
            );
            return Err(ComplianceError::InvalidDescriptor {
                provider_name: String::from("<empty>"),
                reason: String::from("provider_name must not be empty"),
            });
        }
        if provider_name.len() > self.policy.max_provider_name_len {
            tracing::warn!(
                layer = %descriptor.layer,
                len = provider_name.len(),
                limit = self.policy.max_provider_name_len,
                "compliance preflight rejected oversized provider name"
            );
            return Err(ComplianceError::InvalidDescriptor {
                provider_name: provider_name
                    .chars()
                    .take(self.policy.max_provider_name_len.min(32))
                    .collect(),
                reason: format!(
                    "provider_name length exceeds configured {} byte limit",
                    self.policy.max_provider_name_len
                ),
            });
        }

        // 1. Forbidden local CLI credential store and OS keychain check (always first).
        if let Some(marker) = self.find_descriptor_forbidden_marker(descriptor) {
            tracing::error!(
                layer = %descriptor.layer,
                provider = provider_name,
                marker = %marker,
                "compliance preflight blocked forbidden local CLI credential store or keychain access"
            );
            return Err(ComplianceError::ForbiddenCredentialOrigin {
                layer: descriptor.layer,
                provider_name: provider_name.to_string(),
                matched_marker: marker,
            });
        }

        // 2. Explicit authentication presence check.
        if descriptor.auth_kind == ComplianceAuthKind::Missing {
            tracing::warn!(
                layer = %descriptor.layer,
                provider = provider_name,
                "compliance preflight rejected missing authentication mode"
            );
            return Err(ComplianceError::MissingAuthentication {
                layer: descriptor.layer,
                provider_name: provider_name.to_string(),
                reason: String::from(
                    "explicit authentication mode is required before execution or router registration",
                ),
            });
        }

        // 3. Layer-to-authentication kind compatibility check.
        if !descriptor.auth_kind.matches_layer(descriptor.layer) {
            tracing::warn!(
                layer = %descriptor.layer,
                provider = provider_name,
                auth_kind = %descriptor.auth_kind,
                "compliance preflight rejected mismatched layer and authentication kind"
            );
            return Err(ComplianceError::LayerAuthMismatch {
                layer: descriptor.layer,
                provider_name: provider_name.to_string(),
                auth_kind: descriptor.auth_kind,
            });
        }

        // 4. Mode-specific policy enforcement.
        match descriptor.auth_kind {
            ComplianceAuthKind::AcpHarnessManagedSubscription => {
                if !self.policy.allow_acp_subscription_harness {
                    tracing::warn!(
                        layer = %descriptor.layer,
                        provider = provider_name,
                        "compliance policy forbids ACP harness-managed subscription mode"
                    );
                    return Err(ComplianceError::DisallowedUnauthenticatedExecution {
                        layer: descriptor.layer,
                        provider_name: provider_name.to_string(),
                        reason: String::from(
                            "policy disallows AcpHarnessManagedSubscription; supply explicit API key",
                        ),
                    });
                }
            }
            ComplianceAuthKind::A2aPublicDiscoveryOnly => {
                let allowed = descriptor.for_discovery_only
                    && descriptor.allow_unauthenticated_discovery
                    && self.policy.allow_a2a_public_discovery;
                if !allowed {
                    tracing::warn!(
                        layer = %descriptor.layer,
                        provider = provider_name,
                        discovery_only = descriptor.for_discovery_only,
                        opt_in = descriptor.allow_unauthenticated_discovery,
                        "compliance preflight rejected unauthenticated A2A mode"
                    );
                    return Err(ComplianceError::DisallowedUnauthenticatedExecution {
                        layer: descriptor.layer,
                        provider_name: provider_name.to_string(),
                        reason: String::from(
                            "A2aAuthMode::None is disallowed for remote task execution and requires explicit public discovery opt-in",
                        ),
                    });
                }
            }
            _ => {}
        }

        // 5. Header / env binding sanity for modes that name a header or variable.
        if let Some(binding) = &descriptor.header_or_env_name {
            let trimmed = binding.trim();
            if trimmed.is_empty()
                || trimmed.contains('\r')
                || trimmed.contains('\n')
                || trimmed.contains('\0')
                || trimmed.contains('=')
                || trimmed.contains(':')
            {
                tracing::warn!(
                    layer = %descriptor.layer,
                    provider = provider_name,
                    "compliance preflight rejected malformed header or environment variable name"
                );
                return Err(ComplianceError::InvalidDescriptor {
                    provider_name: provider_name.to_string(),
                    reason: String::from(
                        "header_or_env_name must be non-empty and free of delimiter characters",
                    ),
                });
            }
        }

        // 6. Secret presence and minimum length check.
        if descriptor.auth_kind.requires_secret()
            && (!descriptor.has_non_empty_secret
                || descriptor.secret_length < self.policy.min_credential_length)
        {
            tracing::warn!(
                layer = %descriptor.layer,
                provider = provider_name,
                auth_kind = %descriptor.auth_kind,
                "compliance preflight rejected empty or too-short credential"
            );
            return Err(ComplianceError::EmptyCredential {
                layer: descriptor.layer,
                provider_name: provider_name.to_string(),
                auth_kind: descriptor.auth_kind,
            });
        }

        tracing::info!(
            layer = %descriptor.layer,
            provider = provider_name,
            auth_kind = %descriptor.auth_kind,
            "compliance preflight approved provider"
        );
        Ok(PreflightVerdict::Approved {
            layer: descriptor.layer,
            provider_name: provider_name.to_string(),
            auth_label: descriptor.auth_kind.label().to_string(),
        })
    }

    /// Validates a slice of provider descriptors fail-closed and produces a [`ComplianceAuditReport`].
    ///
    /// # Errors
    ///
    /// Returns [`ComplianceError`] when the list is empty, exceeds configured limits,
    /// contains duplicate provider names, or fails any individual preflight check.
    #[tracing::instrument(skip(self, descriptors), fields(count = descriptors.len()))]
    pub fn validate_all(
        &self,
        descriptors: &[ComplianceAuthDescriptor],
    ) -> Result<ComplianceAuditReport, ComplianceError> {
        self.policy.validate()?;
        if descriptors.is_empty() {
            return Err(ComplianceError::EmptyRouter {
                reason: String::from("no providers supplied for compliance audit"),
            });
        }
        if descriptors.len() > self.policy.max_registered_providers {
            return Err(ComplianceError::ProviderLimitExceeded {
                count: descriptors.len(),
                max_providers: self.policy.max_registered_providers,
            });
        }

        let mut seen = BTreeSet::new();
        let mut verdicts = Vec::with_capacity(descriptors.len());
        for descriptor in descriptors {
            let verdict = self.validate(descriptor)?;
            let name_key = verdict.provider_name().to_string();
            if !seen.insert(name_key.clone()) {
                tracing::warn!(provider = %name_key, "duplicate provider rejected by compliance audit");
                return Err(ComplianceError::DuplicateProvider {
                    provider_name: name_key,
                });
            }
            verdicts.push(verdict);
        }

        Ok(ComplianceAuditReport {
            verdicts,
            zero_cli_token_extraction_verified: true,
        })
    }

    fn find_descriptor_forbidden_marker(
        &self,
        descriptor: &ComplianceAuthDescriptor,
    ) -> Option<String> {
        if let Some(marker) = &descriptor.detected_forbidden_marker {
            return Some(marker.clone());
        }
        if let Some(marker) = self.policy.find_forbidden_marker(&descriptor.provider_name) {
            return Some(marker.to_string());
        }
        if let Some(origin) = &descriptor.credential_origin {
            if let Some(marker) = self.policy.find_forbidden_marker(origin) {
                return Some(marker.to_string());
            }
        }
        if let Some(binding) = &descriptor.header_or_env_name {
            if let Some(marker) = self.policy.find_forbidden_marker(binding) {
                return Some(marker.to_string());
            }
        }
        None
    }
}

/// Built-in preset selection for [`ProtocolRouterBuilder`] inside `foundation_ai`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProtocolRouterPreset {
    /// Routes exclusively to one or more validated ACP CLI harnesses.
    AcpOnly,
    /// Routes exclusively to one or more validated remote A2A agents.
    A2aOnly,
    /// Routes across both ACP CLI harnesses and remote A2A agents.
    AcpAndA2a,
    /// Accepts any non-empty validated combination of protocol providers.
    Custom,
}

impl ProtocolRouterPreset {
    /// Returns the canonical preset label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::AcpOnly => "acp_only",
            Self::A2aOnly => "a2a_only",
            Self::AcpAndA2a => "acp_and_a2a",
            Self::Custom => "custom",
        }
    }

    /// Returns the provider layers required by this preset.
    #[must_use]
    pub const fn required_layers(self) -> &'static [ProviderLayer] {
        match self {
            Self::AcpOnly => &[ProviderLayer::AcpHarness],
            Self::A2aOnly => &[ProviderLayer::A2aRemoteAgent],
            Self::AcpAndA2a => &[ProviderLayer::AcpHarness, ProviderLayer::A2aRemoteAgent],
            Self::Custom => &[],
        }
    }
}

impl fmt::Display for ProtocolRouterPreset {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

/// Built protocol router bundled with its verified [`ComplianceAuditReport`].
pub struct BuiltProtocolRouter {
    /// Multi-provider router ready for model resolution and streaming.
    pub router: ProviderRouter,
    /// Verified preflight compliance audit report for all registered providers.
    pub audit: ComplianceAuditReport,
    /// Selected protocol router preset.
    pub preset: ProtocolRouterPreset,
    primary_model: Option<ModelId>,
    memory_model: Option<ModelId>,
    fallback_models: Vec<ModelId>,
}

impl BuiltProtocolRouter {
    /// Converts this built protocol router into a [`RouterPreset`] for `AgentSession::builder`.
    #[must_use]
    pub fn into_router_preset(self) -> RouterPreset {
        RouterPreset {
            router: self.router,
            primary_model: self.primary_model,
            memory_model: self.memory_model,
            fallback_models: self.fallback_models,
        }
    }
}

impl From<BuiltProtocolRouter> for ProviderRouter {
    fn from(built: BuiltProtocolRouter) -> Self {
        built.router
    }
}

impl From<BuiltProtocolRouter> for RouterPreset {
    fn from(built: BuiltProtocolRouter) -> Self {
        built.into_router_preset()
    }
}

enum ProtocolEntry {
    Acp(AcpProvider),
    A2a(A2aProvider),
}

/// Fail-closed builder registering validated [`AcpProvider`] and [`A2aProvider`]
/// instances into a [`ProviderRouter`].
pub struct ProtocolRouterBuilder {
    preset: ProtocolRouterPreset,
    policy: CompliancePolicy,
    entries: Vec<ProtocolEntry>,
    rules: Vec<RoutingRule>,
    primary_model: Option<ModelId>,
    memory_model: Option<ModelId>,
    fallback_models: Vec<ModelId>,
}

impl ProtocolRouterBuilder {
    /// Starts a protocol router builder enforcing `preset`.
    #[must_use]
    pub fn new(preset: ProtocolRouterPreset) -> Self {
        Self {
            preset,
            policy: CompliancePolicy::default(),
            entries: Vec::new(),
            rules: Vec::new(),
            primary_model: None,
            memory_model: None,
            fallback_models: Vec::new(),
        }
    }

    /// Starts a builder targeting [`ProtocolRouterPreset::AcpOnly`].
    #[must_use]
    pub fn acp_only() -> Self {
        Self::new(ProtocolRouterPreset::AcpOnly)
    }

    /// Starts a builder targeting [`ProtocolRouterPreset::A2aOnly`].
    #[must_use]
    pub fn a2a_only() -> Self {
        Self::new(ProtocolRouterPreset::A2aOnly)
    }

    /// Starts a builder targeting [`ProtocolRouterPreset::AcpAndA2a`].
    #[must_use]
    pub fn acp_and_a2a() -> Self {
        Self::new(ProtocolRouterPreset::AcpAndA2a)
    }

    /// Overrides the [`CompliancePolicy`] enforced during preflight audit and build.
    #[must_use]
    pub fn with_policy(mut self, policy: CompliancePolicy) -> Self {
        self.policy = policy;
        self
    }

    /// Registers an [`AcpProvider`] subject to mandatory preflight validation.
    #[must_use]
    pub fn with_acp_provider(mut self, provider: AcpProvider) -> Self {
        self.entries.push(ProtocolEntry::Acp(provider));
        self
    }

    /// Registers an [`A2aProvider`] subject to mandatory preflight validation.
    #[must_use]
    pub fn with_a2a_provider(mut self, provider: A2aProvider) -> Self {
        self.entries.push(ProtocolEntry::A2a(provider));
        self
    }

    /// Adds an explicit [`RoutingRule`] override.
    #[must_use]
    pub fn with_rule(mut self, rule: RoutingRule) -> Self {
        self.rules.push(rule);
        self
    }

    /// Sets the optional primary model identifier for [`RouterPreset`] conversion.
    #[must_use]
    pub fn with_primary_model(mut self, model: impl Into<ModelId>) -> Self {
        self.primary_model = Some(model.into());
        self
    }

    /// Sets the optional memory model identifier for [`RouterPreset`] conversion.
    #[must_use]
    pub fn with_memory_model(mut self, model: impl Into<ModelId>) -> Self {
        self.memory_model = Some(model.into());
        self
    }

    /// Adds an optional fallback model identifier for [`RouterPreset`] conversion.
    #[must_use]
    pub fn with_fallback_model(mut self, model: impl Into<ModelId>) -> Self {
        self.fallback_models.push(model.into());
        self
    }

    /// Runs [`AuthPreflightValidator`] over every staged provider and checks preset coverage.
    ///
    /// # Errors
    ///
    /// Returns [`ComplianceError`] when any provider fails compliance validation or when
    /// a required preset layer is absent.
    #[tracing::instrument(skip(self), fields(preset = %self.preset, count = self.entries.len()))]
    pub fn preflight_audit(&self) -> Result<ComplianceAuditReport, ComplianceError> {
        let validator = AuthPreflightValidator::new(self.policy.clone());
        let descriptors: Vec<ComplianceAuthDescriptor> = self
            .entries
            .iter()
            .map(|entry| match entry {
                ProtocolEntry::Acp(provider) => {
                    ComplianceAuthDescriptor::from_acp_config(provider.config(), &self.policy)
                }
                ProtocolEntry::A2a(provider) => {
                    ComplianceAuthDescriptor::from_a2a_provider(provider, &self.policy)
                }
            })
            .collect();

        let report = validator.validate_all(&descriptors)?;
        for required_layer in self.preset.required_layers() {
            if !report.has_layer(*required_layer) {
                tracing::warn!(
                    preset = %self.preset,
                    required_layer = %required_layer,
                    "protocol router preset missing required provider layer"
                );
                return Err(ComplianceError::PresetRequirementUnmet {
                    preset: self.preset.label().to_string(),
                    required_layer: *required_layer,
                });
            }
        }
        Ok(report)
    }

    /// Runs mandatory fail-closed preflight audit and constructs [`BuiltProtocolRouter`].
    ///
    /// # Errors
    ///
    /// Returns [`ComplianceError`] when preflight validation, preset coverage, or
    /// provider initialization fails.
    #[tracing::instrument(skip(self), fields(preset = %self.preset, count = self.entries.len()))]
    pub fn build(self) -> Result<BuiltProtocolRouter, ComplianceError> {
        let audit = self.preflight_audit()?;
        let min_len = self.policy.min_redaction_secret_len;
        let mut router_builder = ProviderRouter::builder();

        for entry in self.entries {
            match entry {
                ProtocolEntry::Acp(provider) => {
                    let name = format!("acp:{}", provider.config().harness.name());
                    let initialized = provider.create(None).map_err(|err| {
                        ComplianceError::ProviderInitialization {
                            provider_name: name,
                            reason: sanitize_compliance_message(&err.to_string(), &[], min_len),
                        }
                    })?;
                    let boxed: Box<dyn RoutableProvider> = Box::new(initialized);
                    router_builder = router_builder.add_provider(boxed);
                }
                ProtocolEntry::A2a(provider) => {
                    let name = a2a_provider_audit_name(&provider);
                    let initialized = provider.create(None).map_err(|err| {
                        ComplianceError::ProviderInitialization {
                            provider_name: name,
                            reason: sanitize_compliance_message(&err.to_string(), &[], min_len),
                        }
                    })?;
                    let boxed: Box<dyn RoutableProvider> = Box::new(initialized);
                    router_builder = router_builder.add_provider(boxed);
                }
            }
        }

        for rule in self.rules {
            router_builder = router_builder.rule(rule);
        }

        let router = router_builder.build();
        tracing::info!(
            preset = %self.preset,
            providers = audit.provider_count(),
            "built compliance-verified protocol router"
        );
        Ok(BuiltProtocolRouter {
            router,
            audit,
            preset: self.preset,
            primary_model: self.primary_model,
            memory_model: self.memory_model,
            fallback_models: self.fallback_models,
        })
    }
}
