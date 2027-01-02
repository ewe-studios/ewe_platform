//! Isolated write-only secret vault for TenantApp Two.
//!
//! This vault operates in the TenantApp Two security zone and has no shared
//! bindings with Auth Core or other tenant applications. Secrets are sealed
//! with ChaCha20-Poly1305 and a fresh nonce from the injected entropy source.
//! Public responses return metadata and a fixed mask only.

use std::collections::BTreeMap;

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use foundation_compact::crypto::chacha::{open_with, seal_with, ChaChaKey};
use foundation_compact::crypto::{SecureBytes, SecureString};
use foundation_context::Ctx;
use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};

use crate::config::AppConfig;

/// Durable Object namespace binding name for the TenantApp Two app vault.
pub const APP_VAULT_BINDING: &str = "APP_VAULT";

/// Singleton Durable Object instance name for the TenantApp Two app vault.
pub const APP_VAULT_INSTANCE: &str = "tenantapp-two-vault-v1";

/// Display name of the isolated vault shown in the Local Admin interface.
pub const APP_VAULT_DISPLAY_NAME: &str = "versa-finance-vault";

/// Fixed redaction mask returned instead of raw secret values.
pub const MASKED_SECRET_VALUE: &str = "••••••••";

/// Default category assigned when a caller omits the category field.
pub const DEFAULT_SECRET_CATEGORY: &str = "API Key";

/// Default maximum number of secrets stored in the isolated app vault.
pub const DEFAULT_MAX_SECRETS: usize = 256;

/// Default maximum plaintext secret value size in bytes (16 KiB).
pub const DEFAULT_MAX_SECRET_VALUE_BYTES: usize = 16_384;

/// Default maximum secret key name length in ASCII characters.
pub const DEFAULT_MAX_KEY_LEN: usize = 64;

/// Default maximum category label length in bytes.
pub const DEFAULT_MAX_CATEGORY_LEN: usize = 48;

/// SQLite schema statement executed by `TenantAppTwoVault`.
pub const CREATE_APP_VAULT_TABLE_SQL: &str = "\
CREATE TABLE IF NOT EXISTS app_vault_secrets (
    key TEXT PRIMARY KEY,
    category TEXT NOT NULL,
    ciphertext_b64 TEXT NOT NULL,
    updated_at_secs INTEGER NOT NULL,
    status TEXT NOT NULL,
    version INTEGER NOT NULL
);";

/// Capacity and input limits for [`LocalVaultStore`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalVaultLimits {
    /// Maximum number of secret records allowed in the vault.
    pub max_secrets: usize,
    /// Maximum UTF-8 byte length of a single secret value.
    pub max_secret_value_bytes: usize,
    /// Maximum character length of a secret key name.
    pub max_key_len: usize,
    /// Maximum byte length of a category label.
    pub max_category_len: usize,
}

impl Default for LocalVaultLimits {
    fn default() -> Self {
        Self {
            max_secrets: DEFAULT_MAX_SECRETS,
            max_secret_value_bytes: DEFAULT_MAX_SECRET_VALUE_BYTES,
            max_key_len: DEFAULT_MAX_KEY_LEN,
            max_category_len: DEFAULT_MAX_CATEGORY_LEN,
        }
    }
}

/// Lifecycle state reported in vault metadata responses.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum VaultSecretStatus {
    /// Secret was created and has not been rotated yet.
    Active,
    /// Secret was replaced at least once after creation.
    Rotated,
}

impl VaultSecretStatus {
    /// Return the stable database text label.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Rotated => "rotated",
        }
    }

    /// Parse a database text label back into a status variant.
    #[must_use]
    pub fn from_db(raw: &str) -> Self {
        match raw {
            "rotated" => Self::Rotated,
            _ => Self::Active,
        }
    }
}

