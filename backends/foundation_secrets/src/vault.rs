//! Isolated named encrypted secret vaults over portable Structured Query
//! Language (SQL) or memory storage.
//!
//! Each named vault owns its own dedicated SQL table
//! (`secret_vault_<safe_name>`) and its own Key Encryption Key (KEK) sealer
//! set. Every secret is encrypted with Authenticated Encryption with
//! Associated Data (AEAD) bound to
//! `foundation_secrets:v2:{vault}:{scope}:{name}:{version}`.
//!
//! Copying ciphertext across vaults, scopes, or names always fails AEAD
//! verification. Optional secret tags are informational metadata only and do
//! not replace separate environment vaults.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

use foundation_compact::time::unix_millis;
use foundation_context::Ctx;
use foundation_db::{DataValue, QueryStore, SqlRow};
use futures_util::StreamExt as _;
use serde::{Deserialize, Serialize};
use subtle::ConstantTimeEq as _;
use tracing::instrument;
use zeroize::Zeroizing;

use crate::audit_stream::{new_audit_event, SecretAuditStream};
use crate::error::SecretsError;
use crate::migration::{MigrationState, MigrationStatus};
use crate::sealing::{KeySealer, SealedBlob};

/// Portable SQL schema for the vault registry, key migrations, scoped tokens,
/// and append-only audit stream.
///
/// Individual secret tables are provisioned per named vault with
/// [`create_vault_table_sql`]. Runs cleanly on SQLite, Turso, PostgreSQL, and
/// Cloudflare D1.
pub const CREATE_SECRETS_TABLES_SQL: &str = r"
CREATE TABLE IF NOT EXISTS secret_vaults (
    name TEXT PRIMARY KEY,
    table_name TEXT NOT NULL UNIQUE,
    environment TEXT,
    active_kek_id TEXT NOT NULL,
    created_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS vault_migrations (
    vault_name TEXT NOT NULL,
    migration_id TEXT NOT NULL,
    from_kek_id TEXT NOT NULL,
    to_kek_id TEXT NOT NULL,
    cursor_after TEXT,
    migrated_count INTEGER NOT NULL,
    status TEXT NOT NULL,
    updated_at_ms INTEGER NOT NULL,
    PRIMARY KEY (vault_name, migration_id)
);

CREATE TABLE IF NOT EXISTS secret_tokens (
    token_id TEXT PRIMARY KEY,
    vault_name TEXT NOT NULL,
    token_hash TEXT NOT NULL UNIQUE,
    subject TEXT NOT NULL,
    access_mode TEXT NOT NULL,
    revoked INTEGER NOT NULL DEFAULT 0,
    revoked_reason TEXT,
    created_at_ms INTEGER NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_secret_tokens_vault
    ON secret_tokens (vault_name);

CREATE TABLE IF NOT EXISTS secret_token_scopes (
    token_id TEXT NOT NULL,
    scope TEXT NOT NULL,
    PRIMARY KEY (token_id, scope)
);

CREATE INDEX IF NOT EXISTS idx_secret_token_scopes_scope
    ON secret_token_scopes (scope);

CREATE TABLE IF NOT EXISTS secret_audit_stream (
    seq INTEGER PRIMARY KEY,
    event_id TEXT NOT NULL,
    timestamp_ms INTEGER NOT NULL,
    vault_name TEXT NOT NULL,
    actor TEXT NOT NULL,
    action TEXT NOT NULL,
    scope TEXT NOT NULL,
    name TEXT,
    outcome TEXT NOT NULL,
    detail TEXT
);

CREATE INDEX IF NOT EXISTS idx_secret_audit_stream_vault_seq
    ON secret_audit_stream (vault_name, seq);
";

/// Maximum byte length allowed for a validated [`VaultName`].
const MAX_VAULT_NAME_LEN: usize = 63;

/// Configuration for vault identifier and informational tag limits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VaultConfig {
    /// Maximum length in bytes of a scope or secret name.
    ///
    /// Defaults to 128 bytes, matching typical secret-manager key limits.
    pub max_identifier_len: usize,
    /// Maximum length in bytes of one informational secret tag.
    ///
    /// Defaults to 64 bytes, matching standard cloud resource label limits.
    pub max_tag_len: usize,
    /// Maximum number of informational tags attached to one secret.
    ///
    /// Defaults to 32 tags per secret entry.
    pub max_tags_per_secret: usize,
}

impl Default for VaultConfig {
    fn default() -> Self {
        Self {
            max_identifier_len: 128,
            max_tag_len: 64,
            max_tags_per_secret: 32,
        }
    }
}

impl VaultConfig {
    /// Override the maximum allowed identifier byte length.
    #[must_use]
    pub fn with_max_identifier_len(mut self, max_len: usize) -> Self {
        self.max_identifier_len = max_len;
        self
    }

    /// Override the maximum allowed byte length of one secret tag.
    #[must_use]
    pub fn with_max_tag_len(mut self, max_len: usize) -> Self {
        self.max_tag_len = max_len;
        self
    }

    /// Override the maximum number of tags allowed on one secret.
    #[must_use]
    pub fn with_max_tags_per_secret(mut self, max_count: usize) -> Self {
        self.max_tags_per_secret = max_count;
        self
    }
}

fn validate_identifier(value: &str, label: &str, max_len: usize) -> Result<(), SecretsError> {
    if value.is_empty() || value.len() > max_len {
        return Err(SecretsError::InvalidIdentifier(format!(
            "{label} must be 1..={max_len} bytes"
        )));
    }
    if !value
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
    {
        return Err(SecretsError::InvalidIdentifier(format!(
            "{label} {value:?} contains unsupported characters"
        )));
    }
    Ok(())
}

fn validate_tags(tags: &BTreeSet<String>, config: &VaultConfig) -> Result<(), SecretsError> {
    if tags.len() > config.max_tags_per_secret {
        return Err(SecretsError::InvalidIdentifier(format!(
            "secret tags count {} exceeds maximum {}",
            tags.len(),
            config.max_tags_per_secret
        )));
    }
    for tag in tags {
        if tag.is_empty() || tag.len() > config.max_tag_len {
            return Err(SecretsError::InvalidIdentifier(format!(
                "secret tag must be 1..={} bytes",
                config.max_tag_len
            )));
        }
        if !tag
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-' | b':'))
        {
            return Err(SecretsError::InvalidIdentifier(format!(
                "secret tag {tag:?} contains unsupported characters"
            )));
        }
    }
    Ok(())
}

/// Strictly validated named vault identifier.
///
/// A valid name has 1 to 63 bytes, starts with a lowercase ASCII letter
/// `[a-z]`, and uses only `[a-z0-9_-]` for remaining bytes.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct VaultName(String);

impl VaultName {
    /// Validate and construct a named vault identifier.
    ///
    /// # Errors
    /// Returns [`SecretsError::InvalidVaultName`] when `name` is empty, exceeds
    /// 63 bytes, does not start with `[a-z]`, or uses bytes outside `[a-z0-9_-]`.
    pub fn new(name: &str) -> Result<Self, SecretsError> {
        let bytes = name.as_bytes();
        if bytes.is_empty() || bytes.len() > MAX_VAULT_NAME_LEN {
            return Err(SecretsError::InvalidVaultName(format!(
                "vault name must be 1..={MAX_VAULT_NAME_LEN} bytes"
            )));
        }
        if !bytes[0].is_ascii_lowercase() {
            return Err(SecretsError::InvalidVaultName(format!(
                "vault name {name:?} must start with a lowercase ASCII letter [a-z]"
            )));
        }
        if !bytes[1..]
            .iter()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(*b, b'_' | b'-'))
        {
            return Err(SecretsError::InvalidVaultName(format!(
                "vault name {name:?} may contain only [a-z0-9_-]"
            )));
        }
        Ok(Self(name.to_string()))
    }

    /// Borrow the vault name string slice.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Return the dedicated SQL table name for this vault.
    ///
    /// The returned identifier has only lowercase ASCII letters, digits, and
    /// underscores, so SQL injection is impossible.
    #[must_use]
    pub fn sql_table_name(&self) -> String {
        format!("secret_vault_{}", self.0.replace('-', "_"))
    }
}

