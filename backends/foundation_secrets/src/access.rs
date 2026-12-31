//! Vault-scoped access tokens (`All` vs `Selected`) and automatic
//! empty-allowlist revocation.
//!
//! Every bearer token belongs to exactly one named [`VaultName`]. A token for
//! `acme-dev` never accesses `acme-prod`. A token with [`ScopeAccess::All`]
//! accesses every scope inside its vault. A token with [`ScopeAccess::Selected`]
//! accesses only scopes listed in its allowlist. If scope removal or scope
//! deletion empties a `Selected` allowlist, the store revokes the token with
//! `revoked_reason = "empty_allowlist"`.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

use base64::Engine as _;
use foundation_compact::time::unix_millis;
use foundation_context::Ctx;
use foundation_db::{DataValue, QueryStore, SqlRow};
use futures_util::StreamExt as _;
use serde::{Deserialize, Serialize};
use subtle::ConstantTimeEq as _;
use tracing::instrument;

use crate::audit_stream::{new_audit_event, SecretAuditStream};
use crate::error::SecretsError;
use crate::fingerprint::public_fingerprint_hex;
use crate::vault::{SecretValue, VaultName};

/// Reason recorded when removing the last allowed scope revokes a token.
pub const EMPTY_ALLOWLIST_REVOKED_REASON: &str = "empty_allowlist";

/// Configuration for issuing bearer tokens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenPolicyConfig {
    /// Random byte count drawn from the injected entropy source per token.
    ///
    /// Defaults to 32 bytes (256 bits of entropy).
    pub token_bytes: usize,
    /// Prefix prepended to issued raw bearer tokens for identification.
    ///
    /// Defaults to `"ewesec_"`.
    pub token_prefix: String,
}

impl Default for TokenPolicyConfig {
    fn default() -> Self {
        Self {
            token_bytes: 32,
            token_prefix: "ewesec_".to_string(),
        }
    }
}

impl TokenPolicyConfig {
    /// Override the number of random bytes generated per bearer token.
    #[must_use]
    pub fn with_token_bytes(mut self, bytes: usize) -> Self {
        self.token_bytes = bytes;
        self
    }

    /// Override the prefix placed before generated bearer tokens.
    #[must_use]
    pub fn with_token_prefix(mut self, prefix: impl Into<String>) -> Self {
        self.token_prefix = prefix.into();
        self
    }
}

/// Explicit scope authorization policy attached to an access token.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "mode", content = "scopes", rename_all = "snake_case")]
pub enum ScopeAccess {
    /// Token accesses every secret scope inside its bound vault.
    All,
    /// Token accesses only the scopes named in the non-empty set.
    Selected(BTreeSet<String>),
}

impl ScopeAccess {
    /// Return `true` when this policy grants access to `scope`.
    #[must_use]
    pub fn allows(&self, scope: &str) -> bool {
        match self {
            Self::All => true,
            Self::Selected(allowed) => !allowed.is_empty() && allowed.contains(scope),
        }
    }
}

/// Stored metadata and access policy for one vault-scoped service bearer token.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccessTokenRecord {
    /// Unique identifier of this token record.
    pub token_id: String,
    /// Isolated named vault this token is strictly bound to.
    pub vault: VaultName,
    /// Lowercase hexadecimal Secure Hash Algorithm 256-bit (SHA-256) digest of the raw token.
    pub token_hash: String,
    /// Caller subject label recorded in audit events.
    pub subject: String,
    /// Explicit scope access rule (`All` or `Selected`).
    pub access: ScopeAccess,
    /// True when the token is revoked and must fail closed.
    pub revoked: bool,
    /// Optional human-readable revocation cause, such as `"empty_allowlist"`.
    pub revoked_reason: Option<String>,
    /// Creation timestamp in Unix milliseconds.
    pub created_at: i64,
}

/// Newly minted token returned once to the platform owner.
#[derive(Debug, Clone)]
pub struct IssuedToken {
    /// Persisted token policy record.
    pub record: AccessTokenRecord,
    /// Raw bearer token value returned only at creation time.
    pub raw_token: SecretValue,
}

/// Compute the deterministic SHA-256 lookup hash for a raw bearer token.
#[must_use]
pub fn hash_token(raw_token: &str) -> String {
    public_fingerprint_hex(raw_token.as_bytes())
}

