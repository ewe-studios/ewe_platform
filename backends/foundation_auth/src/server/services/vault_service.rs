//! Write-only encrypted vault service over `vault_secrets` and `foundation_secrets`.
//!
//! Each entry is encrypted with ChaCha20-Poly1305 Authenticated Encryption with
//! Associated Data (AEAD) via [`foundation_secrets::KekSealer`]. The associated
//! data binds each ciphertext to `(vault_scope, secret_key, version)`.
//!
//! Secret values never appear in metadata responses or tracing logs.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use foundation_context::Ctx;
use foundation_db::{DataValue, QueryStore};
use foundation_secrets::{KekSealer, KeySealer, SealedBlob};
use futures_lite::StreamExt;
use tracing::{info, instrument};
use zeroize::Zeroizing;

use crate::server::config::TotpKeyRing;
use crate::server::models::vault::{
    normalize_category, validate_secret_key, AllVaultsResponse, VaultError, VaultScope,
    VaultSecretMetadata, VaultSummary, MASKED_SECRET_VALUE,
};
use crate::shared::clock::now_millis;

/// Build Associated Data (AAD) bound to one vault scope, key, and version.
#[must_use]
pub fn vault_secret_aad(scope: &VaultScope, key: &str, version: u64) -> Vec<u8> {
    format!(
        "foundation_auth:vault:v1:{}:{}:{version}",
        scope.as_str(),
        key
    )
    .into_bytes()
}

/// Build the canonical write-only vault keys for an upstream social provider.
///
/// Maps legacy `"twitter"` to canonical `"x"`.
///
/// # Errors
///
/// Returns [`VaultError::InvalidKey`] if the provider slug contains unsupported
/// characters or is empty.
pub fn social_provider_vault_keys(provider_id: &str) -> Result<(String, String, String), VaultError> {
    let canonical = canonical_provider_slug(provider_id)?;
    let upper = canonical.to_ascii_uppercase().replace(['-', '.'], "_");
    let client_id_key = format!("SOCIAL_{upper}_CLIENT_ID");
    let client_secret_key = format!("SOCIAL_{upper}_CLIENT_SECRET");
    Ok((canonical, client_id_key, client_secret_key))
}

/// Normalize a social provider slug and map legacy `"twitter"` to `"x"`.
///
/// # Errors
///
/// Returns [`VaultError::InvalidKey`] if the slug is empty or uses unsupported characters.
pub fn canonical_provider_slug(provider_id: &str) -> Result<String, VaultError> {
    let trimmed = provider_id.trim().to_ascii_lowercase();
    if trimmed.is_empty()
        || trimmed.len() > 64
        || !trimmed
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'-' | b'_'))
    {
        return Err(VaultError::InvalidKey(format!(
            "invalid provider slug: {provider_id}"
        )));
    }
    if trimmed == "twitter" {
        Ok("x".to_string())
    } else {
        Ok(trimmed)
    }
}

/// Write-only encrypted vault service backed by primary SQL storage.
pub struct AuthVaultService {
    store: Arc<dyn QueryStore>,
    keys: TotpKeyRing,
    ctx: Ctx,
}

impl AuthVaultService {
    /// Create a vault service over primary SQL storage, a key ring, and an injected context.
    #[must_use]
    pub fn new(store: Arc<dyn QueryStore>, keys: TotpKeyRing, ctx: Ctx) -> Self {
        Self { store, keys, ctx }
    }

    fn active_sealer(&self) -> Result<KekSealer, VaultError> {
        let (key_id, key_bytes) = self.keys.active().ok_or(VaultError::KeyUnavailable)?;
        let env = self
            .ctx
            .require_env()
            .map_err(|e| VaultError::Crypto(format!("missing environment: {e}")))?;
        Ok(KekSealer::new(key_id, *key_bytes, (*env).clone()))
    }

    fn sealer_for_kek_id(&self, kek_id: &str) -> Result<KekSealer, VaultError> {
        let key_bytes = self.keys.get(kek_id).ok_or(VaultError::KeyUnavailable)?;
        let env = self
            .ctx
            .require_env()
            .map_err(|e| VaultError::Crypto(format!("missing environment: {e}")))?;
        Ok(KekSealer::new(kek_id, *key_bytes, (*env).clone()))
    }