impl TryFrom<String> for VaultName {
    type Error = SecretsError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::new(&value)
    }
}

impl From<VaultName> for String {
    fn from(value: VaultName) -> Self {
        value.0
    }
}

impl core::fmt::Display for VaultName {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.0)
    }
}

impl AsRef<str> for VaultName {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

/// Build Data Definition Language (DDL) SQL to provision the isolated table and
/// scope index for `vault`.
#[must_use]
pub fn create_vault_table_sql(vault: &VaultName) -> String {
    let table = vault.sql_table_name();
    format!(
        "CREATE TABLE IF NOT EXISTS {table} (\n\
            scope TEXT NOT NULL,\n\
            name TEXT NOT NULL,\n\
            version INTEGER NOT NULL,\n\
            kek_id TEXT NOT NULL,\n\
            tags_json TEXT NOT NULL DEFAULT '[]',\n\
            sealed_blob BLOB NOT NULL,\n\
            created_at INTEGER NOT NULL,\n\
            updated_at INTEGER NOT NULL,\n\
            PRIMARY KEY (scope, name)\n\
        );\n\
        CREATE INDEX IF NOT EXISTS idx_{table}_scope ON {table} (scope);"
    )
}

/// Registry metadata for one isolated named vault.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VaultRecord {
    /// Validated vault name.
    pub name: VaultName,
    /// Optional environment name locked to this vault (for example `"prod"`).
    pub environment: Option<String>,
    /// Identifier of the active KEK protecting this vault.
    pub active_kek_id: String,
    /// Creation timestamp in Unix milliseconds.
    pub created_at: i64,
}

impl VaultRecord {
    /// Verify that `requested_env` satisfies this vault's environment lock.
    ///
    /// Unlocked vaults (`environment == None`) accept any environment name.
    /// Locked vaults reject any missing or different environment with
    /// [`SecretsError::EnvironmentMismatch`].
    ///
    /// # Errors
    /// Returns [`SecretsError::EnvironmentMismatch`] when the vault is locked
    /// to a different environment.
    pub fn check_environment_lock(&self, requested_env: &str) -> Result<(), SecretsError> {
        let Some(ref locked_env) = self.environment else {
            return Ok(());
        };
        let requested = requested_env.trim();
        if requested != locked_env.trim() {
            return Err(SecretsError::EnvironmentMismatch {
                vault: self.name.as_str().to_string(),
                locked_env: locked_env.clone(),
                requested_env: requested.to_string(),
            });
        }
        Ok(())
    }
}

/// Validated secret scope identifier, such as `shared`, `dev`, or `prod`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct SecretScope(String);

impl SecretScope {
    /// Validate and construct a secret scope using [`VaultConfig::default`].
    ///
    /// # Errors
    /// Returns [`SecretsError::InvalidIdentifier`] when `scope` is empty,
    /// exceeds the default length cap, or uses characters outside
    /// `[A-Za-z0-9._-]`.
    pub fn new(scope: &str) -> Result<Self, SecretsError> {
        Self::with_config(scope, &VaultConfig::default())
    }

    /// Validate and construct a secret scope under `config`.
    ///
    /// # Errors
    /// Returns [`SecretsError::InvalidIdentifier`] when validation fails.
    pub fn with_config(scope: &str, config: &VaultConfig) -> Result<Self, SecretsError> {
        validate_identifier(scope, "secret scope", config.max_identifier_len)?;
        Ok(Self(scope.to_string()))
    }

    /// Borrow the scope string slice.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl core::fmt::Display for SecretScope {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.0)
    }
}

impl AsRef<str> for SecretScope {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

/// Validated secret entry name within a [`SecretScope`].
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct SecretName(String);

impl SecretName {
    /// Validate and construct a secret name using [`VaultConfig::default`].
    ///
    /// # Errors
    /// Returns [`SecretsError::InvalidIdentifier`] when `name` is empty,
    /// exceeds the default length cap, or uses characters outside
    /// `[A-Za-z0-9._-]`.
    pub fn new(name: &str) -> Result<Self, SecretsError> {
        Self::with_config(name, &VaultConfig::default())
    }

    /// Validate and construct a secret name under `config`.
    ///
    /// # Errors
    /// Returns [`SecretsError::InvalidIdentifier`] when validation fails.
    pub fn with_config(name: &str, config: &VaultConfig) -> Result<Self, SecretsError> {
        validate_identifier(name, "secret name", config.max_identifier_len)?;
        Ok(Self(name.to_string()))
    }

    /// Borrow the secret name string slice.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl core::fmt::Display for SecretName {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.0)
    }
}

impl AsRef<str> for SecretName {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

/// Secret value wrapped in [`Zeroizing`] with redacted debug formatting.
#[derive(Clone)]
pub struct SecretValue(Zeroizing<String>);

impl SecretValue {
    /// Wrap a plaintext secret string so its heap buffer zeroes on drop.
    #[must_use]
    pub fn new(value: impl Into<String>) -> Self {
        Self(Zeroizing::new(value.into()))
    }

    /// Borrow the plaintext secret value.
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }

    /// Unwrap the underlying [`Zeroizing<String>`].
    #[must_use]
    pub fn into_zeroizing(self) -> Zeroizing<String> {
        self.0
    }
}

impl core::fmt::Debug for SecretValue {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("<redacted>")
    }
}

impl PartialEq for SecretValue {
    fn eq(&self, other: &Self) -> bool {
        self.0.as_bytes().ct_eq(other.0.as_bytes()).into()
    }
}

impl Eq for SecretValue {}

/// Non-secret metadata for one current-value vault entry.
///
/// Optional `tags` hold organizational labels only. Tags never replace separate
/// named vaults for environment isolation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SecretEntryMeta {
    /// Vault that owns this secret.
    pub vault: VaultName,
    /// Scope that owns this secret.
    pub scope: SecretScope,
    /// Name of this secret within the scope.
    pub name: SecretName,
    /// Monotonic entry version starting at 1 and incrementing on each update.
    pub version: u64,
    /// Identifier of the KEK protecting the current blob.
    pub kek_id: String,
    /// Optional informational tags for organization and filtering only.
    #[serde(default)]
    pub tags: BTreeSet<String>,
    /// Creation time in Unix milliseconds.
    pub created_at: i64,
    /// Last modification time in Unix milliseconds.
    pub updated_at: i64,
}

/// Stored current-value secret combining metadata and encrypted ciphertext.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SealedSecretRecord {
    /// Entry metadata.
    pub meta: SecretEntryMeta,
    /// Authenticated encrypted secret payload.
    pub blob: SealedBlob,
}

/// Build the Associated Data (AAD) bound to a vault secret row.
///
/// The format is `foundation_secrets:v2:{vault}:{scope}:{name}:{version}`.
#[must_use]
pub fn secret_aad(
    vault: &VaultName,
    scope: &SecretScope,
    name: &SecretName,
    version: u64,
) -> Vec<u8> {
    format!("foundation_secrets:v2:{vault}:{scope}:{name}:{version}").into_bytes()
}

/// Composite cursor key used to page through vault rows deterministically.
#[must_use]
pub fn record_cursor_key(scope: &SecretScope, name: &SecretName) -> String {
    format!("{}/{}", scope.as_str(), name.as_str())
}