/// Generate a new vault-scoped bearer token using injected entropy and clock from `ctx`.
///
/// # Errors
/// Returns [`SecretsError::InvalidRequest`] when `Selected` is empty or
/// `token_bytes` is below 16, or [`SecretsError::Seal`] when entropy fails.
pub fn mint_token(
    vault: VaultName,
    subject: impl Into<String>,
    access: ScopeAccess,
    config: &TokenPolicyConfig,
    ctx: &Ctx,
) -> Result<IssuedToken, SecretsError> {
    if let ScopeAccess::Selected(ref scopes) = access {
        if scopes.is_empty() {
            return Err(SecretsError::InvalidRequest(
                "selected token access requires at least one scope".to_string(),
            ));
        }
    }
    if config.token_bytes < 16 {
        return Err(SecretsError::InvalidRequest(
            "token_bytes must be at least 16".to_string(),
        ));
    }
    let env = ctx
        .require_env()
        .map_err(|e| SecretsError::Seal(format!("missing context env: {e}")))?;
    let mut raw_bytes = zeroize::Zeroizing::new(vec![0u8; config.token_bytes]);
    env.entropy()
        .fill(&mut raw_bytes)
        .map_err(|e| SecretsError::Seal(format!("token entropy failed: {e}")))?;
    let encoded = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(&*raw_bytes);
    let raw_token = SecretValue::new(format!("{}{encoded}", config.token_prefix));
    let token_hash = hash_token(raw_token.expose());
    let token_id = env.ids().next_id().to_string();
    let created_at = unix_millis(ctx.clock().wall_now());
    let record = AccessTokenRecord {
        token_id,
        vault,
        token_hash,
        subject: subject.into(),
        access,
        revoked: false,
        revoked_reason: None,
        created_at,
    };
    Ok(IssuedToken { record, raw_token })
}

/// Persistence and authorization interface for vault-scoped access tokens.
#[async_trait::async_trait]
pub trait TokenPolicyStore: Send + Sync + 'static {
    /// Persist a newly minted [`AccessTokenRecord`].
    async fn create_token(&self, record: &AccessTokenRecord) -> Result<(), SecretsError>;

    /// Look up a token record by its SHA-256 hash.
    async fn find_by_hash(
        &self,
        token_hash: &str,
    ) -> Result<Option<AccessTokenRecord>, SecretsError>;

    /// Look up a token record by its `token_id`.
    async fn get_by_id(&self, token_id: &str) -> Result<Option<AccessTokenRecord>, SecretsError>;

    /// Authenticate `raw_token` without checking vault or scope rules.
    ///
    /// # Errors
    /// Returns [`SecretsError::Unauthorized`] when the token is unknown or revoked.
    async fn authenticate(&self, raw_token: &str) -> Result<AccessTokenRecord, SecretsError> {
        let candidate_hash = hash_token(raw_token);
        let Some(record) = self.find_by_hash(&candidate_hash).await? else {
            return Err(SecretsError::Unauthorized("unknown token".to_string()));
        };
        let hashes_equal: bool = record
            .token_hash
            .as_bytes()
            .ct_eq(candidate_hash.as_bytes())
            .into();
        if !hashes_equal {
            return Err(SecretsError::Unauthorized("unknown token".to_string()));
        }
        if record.revoked {
            let reason = record.revoked_reason.as_deref().unwrap_or("revoked");
            return Err(SecretsError::Unauthorized(format!(
                "token is revoked ({reason})"
            )));
        }
        Ok(record)
    }

    /// Authenticate `raw_token` and verify that it belongs to `vault`.
    ///
    /// # Errors
    /// Returns [`SecretsError::Unauthorized`] for unknown or revoked tokens and
    /// [`SecretsError::Forbidden`] when the token belongs to a different vault.
    async fn authorize_vault(
        &self,
        raw_token: &str,
        vault: &VaultName,
    ) -> Result<AccessTokenRecord, SecretsError> {
        let record = self.authenticate(raw_token).await?;
        if record.vault != *vault {
            return Err(SecretsError::Forbidden(format!(
                "token {} is scoped to vault {} and cannot access vault {vault}",
                record.token_id, record.vault
            )));
        }
        Ok(record)
    }

    /// Authenticate `raw_token` and verify permission to access `(vault, scope)`.
    ///
    /// # Errors
    /// Returns [`SecretsError::Unauthorized`] for unknown or revoked tokens and
    /// [`SecretsError::Forbidden`] when the token vault or scope policy denies access.
    async fn authorize(
        &self,
        raw_token: &str,
        vault: &VaultName,
        scope: &str,
    ) -> Result<AccessTokenRecord, SecretsError> {
        let record = self.authorize_vault(raw_token, vault).await?;
        if !record.access.allows(scope) {
            return Err(SecretsError::Forbidden(format!(
                "token {} is not allowed to access scope {scope} in vault {vault}",
                record.token_id
            )));
        }
        Ok(record)
    }

    /// Remove `scope` from one `Selected` token and immediately revoke it if
    /// its allowlist becomes empty.
    async fn remove_scope_from_token(
        &self,
        token_id: &str,
        scope: &str,
    ) -> Result<Option<AccessTokenRecord>, SecretsError>;

    /// Remove `scope` from every `Selected` token in `vault` and immediately
    /// revoke any token whose allowlist becomes empty.
    ///
    /// Returns the list of tokens newly revoked by the empty-allowlist trigger.
    async fn on_scope_deleted(
        &self,
        vault: &VaultName,
        scope: &str,
    ) -> Result<Vec<AccessTokenRecord>, SecretsError>;

    /// Explicitly revoke `token_id` with `reason`.
    async fn revoke_token(&self, token_id: &str, reason: &str) -> Result<bool, SecretsError>;
}