    /// Encrypt and write or rotate one secret in `scope`.
    ///
    /// Returns only non-secret metadata with a fixed mask string.
    ///
    /// # Errors
    ///
    /// Returns [`VaultError`] when validation, encryption, or SQL storage fails.
    #[instrument(skip(self, plaintext_value), fields(vault_scope = %scope.as_str(), secret_key = key, actor_id))]
    pub async fn put_secret(
        &self,
        scope: &VaultScope,
        key: &str,
        plaintext_value: &str,
        category: &str,
        actor_id: &str,
    ) -> Result<VaultSecretMetadata, VaultError> {
        let clean_key = validate_secret_key(key)?;
        if plaintext_value.is_empty() {
            return Err(VaultError::InvalidValue(
                "secret value must not be empty".to_string(),
            ));
        }
        let clean_category = normalize_category(category);
        let scope_str = scope.as_str();
        let existing = self.load_row_header(&scope_str, &clean_key).await?;
        let now = now_millis(&self.ctx);
        let (version, status, created_at) = match existing {
            Some((prev_version, prev_created_at)) => (
                prev_version.saturating_add(1),
                "rotated".to_string(),
                prev_created_at,
            ),
            None => (1_u64, "active".to_string(), now),
        };

        let sealer = self.active_sealer()?;
        let aad = vault_secret_aad(scope, &clean_key, version);
        let blob = sealer
            .seal(&aad, plaintext_value.as_bytes())
            .await
            .map_err(|e| VaultError::Crypto(e.to_string()))?;
        let sealed_json =
            serde_json::to_string(&blob).map_err(|e| VaultError::Crypto(e.to_string()))?;
        let version_i64 = i64::try_from(version)
            .map_err(|_| VaultError::Storage("secret version overflow".to_string()))?;

        self.store
            .execute(
                "INSERT INTO vault_secrets \
                 (vault_scope, secret_key, category, sealed_blob_json, version, status, updated_by, created_at, updated_at) \
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?) \
                 ON CONFLICT(vault_scope, secret_key) DO UPDATE SET \
                 category = excluded.category, \
                 sealed_blob_json = excluded.sealed_blob_json, \
                 version = excluded.version, \
                 status = excluded.status, \
                 updated_by = excluded.updated_by, \
                 updated_at = excluded.updated_at",
                &[
                    DataValue::Text(scope_str.clone()),
                    DataValue::Text(clean_key.clone()),
                    DataValue::Text(clean_category.clone()),
                    DataValue::Text(sealed_json),
                    DataValue::Integer(version_i64),
                    DataValue::Text(status.clone()),
                    DataValue::Text(actor_id.to_string()),
                    DataValue::Integer(created_at),
                    DataValue::Integer(now),
                ],
            )
            .await
            .map_err(|e| VaultError::Storage(e.to_string()))?;

        info!(
            vault_scope = %scope_str,
            secret_key = %clean_key,
            version,
            status = %status,
            actor_id,
            "stored encrypted vault secret"
        );

        Ok(VaultSecretMetadata {
            vault_scope: scope_str,
            key: clean_key,
            category: clean_category,
            masked_value: MASKED_SECRET_VALUE.to_string(),
            version,
            status,
            updated_at: now,
        })
    }

    /// Decrypt one secret strictly for internal server runtime flows.
    ///
    /// Never expose the return value of this method in HTTP responses or logs.
    ///
    /// # Errors
    ///
    /// Returns [`VaultError`] when key decryption or SQL loading fails.
    #[instrument(skip(self), fields(vault_scope = %scope.as_str(), secret_key = key))]
    pub async fn get_secret_value(
        &self,
        scope: &VaultScope,
        key: &str,
    ) -> Result<Option<Zeroizing<String>>, VaultError> {
        let clean_key = validate_secret_key(key)?;
        let scope_str = scope.as_str();
        let mut stream = self
            .store
            .query(
                "SELECT sealed_blob_json, version FROM vault_secrets \
                 WHERE vault_scope = ? AND secret_key = ? LIMIT 1",
                &[
                    DataValue::Text(scope_str.clone()),
                    DataValue::Text(clean_key.clone()),
                ],
            )
            .await
            .map_err(|e| VaultError::Storage(e.to_string()))?;

        let Some(item) = stream.next().await else {
            return Ok(None);
        };
        let row = item.map_err(|e| VaultError::Storage(e.to_string()))?;
        let sealed_json: String = row
            .get_by_name("sealed_blob_json")
            .map_err(|e| VaultError::Storage(e.to_string()))?;
        let version_i64: i64 = row
            .get_by_name("version")
            .map_err(|e| VaultError::Storage(e.to_string()))?;
        let version = u64::try_from(version_i64)
            .map_err(|_| VaultError::Storage("negative secret version".to_string()))?;

        let blob: SealedBlob = serde_json::from_str(&sealed_json)
            .map_err(|e| VaultError::Crypto(format!("invalid sealed blob: {e}")))?;
        let sealer = self.sealer_for_kek_id(&blob.kek_id)?;
        let aad = vault_secret_aad(scope, &clean_key, version);
        let decrypted = sealer
            .open(&aad, &blob)
            .await
            .map_err(|e| VaultError::Crypto(e.to_string()))?;
        let plaintext = String::from_utf8(decrypted.to_vec())
            .map_err(|_| VaultError::Crypto("decrypted secret is not valid UTF-8".to_string()))?;
        Ok(Some(Zeroizing::new(plaintext)))
    }

