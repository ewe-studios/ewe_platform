//! Portable multi-vault internal Service-Binding request dispatcher for
//! Cloudflare Workers and native hosts.
//!
//! Every route requires a valid non-revoked bearer token or the platform owner
//! token. Every secret, token, scope, migration, and audit route names its
//! target vault under `/internal/vaults/:vault/*`. There are no public
//! unauthenticated routes.

use std::collections::BTreeSet;
use std::sync::Arc;

use foundation_context::Ctx;
use serde::{Deserialize, Serialize};
use serde_json::json;
use subtle::ConstantTimeEq as _;
use tracing::instrument;

use crate::access::{
    hash_token, mint_token, on_scope_deleted_with_audit, ScopeAccess, TokenPolicyConfig,
    TokenPolicyStore,
};
use crate::audit_stream::{new_audit_event, AuditReaderRole, AuditStreamConfig, SecretAuditStream};
use crate::error::SecretsError;
use crate::manifest::{
    resolve_env_in_memory, resolve_env_in_memory_as_owner, ManifestFormat, SecretManifest,
};
use crate::migration::{VaultMigration, VaultMigrationConfig};
use crate::vault::{
    SecretName, SecretScope, SecretValue, SecretVaultManager, SecretVaultStore, VaultName,
};

/// Portable Hypertext Transfer Protocol (HTTP) JSON response returned by
/// [`SecretsServiceHandler::dispatch`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServiceResponse {
    /// HTTP status code (for example `200`, `201`, `400`, `401`, `403`, `404`, `409`).
    pub status: u16,
    /// Structured JavaScript Object Notation (JSON) response payload.
    pub body: serde_json::Value,
}

impl ServiceResponse {
    /// Build a JSON response with `status` and `body`.
    #[must_use]
    pub fn new(status: u16, body: serde_json::Value) -> Self {
        Self { status, body }
    }

    /// Build a structured error JSON response from [`SecretsError`].
    #[must_use]
    pub fn from_error(err: &SecretsError) -> Self {
        let status = match err {
            SecretsError::InvalidIdentifier(_)
            | SecretsError::InvalidVaultName(_)
            | SecretsError::MissingVaultName(_)
            | SecretsError::Manifest(_)
            | SecretsError::InvalidRequest(_)
            | SecretsError::Serialization(_) => 400,
            SecretsError::Unauthorized(_) => 401,
            SecretsError::Forbidden(_) | SecretsError::EnvironmentMismatch { .. } => 403,
            SecretsError::NotFound { .. }
            | SecretsError::VaultNotFound(_)
            | SecretsError::MissingMappedSecret { .. } => 404,
            SecretsError::VaultAlreadyExists(_) => 409,
            SecretsError::Migration(_)
            | SecretsError::Seal(_)
            | SecretsError::Storage(_)
            | SecretsError::KeyStore(_) => 500,
        };
        Self {
            status,
            body: json!({ "error": err.to_string() }),
        }
    }
}

#[derive(Deserialize)]
struct CreateVaultRequest {
    name: String,
    #[serde(default)]
    environment: Option<String>,
    #[serde(default)]
    active_kek_id: Option<String>,
}

#[derive(Deserialize)]
struct PutSecretRequest {
    value: String,
    #[serde(default)]
    tags: BTreeSet<String>,
}

#[derive(Deserialize)]
struct ResolveRequest {
    #[serde(default)]
    manifest_yaml: Option<String>,
    #[serde(default)]
    manifest_toml: Option<String>,
    #[serde(default)]
    manifest: Option<String>,
    #[serde(default)]
    format: Option<String>,
    #[serde(default)]
    env: String,
}

#[derive(Deserialize, Default)]
struct MigrateRequest {
    #[serde(default)]
    migration_id: Option<String>,
    #[serde(default)]
    from_kek_id: Option<String>,
    #[serde(default)]
    batch_size: Option<usize>,
    #[serde(default)]
    single_step: bool,
}