/// Remove `scope` from a token record, revoking immediately if `Selected` becomes empty.
///
/// Returns `true` if this call transitions the token from active to revoked.
fn apply_scope_removal(record: &mut AccessTokenRecord, scope: &str) -> bool {
    let ScopeAccess::Selected(ref mut scopes) = record.access else {
        return false;
    };
    let removed = scopes.remove(scope);
    if removed && scopes.is_empty() && !record.revoked {
        record.revoked = true;
        record.revoked_reason = Some(EMPTY_ALLOWLIST_REVOKED_REASON.to_string());
        return true;
    }
    false
}

/// In-memory [`TokenPolicyStore`] for tests and deterministic simulations.
#[derive(Debug, Default)]
pub struct MemoryTokenPolicyStore {
    by_id: Mutex<BTreeMap<String, AccessTokenRecord>>,
    id_by_hash: Mutex<BTreeMap<String, String>>,
}

impl MemoryTokenPolicyStore {
    /// Create an empty in-memory token policy store.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

#[async_trait::async_trait]
impl TokenPolicyStore for MemoryTokenPolicyStore {
    async fn create_token(&self, record: &AccessTokenRecord) -> Result<(), SecretsError> {
        let mut by_id = self
            .by_id
            .lock()
            .map_err(|e| SecretsError::Storage(format!("token store lock poisoned: {e}")))?;
        let mut id_by_hash = self
            .id_by_hash
            .lock()
            .map_err(|e| SecretsError::Storage(format!("token hash lock poisoned: {e}")))?;
        id_by_hash.insert(record.token_hash.clone(), record.token_id.clone());
        by_id.insert(record.token_id.clone(), record.clone());
        Ok(())
    }

    async fn find_by_hash(
        &self,
        token_hash: &str,
    ) -> Result<Option<AccessTokenRecord>, SecretsError> {
        let token_id = {
            let guard = self
                .id_by_hash
                .lock()
                .map_err(|e| SecretsError::Storage(format!("token hash lock poisoned: {e}")))?;
            guard.get(token_hash).cloned()
        };
        let Some(token_id) = token_id else {
            return Ok(None);
        };
        self.get_by_id(&token_id).await
    }

    async fn get_by_id(&self, token_id: &str) -> Result<Option<AccessTokenRecord>, SecretsError> {
        let guard = self
            .by_id
            .lock()
            .map_err(|e| SecretsError::Storage(format!("token store lock poisoned: {e}")))?;
        Ok(guard.get(token_id).cloned())
    }

    #[instrument(skip(self), fields(token_id, scope))]
    async fn remove_scope_from_token(
        &self,
        token_id: &str,
        scope: &str,
    ) -> Result<Option<AccessTokenRecord>, SecretsError> {
        let mut guard = self
            .by_id
            .lock()
            .map_err(|e| SecretsError::Storage(format!("token store lock poisoned: {e}")))?;
        let Some(record) = guard.get_mut(token_id) else {
            return Ok(None);
        };
        let _ = apply_scope_removal(record, scope);
        Ok(Some(record.clone()))
    }

    #[instrument(skip(self), fields(vault = %vault, scope))]
    async fn on_scope_deleted(
        &self,
        vault: &VaultName,
        scope: &str,
    ) -> Result<Vec<AccessTokenRecord>, SecretsError> {
        let mut guard = self
            .by_id
            .lock()
            .map_err(|e| SecretsError::Storage(format!("token store lock poisoned: {e}")))?;
        let mut newly_revoked = Vec::new();
        for record in guard.values_mut() {
            if record.vault == *vault && apply_scope_removal(record, scope) {
                newly_revoked.push(record.clone());
            }
        }
        Ok(newly_revoked)
    }