    /// Return non-secret metadata for one secret entry in `scope`.
    ///
    /// # Errors
    ///
    /// Returns [`VaultError`] when key validation or SQL loading fails.
    pub async fn get_secret_metadata(
        &self,
        scope: &VaultScope,
        key: &str,
    ) -> Result<Option<VaultSecretMetadata>, VaultError> {
        let clean_key = validate_secret_key(key)?;
        let scope_str = scope.as_str();
        let mut stream = self
            .store
            .query(
                "SELECT vault_scope, secret_key, category, version, status, updated_at \
                 FROM vault_secrets WHERE vault_scope = ? AND secret_key = ? LIMIT 1",
                &[DataValue::Text(scope_str), DataValue::Text(clean_key)],
            )
            .await
            .map_err(|e| VaultError::Storage(e.to_string()))?;

        match stream.next().await {
            Some(Ok(row)) => Ok(Some(parse_metadata_row(&row)?)),
            Some(Err(e)) => Err(VaultError::Storage(e.to_string())),
            None => Ok(None),
        }
    }

    /// List non-secret metadata for all secrets in one vault scope.
    ///
    /// This query never selects `sealed_blob_json`.
    ///
    /// # Errors
    ///
    /// Returns [`VaultError::Storage`] when the SQL query fails.
    pub async fn list_scope_metadata(
        &self,
        scope: &VaultScope,
    ) -> Result<Vec<VaultSecretMetadata>, VaultError> {
        let scope_str = scope.as_str();
        let mut stream = self
            .store
            .query(
                "SELECT vault_scope, secret_key, category, version, status, updated_at \
                 FROM vault_secrets WHERE vault_scope = ? ORDER BY secret_key ASC",
                &[DataValue::Text(scope_str)],
            )
            .await
            .map_err(|e| VaultError::Storage(e.to_string()))?;

        let mut entries = Vec::new();
        while let Some(item) = stream.next().await {
            let row = item.map_err(|e| VaultError::Storage(e.to_string()))?;
            entries.push(parse_metadata_row(&row)?);
        }
        Ok(entries)
    }

    /// List the platform vault and every tenant vault with item counts and metadata.
    ///
    /// This query never selects `sealed_blob_json`.
    ///
    /// # Errors
    ///
    /// Returns [`VaultError::Storage`] when SQL queries fail.
    pub async fn list_all_vaults(&self) -> Result<AllVaultsResponse, VaultError> {
        let mut tenant_ids = BTreeSet::new();
        let mut tenant_stream = self
            .store
            .query("SELECT id FROM tenants ORDER BY id ASC", &[])
            .await
            .map_err(|e| VaultError::Storage(e.to_string()))?;
        while let Some(item) = tenant_stream.next().await {
            let row = item.map_err(|e| VaultError::Storage(e.to_string()))?;
            let id: String = row
                .get_by_name("id")
                .map_err(|e| VaultError::Storage(e.to_string()))?;
            tenant_ids.insert(id);
        }
        drop(tenant_stream);

        let mut by_scope: BTreeMap<String, Vec<VaultSecretMetadata>> = BTreeMap::new();
        let mut stream = self
            .store
            .query(
                "SELECT vault_scope, secret_key, category, version, status, updated_at \
                 FROM vault_secrets ORDER BY vault_scope ASC, secret_key ASC",
                &[],
            )
            .await
            .map_err(|e| VaultError::Storage(e.to_string()))?;
        while let Some(item) = stream.next().await {
            let row = item.map_err(|e| VaultError::Storage(e.to_string()))?;
            let meta = parse_metadata_row(&row)?;
            if let Some(tid) = meta.vault_scope.strip_prefix("tenant:") {
                tenant_ids.insert(tid.to_string());
            }
            by_scope
                .entry(meta.vault_scope.clone())
                .or_default()
                .push(meta);
        }
        drop(stream);

        let platform_secrets = by_scope.remove("platform").unwrap_or_default();
        let mut vaults = Vec::with_capacity(1 + tenant_ids.len());
        vaults.push(VaultSummary {
            vault_scope: "platform".to_string(),
            tenant_id: None,
            item_count: platform_secrets.len(),
            secrets: platform_secrets,
        });

        for tid in tenant_ids {
            let scope_key = format!("tenant:{tid}");
            let secrets = by_scope.remove(&scope_key).unwrap_or_default();
            vaults.push(VaultSummary {
                vault_scope: scope_key,
                tenant_id: Some(tid),
                item_count: secrets.len(),
                secrets,
            });
        }

        Ok(AllVaultsResponse { vaults })
    }