/// Persistence interface for named vaults, sealed secrets, and migration checkpoints.
#[async_trait::async_trait]
pub trait SecretVaultStore: Send + Sync + 'static {
    /// Register a named vault and provision its dedicated isolated storage table.
    ///
    /// # Errors
    /// Returns [`SecretsError::VaultAlreadyExists`] when the vault name or SQL
    /// table name already exists, or [`SecretsError::Storage`] on storage failure.
    async fn create_vault(&self, record: &VaultRecord) -> Result<(), SecretsError>;

    /// Look up a registered vault by name.
    async fn get_vault(&self, vault: &VaultName) -> Result<Option<VaultRecord>, SecretsError>;

    /// List all registered vaults ordered by vault name.
    async fn list_vaults(&self) -> Result<Vec<VaultRecord>, SecretsError>;

    /// Update the recorded active KEK identifier for a registered vault.
    async fn update_vault_active_kek(
        &self,
        vault: &VaultName,
        active_kek_id: &str,
    ) -> Result<(), SecretsError>;

    /// Insert or replace the current-value record for `(scope, name)` in `vault`.
    async fn put_record(
        &self,
        vault: &VaultName,
        record: &SealedSecretRecord,
    ) -> Result<(), SecretsError>;

    /// Load the sealed record for `(scope, name)` in `vault`, or `None` when absent.
    async fn get_record(
        &self,
        vault: &VaultName,
        scope: &SecretScope,
        name: &SecretName,
    ) -> Result<Option<SealedSecretRecord>, SecretsError>;

    /// Delete the record for `(scope, name)` in `vault` and return `true` if one existed.
    async fn delete_record(
        &self,
        vault: &VaultName,
        scope: &SecretScope,
        name: &SecretName,
    ) -> Result<bool, SecretsError>;

    /// Delete every secret in `scope` inside `vault` and return the deleted count.
    async fn delete_scope(
        &self,
        vault: &VaultName,
        scope: &SecretScope,
    ) -> Result<u64, SecretsError>;

    /// List metadata for every secret stored under `scope` inside `vault`.
    async fn list_records_in_scope(
        &self,
        vault: &VaultName,
        scope: &SecretScope,
    ) -> Result<Vec<SecretEntryMeta>, SecretsError>;

    /// List up to `limit` sealed records in `vault` ordered lexicographically by
    /// `"{scope}/{name}"` strictly after `after_key`.
    async fn list_sealed_batch(
        &self,
        vault: &VaultName,
        after_key: Option<&str>,
        limit: usize,
    ) -> Result<Vec<SealedSecretRecord>, SecretsError>;

    /// Load the persisted migration state for `(vault, migration_id)`, if present.
    async fn get_migration_state(
        &self,
        vault: &VaultName,
        migration_id: &str,
    ) -> Result<Option<MigrationState>, SecretsError>;

    /// Insert or update the persisted migration checkpoint.
    async fn save_migration_state(&self, state: &MigrationState) -> Result<(), SecretsError>;
}

/// In-memory [`SecretVaultStore`] isolating each named vault in its own map.
#[derive(Debug, Default)]
pub struct MemorySecretVaultStore {
    vaults: Mutex<BTreeMap<VaultName, VaultRecord>>,
    tables: Mutex<BTreeMap<String, BTreeMap<String, SealedSecretRecord>>>,
    migrations: Mutex<BTreeMap<(VaultName, String), MigrationState>>,
}

impl MemorySecretVaultStore {
    /// Create an empty in-memory multi-vault store.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    fn require_vault_exists(&self, vault: &VaultName) -> Result<String, SecretsError> {
        let guard = self
            .vaults
            .lock()
            .map_err(|e| SecretsError::Storage(format!("vault registry lock poisoned: {e}")))?;
        if !guard.contains_key(vault) {
            return Err(SecretsError::VaultNotFound(vault.as_str().to_string()));
        }
        Ok(vault.sql_table_name())
    }
}

#[async_trait::async_trait]
impl SecretVaultStore for MemorySecretVaultStore {
    async fn create_vault(&self, record: &VaultRecord) -> Result<(), SecretsError> {
        let table_name = record.name.sql_table_name();
        let mut vaults = self
            .vaults
            .lock()
            .map_err(|e| SecretsError::Storage(format!("vault registry lock poisoned: {e}")))?;
        if vaults.contains_key(&record.name)
            || vaults
                .keys()
                .any(|existing| existing.sql_table_name() == table_name)
        {
            return Err(SecretsError::VaultAlreadyExists(
                record.name.as_str().to_string(),
            ));
        }
        let mut tables = self
            .tables
            .lock()
            .map_err(|e| SecretsError::Storage(format!("vault tables lock poisoned: {e}")))?;
        vaults.insert(record.name.clone(), record.clone());
        tables.entry(table_name).or_default();
        Ok(())
    }

    async fn get_vault(&self, vault: &VaultName) -> Result<Option<VaultRecord>, SecretsError> {
        let guard = self
            .vaults
            .lock()
            .map_err(|e| SecretsError::Storage(format!("vault registry lock poisoned: {e}")))?;
        Ok(guard.get(vault).cloned())
    }

    async fn list_vaults(&self) -> Result<Vec<VaultRecord>, SecretsError> {
        let guard = self
            .vaults
            .lock()
            .map_err(|e| SecretsError::Storage(format!("vault registry lock poisoned: {e}")))?;
        Ok(guard.values().cloned().collect())
    }

    async fn update_vault_active_kek(
        &self,
        vault: &VaultName,
        active_kek_id: &str,
    ) -> Result<(), SecretsError> {
        let mut guard = self
            .vaults
            .lock()
            .map_err(|e| SecretsError::Storage(format!("vault registry lock poisoned: {e}")))?;
        let Some(record) = guard.get_mut(vault) else {
            return Err(SecretsError::VaultNotFound(vault.as_str().to_string()));
        };
        record.active_kek_id = active_kek_id.to_string();
        Ok(())
    }

    async fn put_record(
        &self,
        vault: &VaultName,
        record: &SealedSecretRecord,
    ) -> Result<(), SecretsError> {
        let table_name = self.require_vault_exists(vault)?;
        let key = record_cursor_key(&record.meta.scope, &record.meta.name);
        let mut tables = self
            .tables
            .lock()
            .map_err(|e| SecretsError::Storage(format!("vault tables lock poisoned: {e}")))?;
        tables
            .entry(table_name)
            .or_default()
            .insert(key, record.clone());
        Ok(())
    }

    async fn get_record(
        &self,
        vault: &VaultName,
        scope: &SecretScope,
        name: &SecretName,
    ) -> Result<Option<SealedSecretRecord>, SecretsError> {
        let table_name = self.require_vault_exists(vault)?;
        let key = record_cursor_key(scope, name);
        let tables = self
            .tables
            .lock()
            .map_err(|e| SecretsError::Storage(format!("vault tables lock poisoned: {e}")))?;
        Ok(tables
            .get(&table_name)
            .and_then(|entries| entries.get(&key))
            .cloned())
    }

    async fn delete_record(
        &self,
        vault: &VaultName,
        scope: &SecretScope,
        name: &SecretName,
    ) -> Result<bool, SecretsError> {
        let table_name = self.require_vault_exists(vault)?;
        let key = record_cursor_key(scope, name);
        let mut tables = self
            .tables
            .lock()
            .map_err(|e| SecretsError::Storage(format!("vault tables lock poisoned: {e}")))?;
        Ok(tables
            .get_mut(&table_name)
            .is_some_and(|entries| entries.remove(&key).is_some()))
    }

    async fn delete_scope(
        &self,
        vault: &VaultName,
        scope: &SecretScope,
    ) -> Result<u64, SecretsError> {
        let table_name = self.require_vault_exists(vault)?;
        let mut tables = self
            .tables
            .lock()
            .map_err(|e| SecretsError::Storage(format!("vault tables lock poisoned: {e}")))?;
        let Some(entries) = tables.get_mut(&table_name) else {
            return Ok(0);
        };
        let before = entries.len();
        entries.retain(|_, record| &record.meta.scope != scope);
        Ok(u64::try_from(before.saturating_sub(entries.len())).unwrap_or(u64::MAX))
    }

    async fn list_records_in_scope(
        &self,
        vault: &VaultName,
        scope: &SecretScope,
    ) -> Result<Vec<SecretEntryMeta>, SecretsError> {
        let table_name = self.require_vault_exists(vault)?;
        let tables = self
            .tables
            .lock()
            .map_err(|e| SecretsError::Storage(format!("vault tables lock poisoned: {e}")))?;
        Ok(tables.get(&table_name).map_or_default(|entries| {
            entries
                .values()
                .filter(|record| &record.meta.scope == scope)
                .map(|record| record.meta.clone())
                .collect()
        }))
    }

    async fn list_sealed_batch(
        &self,
        vault: &VaultName,
        after_key: Option<&str>,
        limit: usize,
    ) -> Result<Vec<SealedSecretRecord>, SecretsError> {
        let table_name = self.require_vault_exists(vault)?;
        let tables = self
            .tables
            .lock()
            .map_err(|e| SecretsError::Storage(format!("vault tables lock poisoned: {e}")))?;
        Ok(tables.get(&table_name).map_or_default(|entries| {
            entries
                .iter()
                .filter(|(key, _)| after_key.is_none_or(|cursor| key.as_str() > cursor))
                .take(limit)
                .map(|(_, record)| record.clone())
                .collect()
        }))
    }