    async fn revoke_token(&self, token_id: &str, reason: &str) -> Result<bool, SecretsError> {
        let mut guard = self
            .by_id
            .lock()
            .map_err(|e| SecretsError::Storage(format!("token store lock poisoned: {e}")))?;
        let Some(record) = guard.get_mut(token_id) else {
            return Ok(false);
        };
        record.revoked = true;
        record.revoked_reason = Some(reason.to_string());
        Ok(true)
    }
}

/// Structured Query Language (SQL) [`TokenPolicyStore`] over `secret_tokens`
/// and `secret_token_scopes`.
pub struct SqlTokenPolicyStore<QS: QueryStore + ?Sized + 'static> {
    store: Arc<QS>,
}

impl<QS: QueryStore + ?Sized + 'static> std::fmt::Debug for SqlTokenPolicyStore<QS> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SqlTokenPolicyStore")
            .finish_non_exhaustive()
    }
}

impl<QS: QueryStore + ?Sized + 'static> SqlTokenPolicyStore<QS> {
    /// Create a SQL token policy store backed by `store`.
    #[must_use]
    pub fn new(store: Arc<QS>) -> Self {
        Self { store }
    }

    fn rewrite(&self, sql: &str) -> String {
        self.store.dialect().rewrite_placeholders(sql)
    }

    async fn load_scopes(&self, token_id: &str) -> Result<BTreeSet<String>, SecretsError> {
        let sql = self
            .rewrite("SELECT scope FROM secret_token_scopes WHERE token_id = ? ORDER BY scope ASC");
        let rows = self
            .store
            .query(&sql, &[DataValue::Text(token_id.to_string())])
            .await
            .map_err(|e| SecretsError::Storage(format!("reading token scopes: {e}")))?
            .collect_all()
            .await
            .map_err(|e| SecretsError::Storage(format!("collecting token scopes: {e}")))?;
        let mut scopes = BTreeSet::new();
        for row in rows {
            let scope: String = row
                .get_by_name("scope")
                .map_err(|e| SecretsError::Storage(format!("token scope column: {e}")))?;
            scopes.insert(scope);
        }
        Ok(scopes)
    }

    async fn hydrate_token(&self, row: &SqlRow) -> Result<AccessTokenRecord, SecretsError> {
        let token_id: String = row
            .get_by_name("token_id")
            .map_err(|e| SecretsError::Storage(format!("token_id column: {e}")))?;
        let vault_raw: String = row
            .get_by_name("vault_name")
            .map_err(|e| SecretsError::Storage(format!("vault_name column: {e}")))?;
        let token_hash: String = row
            .get_by_name("token_hash")
            .map_err(|e| SecretsError::Storage(format!("token_hash column: {e}")))?;
        let subject: String = row
            .get_by_name("subject")
            .map_err(|e| SecretsError::Storage(format!("subject column: {e}")))?;
        let access_mode: String = row
            .get_by_name("access_mode")
            .map_err(|e| SecretsError::Storage(format!("access_mode column: {e}")))?;
        let revoked_raw: i64 = row
            .get_by_name("revoked")
            .map_err(|e| SecretsError::Storage(format!("revoked column: {e}")))?;
        let revoked_reason: Option<String> = row
            .get_by_name("revoked_reason")
            .map_err(|e| SecretsError::Storage(format!("revoked_reason column: {e}")))?;
        let created_at: i64 = row
            .get_by_name("created_at_ms")
            .map_err(|e| SecretsError::Storage(format!("created_at_ms column: {e}")))?;
        let access = match access_mode.as_str() {
            "all" => ScopeAccess::All,
            "selected" => ScopeAccess::Selected(self.load_scopes(&token_id).await?),
            other => {
                return Err(SecretsError::Storage(format!(
                    "unknown access_mode {other:?}"
                )));
            }
        };
        Ok(AccessTokenRecord {
            token_id,
            vault: VaultName::new(&vault_raw)?,
            token_hash,
            subject,
            access,
            revoked: revoked_raw != 0,
            revoked_reason,
            created_at,
        })
    }
}