#[derive(Deserialize)]
struct CreateTokenRequest {
    subject: String,
    access: CreateTokenAccess,
}

#[derive(Deserialize)]
#[serde(tag = "mode", rename_all = "snake_case")]
enum CreateTokenAccess {
    All,
    Selected { scopes: BTreeSet<String> },
}

enum CallerIdentity {
    Owner { actor: String },
    Service { raw_token: String, subject: String },
}

/// Portable multi-vault internal secrets service dispatcher.
pub struct SecretsServiceHandler<S: SecretVaultStore, A: SecretAuditStream, P: TokenPolicyStore> {
    manager: Arc<SecretVaultManager<S, A>>,
    policy: Arc<P>,
    owner_token_hash: String,
    owner_actor: String,
    policy_config: TokenPolicyConfig,
    audit_config: AuditStreamConfig,
}

impl<S: SecretVaultStore, A: SecretAuditStream, P: TokenPolicyStore> std::fmt::Debug
    for SecretsServiceHandler<S, A, P>
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecretsServiceHandler")
            .field("owner_actor", &self.owner_actor)
            .field("policy_config", &self.policy_config)
            .field("audit_config", &self.audit_config)
            .finish_non_exhaustive()
    }
}

impl<S: SecretVaultStore, A: SecretAuditStream, P: TokenPolicyStore>
    SecretsServiceHandler<S, A, P>
{
    /// Create a new multi-vault internal secrets service dispatcher.
    ///
    /// `owner_token` is hashed immediately so the raw owner token is never held
    /// in struct memory.
    #[must_use]
    pub fn new(
        manager: Arc<SecretVaultManager<S, A>>,
        policy: Arc<P>,
        owner_token: &SecretValue,
        policy_config: TokenPolicyConfig,
        audit_config: AuditStreamConfig,
    ) -> Self {
        Self {
            manager,
            policy,
            owner_token_hash: hash_token(owner_token.expose()),
            owner_actor: "platform-owner".to_string(),
            policy_config,
            audit_config,
        }
    }

    /// Override the actor label recorded in audit events for platform owner calls.
    #[must_use]
    pub fn with_owner_actor(mut self, actor: impl Into<String>) -> Self {
        self.owner_actor = actor.into();
        self
    }

    fn is_owner_token(&self, raw_token: &str) -> bool {
        let candidate = hash_token(raw_token);
        candidate
            .as_bytes()
            .ct_eq(self.owner_token_hash.as_bytes())
            .into()
    }

    async fn authenticate_caller(
        &self,
        auth_bearer: Option<&str>,
    ) -> Result<CallerIdentity, SecretsError> {
        let raw = extract_bearer(auth_bearer)
            .ok_or_else(|| SecretsError::Unauthorized("missing bearer token".to_string()))?;
        if self.is_owner_token(raw) {
            return Ok(CallerIdentity::Owner {
                actor: self.owner_actor.clone(),
            });
        }
        let record = self.policy.authenticate(raw).await?;
        Ok(CallerIdentity::Service {
            raw_token: raw.to_string(),
            subject: record.subject,
        })
    }

    async fn authorize_scope(
        &self,
        caller: &CallerIdentity,
        vault: &VaultName,
        scope: &str,
    ) -> Result<String, SecretsError> {
        match caller {
            CallerIdentity::Owner { actor } => Ok(actor.clone()),
            CallerIdentity::Service { raw_token, .. } => {
                let record = self.policy.authorize(raw_token, vault, scope).await?;
                Ok(record.subject)
            }
        }
    }

    /// Dispatch one internal service request and return a portable JSON response.
    #[instrument(skip(self, auth_bearer, body, ctx), fields(method, path))]
    pub async fn dispatch(
        &self,
        method: &str,
        path: &str,
        auth_bearer: Option<&str>,
        body: &[u8],
        ctx: &Ctx,
    ) -> ServiceResponse {
        match self
            .dispatch_inner(method, path, auth_bearer, body, ctx)
            .await
        {
            Ok(response) => response,
            Err(err) => ServiceResponse::from_error(&err),
        }
    }

    async fn dispatch_inner(
        &self,
        method: &str,
        path: &str,
        auth_bearer: Option<&str>,
        body: &[u8],
        ctx: &Ctx,
    ) -> Result<ServiceResponse, SecretsError> {
        let caller = self.authenticate_caller(auth_bearer).await?;
        let (clean_path, query) = path.split_once('?').unwrap_or((path, ""));
        let segments: Vec<&str> = clean_path
            .trim_matches('/')
            .split('/')
            .filter(|segment| !segment.is_empty())
            .collect();

        match (method, segments.as_slice()) {
            ("POST", ["internal", "vaults"]) => self.handle_create_vault(&caller, body).await,
            ("GET", ["internal", "vaults"]) => self.handle_list_vaults(&caller).await,
            ("POST", ["internal", "vaults", vault_raw, "secrets", "resolve"]) => {
                self.handle_resolve(&caller, vault_raw, body, ctx).await
            }
            ("PUT", ["internal", "vaults", vault_raw, "secrets", scope_raw, name_raw]) => {
                self.handle_put_secret(&caller, vault_raw, scope_raw, name_raw, body)
                    .await
            }
            ("GET", ["internal", "vaults", vault_raw, "secrets", scope_raw, name_raw]) => {
                self.handle_get_secret(&caller, vault_raw, scope_raw, name_raw)
                    .await
            }
            ("DELETE", ["internal", "vaults", vault_raw, "secrets", scope_raw, name_raw]) => {
                self.handle_delete_secret(&caller, vault_raw, scope_raw, name_raw)
                    .await
            }
            ("GET", ["internal", "vaults", vault_raw, "secrets", scope_raw]) => {
                self.handle_list_scope(&caller, vault_raw, scope_raw, query)
                    .await
            }
            ("POST", ["internal", "vaults", vault_raw, "tokens"]) => {
                self.handle_create_token(&caller, vault_raw, body, ctx)
                    .await
            }
            ("DELETE", ["internal", "vaults", vault_raw, "scopes", scope_raw]) => {
                self.handle_delete_scope(&caller, vault_raw, scope_raw, ctx)
                    .await
            }
            ("POST", ["internal", "vaults", vault_raw, "migrate"]) => {
                self.handle_vault_migrate(&caller, vault_raw, body, ctx)
                    .await
            }
            ("GET", ["internal", "vaults", vault_raw, "audit"]) => {
                self.handle_read_audit(&caller, vault_raw, query).await
            }
            _ => Ok(ServiceResponse::new(
                404,
                json!({ "error": "route not found" }),
            )),
        }
    }

    async fn handle_create_vault(
        &self,
        caller: &CallerIdentity,
        body: &[u8],
    ) -> Result<ServiceResponse, SecretsError> {
        let CallerIdentity::Owner { actor } = caller else {
            return Err(SecretsError::Forbidden(
                "only the platform owner can create named vaults".to_string(),
            ));
        };
        let req: CreateVaultRequest = serde_json::from_slice(body).map_err(|e| {
            SecretsError::InvalidRequest(format!("invalid create vault payload: {e}"))
        })?;
        let name = VaultName::new(req.name.trim())?;
        let record = self
            .manager
            .create_vault(actor, name, req.environment, req.active_kek_id)
            .await?;
        let table_name = record.name.sql_table_name();
        Ok(ServiceResponse::new(
            201,
            json!({
                "vault": record,
                "table_name": table_name,
            }),
        ))
    }

    async fn handle_list_vaults(
        &self,
        caller: &CallerIdentity,
    ) -> Result<ServiceResponse, SecretsError> {
        let CallerIdentity::Owner { .. } = caller else {
            return Err(SecretsError::Forbidden(
                "only the platform owner can list named vaults".to_string(),
            ));
        };
        let vaults = self.manager.list_vaults().await?;
        Ok(ServiceResponse::new(200, json!({ "vaults": vaults })))
    }

    async fn handle_put_secret(
        &self,
        caller: &CallerIdentity,
        vault_raw: &str,
        scope_raw: &str,
        name_raw: &str,
        body: &[u8],
    ) -> Result<ServiceResponse, SecretsError> {
        let vault_name = VaultName::new(vault_raw)?;
        let scope = SecretScope::new(scope_raw)?;
        let name = SecretName::new(name_raw)?;
        let actor = self
            .authorize_scope(caller, &vault_name, scope.as_str())
            .await?;
        let req: PutSecretRequest = serde_json::from_slice(body)
            .map_err(|e| SecretsError::InvalidRequest(format!("invalid put payload: {e}")))?;
        let vault = self.manager.open_vault(&vault_name).await?;
        let secret = SecretValue::new(req.value);
        let meta = vault
            .put_secret_with_tags(&actor, &scope, &name, &secret, req.tags)
            .await?;
        Ok(ServiceResponse::new(200, json!({ "meta": meta })))
    }

    async fn handle_get_secret(
        &self,
        caller: &CallerIdentity,
        vault_raw: &str,
        scope_raw: &str,
        name_raw: &str,
    ) -> Result<ServiceResponse, SecretsError> {
        let vault_name = VaultName::new(vault_raw)?;
        let scope = SecretScope::new(scope_raw)?;
        let name = SecretName::new(name_raw)?;
        let actor = self
            .authorize_scope(caller, &vault_name, scope.as_str())
            .await?;
        let vault = self.manager.open_vault(&vault_name).await?;
        let secret = vault.get_secret(&actor, &scope, &name).await?;
        Ok(ServiceResponse::new(
            200,
            json!({
                "vault": vault_name.as_str(),
                "scope": scope.as_str(),
                "name": name.as_str(),
                "value": secret.expose(),
            }),
        ))
    }

    async fn handle_delete_secret(
        &self,
        caller: &CallerIdentity,
        vault_raw: &str,
        scope_raw: &str,
        name_raw: &str,
    ) -> Result<ServiceResponse, SecretsError> {
        let vault_name = VaultName::new(vault_raw)?;
        let scope = SecretScope::new(scope_raw)?;
        let name = SecretName::new(name_raw)?;
        let actor = self
            .authorize_scope(caller, &vault_name, scope.as_str())
            .await?;
        let vault = self.manager.open_vault(&vault_name).await?;
        let deleted = vault.delete_secret(&actor, &scope, &name).await?;
        Ok(ServiceResponse::new(
            200,
            json!({
                "vault": vault_name.as_str(),
                "deleted": deleted,
            }),
        ))
    }

    async fn handle_list_scope(
        &self,
        caller: &CallerIdentity,
        vault_raw: &str,
        scope_raw: &str,
        query: &str,
    ) -> Result<ServiceResponse, SecretsError> {
        let vault_name = VaultName::new(vault_raw)?;
        let scope = SecretScope::new(scope_raw)?;
        let actor = self
            .authorize_scope(caller, &vault_name, scope.as_str())
            .await?;
        let tag_filter = parse_tag_query(query)?;
        let vault = self.manager.open_vault(&vault_name).await?;
        let secrets = vault
            .list_metadata(&actor, &scope, tag_filter.as_deref())
            .await?;
        Ok(ServiceResponse::new(
            200,
            json!({
                "vault": vault_name.as_str(),
                "secrets": secrets,
            }),
        ))
    }

    async fn handle_resolve(
        &self,
        caller: &CallerIdentity,
        vault_raw: &str,
        body: &[u8],
        ctx: &Ctx,
    ) -> Result<ServiceResponse, SecretsError> {
        let vault_name = VaultName::new(vault_raw)?;
        if let CallerIdentity::Service { raw_token, .. } = caller {
            let _ = self.policy.authorize_vault(raw_token, &vault_name).await?;
        }
        let vault = self.manager.open_vault(&vault_name).await?;
        let req: ResolveRequest = serde_json::from_slice(body)
            .map_err(|e| SecretsError::InvalidRequest(format!("invalid resolve payload: {e}")))?;

        // Enforce the vault-level environment lock before reading any secrets.
        vault.check_environment_lock(&req.env).await?;

        let manifest = parse_resolve_manifest(&req)?;
        let (actor, resolved) = match caller {
            CallerIdentity::Owner { actor } => (
                actor.as_str(),
                resolve_env_in_memory_as_owner(&manifest, &req.env, actor, &vault).await?,
            ),
            CallerIdentity::Service { raw_token, subject } => (
                subject.as_str(),
                resolve_env_in_memory(&manifest, &req.env, &vault, self.policy.as_ref(), raw_token)
                    .await?,
            ),
        };
        let env_scope = if req.env.trim().is_empty() {
            "shared"
        } else {
            req.env.trim()
        };
        let event = new_audit_event(
            ctx,
            vault_name.as_str(),
            actor,
            "secret.resolve",
            env_scope,
            None,
            "ok",
            Some(format!("resolved_vars={}", resolved.len())),
        );
        self.manager.audit().append(event).await?;
        let mut env_map = serde_json::Map::new();
        for (key, value) in resolved.iter() {
            env_map.insert(
                key.to_string(),
                serde_json::Value::String(value.to_string()),
            );
        }
        Ok(ServiceResponse::new(
            200,
            json!({
                "vault": vault_name.as_str(),
                "env_name": env_scope,
                "env": serde_json::Value::Object(env_map),
            }),
        ))
    }

    async fn handle_vault_migrate(
        &self,
        caller: &CallerIdentity,
        vault_raw: &str,
        body: &[u8],
        ctx: &Ctx,
    ) -> Result<ServiceResponse, SecretsError> {
        let CallerIdentity::Owner { actor } = caller else {
            return Err(SecretsError::Forbidden(
                "only the platform owner can run vault key rotation".to_string(),
            ));
        };
        let vault_name = VaultName::new(vault_raw)?;
        let vault = self.manager.open_vault(&vault_name).await?;
        let req: MigrateRequest = if body.is_empty() {
            MigrateRequest::default()
        } else {
            serde_json::from_slice(body).map_err(|e| {
                SecretsError::InvalidRequest(format!("invalid migrate payload: {e}"))
            })?
        };
        let old_sealer = if let Some(from_id) = req.from_kek_id.as_deref() {
            vault
                .previous_sealers()
                .iter()
                .find(|sealer| sealer.accepts_kek_id(from_id))
                .ok_or_else(|| {
                    SecretsError::Migration(format!(
                        "no previous Key Encryption Key (KEK) sealer registered for {from_id} in vault {vault_name}"
                    ))
                })?
        } else {
            vault.previous_sealers().first().ok_or_else(|| {
                SecretsError::Migration(format!(
                    "no previous Key Encryption Key (KEK) sealer configured for rotation in vault {vault_name}"
                ))
            })?
        };
        let new_sealer = vault.sealer();
        let target_kek_id = new_sealer.kek_id();
        let migration_id = req
            .migration_id
            .filter(|id| !id.trim().is_empty())
            .unwrap_or_else(|| format!("rotate:{}:{target_kek_id}", old_sealer.kek_id()));
        let mut config = VaultMigrationConfig::default();
        if let Some(batch_size) = req.batch_size {
            config = config.with_batch_size(batch_size);
        }
        let state = if req.single_step {
            VaultMigration::run_step(
                &vault_name,
                &migration_id,
                vault.store().as_ref(),
                old_sealer.as_ref(),
                new_sealer.as_ref(),
                target_kek_id,
                &config,
                ctx,
            )
            .await?
        } else {
            VaultMigration::run_to_completion(
                &vault_name,
                &migration_id,
                vault.store().as_ref(),
                old_sealer.as_ref(),
                new_sealer.as_ref(),
                target_kek_id,
                &config,
                ctx,
            )
            .await?
        };
        let event = new_audit_event(
            ctx,
            vault_name.as_str(),
            actor,
            "vault.migrate",
            "*",
            None,
            "ok",
            Some(format!(
                "migration_id={} from={} to={} migrated={}",
                state.migration_id, state.from_kek_id, state.to_kek_id, state.migrated_count
            )),
        );
        self.manager.audit().append(event).await?;
        Ok(ServiceResponse::new(
            200,
            json!({
                "vault": vault_name.as_str(),
                "migration": state,
            }),
        ))
    }

    async fn handle_create_token(
        &self,
        caller: &CallerIdentity,
        vault_raw: &str,
        body: &[u8],
        ctx: &Ctx,
    ) -> Result<ServiceResponse, SecretsError> {
        let CallerIdentity::Owner { actor } = caller else {
            return Err(SecretsError::Forbidden(
                "only the platform owner can create secret access tokens".to_string(),
            ));
        };
        let vault_name = VaultName::new(vault_raw)?;
        if self.manager.get_vault_record(&vault_name).await?.is_none() {
            return Err(SecretsError::VaultNotFound(vault_name.as_str().to_string()));
        }
        let req: CreateTokenRequest = serde_json::from_slice(body)
            .map_err(|e| SecretsError::InvalidRequest(format!("invalid token payload: {e}")))?;
        let access = match req.access {
            CreateTokenAccess::All => ScopeAccess::All,
            CreateTokenAccess::Selected { scopes } => ScopeAccess::Selected(scopes),
        };
        let issued = mint_token(
            vault_name.clone(),
            req.subject,
            access,
            &self.policy_config,
            ctx,
        )?;
        self.policy.create_token(&issued.record).await?;
        let event = new_audit_event(
            ctx,
            vault_name.as_str(),
            actor,
            "token.create",
            "*",
            None,
            "ok",
            Some(format!(
                "token_id={} subject={}",
                issued.record.token_id, issued.record.subject
            )),
        );
        self.manager.audit().append(event).await?;
        Ok(ServiceResponse::new(
            201,
            json!({
                "token_id": issued.record.token_id,
                "vault": issued.record.vault.as_str(),
                "token": issued.raw_token.expose(),
                "subject": issued.record.subject,
                "access": issued.record.access,
            }),
        ))
    }

    async fn handle_delete_scope(
        &self,
        caller: &CallerIdentity,
        vault_raw: &str,
        scope_raw: &str,
        ctx: &Ctx,
    ) -> Result<ServiceResponse, SecretsError> {
        let CallerIdentity::Owner { actor } = caller else {
            return Err(SecretsError::Forbidden(
                "only the platform owner can delete secret scopes".to_string(),
            ));
        };
        let vault_name = VaultName::new(vault_raw)?;
        if self.manager.get_vault_record(&vault_name).await?.is_none() {
            return Err(SecretsError::VaultNotFound(vault_name.as_str().to_string()));
        }
        let scope = SecretScope::new(scope_raw)?;
        let deleted_secrets = self
            .manager
            .store()
            .delete_scope(&vault_name, &scope)
            .await?;
        let revoked_tokens = on_scope_deleted_with_audit(
            self.policy.as_ref(),
            self.manager.audit().as_ref(),
            &vault_name,
            actor,
            scope.as_str(),
            ctx,
        )
        .await?;
        let event = new_audit_event(
            ctx,
            vault_name.as_str(),
            actor,
            "scope.delete",
            scope.as_str(),
            None,
            "ok",
            Some(format!(
                "deleted_secrets={deleted_secrets} revoked_tokens={}",
                revoked_tokens.len()
            )),
        );
        self.manager.audit().append(event).await?;
        let revoked_token_ids: Vec<&str> = revoked_tokens
            .iter()
            .map(|token| token.token_id.as_str())
            .collect();
        Ok(ServiceResponse::new(
            200,
            json!({
                "vault": vault_name.as_str(),
                "scope": scope.as_str(),
                "deleted_secrets": deleted_secrets,
                "revoked_token_ids": revoked_token_ids,
            }),
        ))
    }

    async fn handle_read_audit(
        &self,
        caller: &CallerIdentity,
        vault_raw: &str,
        query: &str,
    ) -> Result<ServiceResponse, SecretsError> {
        let vault_name = VaultName::new(vault_raw)?;
        let role = match caller {
            CallerIdentity::Owner { .. } => AuditReaderRole::PlatformOwner,
            CallerIdentity::Service { .. } => AuditReaderRole::ServiceCaller,
        };
        let (since_seq, limit) = parse_audit_query(query, self.audit_config.default_read_limit)?;
        // Enforce owner-only read before checking vault existence so service callers always get 403.
        let events = self
            .manager
            .audit()
            .read_vault_events(role, &vault_name, since_seq, limit)
            .await?;
        if self.manager.get_vault_record(&vault_name).await?.is_none() {
            return Err(SecretsError::VaultNotFound(vault_name.as_str().to_string()));
        }
        Ok(ServiceResponse::new(
            200,
            json!({
                "vault": vault_name.as_str(),
                "events": events,
            }),
        ))
    }
}