    async fn get_migration_state(
        &self,
        vault: &VaultName,
        migration_id: &str,
    ) -> Result<Option<MigrationState>, SecretsError> {
        let guard = self
            .migrations
            .lock()
            .map_err(|e| SecretsError::Storage(format!("migration lock poisoned: {e}")))?;
        Ok(guard
            .get(&(vault.clone(), migration_id.to_string()))
            .cloned())
    }

    async fn save_migration_state(&self, state: &MigrationState) -> Result<(), SecretsError> {
        let mut guard = self
            .migrations
            .lock()
            .map_err(|e| SecretsError::Storage(format!("migration lock poisoned: {e}")))?;
        guard.insert(
            (state.vault.clone(), state.migration_id.clone()),
            state.clone(),
        );
        Ok(())
    }
}

/// SQL-backed [`SecretVaultStore`] over any [`QueryStore`] backend.
pub struct SqlSecretVaultStore<QS: QueryStore + ?Sized + 'static> {
    store: Arc<QS>,
}

impl<QS: QueryStore + ?Sized + 'static> std::fmt::Debug for SqlSecretVaultStore<QS> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SqlSecretVaultStore")
            .finish_non_exhaustive()
    }
}

impl<QS: QueryStore + ?Sized + 'static> SqlSecretVaultStore<QS> {
    /// Create a SQL vault store backed by `store`.
    #[must_use]
    pub fn new(store: Arc<QS>) -> Self {
        Self { store }
    }

    /// Create shared registry, migration, token, and audit tables if missing.
    ///
    /// # Errors
    /// Returns [`SecretsError::Storage`] when DDL execution fails.
    pub async fn init_schema(&self) -> Result<(), SecretsError> {
        self.store
            .execute_batch(CREATE_SECRETS_TABLES_SQL)
            .await
            .map_err(|e| SecretsError::Storage(format!("initializing secrets schema: {e}")))
    }

    fn rewrite(&self, sql: &str) -> String {
        self.store.dialect().rewrite_placeholders(sql)
    }

    async fn require_vault_table(&self, vault: &VaultName) -> Result<String, SecretsError> {
        let Some(_) = self.get_vault(vault).await? else {
            return Err(SecretsError::VaultNotFound(vault.as_str().to_string()));
        };
        Ok(vault.sql_table_name())
    }
}

fn parse_vault_row(row: &SqlRow) -> Result<VaultRecord, SecretsError> {
    let name_raw: String = row
        .get_by_name("name")
        .map_err(|e| SecretsError::Storage(format!("vault name column: {e}")))?;
    let environment: Option<String> = row
        .get_by_name("environment")
        .map_err(|e| SecretsError::Storage(format!("vault environment column: {e}")))?;
    let active_kek_id: String = row
        .get_by_name("active_kek_id")
        .map_err(|e| SecretsError::Storage(format!("vault active_kek_id column: {e}")))?;
    let created_at: i64 = row
        .get_by_name("created_at")
        .map_err(|e| SecretsError::Storage(format!("vault created_at column: {e}")))?;
    Ok(VaultRecord {
        name: VaultName::new(&name_raw)?,
        environment,
        active_kek_id,
        created_at,
    })
}

fn parse_meta_row(vault: &VaultName, row: &SqlRow) -> Result<SecretEntryMeta, SecretsError> {
    let scope_raw: String = row
        .get_by_name("scope")
        .map_err(|e| SecretsError::Storage(format!("secret scope column: {e}")))?;
    let name_raw: String = row
        .get_by_name("name")
        .map_err(|e| SecretsError::Storage(format!("secret name column: {e}")))?;
    let version_raw: i64 = row
        .get_by_name("version")
        .map_err(|e| SecretsError::Storage(format!("secret version column: {e}")))?;
    let version = u64::try_from(version_raw)
        .map_err(|_| SecretsError::Storage(format!("negative version {version_raw}")))?;
    let kek_id: String = row
        .get_by_name("kek_id")
        .map_err(|e| SecretsError::Storage(format!("secret kek_id column: {e}")))?;
    let tags_json: String = row
        .get_by_name("tags_json")
        .map_err(|e| SecretsError::Storage(format!("secret tags_json column: {e}")))?;
    let tags: BTreeSet<String> = serde_json::from_str(&tags_json)
        .map_err(|e| SecretsError::Serialization(format!("decoding secret tags: {e}")))?;
    let created_at: i64 = row
        .get_by_name("created_at")
        .map_err(|e| SecretsError::Storage(format!("secret created_at column: {e}")))?;
    let updated_at: i64 = row
        .get_by_name("updated_at")
        .map_err(|e| SecretsError::Storage(format!("secret updated_at column: {e}")))?;
    Ok(SecretEntryMeta {
        vault: vault.clone(),
        scope: SecretScope::new(&scope_raw)?,
        name: SecretName::new(&name_raw)?,
        version,
        kek_id,
        tags,
        created_at,
        updated_at,
    })
}

fn parse_sealed_row(vault: &VaultName, row: &SqlRow) -> Result<SealedSecretRecord, SecretsError> {
    let meta = parse_meta_row(vault, row)?;
    let sealed_blob: Vec<u8> = row
        .get_by_name("sealed_blob")
        .map_err(|e| SecretsError::Storage(format!("secret sealed_blob column: {e}")))?;
    let blob: SealedBlob = serde_json::from_slice(&sealed_blob)
        .map_err(|e| SecretsError::Serialization(format!("decoding sealed blob: {e}")))?;
    Ok(SealedSecretRecord { meta, blob })
}

fn parse_migration_row(row: &SqlRow) -> Result<MigrationState, SecretsError> {
    let vault_raw: String = row
        .get_by_name("vault_name")
        .map_err(|e| SecretsError::Storage(format!("vault_name column: {e}")))?;
    let migration_id: String = row
        .get_by_name("migration_id")
        .map_err(|e| SecretsError::Storage(format!("migration_id column: {e}")))?;
    let from_kek_id: String = row
        .get_by_name("from_kek_id")
        .map_err(|e| SecretsError::Storage(format!("from_kek_id column: {e}")))?;
    let to_kek_id: String = row
        .get_by_name("to_kek_id")
        .map_err(|e| SecretsError::Storage(format!("to_kek_id column: {e}")))?;
    let cursor_after: Option<String> = row
        .get_by_name("cursor_after")
        .map_err(|e| SecretsError::Storage(format!("cursor_after column: {e}")))?;
    let migrated_raw: i64 = row
        .get_by_name("migrated_count")
        .map_err(|e| SecretsError::Storage(format!("migrated_count column: {e}")))?;
    let migrated_count = u64::try_from(migrated_raw)
        .map_err(|_| SecretsError::Storage(format!("negative migrated_count {migrated_raw}")))?;
    let status_raw: String = row
        .get_by_name("status")
        .map_err(|e| SecretsError::Storage(format!("status column: {e}")))?;
    let status = match status_raw.as_str() {
        "in_progress" => MigrationStatus::InProgress,
        "completed" => MigrationStatus::Completed,
        other => {
            return Err(SecretsError::Storage(format!(
                "unknown migration status {other:?}"
            )));
        }
    };
    let updated_at: i64 = row
        .get_by_name("updated_at_ms")
        .map_err(|e| SecretsError::Storage(format!("updated_at_ms column: {e}")))?;
    Ok(MigrationState {
        vault: VaultName::new(&vault_raw)?,
        migration_id,
        from_kek_id,
        to_kek_id,
        cursor_after,
        migrated_count,
        status,
        updated_at,
    })
}