#[async_trait::async_trait]
impl<QS: QueryStore + ?Sized + 'static> TokenPolicyStore for SqlTokenPolicyStore<QS> {
    async fn create_token(&self, record: &AccessTokenRecord) -> Result<(), SecretsError> {
        let access_mode = match &record.access {
            ScopeAccess::All => "all",
            ScopeAccess::Selected(_) => "selected",
        };
        let insert_token = self.rewrite(
            "INSERT INTO secret_tokens \
             (token_id, vault_name, token_hash, subject, access_mode, revoked, revoked_reason, created_at_ms) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        );
        self.store
            .execute(
                &insert_token,
                &[
                    DataValue::Text(record.token_id.clone()),
                    DataValue::Text(record.vault.as_str().to_string()),
                    DataValue::Text(record.token_hash.clone()),
                    DataValue::Text(record.subject.clone()),
                    DataValue::Text(access_mode.to_string()),
                    DataValue::Integer(i64::from(record.revoked)),
                    record
                        .revoked_reason
                        .as_ref()
                        .map_or(DataValue::Null, |r| DataValue::Text(r.clone())),
                    DataValue::Integer(record.created_at),
                ],
            )
            .await
            .map_err(|e| SecretsError::Storage(format!("inserting token: {e}")))?;

        if let ScopeAccess::Selected(scopes) = &record.access {
            let insert_scope =
                self.rewrite("INSERT INTO secret_token_scopes (token_id, scope) VALUES (?, ?)");
            for scope in scopes {
                self.store
                    .execute(
                        &insert_scope,
                        &[
                            DataValue::Text(record.token_id.clone()),
                            DataValue::Text(scope.clone()),
                        ],
                    )
                    .await
                    .map_err(|e| SecretsError::Storage(format!("inserting token scope: {e}")))?;
            }
        }
        Ok(())
    }

    async fn find_by_hash(
        &self,
        token_hash: &str,
    ) -> Result<Option<AccessTokenRecord>, SecretsError> {
        let sql = self.rewrite(
            "SELECT token_id, vault_name, token_hash, subject, access_mode, revoked, revoked_reason, created_at_ms \
             FROM secret_tokens WHERE token_hash = ?",
        );
        let row = {
            let mut stream = self
                .store
                .query(&sql, &[DataValue::Text(token_hash.to_string())])
                .await
                .map_err(|e| SecretsError::Storage(format!("querying token by hash: {e}")))?;
            stream.next().await
        };
        match row {
            Some(Ok(row)) => Ok(Some(self.hydrate_token(&row).await?)),
            Some(Err(e)) => Err(SecretsError::Storage(format!("reading token row: {e}"))),
            None => Ok(None),
        }
    }

    async fn get_by_id(&self, token_id: &str) -> Result<Option<AccessTokenRecord>, SecretsError> {
        let sql = self.rewrite(
            "SELECT token_id, vault_name, token_hash, subject, access_mode, revoked, revoked_reason, created_at_ms \
             FROM secret_tokens WHERE token_id = ?",
        );
        let row = {
            let mut stream = self
                .store
                .query(&sql, &[DataValue::Text(token_id.to_string())])
                .await
                .map_err(|e| SecretsError::Storage(format!("querying token by id: {e}")))?;
            stream.next().await
        };
        match row {
            Some(Ok(row)) => Ok(Some(self.hydrate_token(&row).await?)),
            Some(Err(e)) => Err(SecretsError::Storage(format!("reading token row: {e}"))),
            None => Ok(None),
        }
    }

    #[instrument(skip(self), fields(token_id, scope))]
    async fn remove_scope_from_token(
        &self,
        token_id: &str,
        scope: &str,
    ) -> Result<Option<AccessTokenRecord>, SecretsError> {
        let Some(mut record) = self.get_by_id(token_id).await? else {
            return Ok(None);
        };
        if !matches!(record.access, ScopeAccess::Selected(_)) {
            return Ok(Some(record));
        }
        let delete_sql =
            self.rewrite("DELETE FROM secret_token_scopes WHERE token_id = ? AND scope = ?");
        self.store
            .execute(
                &delete_sql,
                &[
                    DataValue::Text(token_id.to_string()),
                    DataValue::Text(scope.to_string()),
                ],
            )
            .await
            .map_err(|e| SecretsError::Storage(format!("removing token scope: {e}")))?;

        let newly_revoked = apply_scope_removal(&mut record, scope);
        if newly_revoked {
            self.revoke_token(token_id, EMPTY_ALLOWLIST_REVOKED_REASON)
                .await?;
        }
        Ok(Some(record))
    }

    #[instrument(skip(self), fields(vault = %vault, scope))]
    async fn on_scope_deleted(
        &self,
        vault: &VaultName,
        scope: &str,
    ) -> Result<Vec<AccessTokenRecord>, SecretsError> {
        let affected_sql = self.rewrite(
            "SELECT s.token_id \
             FROM secret_token_scopes s \
             INNER JOIN secret_tokens t ON t.token_id = s.token_id \
             WHERE t.vault_name = ? AND s.scope = ?",
        );
        let rows = self
            .store
            .query(
                &affected_sql,
                &[
                    DataValue::Text(vault.as_str().to_string()),
                    DataValue::Text(scope.to_string()),
                ],
            )
            .await
            .map_err(|e| SecretsError::Storage(format!("finding tokens for vault scope: {e}")))?
            .collect_all()
            .await
            .map_err(|e| SecretsError::Storage(format!("collecting vault scope tokens: {e}")))?;

        let mut token_ids = Vec::with_capacity(rows.len());
        for row in rows {
            let id: String = row
                .get_by_name("token_id")
                .map_err(|e| SecretsError::Storage(format!("token_id column: {e}")))?;
            token_ids.push(id);
        }

        let mut newly_revoked = Vec::new();
        for token_id in token_ids {
            let was_revoked = self
                .get_by_id(&token_id)
                .await?
                .is_some_and(|record| record.revoked);
            if let Some(updated) = self.remove_scope_from_token(&token_id, scope).await? {
                if !was_revoked && updated.revoked {
                    newly_revoked.push(updated);
                }
            }
        }
        Ok(newly_revoked)
    }

    async fn revoke_token(&self, token_id: &str, reason: &str) -> Result<bool, SecretsError> {
        let sql = self
            .rewrite("UPDATE secret_tokens SET revoked = 1, revoked_reason = ? WHERE token_id = ?");
        let updated = self
            .store
            .execute(
                &sql,
                &[
                    DataValue::Text(reason.to_string()),
                    DataValue::Text(token_id.to_string()),
                ],
            )
            .await
            .map_err(|e| SecretsError::Storage(format!("revoking token: {e}")))?;
        Ok(updated > 0)
    }
}

