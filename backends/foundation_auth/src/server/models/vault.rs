//! Write-only vault and social provider credential models.

use derive_more::{Display, Error};
use serde::{Deserialize, Serialize};

/// Fixed mask returned for every secret value in vault metadata responses.
pub const MASKED_SECRET_VALUE: &str = "••••••••";

/// Default secret category when a write request omits one.
pub const DEFAULT_SECRET_CATEGORY: &str = "general";

/// Isolation boundary for encrypted secrets in the vault table.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum VaultScope {
    /// Platform-wide secrets managed only by the `SuperAdmin`.
    Platform,
    /// Tenant-scoped secrets isolated to one tenant identifier.
    Tenant(String),
}

impl VaultScope {
    /// Return the wire and database scope string.
    #[must_use]
    pub fn as_str(&self) -> String {
        match self {
            Self::Platform => "platform".to_string(),
            Self::Tenant(id) => format!("tenant:{id}"),
        }
    }

    /// Return the tenant identifier when this scope belongs to a tenant.
    #[must_use]
    pub fn tenant_id(&self) -> Option<&str> {
        match self {
            Self::Platform => None,
            Self::Tenant(id) => Some(id.as_str()),
        }
    }

    /// Validate and construct a tenant-scoped vault identifier.
    ///
    /// # Errors
    ///
    /// Returns [`VaultError::InvalidScope`] when `tenant_id` is empty or uses
    /// unsupported characters.
    pub fn tenant(tenant_id: &str) -> Result<Self, VaultError> {
        let trimmed = tenant_id.trim();
        if !is_valid_identifier(trimmed, 128) {
            return Err(VaultError::InvalidScope(format!(
                "invalid tenant vault scope: {tenant_id}"
            )));
        }
        Ok(Self::Tenant(trimmed.to_string()))
    }

    /// Parse `"platform"` or `"tenant:<tenant_id>"` into a [`VaultScope`].
    ///
    /// # Errors
    ///
    /// Returns [`VaultError::InvalidScope`] if the scope string is invalid.
    pub fn parse(raw: &str) -> Result<Self, VaultError> {
        let trimmed = raw.trim();
        if trimmed == "platform" {
            return Ok(Self::Platform);
        }
        if let Some(tid) = trimmed.strip_prefix("tenant:") {
            return Self::tenant(tid);
        }
        Err(VaultError::InvalidScope(format!(
            "invalid vault scope: {raw}"
        )))
    }
}

/// Validate that `value` contains only ASCII `[A-Za-z0-9._-]` within `max_len`.
#[must_use]
pub fn is_valid_identifier(value: &str, max_len: usize) -> bool {
    !value.is_empty()
        && value.len() <= max_len
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

/// Validate a vault secret key name.
///
/// # Errors
///
/// Returns [`VaultError::InvalidKey`] if the key is empty, too long, or uses
/// unsupported characters.
pub fn validate_secret_key(raw: &str) -> Result<String, VaultError> {
    let trimmed = raw.trim();
    if !is_valid_identifier(trimmed, 128) {
        return Err(VaultError::InvalidKey(format!(
            "invalid secret key: {raw}"
        )));
    }
    Ok(trimmed.to_string())
}

/// Validate a vault secret category label.
#[must_use]
pub fn normalize_category(raw: &str) -> String {
    let trimmed = raw.trim();
    if is_valid_identifier(trimmed, 64) {
        trimmed.to_string()
    } else {
        DEFAULT_SECRET_CATEGORY.to_string()
    }
}

/// Non-secret metadata returned by every vault `GET`, `POST`, and `PUT` endpoint.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VaultSecretMetadata {
    /// Scope owning this entry (`"platform"` or `"tenant:<tenant_id>"`).
    pub vault_scope: String,
    /// Secret key identifier inside the scope.
    pub key: String,
    /// Informational category label (for example `"social_provider"` or `"general"`).
    pub category: String,
    /// Fixed mask string (`"••••••••"`). Never contains raw secret material.
    pub masked_value: String,
    /// Monotonic secret version starting at 1.
    pub version: u64,
    /// Status string: `"active"` on initial write or `"rotated"` after update.
    pub status: String,
    /// Last modification timestamp in Unix milliseconds.
    pub updated_at: i64,
}

/// Summary of one vault returned by `GET /api/auth/admin/vaults`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VaultSummary {
    /// Scope string (`"platform"` or `"tenant:<tenant_id>"`).
    pub vault_scope: String,
    /// Tenant identifier for tenant vaults; `None` for the platform vault.
    pub tenant_id: Option<String>,
    /// Number of stored secrets in this vault.
    pub item_count: usize,
    /// Write-only metadata entries for secrets stored in this vault.
    pub secrets: Vec<VaultSecretMetadata>,
}

/// Response returned by `GET /api/auth/admin/vaults` (`SuperAdmin` only).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AllVaultsResponse {
    /// Platform vault followed by all tenant vaults ordered by tenant identifier.
    pub vaults: Vec<VaultSummary>,
}

fn default_category() -> String {
    DEFAULT_SECRET_CATEGORY.to_string()
}

fn default_true() -> bool {
    true
}

/// Request payload for `POST` or `PUT` on a vault collection endpoint.
#[derive(Clone, Deserialize)]
pub struct WriteVaultSecretRequest {
    /// Secret key identifier.
    pub key: String,
    /// Write-only plaintext secret value.
    pub value: String,
    /// Optional informational category label.
    #[serde(default = "default_category")]
    pub category: String,
    /// Optional target scope (validated by handler authorization rules).
    #[serde(default)]
    pub vault_scope: Option<String>,
}