#[async_trait::async_trait]
impl<QS: QueryStore + ?Sized + 'static> SecretVaultStore for SqlSecretVaultStore<QS> {
    #[instrument(skip(self, record), fields(vault = %record.name))]
    async fn create_vault(&self, record: &VaultRecord) -> Result<(), SecretsError> {
        let table_name = record.name.sql_table_name();
        let check_sql =
            self.rewrite("SELECT name FROM secret_vaults WHERE name = ? OR table_name = ? LIMIT 1");
        let existing = {
            let mut stream = self
                .store
                .query(
                    &check_sql,
                    &[
                        DataValue::Text(record.name.as_str().to_string()),
                        DataValue::Text(table_name.clone()),
                    ],
                )
                .await
                .map_err(|e| SecretsError::Storage(format!("checking existing vault: {e}")))?;
            stream.next().await
        };
        if let Some(row_res) = existing {
            row_res.map_err(|e| SecretsError::Storage(format!("reading existing vault: {e}")))?;
            return Err(SecretsError::VaultAlreadyExists(
                record.name.as_str().to_string(),
            ));
        }

        let ddl = create_vault_table_sql(&record.name);
        self.store
            .execute_batch(&ddl)
            .await
            .map_err(|e| SecretsError::Storage(format!("provisioning vault table: {e}")))?;

        let insert_sql = self.rewrite(
            "INSERT INTO secret_vaults (name, table_name, environment, active_kek_id, created_at) \
             VALUES (?, ?, ?, ?, ?)",
        );
        self.store
            .execute(
                &insert_sql,
                &[
                    DataValue::Text(record.name.as_str().to_string()),
                    DataValue::Text(table_name),
                    record
                        .environment
                        .as_ref()
                        .map_or(DataValue::Null, |env| DataValue::Text(env.clone())),
                    DataValue::Text(record.active_kek_id.clone()),
                    DataValue::Integer(record.created_at),
                ],
            )
            .await
            .map_err(|e| SecretsError::Storage(format!("registering vault: {e}")))?;
        Ok(())
    }

    async fn get_vault(&self, vault: &VaultName) -> Result<Option<VaultRecord>, SecretsError> {
        let sql = self.rewrite(
            "SELECT name, environment, active_kek_id, created_at \
             FROM secret_vaults WHERE name = ?",
        );
        let mut stream = self
            .store
            .query(&sql, &[DataValue::Text(vault.as_str().to_string())])
            .await
            .map_err(|e| SecretsError::Storage(format!("reading vault record: {e}")))?;
        match stream.next().await {
            Some(Ok(row)) => Ok(Some(parse_vault_row(&row)?)),
            Some(Err(e)) => Err(SecretsError::Storage(format!("reading vault row: {e}"))),
            None => Ok(None),
        }
    }

    async fn list_vaults(&self) -> Result<Vec<VaultRecord>, SecretsError> {
        let sql = "SELECT name, environment, active_kek_id, created_at \
                   FROM secret_vaults ORDER BY name ASC";
        let rows = self
            .store
            .query(sql, &[])
            .await
            .map_err(|e| SecretsError::Storage(format!("listing vaults: {e}")))?
            .collect_all()
            .await
            .map_err(|e| SecretsError::Storage(format!("collecting vaults: {e}")))?;
        rows.iter().map(parse_vault_row).collect()
    }

    async fn update_vault_active_kek(
        &self,
        vault: &VaultName,
        active_kek_id: &str,
    ) -> Result<(), SecretsError> {
        let sql = self.rewrite("UPDATE secret_vaults SET active_kek_id = ? WHERE name = ?");
        let updated = self
            .store
            .execute(
                &sql,
                &[
                    DataValue::Text(active_kek_id.to_string()),
                    DataValue::Text(vault.as_str().to_string()),
                ],
            )
            .await
            .map_err(|e| SecretsError::Storage(format!("updating vault active KEK: {e}")))?;
        if updated == 0 {
            return Err(SecretsError::VaultNotFound(vault.as_str().to_string()));
        }
        Ok(())
    }

    async fn put_record(
        &self,
        vault: &VaultName,
        record: &SealedSecretRecord,
    ) -> Result<(), SecretsError> {
        let table = self.require_vault_table(vault).await?;
        let sealed_blob = serde_json::to_vec(&record.blob)
            .map_err(|e| SecretsError::Serialization(format!("encoding sealed blob: {e}")))?;
        let tags_json = serde_json::to_string(&record.meta.tags)
            .map_err(|e| SecretsError::Serialization(format!("encoding secret tags: {e}")))?;
        let version = i64::try_from(record.meta.version)
            .map_err(|_| SecretsError::Storage("secret version overflow".to_string()))?;
        let raw_sql = format!(
            "INSERT INTO {table} \
             (scope, name, version, kek_id, tags_json, sealed_blob, created_at, updated_at) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?) \
             ON CONFLICT (scope, name) DO UPDATE SET \
               version = excluded.version, \
               kek_id = excluded.kek_id, \
               tags_json = excluded.tags_json, \
               sealed_blob = excluded.sealed_blob, \
               updated_at = excluded.updated_at"
        );
        let sql = self.rewrite(&raw_sql);
        self.store
            .execute(
                &sql,
                &[
                    DataValue::Text(record.meta.scope.as_str().to_string()),
                    DataValue::Text(record.meta.name.as_str().to_string()),
                    DataValue::Integer(version),
                    DataValue::Text(record.meta.kek_id.clone()),
                    DataValue::Text(tags_json),
                    DataValue::Blob(sealed_blob),
                    DataValue::Integer(record.meta.created_at),
                    DataValue::Integer(record.meta.updated_at),
                ],
            )
            .await
            .map_err(|e| SecretsError::Storage(format!("writing secret entry: {e}")))?;
        Ok(())
    }

    async fn get_record(
        &self,
        vault: &VaultName,
        scope: &SecretScope,
        name: &SecretName,
    ) -> Result<Option<SealedSecretRecord>, SecretsError> {
        let table = self.require_vault_table(vault).await?;
        let raw_sql = format!(
            "SELECT scope, name, version, kek_id, tags_json, sealed_blob, created_at, updated_at \
             FROM {table} \
             WHERE scope = ? AND name = ?"
        );
        let sql = self.rewrite(&raw_sql);
        let mut stream = self
            .store
            .query(
                &sql,
                &[
                    DataValue::Text(scope.as_str().to_string()),
                    DataValue::Text(name.as_str().to_string()),
                ],
            )
            .await
            .map_err(|e| SecretsError::Storage(format!("reading secret entry: {e}")))?;
        match stream.next().await {
            Some(Ok(row)) => Ok(Some(parse_sealed_row(vault, &row)?)),
            Some(Err(e)) => Err(SecretsError::Storage(format!("reading secret row: {e}"))),
            None => Ok(None),
        }
    }

    async fn delete_record(
        &self,
        vault: &VaultName,
        scope: &SecretScope,
        name: &SecretName,
    ) -> Result<bool, SecretsError> {
        let table = self.require_vault_table(vault).await?;
        let sql = self.rewrite(&format!("DELETE FROM {table} WHERE scope = ? AND name = ?"));
        let deleted = self
            .store
            .execute(
                &sql,
                &[
                    DataValue::Text(scope.as_str().to_string()),
                    DataValue::Text(name.as_str().to_string()),
                ],
            )
            .await
            .map_err(|e| SecretsError::Storage(format!("deleting secret entry: {e}")))?;
        Ok(deleted > 0)
    }

    async fn delete_scope(
        &self,
        vault: &VaultName,
        scope: &SecretScope,
    ) -> Result<u64, SecretsError> {
        let table = self.require_vault_table(vault).await?;
        let sql = self.rewrite(&format!("DELETE FROM {table} WHERE scope = ?"));
        self.store
            .execute(&sql, &[DataValue::Text(scope.as_str().to_string())])
            .await
            .map_err(|e| SecretsError::Storage(format!("deleting secret scope: {e}")))
    }

    async fn list_records_in_scope(
        &self,
        vault: &VaultName,
        scope: &SecretScope,
    ) -> Result<Vec<SecretEntryMeta>, SecretsError> {
        let table = self.require_vault_table(vault).await?;
        let raw_sql = format!(
            "SELECT scope, name, version, kek_id, tags_json, created_at, updated_at \
             FROM {table} \
             WHERE scope = ? \
             ORDER BY name ASC"
        );
        let sql = self.rewrite(&raw_sql);
        let rows = self
            .store
            .query(&sql, &[DataValue::Text(scope.as_str().to_string())])
            .await
            .map_err(|e| SecretsError::Storage(format!("listing secret metadata: {e}")))?
            .collect_all()
            .await
            .map_err(|e| SecretsError::Storage(format!("collecting secret metadata: {e}")))?;
        rows.iter().map(|row| parse_meta_row(vault, row)).collect()
    }

    async fn list_sealed_batch(
        &self,
        vault: &VaultName,
        after_key: Option<&str>,
        limit: usize,
    ) -> Result<Vec<SealedSecretRecord>, SecretsError> {
        let table = self.require_vault_table(vault).await?;
        let limit_i64 = i64::try_from(limit).unwrap_or(i64::MAX);
        let (raw_sql, params) = if let Some(cursor) = after_key {
            let (after_scope, after_name) = cursor.split_once('/').unwrap_or((cursor, ""));
            (
                format!(
                    "SELECT scope, name, version, kek_id, tags_json, sealed_blob, created_at, updated_at \
                     FROM {table} \
                     WHERE (scope > ?) OR (scope = ? AND name > ?) \
                     ORDER BY scope ASC, name ASC \
                     LIMIT ?"
                ),
                vec![
                    DataValue::Text(after_scope.to_string()),
                    DataValue::Text(after_scope.to_string()),
                    DataValue::Text(after_name.to_string()),
                    DataValue::Integer(limit_i64),
                ],
            )
        } else {
            (
                format!(
                    "SELECT scope, name, version, kek_id, tags_json, sealed_blob, created_at, updated_at \
                     FROM {table} \
                     ORDER BY scope ASC, name ASC \
                     LIMIT ?"
                ),
                vec![DataValue::Integer(limit_i64)],
            )
        };
        let sql = self.rewrite(&raw_sql);
        let rows = self
            .store
            .query(&sql, &params)
            .await
            .map_err(|e| SecretsError::Storage(format!("listing migration batch: {e}")))?
            .collect_all()
            .await
            .map_err(|e| SecretsError::Storage(format!("collecting migration batch: {e}")))?;
        rows.iter()
            .map(|row| parse_sealed_row(vault, row))
            .collect()
    }

    async fn get_migration_state(
        &self,
        vault: &VaultName,
        migration_id: &str,
    ) -> Result<Option<MigrationState>, SecretsError> {
        let sql = self.rewrite(
            "SELECT vault_name, migration_id, from_kek_id, to_kek_id, cursor_after, migrated_count, status, updated_at_ms \
             FROM vault_migrations \
             WHERE vault_name = ? AND migration_id = ?",
        );
        let mut stream = self
            .store
            .query(
                &sql,
                &[
                    DataValue::Text(vault.as_str().to_string()),
                    DataValue::Text(migration_id.to_string()),
                ],
            )
            .await
            .map_err(|e| SecretsError::Storage(format!("reading migration state: {e}")))?;
        match stream.next().await {
            Some(Ok(row)) => Ok(Some(parse_migration_row(&row)?)),
            Some(Err(e)) => Err(SecretsError::Storage(format!("reading migration row: {e}"))),
            None => Ok(None),
        }
    }

    async fn save_migration_state(&self, state: &MigrationState) -> Result<(), SecretsError> {
        let migrated_count = i64::try_from(state.migrated_count)
            .map_err(|_| SecretsError::Storage("migrated_count overflow".to_string()))?;
        let status = match state.status {
            MigrationStatus::InProgress => "in_progress",
            MigrationStatus::Completed => "completed",
        };
        let sql = self.rewrite(
            "INSERT INTO vault_migrations \
             (vault_name, migration_id, from_kek_id, to_kek_id, cursor_after, migrated_count, status, updated_at_ms) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?) \
             ON CONFLICT (vault_name, migration_id) DO UPDATE SET \
               from_kek_id = excluded.from_kek_id, \
               to_kek_id = excluded.to_kek_id, \
               cursor_after = excluded.cursor_after, \
               migrated_count = excluded.migrated_count, \
               status = excluded.status, \
               updated_at_ms = excluded.updated_at_ms",
        );
        self.store
            .execute(
                &sql,
                &[
                    DataValue::Text(state.vault.as_str().to_string()),
                    DataValue::Text(state.migration_id.clone()),
                    DataValue::Text(state.from_kek_id.clone()),
                    DataValue::Text(state.to_kek_id.clone()),
                    state
                        .cursor_after
                        .as_ref()
                        .map_or(DataValue::Null, |c| DataValue::Text(c.clone())),
                    DataValue::Integer(migrated_count),
                    DataValue::Text(status.to_string()),
                    DataValue::Integer(state.updated_at),
                ],
            )
            .await
            .map_err(|e| SecretsError::Storage(format!("saving migration state: {e}")))?;
        Ok(())
    }
}