fn parse_resolve_manifest(req: &ResolveRequest) -> Result<SecretManifest, SecretsError> {
    let field_count = usize::from(req.manifest_yaml.is_some())
        + usize::from(req.manifest_toml.is_some())
        + usize::from(req.manifest.is_some());
    if field_count == 0 {
        return Err(SecretsError::InvalidRequest(
            "resolve payload requires 'manifest_yaml', 'manifest_toml', or 'manifest'".to_string(),
        ));
    }
    if field_count > 1 {
        return Err(SecretsError::InvalidRequest(
            "resolve payload must provide only one manifest field".to_string(),
        ));
    }
    if let Some(yaml) = req.manifest_yaml.as_deref() {
        return SecretManifest::parse_yaml(yaml);
    }
    if let Some(toml_content) = req.manifest_toml.as_deref() {
        return SecretManifest::parse_toml(toml_content);
    }
    let content = req.manifest.as_deref().unwrap_or_default();
    let format = match req.format.as_deref() {
        Some(ext) => ManifestFormat::from_extension(ext)?,
        None => ManifestFormat::Yaml,
    };
    SecretManifest::parse_str(content, format)
}

fn extract_bearer(header: Option<&str>) -> Option<&str> {
    let raw = header?.trim();
    if raw.is_empty() {
        return None;
    }
    if let Some(stripped) = raw
        .strip_prefix("Bearer ")
        .or_else(|| raw.strip_prefix("bearer "))
    {
        let token = stripped.trim();
        return (!token.is_empty()).then_some(token);
    }
    Some(raw)
}