impl core::fmt::Debug for WriteVaultSecretRequest {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("WriteVaultSecretRequest")
            .field("key", &self.key)
            .field("value", &"<redacted>")
            .field("category", &self.category)
            .field("vault_scope", &self.vault_scope)
            .finish()
    }
}

/// Request payload for `PUT` on a keyed vault item endpoint (`/vault/{key}`).
#[derive(Clone, Deserialize)]
pub struct UpdateVaultSecretRequest {
    /// Write-only plaintext secret value.
    pub value: String,
    /// Optional updated category label.
    #[serde(default)]
    pub category: Option<String>,
    /// Optional target scope (validated by handler authorization rules).
    #[serde(default)]
    pub vault_scope: Option<String>,
}

impl core::fmt::Debug for UpdateVaultSecretRequest {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("UpdateVaultSecretRequest")
            .field("value", &"<redacted>")
            .field("category", &self.category)
            .field("vault_scope", &self.vault_scope)
            .finish()
    }
}

/// Request payload for `PUT` on platform or tenant social provider setup endpoints.
#[derive(Clone, Deserialize)]
pub struct UpsertSocialProviderRequest {
    /// Public upstream OAuth 2.0 or `OpenID` Connect (OIDC) client identifier.
    pub client_id: String,
    /// Optional write-only client secret stored exclusively in the matching vault.
    #[serde(default)]
    pub client_secret: Option<String>,
    /// Optional display name override.
    #[serde(default)]
    pub name: Option<String>,
    /// Optional provider type override (`"oidc"` or `"oauth2"`).
    #[serde(default)]
    pub provider_type: Option<String>,
    /// Optional OIDC discovery document URL override.
    #[serde(default)]
    pub discovery_url: Option<String>,
    /// Optional OAuth 2.0 authorization URL override.
    #[serde(default)]
    pub authorization_url: Option<String>,
    /// Optional OAuth 2.0 token URL override.
    #[serde(default)]
    pub token_url: Option<String>,
    /// Optional userinfo URL override.
    #[serde(default)]
    pub userinfo_url: Option<String>,
    /// Optional OAuth scope list override.
    #[serde(default)]
    pub scopes: Option<Vec<String>>,
    /// Whether this provider is enabled for sign-in in the target scope.
    #[serde(default = "default_true")]
    pub enabled: bool,
}

impl core::fmt::Debug for UpsertSocialProviderRequest {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("UpsertSocialProviderRequest")
            .field("client_id", &self.client_id)
            .field("client_secret", &"<redacted>")
            .field("name", &self.name)
            .field("provider_type", &self.provider_type)
            .field("discovery_url", &self.discovery_url)
            .field("authorization_url", &self.authorization_url)
            .field("token_url", &self.token_url)
            .field("userinfo_url", &self.userinfo_url)
            .field("scopes", &self.scopes)
            .field("enabled", &self.enabled)
            .finish()
    }
}

/// Non-secret response returned after updating a platform or tenant social provider.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SocialProviderSetupResponse {
    /// Vault scope holding this provider's credentials.
    pub vault_scope: String,
    /// Tenant identifier for tenant providers; `None` for the platform provider.
    pub tenant_id: Option<String>,
    /// Canonical provider slug (for example `"google"`, `"facebook"`, or `"x"`).
    pub provider: String,
    /// Public upstream client identifier.
    pub client_id: String,
    /// Vault key holding the client identifier.
    pub client_id_key: String,
    /// Vault key holding the write-only client secret.
    pub client_secret_key: String,
    /// Whether a client secret exists in the matching vault.
    pub secret_configured: bool,
    /// Always `"••••••••"` when `secret_configured` is `true`, else empty.
    pub masked_secret: String,
    /// Whether this provider is enabled for sign-in in the target scope.
    pub enabled: bool,
    /// Last modification timestamp in Unix milliseconds.
    pub updated_at: i64,
}

/// Typed errors returned by the write-only vault service.
#[derive(Debug, Display, Error, PartialEq, Eq)]
pub enum VaultError {
    /// Supplied an invalid vault scope string.
    #[display("{_0}")]
    InvalidScope(#[error(not(source))] String),
    /// Supplied an invalid secret key name.
    #[display("{_0}")]
    InvalidKey(#[error(not(source))] String),
    /// Supplied an empty or invalid secret value or request field.
    #[display("{_0}")]
    InvalidValue(#[error(not(source))] String),
    /// Requested vault secret or tenant was not found.
    #[display("{_0}")]
    NotFound(#[error(not(source))] String),
    /// Active vault encryption key is missing or unavailable.
    #[display("vault encryption key is not configured")]
    KeyUnavailable,
    /// Encryption or decryption failed.
    #[display("vault crypto error: {_0}")]
    Crypto(#[error(not(source))] String),
    /// Underlying SQL storage failure.
    #[display("vault storage error: {_0}")]
    Storage(#[error(not(source))] String),
}

impl VaultError {
    /// Map this error to `(http_status, error_code)`.
    #[must_use]
    pub const fn http_status_and_code(&self) -> (u16, &'static str) {
        match self {
            Self::InvalidScope(_) => (400, "invalid_vault_scope"),
            Self::InvalidKey(_) => (400, "invalid_secret_key"),
            Self::InvalidValue(_) => (400, "invalid_secret_value"),
            Self::NotFound(_) => (404, "not_found"),
            Self::KeyUnavailable => (503, "vault_unavailable"),
            Self::Crypto(_) | Self::Storage(_) => (500, "server_error"),
        }
    }
}