/// Write-only metadata view returned by `GET`, `POST`, and `DELETE` vault APIs.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct VaultSecretMetadata {
    /// Normalized uppercase secret key name.
    pub key: String,
    /// Secret category label.
    pub category: String,
    /// Always equals [`MASKED_SECRET_VALUE`]; raw values are never returned.
    pub masked_value: String,
    /// Formatted UTC update timestamp (`YYYY-MM-DD HH:MM`).
    pub updated_at: String,
    /// Unix update timestamp in seconds.
    pub updated_at_secs: i64,
    /// Creation or rotation state.
    pub status: VaultSecretStatus,
    /// Monotonic version counter starting at 1.
    pub version: u32,
}

/// Encrypted secret record persisted inside the Durable Object SQLite table.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct VaultSealedRecord {
    /// Normalized uppercase secret key name.
    pub key: String,
    /// Secret category label.
    pub category: String,
    /// Standard base64 encoding of `nonce (12 bytes) || ciphertext || tag (16 bytes)`.
    pub ciphertext_b64: String,
    /// Unix update timestamp in seconds.
    pub updated_at_secs: i64,
    /// Lifecycle state label.
    pub status: String,
    /// Monotonic version counter.
    pub version: u32,
}

impl VaultSealedRecord {
    /// Convert a sealed database row into a redacted public metadata view.
    #[must_use]
    pub fn to_metadata(&self) -> VaultSecretMetadata {
        VaultSecretMetadata {
            key: self.key.clone(),
            category: self.category.clone(),
            masked_value: MASKED_SECRET_VALUE.to_string(),
            updated_at: format_utc_timestamp(self.updated_at_secs),
            updated_at_secs: self.updated_at_secs,
            status: VaultSecretStatus::from_db(&self.status),
            version: self.version,
        }
    }
}

/// Request payload for `POST /api/local-admin/vault`.
#[derive(Debug, Clone, Deserialize)]
pub struct UpsertVaultSecretRequest {
    /// Secret key name (normalized to uppercase ASCII letters, digits, and `_`).
    pub key: String,
    /// Optional category label (defaults to `API Key`).
    #[serde(default)]
    pub category: Option<String>,
    /// Write-only secret value; zeroized on drop and never logged or echoed.
    pub value: String,
}

/// Typed error returned by [`LocalVaultStore`] and validation helpers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LocalVaultError {
    /// Key, category, or secret value violates input validation rules.
    InvalidInput(String),
    /// Requested secret key does not exist.
    NotFound(String),
    /// Vault capacity limit is reached.
    Conflict(String),
    /// Encryption or entropy failure.
    Crypto(String),
}

impl LocalVaultError {
    /// Map this error to an HTTP status code and machine-readable code string.
    #[must_use]
    pub fn status_and_code(&self) -> (u16, &'static str) {
        match self {
            Self::InvalidInput(_) => (400, "invalid_request"),
            Self::NotFound(_) => (404, "not_found"),
            Self::Conflict(_) => (409, "conflict"),
            Self::Crypto(_) => (500, "vault_error"),
        }
    }

    /// Return the human-readable error message without secret values.
    #[must_use]
    pub fn message(&self) -> &str {
        match self {
            Self::InvalidInput(msg)
            | Self::NotFound(msg)
            | Self::Conflict(msg)
            | Self::Crypto(msg) => msg,
        }
    }
}

/// Derive a 256-bit ChaCha20-Poly1305 key scoped to one app and tenant.
#[must_use]
pub fn derive_vault_key(tenant_id: &str, config_key_material: &str) -> ChaChaKey {
    let mut hasher = Sha256::new();
    hasher.update(b"tenantapp-two|isolated-app-vault|v1|");
    hasher.update(tenant_id.as_bytes());
    hasher.update(b"|");
    hasher.update(config_key_material.as_bytes());
    let digest: [u8; 32] = hasher.finalize().into();
    ChaChaKey::from_bytes(digest)
}

/// Build the associated authenticated data (AAD) that binds ciphertext to one slot.
#[must_use]
pub fn vault_aad(tenant_id: &str, key: &str, category: &str) -> Vec<u8> {
    format!("{tenant_id}|{key}|{category}").into_bytes()
}