fn parse_tag_query(query: &str) -> Result<Option<String>, SecretsError> {
    let mut tag = None;
    for pair in query.split('&').filter(|segment| !segment.is_empty()) {
        let Some((key, value)) = pair.split_once('=') else {
            return Err(SecretsError::InvalidRequest(format!(
                "invalid query parameter {pair:?}"
            )));
        };
        if key == "tag" && !value.trim().is_empty() {
            tag = Some(value.trim().to_string());
        }
    }
    Ok(tag)
}

fn parse_audit_query(query: &str, default_limit: usize) -> Result<(u64, usize), SecretsError> {
    let mut since_seq = 0u64;
    let mut limit = default_limit;
    for pair in query.split('&').filter(|segment| !segment.is_empty()) {
        let Some((key, value)) = pair.split_once('=') else {
            return Err(SecretsError::InvalidRequest(format!(
                "invalid query parameter {pair:?}"
            )));
        };
        match key {
            "since_seq" => {
                since_seq = value.parse::<u64>().map_err(|_| {
                    SecretsError::InvalidRequest(format!("invalid since_seq {value:?}"))
                })?;
            }
            "limit" => {
                limit = value.parse::<usize>().map_err(|_| {
                    SecretsError::InvalidRequest(format!("invalid limit {value:?}"))
                })?;
            }
            _ => {}
        }
    }
    Ok((since_seq, limit))
}