/// Active and previous KEK sealers registered for one isolated vault.
#[derive(Clone)]
pub struct VaultSealerSet {
    /// Active sealer used for all new writes and rotation targets.
    pub active: Arc<dyn KeySealer>,
    /// Previous sealers retained only for opening old blobs during rotation.
    pub previous: Vec<Arc<dyn KeySealer>>,
}

impl std::fmt::Debug for VaultSealerSet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("VaultSealerSet")
            .field("active_kek_id", &self.active.kek_id())
            .field("previous_sealers", &self.previous.len())
            .finish()
    }
}

/// Multi-vault coordinator mapping each named vault to its own KEK sealer set
/// and dedicated SQL table.
pub struct SecretVaultManager<S: SecretVaultStore, A: SecretAuditStream> {
    store: Arc<S>,
    audit: Arc<A>,
    sealers: Mutex<BTreeMap<VaultName, VaultSealerSet>>,
    config: VaultConfig,
    ctx: Ctx,
}

impl<S: SecretVaultStore, A: SecretAuditStream> std::fmt::Debug for SecretVaultManager<S, A> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let count = self.sealers.lock().map_or(0, |guard| guard.len());
        f.debug_struct("SecretVaultManager")
            .field("registered_sealer_vaults", &count)
            .field("config", &self.config)
            .finish_non_exhaustive()
    }
}

impl<S: SecretVaultStore, A: SecretAuditStream> SecretVaultManager<S, A> {
    /// Create a new multi-vault manager over `store`, `audit`, and `ctx`.
    #[must_use]
    pub fn new(store: Arc<S>, audit: Arc<A>, ctx: Ctx) -> Self {
        Self {
            store,
            audit,
            sealers: Mutex::new(BTreeMap::new()),
            config: VaultConfig::default(),
            ctx,
        }
    }

    /// Override identifier and tag validation limits for vaults opened by this manager.
    #[must_use]
    pub fn with_config(mut self, config: VaultConfig) -> Self {
        self.config = config;
        self
    }

    /// Borrow the underlying vault store.
    #[must_use]
    pub fn store(&self) -> &Arc<S> {
        &self.store
    }

    /// Borrow the underlying append-only audit stream.
    #[must_use]
    pub fn audit(&self) -> &Arc<A> {
        &self.audit
    }

    /// Register the active and previous KEK sealers for `vault`.
    ///
    /// # Errors
    /// Returns [`SecretsError::Storage`] when the internal registry lock is poisoned.
    pub fn register_vault_sealer(
        &self,
        vault: VaultName,
        active_sealer: Arc<dyn KeySealer>,
        previous_sealers: Vec<Arc<dyn KeySealer>>,
    ) -> Result<(), SecretsError> {
        let mut guard = self
            .sealers
            .lock()
            .map_err(|e| SecretsError::Storage(format!("sealer registry lock poisoned: {e}")))?;
        guard.insert(
            vault,
            VaultSealerSet {
                active: active_sealer,
                previous: previous_sealers,
            },
        );
        Ok(())
    }