/// Normalize and validate a secret key name.
pub fn normalize_vault_key(raw: &str, limits: &LocalVaultLimits) -> Result<String, LocalVaultError> {
    let trimmed = raw.trim().to_ascii_uppercase();
    if trimmed.is_empty() || trimmed.len() > limits.max_key_len {
        return Err(LocalVaultError::InvalidInput(format!(
            "secret key must be 1 to {} characters",
            limits.max_key_len
        )));
    }
    let bytes = trimmed.as_bytes();
    if !(bytes[0].is_ascii_uppercase() || bytes[0] == b'_') {
        return Err(LocalVaultError::InvalidInput(
            "secret key must start with an ASCII letter or '_'".to_string(),
        ));
    }
    if !bytes
        .iter()
        .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || *b == b'_')
    {
        return Err(LocalVaultError::InvalidInput(
            "secret key may only contain ASCII letters, digits, and '_'".to_string(),
        ));
    }
    Ok(trimmed)
}

/// Normalize and validate a secret category label.
pub fn validate_category(
    raw: Option<&str>,
    limits: &LocalVaultLimits,
) -> Result<String, LocalVaultError> {
    let category = raw
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(DEFAULT_SECRET_CATEGORY);
    if category.len() > limits.max_category_len {
        return Err(LocalVaultError::InvalidInput(format!(
            "secret category must be at most {} bytes",
            limits.max_category_len
        )));
    }
    if category.chars().any(char::is_control) {
        return Err(LocalVaultError::InvalidInput(
            "secret category must not contain control characters".to_string(),
        ));
    }
    Ok(category.to_string())
}

/// Validate a write-only secret value against configured size limits.
pub fn validate_secret_value(
    raw: String,
    limits: &LocalVaultLimits,
) -> Result<SecureString, LocalVaultError> {
    let secret = SecureString::new(raw);
    if secret.trim().is_empty() {
        return Err(LocalVaultError::InvalidInput(
            "secret value must not be empty".to_string(),
        ));
    }
    if secret.len() > limits.max_secret_value_bytes {
        return Err(LocalVaultError::InvalidInput(format!(
            "secret value exceeds {} bytes",
            limits.max_secret_value_bytes
        )));
    }
    Ok(secret)
}

/// Encrypt a secret value using a fresh 12-byte nonce from `ctx`.
pub fn seal_secret_value(
    vault_key: &ChaChaKey,
    tenant_id: &str,
    key: &str,
    category: &str,
    value: &SecureString,
    ctx: &Ctx,
) -> Result<String, LocalVaultError> {
    let env = ctx
        .require_env()
        .map_err(|err| LocalVaultError::Crypto(format!("host effect bundle missing: {err}")))?;
    let mut nonce = [0u8; 12];
    env.entropy()
        .fill(&mut nonce)
        .map_err(|err| LocalVaultError::Crypto(format!("entropy fill failed: {err}")))?;
    let aad = vault_aad(tenant_id, key, category);
    let sealed = seal_with(vault_key, nonce, &aad, value.as_bytes())
        .map_err(|err| LocalVaultError::Crypto(format!("secret encryption failed: {err}")))?;
    Ok(STANDARD.encode(sealed))
}

/// Decrypt a sealed record for cryptographic verification tests.
pub fn open_secret_value(
    vault_key: &ChaChaKey,
    tenant_id: &str,
    record: &VaultSealedRecord,
) -> Result<SecureBytes, LocalVaultError> {
    let raw = STANDARD
        .decode(&record.ciphertext_b64)
        .map_err(|_| LocalVaultError::Crypto("invalid sealed secret encoding".to_string()))?;
    if raw.len() < 12 {
        return Err(LocalVaultError::Crypto(
            "sealed secret payload is truncated".to_string(),
        ));
    }
    let nonce: [u8; 12] = raw[..12]
        .try_into()
        .map_err(|_| LocalVaultError::Crypto("invalid sealed nonce length".to_string()))?;
    let aad = vault_aad(tenant_id, &record.key, &record.category);
    open_with(vault_key, &nonce, &aad, &raw[12..])
        .map_err(|err| LocalVaultError::Crypto(format!("secret decryption failed: {err}")))
}