    /// Delete one secret from `scope`. Returns `true` if a row existed.
    ///
    /// # Errors
    ///
    /// Returns [`VaultError`] when key validation or SQL deletion fails.
    #[instrument(skip(self), fields(vault_scope = %scope.as_str(), secret_key = key))]
    pub async fn delete_secret(&self, scope: &VaultScope, key: &str) -> Result<bool, VaultError> {
        let clean_key = validate_secret_key(key)?;
        let scope_str = scope.as_str();
        let existed = self.load_row_header(&scope_str, &clean_key).await?.is_some();
        if !existed {
            return Ok(false);
        }
        self.store
            .execute(
                "DELETE FROM vault_secrets WHERE vault_scope = ? AND secret_key = ?",
                &[DataValue::Text(scope_str.clone()), DataValue::Text(clean_key.clone())],
            )
            .await
            .map_err(|e| VaultError::Storage(e.to_string()))?;
        info!(vault_scope = %scope_str, secret_key = %clean_key, "deleted vault secret");
        Ok(true)
    }

    /// Resolve social provider credentials strictly from the matching scope vault.
    ///
    /// Tenant logins read only `tenant:<tenant_id>` and never fall back to the
    /// platform vault.
    ///
    /// # Errors
    ///
    /// Returns [`VaultError`] when key validation, decryption, or SQL fails.
    pub async fn resolve_social_credentials(
        &self,
        tenant_id: Option<&str>,
        provider_id: &str,
    ) -> Result<(Option<String>, Option<Zeroizing<String>>), VaultError> {
        let (_canonical, client_id_key, client_secret_key) =
            social_provider_vault_keys(provider_id)?;
        let scope = match tenant_id {
            Some(tid) => VaultScope::tenant(tid)?,
            None => VaultScope::Platform,
        };
        let client_id = self
            .get_secret_value(&scope, &client_id_key)
            .await?
            .map(|v| v.to_string());
        let client_secret = self.get_secret_value(&scope, &client_secret_key).await?;
        Ok((client_id, client_secret))
    }

    /// Return `true` when `key` exists in `scope` without decrypting it.
    ///
    /// # Errors
    ///
    /// Returns [`VaultError`] when validation or SQL loading fails.
    pub async fn has_secret(&self, scope: &VaultScope, key: &str) -> Result<bool, VaultError> {
        let clean_key = validate_secret_key(key)?;
        let scope_str = scope.as_str();
        Ok(self.load_row_header(&scope_str, &clean_key).await?.is_some())
    }

    async fn load_row_header(
        &self,
        scope: &str,
        key: &str,
    ) -> Result<Option<(u64, i64)>, VaultError> {
        let mut stream = self
            .store
            .query(
                "SELECT version, created_at FROM vault_secrets \
                 WHERE vault_scope = ? AND secret_key = ? LIMIT 1",
                &[DataValue::Text(scope.to_string()), DataValue::Text(key.to_string())],
            )
            .await
            .map_err(|e| VaultError::Storage(e.to_string()))?;

        match stream.next().await {
            Some(Ok(row)) => {
                let version_i64: i64 = row
                    .get_by_name("version")
                    .map_err(|e| VaultError::Storage(e.to_string()))?;
                let created_at: i64 = row
                    .get_by_name("created_at")
                    .map_err(|e| VaultError::Storage(e.to_string()))?;
                let version = u64::try_from(version_i64)
                    .map_err(|_| VaultError::Storage("negative secret version".to_string()))?;
                Ok(Some((version, created_at)))
            }
            Some(Err(e)) => Err(VaultError::Storage(e.to_string())),
            None => Ok(None),
        }
    }
}

fn parse_metadata_row(
    row: &foundation_db::core::storage_provider::SqlRow,
) -> Result<VaultSecretMetadata, VaultError> {
    let version_i64: i64 = row
        .get_by_name("version")
        .map_err(|e| VaultError::Storage(e.to_string()))?;
    let version = u64::try_from(version_i64)
        .map_err(|_| VaultError::Storage("negative secret version".to_string()))?;
    Ok(VaultSecretMetadata {
        vault_scope: row
            .get_by_name("vault_scope")
            .map_err(|e| VaultError::Storage(e.to_string()))?,
        key: row
            .get_by_name("secret_key")
            .map_err(|e| VaultError::Storage(e.to_string()))?,
        category: row
            .get_by_name("category")
            .map_err(|e| VaultError::Storage(e.to_string()))?,
        masked_value: MASKED_SECRET_VALUE.to_string(),
        version,
        status: row
            .get_by_name("status")
            .map_err(|e| VaultError::Storage(e.to_string()))?,
        updated_at: row
            .get_by_name("updated_at")
            .map_err(|e| VaultError::Storage(e.to_string()))?,
    })
}