    /// Provision a new isolated named vault and its dedicated SQL table.
    ///
    /// # Errors
    /// Returns [`SecretsError::InvalidRequest`] when `active_kek_id` is empty
    /// or conflicts with a registered sealer, [`SecretsError::VaultAlreadyExists`]
    /// on duplicate names, or storage and audit errors.
    #[instrument(skip(self), fields(actor, vault = %name, ?environment))]
    pub async fn create_vault(
        &self,
        actor: &str,
        name: VaultName,
        environment: Option<String>,
        active_kek_id: Option<String>,
    ) -> Result<VaultRecord, SecretsError> {
        let normalized_env = environment
            .map(|e| e.trim().to_string())
            .filter(|e| !e.is_empty());
        let registered_sealer = {
            let guard = self.sealers.lock().map_err(|e| {
                SecretsError::Storage(format!("sealer registry lock poisoned: {e}"))
            })?;
            guard.get(&name).cloned()
        };

        let resolved_kek_id = match (active_kek_id, registered_sealer) {
            (Some(requested), Some(sealer_set)) => {
                let trimmed = requested.trim();
                if trimmed.is_empty() {
                    return Err(SecretsError::InvalidRequest(
                        "active_kek_id must not be empty".to_string(),
                    ));
                }
                if !sealer_set.active.accepts_kek_id(trimmed) {
                    return Err(SecretsError::InvalidRequest(format!(
                        "active_kek_id {trimmed:?} does not match configured sealer {} for vault {name}",
                        sealer_set.active.kek_id()
                    )));
                }
                trimmed.to_string()
            }
            (None, Some(sealer_set)) => sealer_set.active.kek_id().to_string(),
            (Some(requested), None) => {
                let trimmed = requested.trim();
                if trimmed.is_empty() {
                    return Err(SecretsError::InvalidRequest(
                        "active_kek_id must not be empty".to_string(),
                    ));
                }
                trimmed.to_string()
            }
            (None, None) => {
                return Err(SecretsError::InvalidRequest(format!(
                    "active_kek_id is required when no sealer is registered for vault {name}"
                )));
            }
        };

        let record = VaultRecord {
            name: name.clone(),
            environment: normalized_env,
            active_kek_id: resolved_kek_id,
            created_at: unix_millis(self.ctx.clock().wall_now()),
        };
        self.store.create_vault(&record).await?;

        let detail = format!(
            "table={} env={} active_kek_id={}",
            record.name.sql_table_name(),
            record.environment.as_deref().unwrap_or("none"),
            record.active_kek_id
        );
        let event = new_audit_event(
            &self.ctx,
            record.name.as_str(),
            actor,
            "vault.create",
            "*",
            None,
            "ok",
            Some(detail),
        );
        self.audit.append(event).await?;
        Ok(record)
    }

    /// Look up the registry metadata for `vault`.
    ///
    /// # Errors
    /// Returns [`SecretsError::Storage`] on storage failure.
    pub async fn get_vault_record(
        &self,
        vault: &VaultName,
    ) -> Result<Option<VaultRecord>, SecretsError> {
        self.store.get_vault(vault).await
    }

    /// List all registered named vaults.
    ///
    /// # Errors
    /// Returns [`SecretsError::Storage`] on storage failure.
    pub async fn list_vaults(&self) -> Result<Vec<VaultRecord>, SecretsError> {
        self.store.list_vaults().await
    }

    /// Open a [`SecretVault`] handle for `vault` bound to its registered KEK sealers.
    ///
    /// # Errors
    /// Returns [`SecretsError::VaultNotFound`] when the vault is not provisioned
    /// or [`SecretsError::Seal`] when no sealer is registered for `vault`.
    #[instrument(skip(self), fields(vault = %vault))]
    pub async fn open_vault(&self, vault: &VaultName) -> Result<SecretVault<S, A>, SecretsError> {
        let Some(record) = self.store.get_vault(vault).await? else {
            return Err(SecretsError::VaultNotFound(vault.as_str().to_string()));
        };
        let sealer_set = {
            let guard = self.sealers.lock().map_err(|e| {
                SecretsError::Storage(format!("sealer registry lock poisoned: {e}"))
            })?;
            guard.get(vault).cloned().ok_or_else(|| {
                SecretsError::Seal(format!("no KEK sealer registered for vault {vault}"))
            })?
        };
        let mut handle = SecretVault::new(
            record.name,
            Arc::clone(&self.store),
            sealer_set.active,
            Arc::clone(&self.audit),
            self.ctx.clone(),
        )
        .with_previous_sealers(sealer_set.previous)
        .with_config(self.config);
        if let Some(env) = record.environment {
            handle = handle.with_environment(env);
        }
        Ok(handle)
    }
}

/// Current-value encrypted secret vault bound to one isolated [`VaultName`].
pub struct SecretVault<S: SecretVaultStore, A: SecretAuditStream> {
    name: VaultName,
    environment: Option<String>,
    store: Arc<S>,
    sealer: Arc<dyn KeySealer>,
    previous_sealers: Vec<Arc<dyn KeySealer>>,
    audit: Arc<A>,
    config: VaultConfig,
    ctx: Ctx,
}

impl<S: SecretVaultStore, A: SecretAuditStream> std::fmt::Debug for SecretVault<S, A> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecretVault")
            .field("name", &self.name)
            .field("environment", &self.environment)
            .field("active_kek_id", &self.sealer.kek_id())
            .field("previous_sealers", &self.previous_sealers.len())
            .finish_non_exhaustive()
    }
}

impl<S: SecretVaultStore, A: SecretAuditStream> SecretVault<S, A> {
    /// Create a named vault handle using `store`, `sealer`, `audit`, and `ctx`.
    #[must_use]
    pub fn new(
        name: VaultName,
        store: Arc<S>,
        sealer: Arc<dyn KeySealer>,
        audit: Arc<A>,
        ctx: Ctx,
    ) -> Self {
        Self {
            name,
            environment: None,
            store,
            sealer,
            previous_sealers: Vec::new(),
            audit,
            config: VaultConfig::default(),
            ctx,
        }
    }

    /// Lock this vault handle to one environment name.
    #[must_use]
    pub fn with_environment(mut self, environment: impl Into<String>) -> Self {
        let trimmed = environment.into().trim().to_string();
        self.environment = (!trimmed.is_empty()).then_some(trimmed);
        self
    }

    /// Register older sealers that still open blobs during a KEK rotation.
    #[must_use]
    pub fn with_previous_sealers(mut self, previous: Vec<Arc<dyn KeySealer>>) -> Self {
        self.previous_sealers = previous;
        self
    }

    /// Override identifier and tag limits for this vault handle.
    #[must_use]
    pub fn with_config(mut self, config: VaultConfig) -> Self {
        self.config = config;
        self
    }

    /// Borrow the validated name of this vault.
    #[must_use]
    pub fn name(&self) -> &VaultName {
        &self.name
    }

    /// Borrow the optional environment lock configured on this handle.
    #[must_use]
    pub fn environment(&self) -> Option<&str> {
        self.environment.as_deref()
    }

    /// Borrow the underlying vault store.
    #[must_use]
    pub fn store(&self) -> &Arc<S> {
        &self.store
    }

    /// Borrow the underlying append-only audit stream.
    #[must_use]
    pub fn audit(&self) -> &Arc<A> {
        &self.audit
    }

    /// Borrow the active key sealer.
    #[must_use]
    pub fn sealer(&self) -> &Arc<dyn KeySealer> {
        &self.sealer
    }

    /// Borrow previous key sealers registered for KEK rotation.
    #[must_use]
    pub fn previous_sealers(&self) -> &[Arc<dyn KeySealer>] {
        &self.previous_sealers
    }

    /// Register this vault and provision its SQL table if not already created.
    ///
    /// # Errors
    /// Returns storage errors when registration or table provisioning fails.
    #[instrument(skip(self), fields(vault = %self.name))]
    pub async fn ensure_registered(&self) -> Result<VaultRecord, SecretsError> {
        if let Some(existing) = self.store.get_vault(&self.name).await? {
            return Ok(existing);
        }
        let record = VaultRecord {
            name: self.name.clone(),
            environment: self.environment.clone(),
            active_kek_id: self.sealer.kek_id().to_string(),
            created_at: unix_millis(self.ctx.clock().wall_now()),
        };
        self.store.create_vault(&record).await?;
        Ok(record)
    }

    /// Verify that `requested_env` satisfies the vault's persisted or configured
    /// environment lock.
    ///
    /// # Errors
    /// Returns [`SecretsError::EnvironmentMismatch`] when the vault is locked
    /// to a different environment, or [`SecretsError::VaultNotFound`] when the
    /// vault does not exist in storage.
    #[instrument(skip(self), fields(vault = %self.name, requested_env))]
    pub async fn check_environment_lock(&self, requested_env: &str) -> Result<(), SecretsError> {
        if let Some(record) = self.store.get_vault(&self.name).await? {
            record.check_environment_lock(requested_env)?;
        } else if let Some(ref locked_env) = self.environment {
            let requested = requested_env.trim();
            if requested != locked_env.trim() {
                return Err(SecretsError::EnvironmentMismatch {
                    vault: self.name.as_str().to_string(),
                    locked_env: locked_env.clone(),
                    requested_env: requested.to_string(),
                });
            }
        }
        Ok(())
    }