/// Pure-Rust in-memory encrypted vault mirroring the Durable Object SQLite store.
#[derive(Debug, Clone)]
pub struct LocalVaultStore {
    tenant_id: String,
    limits: LocalVaultLimits,
    key: ChaChaKey,
    records: BTreeMap<String, VaultSealedRecord>,
}

impl LocalVaultStore {
    /// Construct an empty vault store from [`AppConfig`].
    #[must_use]
    pub fn from_config(config: &AppConfig) -> Self {
        let material = config
            .vault_key
            .as_deref()
            .unwrap_or(config.state_secret.as_str());
        Self {
            tenant_id: config.tenant_id.clone(),
            limits: config.vault_limits.clone(),
            key: derive_vault_key(&config.tenant_id, material),
            records: BTreeMap::new(),
        }
    }

    /// Return metadata for all stored secrets without exposing values.
    #[must_use]
    pub fn list_metadata(&self) -> Vec<VaultSecretMetadata> {
        self.records
            .values()
            .map(VaultSealedRecord::to_metadata)
            .collect()
    }

    /// Add or rotate a secret and return redacted metadata only.
    pub fn upsert_secret(
        &mut self,
        req: UpsertVaultSecretRequest,
        ctx: &Ctx,
    ) -> Result<VaultSecretMetadata, LocalVaultError> {
        let key = normalize_vault_key(&req.key, &self.limits)?;
        let category = validate_category(req.category.as_deref(), &self.limits)?;
        let secret = validate_secret_value(req.value, &self.limits)?;

        if !self.records.contains_key(&key) && self.records.len() >= self.limits.max_secrets {
            return Err(LocalVaultError::Conflict(format!(
                "app vault secret limit reached ({})",
                self.limits.max_secrets
            )));
        }

        let ciphertext_b64 =
            seal_secret_value(&self.key, &self.tenant_id, &key, &category, &secret, ctx)?;
        let now_secs = foundation_compact::time::unix_seconds(ctx.clock().wall_now());
        let (status, version) = match self.records.get(&key) {
            Some(existing) => (
                VaultSecretStatus::Rotated,
                existing.version.saturating_add(1),
            ),
            None => (VaultSecretStatus::Active, 1),
        };
        let record = VaultSealedRecord {
            key: key.clone(),
            category,
            ciphertext_b64,
            updated_at_secs: now_secs,
            status: status.as_str().to_string(),
            version,
        };
        let metadata = record.to_metadata();
        self.records.insert(key, record);
        Ok(metadata)
    }

    /// Delete a secret by key name and return its last redacted metadata.
    pub fn delete_secret(&mut self, raw_key: &str) -> Result<VaultSecretMetadata, LocalVaultError> {
        let key = normalize_vault_key(raw_key, &self.limits)?;
        let removed = self
            .records
            .remove(&key)
            .ok_or_else(|| LocalVaultError::NotFound(format!("secret '{key}' not found")))?;
        Ok(removed.to_metadata())
    }

    /// Fetch a sealed record for cryptographic tests only.
    #[must_use]
    pub fn sealed_record(&self, key: &str) -> Option<&VaultSealedRecord> {
        self.records.get(key)
    }

    /// Return the derived encryption key for cryptographic tests only.
    #[must_use]
    pub fn vault_key(&self) -> &ChaChaKey {
        &self.key
    }
}

/// Format a Unix timestamp in seconds as `YYYY-MM-DD HH:MM` in UTC.
///
/// Uses Howard Hinnant's civil-from-days algorithm with no external crates.
#[must_use]
pub fn format_utc_timestamp(unix_secs: i64) -> String {
    let secs = unix_secs.max(0);
    let days = secs.div_euclid(86_400);
    let secs_of_day = secs.rem_euclid(86_400);
    let hour = secs_of_day / 3_600;
    let minute = (secs_of_day % 3_600) / 60;

    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };

    format!("{year:04}-{m:02}-{d:02} {hour:02}:{minute:02}")
}