/// Remove `scope` from one token and append an audit event if empty-allowlist
/// revocation triggers.
///
/// # Errors
/// Returns storage or audit errors.
pub async fn remove_scope_with_audit<
    P: TokenPolicyStore + ?Sized,
    A: SecretAuditStream + ?Sized,
>(
    policy: &P,
    audit: &A,
    actor: &str,
    token_id: &str,
    scope: &str,
    ctx: &Ctx,
) -> Result<Option<AccessTokenRecord>, SecretsError> {
    let was_revoked = policy
        .get_by_id(token_id)
        .await?
        .is_some_and(|record| record.revoked);
    let updated = policy.remove_scope_from_token(token_id, scope).await?;
    if let Some(ref record) = updated {
        if !was_revoked && record.revoked {
            let event = new_audit_event(
                ctx,
                record.vault.as_str(),
                actor,
                "token.revoked",
                scope,
                None,
                "revoked",
                Some(format!(
                    "token_id={} reason={}",
                    record.token_id,
                    record
                        .revoked_reason
                        .as_deref()
                        .unwrap_or(EMPTY_ALLOWLIST_REVOKED_REASON)
                )),
            );
            audit.append(event).await?;
        }
    }
    Ok(updated)
}

/// Cascade-remove `scope` from every token in `vault` and append audit events
/// for every token revoked by the empty-allowlist trigger.
///
/// # Errors
/// Returns storage or audit errors.
pub async fn on_scope_deleted_with_audit<
    P: TokenPolicyStore + ?Sized,
    A: SecretAuditStream + ?Sized,
>(
    policy: &P,
    audit: &A,
    vault: &VaultName,
    actor: &str,
    scope: &str,
    ctx: &Ctx,
) -> Result<Vec<AccessTokenRecord>, SecretsError> {
    let revoked = policy.on_scope_deleted(vault, scope).await?;
    for record in &revoked {
        let event = new_audit_event(
            ctx,
            vault.as_str(),
            actor,
            "token.revoked",
            scope,
            None,
            "revoked",
            Some(format!(
                "token_id={} reason={}",
                record.token_id,
                record
                    .revoked_reason
                    .as_deref()
                    .unwrap_or(EMPTY_ALLOWLIST_REVOKED_REASON)
            )),
        );
        audit.append(event).await?;
    }
    Ok(revoked)
}