    fn resolve_opener(&self, kek_id: &str) -> Result<&Arc<dyn KeySealer>, SecretsError> {
        if self.sealer.accepts_kek_id(kek_id) {
            return Ok(&self.sealer);
        }
        self.previous_sealers
            .iter()
            .find(|sealer| sealer.accepts_kek_id(kek_id))
            .ok_or_else(|| SecretsError::Seal(format!("no sealer registered for KEK {kek_id}")))
    }

    /// Encrypt and store the current value for `(scope, name)` without tags.
    ///
    /// # Errors
    /// Returns sealing, storage, or audit errors.
    #[instrument(skip(self, value), fields(vault = %self.name, actor, scope = %scope, name = %name))]
    pub async fn put_secret(
        &self,
        actor: &str,
        scope: &SecretScope,
        name: &SecretName,
        value: &SecretValue,
    ) -> Result<SecretEntryMeta, SecretsError> {
        self.put_secret_with_tags(actor, scope, name, value, BTreeSet::new())
            .await
    }

    /// Encrypt and store the current value for `(scope, name)` with optional
    /// informational `tags`, incrementing `version`.
    ///
    /// Tags are organizational metadata only and do not replace separate
    /// environment vaults.
    ///
    /// # Errors
    /// Returns validation, sealing, storage, or audit errors.
    #[instrument(skip(self, value, tags), fields(vault = %self.name, actor, scope = %scope, name = %name))]
    pub async fn put_secret_with_tags(
        &self,
        actor: &str,
        scope: &SecretScope,
        name: &SecretName,
        value: &SecretValue,
        tags: BTreeSet<String>,
    ) -> Result<SecretEntryMeta, SecretsError> {
        validate_tags(&tags, &self.config)?;
        let now_ms = unix_millis(self.ctx.clock().wall_now());
        let existing = self.store.get_record(&self.name, scope, name).await?;
        let (version, created_at) = match existing {
            Some(record) => (
                record.meta.version.saturating_add(1),
                record.meta.created_at,
            ),
            None => (1, now_ms),
        };
        let aad = secret_aad(&self.name, scope, name, version);
        let blob = self
            .sealer
            .seal(&aad, value.expose().as_bytes())
            .await
            .map_err(|e| SecretsError::Seal(e.to_string()))?;
        let meta = SecretEntryMeta {
            vault: self.name.clone(),
            scope: scope.clone(),
            name: name.clone(),
            version,
            kek_id: blob.kek_id.clone(),
            tags,
            created_at,
            updated_at: now_ms,
        };
        let record = SealedSecretRecord {
            meta: meta.clone(),
            blob,
        };
        self.store.put_record(&self.name, &record).await?;
        let event = new_audit_event(
            &self.ctx,
            self.name.as_str(),
            actor,
            "secret.put",
            scope.as_str(),
            Some(name.as_str().to_string()),
            "ok",
            Some(format!("version={version}")),
        );
        self.audit.append(event).await?;
        Ok(meta)
    }

    /// Load, verify AAD, and decrypt the current value for `(scope, name)`.
    ///
    /// # Errors
    /// Returns [`SecretsError::NotFound`] when absent, [`SecretsError::Seal`]
    /// when AAD verification or decryption fails, or storage and audit errors.
    #[instrument(skip(self), fields(vault = %self.name, actor, scope = %scope, name = %name))]
    pub async fn get_secret(
        &self,
        actor: &str,
        scope: &SecretScope,
        name: &SecretName,
    ) -> Result<SecretValue, SecretsError> {
        let Some(record) = self.store.get_record(&self.name, scope, name).await? else {
            let event = new_audit_event(
                &self.ctx,
                self.name.as_str(),
                actor,
                "secret.get",
                scope.as_str(),
                Some(name.as_str().to_string()),
                "not_found",
                None,
            );
            self.audit.append(event).await?;
            return Err(SecretsError::NotFound {
                vault: self.name.as_str().to_string(),
                scope: scope.as_str().to_string(),
                name: name.as_str().to_string(),
            });
        };

        // Bind AAD to vault, scope, name, and version so swapped rows always fail.
        if record.meta.vault != self.name
            || record.meta.scope != *scope
            || record.meta.name != *name
        {
            let event = new_audit_event(
                &self.ctx,
                self.name.as_str(),
                actor,
                "secret.get",
                scope.as_str(),
                Some(name.as_str().to_string()),
                "denied_tampered",
                Some("record metadata mismatch".to_string()),
            );
            self.audit.append(event).await?;
            return Err(SecretsError::Seal(
                "stored record vault, scope, or name does not match request".to_string(),
            ));
        }

        let aad = secret_aad(&self.name, scope, name, record.meta.version);
        let sealer = self.resolve_opener(&record.blob.kek_id)?;
        let decrypted = match sealer.open(&aad, &record.blob).await {
            Ok(bytes) => bytes,
            Err(err) => {
                let event = new_audit_event(
                    &self.ctx,
                    self.name.as_str(),
                    actor,
                    "secret.get",
                    scope.as_str(),
                    Some(name.as_str().to_string()),
                    "denied_tampered",
                    Some("associated data or ciphertext authentication failed".to_string()),
                );
                self.audit.append(event).await?;
                return Err(SecretsError::Seal(err.to_string()));
            }
        };
        let plaintext = String::from_utf8(decrypted.to_vec())
            .map_err(|_| SecretsError::Seal("decrypted secret is not valid UTF-8".to_string()))?;
        let event = new_audit_event(
            &self.ctx,
            self.name.as_str(),
            actor,
            "secret.get",
            scope.as_str(),
            Some(name.as_str().to_string()),
            "ok",
            Some(format!("version={}", record.meta.version)),
        );
        self.audit.append(event).await?;
        Ok(SecretValue::new(plaintext))
    }

    /// Delete `(scope, name)` from this vault and append an audit event.
    ///
    /// # Errors
    /// Returns storage or audit errors.
    #[instrument(skip(self), fields(vault = %self.name, actor, scope = %scope, name = %name))]
    pub async fn delete_secret(
        &self,
        actor: &str,
        scope: &SecretScope,
        name: &SecretName,
    ) -> Result<bool, SecretsError> {
        let deleted = self.store.delete_record(&self.name, scope, name).await?;
        let event = new_audit_event(
            &self.ctx,
            self.name.as_str(),
            actor,
            "secret.delete",
            scope.as_str(),
            Some(name.as_str().to_string()),
            if deleted { "ok" } else { "not_found" },
            None,
        );
        self.audit.append(event).await?;
        Ok(deleted)
    }

    /// List non-secret entry metadata in `scope`, optionally filtered by one
    /// informational `tag_filter`, and append an audit event.
    ///
    /// # Errors
    /// Returns storage or audit errors.
    #[instrument(skip(self), fields(vault = %self.name, actor, scope = %scope, ?tag_filter))]
    pub async fn list_metadata(
        &self,
        actor: &str,
        scope: &SecretScope,
        tag_filter: Option<&str>,
    ) -> Result<Vec<SecretEntryMeta>, SecretsError> {
        let mut items = self.store.list_records_in_scope(&self.name, scope).await?;
        if let Some(tag) = tag_filter.map(str::trim).filter(|tag| !tag.is_empty()) {
            items.retain(|meta| meta.tags.contains(tag));
        }
        let detail = tag_filter
            .map(str::trim)
            .filter(|tag| !tag.is_empty())
            .map_or_else(
                || format!("count={}", items.len()),
                |tag| format!("count={} tag={tag}", items.len()),
            );
        let event = new_audit_event(
            &self.ctx,
            self.name.as_str(),
            actor,
            "secret.list",
            scope.as_str(),
            None,
            "ok",
            Some(detail),
        );
        self.audit.append(event).await?;
        Ok(items)
    }
}
