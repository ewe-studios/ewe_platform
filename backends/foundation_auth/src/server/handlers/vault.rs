//! HTTP/JSON handlers for write-only vaults and social provider credential setup.
//!
//! All secret values are write-only. Every `GET`, `POST`, and `PUT` response
//! returns only non-secret metadata with a fixed masked value.

use std::sync::Arc;

use foundation_context::Ctx;
use foundation_db::{DataValue, KeyValueStore, QueryStore};
use foundation_email::EmailSender;
use foundation_http::SimpleIncomingRequest;
use futures_lite::StreamExt;
use serde::Deserialize;
use tracing::instrument;

use crate::company_access::{AccountId, TenantId, TenantStatus};
use crate::delegated_admin::{DelegatedAdminService, SqlDelegatedAdminService};
use crate::manage_company_members::InvitationConfig;
use crate::ownership::UserId;
use crate::server::config::IdpConfig;
use crate::server::models::provider::{ProviderMapping, ProviderType, UpstreamProvider};
use crate::server::models::sign_in_policy::SignInMethod;
use crate::server::models::vault::{
    SocialProviderSetupResponse, UpdateVaultSecretRequest, UpsertSocialProviderRequest, VaultError,
    VaultScope, WriteVaultSecretRequest, DEFAULT_SECRET_CATEGORY, MASKED_SECRET_VALUE,
};
use crate::server::services::tenant_cedar::{
    is_delegated_admin_action_allowed, is_super_admin, is_tenant_action_allowed, is_tenant_owner,
    load_tenant_status,
};
use crate::server::services::{
    canonical_provider_slug, social_provider_vault_keys, AuthVaultService, SignInPolicyService,
};
use crate::server::storage::HandlerStorage;
use crate::shared::clock::now_millis;

use super::core::{HandlerResponse, IdpError};
use super::policy::CallerIdentity;

const SOCIAL_CATEGORY: &str = "social_provider";

#[derive(Debug, Deserialize)]
struct DeleteVaultQueryBody {
    #[serde(default)]
    key: Option<String>,
    #[serde(default)]
    vault_scope: Option<String>,
}

fn body_text(req: &SimpleIncomingRequest) -> String {
    match req.body.as_ref() {
        Some(foundation_netio::shared::http::SendSafeBody::Text(t)) => t.clone(),
        Some(foundation_netio::shared::http::SendSafeBody::Bytes(b)) => {
            String::from_utf8_lossy(b).to_string()
        }
        _ => String::new(),
    }
}

fn parse_json<T: for<'de> Deserialize<'de>>(req: &SimpleIncomingRequest) -> Result<T, IdpError> {
    let text = body_text(req);
    serde_json::from_str(&text).map_err(|e| IdpError::BadRequest(format!("Invalid JSON: {e}")))
}

fn extract_query_param(url: &str, key: &str) -> Option<String> {
    let query = url.split('?').nth(1)?;
    query.split('&').find_map(|pair| {
        let mut parts = pair.splitn(2, '=');
        let k = parts.next()?;
        let v = parts.next().unwrap_or("");
        let decoded_k = urlencoding::decode(k).ok()?;
        if decoded_k == key {
            Some(urlencoding::decode(v).ok()?.into_owned())
        } else {
            None
        }
    })
}

fn path_without_query(url: &str) -> &str {
    url.split('?').next().unwrap_or(url)
}

fn extract_tenant_id(url: &str) -> Result<TenantId, IdpError> {
    let rest = path_without_query(url)
        .strip_prefix("/api/auth/tenants/")
        .ok_or_else(|| IdpError::BadRequest("Missing tenant ID".into()))?;
    let id = rest.split('/').next().unwrap_or("");
    if id.is_empty() {
        return Err(IdpError::BadRequest("Missing tenant ID".into()));
    }
    Ok(TenantId::new(id))
}

fn extract_admin_vault_key(url: &str) -> Result<String, IdpError> {
    let rest = path_without_query(url)
        .strip_prefix("/api/auth/admin/vault/")
        .ok_or_else(|| IdpError::BadRequest("Missing secret key".into()))?;
    let raw = rest.split('/').next().unwrap_or("");
    if raw.is_empty() {
        return Err(IdpError::BadRequest("Missing secret key".into()));
    }
    urlencoding::decode(raw)
        .map(std::borrow::Cow::into_owned)
        .map_err(|e| IdpError::BadRequest(format!("Invalid secret key encoding: {e}")))
}

fn extract_tenant_vault_key(url: &str) -> Result<(TenantId, String), IdpError> {
    let rest = path_without_query(url)
        .strip_prefix("/api/auth/tenants/")
        .ok_or_else(|| IdpError::BadRequest("Missing tenant ID".into()))?;
    let mut parts = rest.split('/');
    let tid = parts.next().unwrap_or("");
    let segment = parts.next().unwrap_or("");
    let raw_key = parts.next().unwrap_or("");
    if tid.is_empty() || segment != "vault" || raw_key.is_empty() {
        return Err(IdpError::BadRequest("Invalid tenant vault path".into()));
    }
    let key = urlencoding::decode(raw_key)
        .map(std::borrow::Cow::into_owned)
        .map_err(|e| IdpError::BadRequest(format!("Invalid secret key encoding: {e}")))?;
    Ok((TenantId::new(tid), key))
}

fn extract_admin_provider_slug(url: &str) -> Result<String, IdpError> {
    let rest = path_without_query(url)
        .strip_prefix("/api/auth/admin/security/providers/")
        .ok_or_else(|| IdpError::BadRequest("Missing provider ID".into()))?;
    let raw = rest.split('/').next().unwrap_or("");
    if raw.is_empty() {
        return Err(IdpError::BadRequest("Missing provider ID".into()));
    }
    Ok(raw.to_string())
}

fn extract_tenant_provider_slug(url: &str) -> Result<(TenantId, String), IdpError> {
    let rest = path_without_query(url)
        .strip_prefix("/api/auth/tenants/")
        .ok_or_else(|| IdpError::BadRequest("Missing tenant ID".into()))?;
    let mut parts = rest.split('/');
    let tid = parts.next().unwrap_or("");
    let segment = parts.next().unwrap_or("");
    let raw_provider = parts.next().unwrap_or("");
    if tid.is_empty() || segment != "providers" || raw_provider.is_empty() {
        return Err(IdpError::BadRequest("Invalid tenant provider path".into()));
    }
    Ok((TenantId::new(tid), raw_provider.to_string()))
}

fn map_vault_error(err: VaultError) -> Result<HandlerResponse, IdpError> {
    let (status, code) = err.http_status_and_code();
    match err {
        VaultError::KeyUnavailable => Err(IdpError::ServiceUnavailable(err.to_string())),
        VaultError::Crypto(msg) | VaultError::Storage(msg) => Err(IdpError::Internal(msg)),
        other => Ok(HandlerResponse::error(status, code, other.to_string())),
    }
}

async fn has_super_admin_record(store: &dyn QueryStore) -> Result<bool, IdpError> {
    let mut stream = store
        .query(
            "SELECT singleton FROM super_admin WHERE singleton = 1 LIMIT 1",
            &[],
        )
        .await
        .map_err(|e| IdpError::Internal(e.to_string()))?;
    match stream.next().await {
        Some(Ok(_)) => Ok(true),
        Some(Err(e)) => Err(IdpError::Internal(e.to_string())),
        None => Ok(false),
    }
}

async fn is_instance_super_admin(
    store: &dyn QueryStore,
    caller: &CallerIdentity,
) -> Result<bool, IdpError> {
    if is_super_admin(store, &caller.subject)
        .await
        .map_err(IdpError::Internal)?
    {
        return Ok(true);
    }
    if caller.is_admin && !has_super_admin_record(store).await? {
        return Ok(true);
    }
    Ok(false)
}

async fn require_super_admin(
    store: &dyn QueryStore,
    caller: &CallerIdentity,
) -> Result<(), IdpError> {
    if is_instance_super_admin(store, caller).await? {
        Ok(())
    } else {
        Err(IdpError::Forbidden("SuperAdmin privilege required".into()))
    }
}

async fn resolve_caller_tenant_account(
    store: &dyn QueryStore,
    main_user_id: &str,
    tenant: &TenantId,
) -> Result<AccountId, IdpError> {
    let mut stream = store
        .query(
            "SELECT local_account_id FROM tenant_user_links WHERE main_user_id = ? AND tenant_id = ?",
            &[
                DataValue::Text(main_user_id.to_string()),
                DataValue::Text(tenant.as_str().to_string()),
            ],
        )
        .await
        .map_err(|e| IdpError::Internal(e.to_string()))?;
    match stream.next().await {
        Some(Ok(row)) => {
            let local_id: String = row
                .get_by_name("local_account_id")
                .map_err(|e| IdpError::Internal(e.to_string()))?;
            Ok(AccountId::new(&local_id))
        }
        Some(Err(e)) => Err(IdpError::Internal(e.to_string())),
        None => Ok(AccountId::new(main_user_id)),
    }
}

/// Check whether a `DelegatedAdmin` holds an active assignment for `tenant`
/// and satisfies the requested Cedar action.
async fn is_scoped_delegated_admin_allowed(
    config: &IdpConfig,
    store: &Arc<dyn QueryStore>,
    email_sender: Option<&Arc<dyn EmailSender>>,
    caller: &CallerIdentity,
    tenant: &TenantId,
    ctx: &Ctx,
    actions: &[&str],
) -> Result<bool, IdpError> {
    let sender: Arc<dyn EmailSender> = email_sender
        .cloned()
        .unwrap_or_else(|| Arc::new(foundation_email::MemoryEmailSender::new()));
    let inv_cfg = InvitationConfig::default()
        .with_ttl_seconds(config.tenant_invitation_ttl_seconds)
        .with_from_address(config.effective_email_from());
    let delegated = SqlDelegatedAdminService::new(Arc::clone(store), sender, ctx.clone(), inv_cfg);
    let user_id = UserId::new(&caller.subject);
    let has_scope = delegated
        .has_delegated_scope_for(&user_id, tenant)
        .await
        .map_err(|e| IdpError::Internal(e.to_string()))?;
    if !has_scope {
        return Ok(false);
    }
    let status = load_tenant_status(store.as_ref(), tenant)
        .await
        .map_err(IdpError::Internal)?;
    if status != Some(TenantStatus::Active) {
        return Ok(false);
    }
    let actor = AccountId::new(&caller.subject);
    for action in actions {
        if is_delegated_admin_action_allowed(store.as_ref(), tenant, &actor, action)
            .await
            .map_err(IdpError::Internal)?
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Authorize direct tenant vault endpoints (`/api/auth/tenants/{tenant_id}/vault*`).
///
/// Only `SuperAdmin` or an assigned `DelegatedAdmin` with explicit Cedar
/// `read_vault` (for reads) or `manage_vault` (for writes/reads) permission is
/// allowed. `TenantOwner`, tenant `Administrator`, and `OrdinaryMember` always
/// receive `403 Forbidden`.
async fn authorize_tenant_vault_access(
    config: &IdpConfig,
    store: &Arc<dyn QueryStore>,
    email_sender: Option<&Arc<dyn EmailSender>>,
    caller: &CallerIdentity,
    tenant: &TenantId,
    ctx: &Ctx,
    write: bool,
) -> Result<(), IdpError> {
    if is_instance_super_admin(store.as_ref(), caller).await? {
        return Ok(());
    }
    let actions: &[&str] = if write {
        &["manage_vault"]
    } else {
        &["read_vault", "manage_vault"]
    };
    if is_scoped_delegated_admin_allowed(config, store, email_sender, caller, tenant, ctx, actions)
        .await?
    {
        return Ok(());
    }
    Err(IdpError::Forbidden(
        "SuperAdmin or vault-scoped DelegatedAdmin privilege required for this tenant vault".into(),
    ))
}

/// Authorize write-only social provider setup endpoints
/// (`/api/auth/tenants/{tenant_id}/providers/{provider}`).
///
/// Allows `SuperAdmin`, `TenantOwner`, tenant `Administrator`, or an assigned
/// `DelegatedAdmin` permitted for `manage_sign_in_methods` or `manage_vault`.
async fn authorize_tenant_provider_admin(
    config: &IdpConfig,
    store: &Arc<dyn QueryStore>,
    email_sender: Option<&Arc<dyn EmailSender>>,
    caller: &CallerIdentity,
    tenant: &TenantId,
    ctx: &Ctx,
) -> Result<(), IdpError> {
    if is_instance_super_admin(store.as_ref(), caller).await? {
        return Ok(());
    }
    let actor = resolve_caller_tenant_account(store.as_ref(), &caller.subject, tenant).await?;
    if is_tenant_owner(store.as_ref(), tenant, &actor)
        .await
        .map_err(IdpError::Internal)?
    {
        return Ok(());
    }
    if is_tenant_action_allowed(store.as_ref(), tenant, &actor, "tenant_admin")
        .await
        .map_err(IdpError::Internal)?
    {
        return Ok(());
    }
    if is_scoped_delegated_admin_allowed(
        config,
        store,
        email_sender,
        caller,
        tenant,
        ctx,
        &["manage_sign_in_methods", "manage_vault"],
    )
    .await?
    {
        return Ok(());
    }
    Err(IdpError::Forbidden(
        "not authorized to configure social providers for this tenant".into(),
    ))
}

async fn tenant_exists(store: &dyn QueryStore, tenant_id: &str) -> Result<bool, IdpError> {
    let mut stream = store
        .query(
            "SELECT id FROM tenants WHERE id = ? LIMIT 1",
            &[DataValue::Text(tenant_id.to_string())],
        )
        .await
        .map_err(|e| IdpError::Internal(e.to_string()))?;
    match stream.next().await {
        Some(Ok(_)) => Ok(true),
        Some(Err(e)) => Err(IdpError::Internal(e.to_string())),
        None => Ok(false),
    }
}

fn resolve_admin_scope(
    req: &SimpleIncomingRequest,
    body_scope: Option<&str>,
) -> Result<VaultScope, IdpError> {
    let query_scope = extract_query_param(&req.request_url.url, "scope")
        .or_else(|| extract_query_param(&req.request_url.url, "vault_scope"));
    let raw = match (query_scope.as_deref(), body_scope) {
        (Some(q), Some(b)) if q.trim() != b.trim() => {
            return Err(IdpError::BadRequest(
                "query scope and body vault_scope do not match".into(),
            ));
        }
        (Some(q), _) => q,
        (None, Some(b)) => b,
        (None, None) => "platform",
    };
    VaultScope::parse(raw).map_err(|e| IdpError::BadRequest(e.to_string()))
}

fn enforce_tenant_scope_only(
    tenant: &TenantId,
    req: &SimpleIncomingRequest,
    body_scope: Option<&str>,
) -> Result<VaultScope, IdpError> {
    let expected = format!("tenant:{}", tenant.as_str());
    let query_scope = extract_query_param(&req.request_url.url, "scope")
        .or_else(|| extract_query_param(&req.request_url.url, "vault_scope"));
    if let Some(q) = query_scope.as_deref() {
        if q.trim() != expected {
            return Err(IdpError::Forbidden(
                "cross-scope vault access is forbidden".into(),
            ));
        }
    }
    if let Some(b) = body_scope {
        if b.trim() != expected {
            return Err(IdpError::Forbidden(
                "cross-scope vault access is forbidden".into(),
            ));
        }
    }
    VaultScope::tenant(tenant.as_str()).map_err(|e| IdpError::BadRequest(e.to_string()))
}

fn vault_service<KV: KeyValueStore + Clone>(
    config: &IdpConfig,
    storage: &HandlerStorage<KV>,
    ctx: &Ctx,
) -> AuthVaultService {
    AuthVaultService::new(
        Arc::clone(&storage.query_store),
        config.vault_keys.clone(),
        ctx.clone(),
    )
}

fn build_provider_metadata(
    canonical: &str,
    payload: &UpsertSocialProviderRequest,
) -> Result<UpstreamProvider, IdpError> {
    let client_id = payload.client_id.trim();
    if client_id.is_empty() {
        return Err(IdpError::BadRequest("client_id must not be empty".into()));
    }
    let mut provider = match canonical {
        "google" => UpstreamProvider::google(client_id),
        "facebook" => UpstreamProvider::facebook(client_id),
        "x" => UpstreamProvider::x(client_id),
        other => {
            let provider_type = match payload.provider_type.as_deref() {
                Some("oauth2") => ProviderType::Oauth2,
                Some("oidc") | None => ProviderType::Oidc,
                Some(bad) => {
                    return Err(IdpError::BadRequest(format!(
                        "unsupported provider_type: {bad}"
                    )));
                }
            };
            UpstreamProvider {
                id: other.to_string(),
                name: payload
                    .name
                    .clone()
                    .unwrap_or_else(|| other.to_string()),
                provider_type,
                client_id: client_id.to_string(),
                client_secret_ciphertext: None,
                encryption_key_id: "vault".to_string(),
                authorization_url: None,
                token_url: None,
                userinfo_url: None,
                discovery_url: None,
                scopes: vec!["openid".into(), "email".into(), "profile".into()],
                is_active: payload.enabled,
                mapping_config: ProviderMapping::default(),
                created_at: 0,
                updated_at: 0,
            }
        }
    };
    if let Some(ref name) = payload.name {
        if !name.trim().is_empty() {
            provider.name = name.trim().to_string();
        }
    }
    if let Some(ref pt) = payload.provider_type {
        provider.provider_type = match pt.as_str() {
            "oidc" => ProviderType::Oidc,
            "oauth2" => ProviderType::Oauth2,
            other => {
                return Err(IdpError::BadRequest(format!(
                    "unsupported provider_type: {other}"
                )));
            }
        };
    }
    if payload.discovery_url.is_some() {
        provider.discovery_url = payload.discovery_url.clone().filter(|s| !s.trim().is_empty());
    }
    if payload.authorization_url.is_some() {
        provider.authorization_url = payload
            .authorization_url
            .clone()
            .filter(|s| !s.trim().is_empty());
    }
    if payload.token_url.is_some() {
        provider.token_url = payload.token_url.clone().filter(|s| !s.trim().is_empty());
    }
    if payload.userinfo_url.is_some() {
        provider.userinfo_url = payload.userinfo_url.clone().filter(|s| !s.trim().is_empty());
    }
    if let Some(ref scopes) = payload.scopes {
        if !scopes.is_empty() {
            provider.scopes.clone_from(scopes);
        }
    }
    if !provider.has_endpoints() {
        return Err(IdpError::BadRequest(
            "provider requires discovery_url or both authorization_url and token_url".into(),
        ));
    }
    provider.is_active = payload.enabled;
    Ok(provider)
}

fn opt_text(val: Option<&str>) -> DataValue {
    match val {
        Some(s) => DataValue::Text(s.to_string()),
        None => DataValue::Null,
    }
}

/// Handle `GET /api/auth/admin/vaults` (`SuperAdmin` only).
///
/// # Errors
///
/// Returns [`IdpError`] if authorization or storage fails.
#[instrument(skip_all)]
pub async fn admin_list_vaults<KV: KeyValueStore + Clone>(
    config: &IdpConfig,
    storage: &HandlerStorage<KV>,
    caller: &CallerIdentity,
    ctx: &Ctx,
) -> Result<HandlerResponse, IdpError> {
    require_super_admin(storage.query_store.as_ref(), caller).await?;
    let svc = vault_service(config, storage, ctx);
    match svc.list_all_vaults().await {
        Ok(resp) => {
            let body = serde_json::to_value(resp).map_err(|e| IdpError::Internal(e.to_string()))?;
            Ok(HandlerResponse::ok(body))
        }
        Err(err) => map_vault_error(err),
    }
}

/// Handle `GET /api/auth/admin/vault` (`SuperAdmin` only).
///
/// # Errors
///
/// Returns [`IdpError`] if authorization, scope validation, or storage fails.
#[instrument(skip_all)]
pub async fn admin_list_vault<KV: KeyValueStore + Clone>(
    config: &IdpConfig,
    storage: &HandlerStorage<KV>,
    caller: &CallerIdentity,
    ctx: &Ctx,
    req: &SimpleIncomingRequest,
) -> Result<HandlerResponse, IdpError> {
    require_super_admin(storage.query_store.as_ref(), caller).await?;
    let scope = resolve_admin_scope(req, None)?;
    let svc = vault_service(config, storage, ctx);
    match svc.list_scope_metadata(&scope).await {
        Ok(secrets) => Ok(HandlerResponse::ok(serde_json::json!({
            "vault_scope": scope.as_str(),
            "tenant_id": scope.tenant_id(),
            "item_count": secrets.len(),
            "secrets": secrets,
        }))),
        Err(err) => map_vault_error(err),
    }
}

/// Handle `POST` or `PUT /api/auth/admin/vault` (`SuperAdmin` only).
///
/// # Errors
///
/// Returns [`IdpError`] if authorization, JSON parsing, encryption, or storage fails.
#[instrument(skip_all)]
pub async fn admin_write_vault<KV: KeyValueStore + Clone>(
    config: &IdpConfig,
    storage: &HandlerStorage<KV>,
    caller: &CallerIdentity,
    ctx: &Ctx,
    req: &SimpleIncomingRequest,
) -> Result<HandlerResponse, IdpError> {
    require_super_admin(storage.query_store.as_ref(), caller).await?;
    let payload: WriteVaultSecretRequest = parse_json(req)?;
    let scope = resolve_admin_scope(req, payload.vault_scope.as_deref())?;
    let svc = vault_service(config, storage, ctx);
    match svc
        .put_secret(
            &scope,
            &payload.key,
            &payload.value,
            &payload.category,
            &caller.subject,
        )
        .await
    {
        Ok(meta) => {
            let body = serde_json::to_value(meta).map_err(|e| IdpError::Internal(e.to_string()))?;
            Ok(HandlerResponse::ok(body))
        }
        Err(err) => map_vault_error(err),
    }
}

/// Handle `DELETE /api/auth/admin/vault` (`SuperAdmin` only).
///
/// # Errors
///
/// Returns [`IdpError`] if authorization, key lookup, or storage fails.
#[instrument(skip_all)]
pub async fn admin_delete_vault_query<KV: KeyValueStore + Clone>(
    config: &IdpConfig,
    storage: &HandlerStorage<KV>,
    caller: &CallerIdentity,
    ctx: &Ctx,
    req: &SimpleIncomingRequest,
) -> Result<HandlerResponse, IdpError> {
    require_super_admin(storage.query_store.as_ref(), caller).await?;
    let text = body_text(req);
    let body: DeleteVaultQueryBody = if text.trim().is_empty() {
        DeleteVaultQueryBody {
            key: None,
            vault_scope: None,
        }
    } else {
        serde_json::from_str(&text)
            .map_err(|e| IdpError::BadRequest(format!("Invalid JSON: {e}")))?
    };
    let scope = resolve_admin_scope(req, body.vault_scope.as_deref())?;
    let key = extract_query_param(&req.request_url.url, "key")
        .or(body.key)
        .ok_or_else(|| IdpError::BadRequest("Missing secret key".into()))?;
    let svc = vault_service(config, storage, ctx);
    match svc.delete_secret(&scope, &key).await {
        Ok(true) => Ok(HandlerResponse::ok(serde_json::json!({
            "vault_scope": scope.as_str(),
            "key": key,
            "deleted": true,
        }))),
        Ok(false) => Ok(HandlerResponse::error(
            404,
            "not_found",
            format!("secret not found: {key}"),
        )),
        Err(err) => map_vault_error(err),
    }
}

/// Handle `GET /api/auth/admin/vault/{key}` (`SuperAdmin` only).
///
/// # Errors
///
/// Returns [`IdpError`] if authorization, scope validation, or storage fails.
#[instrument(skip_all)]
pub async fn admin_get_vault_key<KV: KeyValueStore + Clone>(
    config: &IdpConfig,
    storage: &HandlerStorage<KV>,
    caller: &CallerIdentity,
    ctx: &Ctx,
    req: &SimpleIncomingRequest,
) -> Result<HandlerResponse, IdpError> {
    require_super_admin(storage.query_store.as_ref(), caller).await?;
    let scope = resolve_admin_scope(req, None)?;
    let key = extract_admin_vault_key(&req.request_url.url)?;
    let svc = vault_service(config, storage, ctx);
    match svc.get_secret_metadata(&scope, &key).await {
        Ok(Some(meta)) => {
            let body = serde_json::to_value(meta).map_err(|e| IdpError::Internal(e.to_string()))?;
            Ok(HandlerResponse::ok(body))
        }
        Ok(None) => Ok(HandlerResponse::error(
            404,
            "not_found",
            format!("secret not found: {key}"),
        )),
        Err(err) => map_vault_error(err),
    }
}

/// Handle `PUT /api/auth/admin/vault/{key}` (`SuperAdmin` only).
///
/// # Errors
///
/// Returns [`IdpError`] if authorization, JSON parsing, encryption, or storage fails.
#[instrument(skip_all)]
pub async fn admin_put_vault_key<KV: KeyValueStore + Clone>(
    config: &IdpConfig,
    storage: &HandlerStorage<KV>,
    caller: &CallerIdentity,
    ctx: &Ctx,
    req: &SimpleIncomingRequest,
) -> Result<HandlerResponse, IdpError> {
    require_super_admin(storage.query_store.as_ref(), caller).await?;
    let key = extract_admin_vault_key(&req.request_url.url)?;
    let payload: UpdateVaultSecretRequest = parse_json(req)?;
    let scope = resolve_admin_scope(req, payload.vault_scope.as_deref())?;
    let category = payload
        .category
        .as_deref()
        .unwrap_or(DEFAULT_SECRET_CATEGORY);
    let svc = vault_service(config, storage, ctx);
    match svc
        .put_secret(&scope, &key, &payload.value, category, &caller.subject)
        .await
    {
        Ok(meta) => {
            let body = serde_json::to_value(meta).map_err(|e| IdpError::Internal(e.to_string()))?;
            Ok(HandlerResponse::ok(body))
        }
        Err(err) => map_vault_error(err),
    }
}

/// Handle `DELETE /api/auth/admin/vault/{key}` (`SuperAdmin` only).
///
/// # Errors
///
/// Returns [`IdpError`] if authorization, scope validation, or storage fails.
#[instrument(skip_all)]
pub async fn admin_delete_vault_key<KV: KeyValueStore + Clone>(
    config: &IdpConfig,
    storage: &HandlerStorage<KV>,
    caller: &CallerIdentity,
    ctx: &Ctx,
    req: &SimpleIncomingRequest,
) -> Result<HandlerResponse, IdpError> {
    require_super_admin(storage.query_store.as_ref(), caller).await?;
    let scope = resolve_admin_scope(req, None)?;
    let key = extract_admin_vault_key(&req.request_url.url)?;
    let svc = vault_service(config, storage, ctx);
    match svc.delete_secret(&scope, &key).await {
        Ok(true) => Ok(HandlerResponse::ok(serde_json::json!({
            "vault_scope": scope.as_str(),
            "key": key,
            "deleted": true,
        }))),
        Ok(false) => Ok(HandlerResponse::error(
            404,
            "not_found",
            format!("secret not found: {key}"),
        )),
        Err(err) => map_vault_error(err),
    }
}

/// Handle `GET /api/auth/tenants/{tenant_id}/vault`.
///
/// # Errors
///
/// Returns [`IdpError`] if authorization, scope checks, or storage fails.
#[instrument(skip_all)]
pub async fn tenant_list_vault<KV: KeyValueStore + Clone>(
    config: &IdpConfig,
    storage: &HandlerStorage<KV>,
    email_sender: Option<&Arc<dyn EmailSender>>,
    caller: &CallerIdentity,
    ctx: &Ctx,
    req: &SimpleIncomingRequest,
) -> Result<HandlerResponse, IdpError> {
    let tenant = extract_tenant_id(&req.request_url.url)?;
    authorize_tenant_vault_access(
        config,
        &storage.query_store,
        email_sender,
        caller,
        &tenant,
        ctx,
        false,
    )
    .await?;
    let scope = enforce_tenant_scope_only(&tenant, req, None)?;
    if !tenant_exists(storage.query_store.as_ref(), tenant.as_str()).await? {
        return Err(IdpError::NotFound(format!(
            "tenant not found: {}",
            tenant.as_str()
        )));
    }
    let svc = vault_service(config, storage, ctx);
    match svc.list_scope_metadata(&scope).await {
        Ok(secrets) => Ok(HandlerResponse::ok(serde_json::json!({
            "vault_scope": scope.as_str(),
            "tenant_id": tenant.as_str(),
            "item_count": secrets.len(),
            "secrets": secrets,
        }))),
        Err(err) => map_vault_error(err),
    }
}

/// Handle `POST` or `PUT /api/auth/tenants/{tenant_id}/vault`.
///
/// # Errors
///
/// Returns [`IdpError`] if authorization, scope checks, encryption, or storage fails.
#[instrument(skip_all)]
pub async fn tenant_write_vault<KV: KeyValueStore + Clone>(
    config: &IdpConfig,
    storage: &HandlerStorage<KV>,
    email_sender: Option<&Arc<dyn EmailSender>>,
    caller: &CallerIdentity,
    ctx: &Ctx,
    req: &SimpleIncomingRequest,
) -> Result<HandlerResponse, IdpError> {
    let tenant = extract_tenant_id(&req.request_url.url)?;
    authorize_tenant_vault_access(
        config,
        &storage.query_store,
        email_sender,
        caller,
        &tenant,
        ctx,
        true,
    )
    .await?;
    let payload: WriteVaultSecretRequest = parse_json(req)?;
    let scope = enforce_tenant_scope_only(&tenant, req, payload.vault_scope.as_deref())?;
    if !tenant_exists(storage.query_store.as_ref(), tenant.as_str()).await? {
        return Err(IdpError::NotFound(format!(
            "tenant not found: {}",
            tenant.as_str()
        )));
    }
    let svc = vault_service(config, storage, ctx);
    match svc
        .put_secret(
            &scope,
            &payload.key,
            &payload.value,
            &payload.category,
            &caller.subject,
        )
        .await
    {
        Ok(meta) => {
            let body = serde_json::to_value(meta).map_err(|e| IdpError::Internal(e.to_string()))?;
            Ok(HandlerResponse::ok(body))
        }
        Err(err) => map_vault_error(err),
    }
}

/// Handle `DELETE /api/auth/tenants/{tenant_id}/vault`.
///
/// # Errors
///
/// Returns [`IdpError`] if authorization, scope checks, or storage fails.
#[instrument(skip_all)]
pub async fn tenant_delete_vault_query<KV: KeyValueStore + Clone>(
    config: &IdpConfig,
    storage: &HandlerStorage<KV>,
    email_sender: Option<&Arc<dyn EmailSender>>,
    caller: &CallerIdentity,
    ctx: &Ctx,
    req: &SimpleIncomingRequest,
) -> Result<HandlerResponse, IdpError> {
    let tenant = extract_tenant_id(&req.request_url.url)?;
    authorize_tenant_vault_access(
        config,
        &storage.query_store,
        email_sender,
        caller,
        &tenant,
        ctx,
        true,
    )
    .await?;
    let text = body_text(req);
    let body: DeleteVaultQueryBody = if text.trim().is_empty() {
        DeleteVaultQueryBody {
            key: None,
            vault_scope: None,
        }
    } else {
        serde_json::from_str(&text)
            .map_err(|e| IdpError::BadRequest(format!("Invalid JSON: {e}")))?
    };
    let scope = enforce_tenant_scope_only(&tenant, req, body.vault_scope.as_deref())?;
    let key = extract_query_param(&req.request_url.url, "key")
        .or(body.key)
        .ok_or_else(|| IdpError::BadRequest("Missing secret key".into()))?;
    let svc = vault_service(config, storage, ctx);
    match svc.delete_secret(&scope, &key).await {
        Ok(true) => Ok(HandlerResponse::ok(serde_json::json!({
            "vault_scope": scope.as_str(),
            "key": key,
            "deleted": true,
        }))),
        Ok(false) => Ok(HandlerResponse::error(
            404,
            "not_found",
            format!("secret not found: {key}"),
        )),
        Err(err) => map_vault_error(err),
    }
}

/// Handle `GET /api/auth/tenants/{tenant_id}/vault/{key}`.
///
/// # Errors
///
/// Returns [`IdpError`] if authorization, scope checks, or storage fails.
#[instrument(skip_all)]
pub async fn tenant_get_vault_key<KV: KeyValueStore + Clone>(
    config: &IdpConfig,
    storage: &HandlerStorage<KV>,
    email_sender: Option<&Arc<dyn EmailSender>>,
    caller: &CallerIdentity,
    ctx: &Ctx,
    req: &SimpleIncomingRequest,
) -> Result<HandlerResponse, IdpError> {
    let (tenant, key) = extract_tenant_vault_key(&req.request_url.url)?;
    authorize_tenant_vault_access(
        config,
        &storage.query_store,
        email_sender,
        caller,
        &tenant,
        ctx,
        false,
    )
    .await?;
    let scope = enforce_tenant_scope_only(&tenant, req, None)?;
    let svc = vault_service(config, storage, ctx);
    match svc.get_secret_metadata(&scope, &key).await {
        Ok(Some(meta)) => {
            let body = serde_json::to_value(meta).map_err(|e| IdpError::Internal(e.to_string()))?;
            Ok(HandlerResponse::ok(body))
        }
        Ok(None) => Ok(HandlerResponse::error(
            404,
            "not_found",
            format!("secret not found: {key}"),
        )),
        Err(err) => map_vault_error(err),
    }
}

/// Handle `PUT /api/auth/tenants/{tenant_id}/vault/{key}`.
///
/// # Errors
///
/// Returns [`IdpError`] if authorization, scope checks, encryption, or storage fails.
#[instrument(skip_all)]
pub async fn tenant_put_vault_key<KV: KeyValueStore + Clone>(
    config: &IdpConfig,
    storage: &HandlerStorage<KV>,
    email_sender: Option<&Arc<dyn EmailSender>>,
    caller: &CallerIdentity,
    ctx: &Ctx,
    req: &SimpleIncomingRequest,
) -> Result<HandlerResponse, IdpError> {
    let (tenant, key) = extract_tenant_vault_key(&req.request_url.url)?;
    authorize_tenant_vault_access(
        config,
        &storage.query_store,
        email_sender,
        caller,
        &tenant,
        ctx,
        true,
    )
    .await?;
    let payload: UpdateVaultSecretRequest = parse_json(req)?;
    let scope = enforce_tenant_scope_only(&tenant, req, payload.vault_scope.as_deref())?;
    if !tenant_exists(storage.query_store.as_ref(), tenant.as_str()).await? {
        return Err(IdpError::NotFound(format!(
            "tenant not found: {}",
            tenant.as_str()
        )));
    }
    let category = payload
        .category
        .as_deref()
        .unwrap_or(DEFAULT_SECRET_CATEGORY);
    let svc = vault_service(config, storage, ctx);
    match svc
        .put_secret(&scope, &key, &payload.value, category, &caller.subject)
        .await
    {
        Ok(meta) => {
            let body = serde_json::to_value(meta).map_err(|e| IdpError::Internal(e.to_string()))?;
            Ok(HandlerResponse::ok(body))
        }
        Err(err) => map_vault_error(err),
    }
}

/// Handle `DELETE /api/auth/tenants/{tenant_id}/vault/{key}`.
///
/// # Errors
///
/// Returns [`IdpError`] if authorization, scope checks, or storage fails.
#[instrument(skip_all)]
pub async fn tenant_delete_vault_key<KV: KeyValueStore + Clone>(
    config: &IdpConfig,
    storage: &HandlerStorage<KV>,
    email_sender: Option<&Arc<dyn EmailSender>>,
    caller: &CallerIdentity,
    ctx: &Ctx,
    req: &SimpleIncomingRequest,
) -> Result<HandlerResponse, IdpError> {
    let (tenant, key) = extract_tenant_vault_key(&req.request_url.url)?;
    authorize_tenant_vault_access(
        config,
        &storage.query_store,
        email_sender,
        caller,
        &tenant,
        ctx,
        true,
    )
    .await?;
    let scope = enforce_tenant_scope_only(&tenant, req, None)?;
    let svc = vault_service(config, storage, ctx);
    match svc.delete_secret(&scope, &key).await {
        Ok(true) => Ok(HandlerResponse::ok(serde_json::json!({
            "vault_scope": scope.as_str(),
            "key": key,
            "deleted": true,
        }))),
        Ok(false) => Ok(HandlerResponse::error(
            404,
            "not_found",
            format!("secret not found: {key}"),
        )),
        Err(err) => map_vault_error(err),
    }
}

async fn store_provider_vault_secrets(
    svc: &AuthVaultService,
    scope: &VaultScope,
    client_id_key: &str,
    client_secret_key: &str,
    client_id: &str,
    client_secret: Option<&str>,
    actor_id: &str,
) -> Result<bool, VaultError> {
    svc.put_secret(scope, client_id_key, client_id, SOCIAL_CATEGORY, actor_id)
        .await?;
    if let Some(secret) = client_secret {
        svc.put_secret(scope, client_secret_key, secret, SOCIAL_CATEGORY, actor_id)
            .await?;
    }
    svc.has_secret(scope, client_secret_key).await
}

struct ProviderResponseContext<'a> {
    scope: &'a VaultScope,
    tenant_id: Option<String>,
    provider: String,
    client_id: String,
    client_id_key: String,
    client_secret_key: String,
    secret_configured: bool,
    enabled: bool,
    updated_at: i64,
}

fn provider_setup_response(ctx: ProviderResponseContext<'_>) -> Result<HandlerResponse, IdpError> {
    let response = SocialProviderSetupResponse {
        vault_scope: ctx.scope.as_str(),
        tenant_id: ctx.tenant_id,
        provider: ctx.provider,
        client_id: ctx.client_id,
        client_id_key: ctx.client_id_key,
        client_secret_key: ctx.client_secret_key,
        secret_configured: ctx.secret_configured,
        masked_secret: if ctx.secret_configured {
            MASKED_SECRET_VALUE.to_string()
        } else {
            String::new()
        },
        enabled: ctx.enabled,
        updated_at: ctx.updated_at,
    };
    let body = serde_json::to_value(response).map_err(|e| IdpError::Internal(e.to_string()))?;
    Ok(HandlerResponse::ok(body))
}

async fn upsert_platform_provider_row(
    store: &dyn QueryStore,
    canonical: &str,
    provider: &UpstreamProvider,
    enabled: bool,
    now: i64,
) -> Result<(), IdpError> {
    let scopes_json =
        serde_json::to_string(&provider.scopes).map_err(|e| IdpError::Internal(e.to_string()))?;
    let mapping_json = serde_json::to_string(&provider.mapping_config)
        .map_err(|e| IdpError::Internal(e.to_string()))?;
    store
        .execute(
            "INSERT INTO upstream_providers \
             (id, name, provider_type, client_id, client_secret_ciphertext, encryption_key_id, \
              authorization_url, token_url, userinfo_url, discovery_url, scopes, is_active, \
              mapping_config, created_at, updated_at) \
             VALUES (?, ?, ?, ?, NULL, 'vault', ?, ?, ?, ?, ?, ?, ?, ?, ?) \
             ON CONFLICT(id) DO UPDATE SET \
             name = excluded.name, \
             provider_type = excluded.provider_type, \
             client_id = excluded.client_id, \
             client_secret_ciphertext = NULL, \
             encryption_key_id = 'vault', \
             authorization_url = excluded.authorization_url, \
             token_url = excluded.token_url, \
             userinfo_url = excluded.userinfo_url, \
             discovery_url = excluded.discovery_url, \
             scopes = excluded.scopes, \
             is_active = excluded.is_active, \
             mapping_config = excluded.mapping_config, \
             updated_at = excluded.updated_at",
            &[
                DataValue::Text(canonical.to_string()),
                DataValue::Text(provider.name.clone()),
                DataValue::Text(provider.provider_type.as_str().to_string()),
                DataValue::Text(provider.client_id.clone()),
                opt_text(provider.authorization_url.as_deref()),
                opt_text(provider.token_url.as_deref()),
                opt_text(provider.userinfo_url.as_deref()),
                opt_text(provider.discovery_url.as_deref()),
                DataValue::Text(scopes_json),
                DataValue::Integer(i64::from(enabled)),
                DataValue::Text(mapping_json),
                DataValue::Integer(now),
                DataValue::Integer(now),
            ],
        )
        .await
        .map_err(|e| IdpError::Internal(e.to_string()))?;
    Ok(())
}

async fn upsert_tenant_provider_row(
    store: &dyn QueryStore,
    tenant_id: &str,
    canonical: &str,
    provider: &UpstreamProvider,
    enabled: bool,
    now: i64,
) -> Result<(), IdpError> {
    let scopes_json =
        serde_json::to_string(&provider.scopes).map_err(|e| IdpError::Internal(e.to_string()))?;
    let mapping_json = serde_json::to_string(&provider.mapping_config)
        .map_err(|e| IdpError::Internal(e.to_string()))?;
    store
        .execute(
            "INSERT INTO tenant_upstream_providers \
             (tenant_id, provider_id, name, provider_type, client_id, \
              authorization_url, token_url, userinfo_url, discovery_url, scopes, is_active, \
              mapping_config, created_at, updated_at) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?) \
             ON CONFLICT(tenant_id, provider_id) DO UPDATE SET \
             name = excluded.name, \
             provider_type = excluded.provider_type, \
             client_id = excluded.client_id, \
             authorization_url = excluded.authorization_url, \
             token_url = excluded.token_url, \
             userinfo_url = excluded.userinfo_url, \
             discovery_url = excluded.discovery_url, \
             scopes = excluded.scopes, \
             is_active = excluded.is_active, \
             mapping_config = excluded.mapping_config, \
             updated_at = excluded.updated_at",
            &[
                DataValue::Text(tenant_id.to_string()),
                DataValue::Text(canonical.to_string()),
                DataValue::Text(provider.name.clone()),
                DataValue::Text(provider.provider_type.as_str().to_string()),
                DataValue::Text(provider.client_id.clone()),
                opt_text(provider.authorization_url.as_deref()),
                opt_text(provider.token_url.as_deref()),
                opt_text(provider.userinfo_url.as_deref()),
                opt_text(provider.discovery_url.as_deref()),
                DataValue::Text(scopes_json),
                DataValue::Integer(i64::from(enabled)),
                DataValue::Text(mapping_json),
                DataValue::Integer(now),
                DataValue::Integer(now),
            ],
        )
        .await
        .map_err(|e| IdpError::Internal(e.to_string()))?;
    Ok(())
}

/// Handle `PUT /api/auth/admin/security/providers/{provider}` (`SuperAdmin` only).
///
/// Stores `client_id` and write-only `client_secret` in the Platform Vault,
/// updates `upstream_providers` metadata without storing any secret column,
/// and toggles the Panel 1 platform admin sign-in method flag.
///
/// # Errors
///
/// Returns [`IdpError`] if authorization, validation, encryption, or storage fails.
#[instrument(skip_all)]
pub async fn admin_put_social_provider<KV: KeyValueStore + Clone>(
    config: &IdpConfig,
    storage: &HandlerStorage<KV>,
    caller: &CallerIdentity,
    ctx: &Ctx,
    req: &SimpleIncomingRequest,
) -> Result<HandlerResponse, IdpError> {
    require_super_admin(storage.query_store.as_ref(), caller).await?;
    let raw_provider = extract_admin_provider_slug(&req.request_url.url)?;
    let (canonical, client_id_key, client_secret_key) =
        match social_provider_vault_keys(&raw_provider) {
            Ok(keys) => keys,
            Err(err) => return map_vault_error(err),
        };
    let payload: UpsertSocialProviderRequest = parse_json(req)?;
    let provider = build_provider_metadata(&canonical, &payload)?;
    if payload
        .client_secret
        .as_deref()
        .is_some_and(|s| s.trim().is_empty())
    {
        return Err(IdpError::BadRequest(
            "client_secret must not be empty".into(),
        ));
    }
    let scope = VaultScope::Platform;
    let svc = vault_service(config, storage, ctx);
    let secret_configured = match store_provider_vault_secrets(
        &svc,
        &scope,
        &client_id_key,
        &client_secret_key,
        &provider.client_id,
        payload.client_secret.as_deref(),
        &caller.subject,
    )
    .await
    {
        Ok(flag) => flag,
        Err(err) => return map_vault_error(err),
    };
    let now = now_millis(ctx);
    upsert_platform_provider_row(
        storage.query_store.as_ref(),
        &canonical,
        &provider,
        payload.enabled,
        now,
    )
    .await?;
    if let Some(method) = SignInMethod::from_social_provider(&canonical) {
        let policy_svc = SignInPolicyService::new(Arc::clone(&storage.query_store), ctx.clone());
        policy_svc
            .set_platform_method(&caller.subject, method, payload.enabled)
            .await
            .map_err(|e| IdpError::Internal(e.to_string()))?;
    }
    provider_setup_response(ProviderResponseContext {
        scope: &scope,
        tenant_id: None,
        provider: canonical,
        client_id: provider.client_id,
        client_id_key,
        client_secret_key,
        secret_configured,
        enabled: payload.enabled,
        updated_at: now,
    })
}

/// Handle `DELETE /api/auth/admin/security/providers/{provider}` (`SuperAdmin` only).
///
/// # Errors
///
/// Returns [`IdpError`] if authorization or storage fails.
#[instrument(skip_all)]
pub async fn admin_delete_social_provider<KV: KeyValueStore + Clone>(
    config: &IdpConfig,
    storage: &HandlerStorage<KV>,
    caller: &CallerIdentity,
    ctx: &Ctx,
    req: &SimpleIncomingRequest,
) -> Result<HandlerResponse, IdpError> {
    require_super_admin(storage.query_store.as_ref(), caller).await?;
    let raw_provider = extract_admin_provider_slug(&req.request_url.url)?;
    let (canonical, client_id_key, client_secret_key) =
        match social_provider_vault_keys(&raw_provider) {
            Ok(keys) => keys,
            Err(err) => return map_vault_error(err),
        };
    let svc = vault_service(config, storage, ctx);
    let scope = VaultScope::Platform;
    if let Err(err) = svc.delete_secret(&scope, &client_id_key).await {
        return map_vault_error(err);
    }
    if let Err(err) = svc.delete_secret(&scope, &client_secret_key).await {
        return map_vault_error(err);
    }
    storage
        .query_store
        .execute(
            "DELETE FROM upstream_providers WHERE id = ?",
            &[DataValue::Text(canonical.clone())],
        )
        .await
        .map_err(|e| IdpError::Internal(e.to_string()))?;
    if canonical == "x" {
        storage
            .query_store
            .execute(
                "DELETE FROM upstream_providers WHERE id = 'twitter'",
                &[],
            )
            .await
            .map_err(|e| IdpError::Internal(e.to_string()))?;
    }
    if let Some(method) = SignInMethod::from_social_provider(&canonical) {
        let policy_svc = SignInPolicyService::new(Arc::clone(&storage.query_store), ctx.clone());
        policy_svc
            .set_platform_method(&caller.subject, method, false)
            .await
            .map_err(|e| IdpError::Internal(e.to_string()))?;
    }
    Ok(HandlerResponse::ok(serde_json::json!({
        "vault_scope": scope.as_str(),
        "provider": canonical,
        "deleted": true,
    })))
}

/// Handle `PUT /api/auth/tenants/{tenant_id}/providers/{provider}`.
///
/// Verifies that `SuperAdmin` permits this provider for tenants (Panel 2),
/// stores `client_id` and write-only `client_secret` strictly inside
/// `tenant:<tenant_id>`, updates `tenant_upstream_providers` without any secret
/// column, and toggles the tenant sign-in method flag.
///
/// # Errors
///
/// Returns [`IdpError`] if authorization, policy check, validation, encryption,
/// or storage fails.
#[instrument(skip_all)]
pub async fn tenant_put_social_provider<KV: KeyValueStore + Clone>(
    config: &IdpConfig,
    storage: &HandlerStorage<KV>,
    email_sender: Option<&Arc<dyn EmailSender>>,
    caller: &CallerIdentity,
    ctx: &Ctx,
    req: &SimpleIncomingRequest,
) -> Result<HandlerResponse, IdpError> {
    let (tenant, raw_provider) = extract_tenant_provider_slug(&req.request_url.url)?;
    authorize_tenant_provider_admin(
        config,
        &storage.query_store,
        email_sender,
        caller,
        &tenant,
        ctx,
    )
    .await?;
    if !tenant_exists(storage.query_store.as_ref(), tenant.as_str()).await? {
        return Err(IdpError::NotFound(format!(
            "tenant not found: {}",
            tenant.as_str()
        )));
    }
    let (canonical, client_id_key, client_secret_key) =
        match social_provider_vault_keys(&raw_provider) {
            Ok(keys) => keys,
            Err(err) => return map_vault_error(err),
        };
    let canonical = canonical_provider_slug(&canonical).map_err(|e| IdpError::BadRequest(e.to_string()))?;

    let policy_svc = SignInPolicyService::new(Arc::clone(&storage.query_store), ctx.clone());
    if let Some(method) = SignInMethod::from_social_provider(&canonical) {
        let instance = policy_svc
            .get_instance_policy()
            .await
            .map_err(|e| IdpError::Internal(e.to_string()))?;
        if !instance.is_enabled(method) {
            return Ok(HandlerResponse::error(
                403,
                "sign_in_method_not_allowed_for_tenants",
                format!(
                    "sign-in method '{}' is not allowed for tenants by SuperAdmin",
                    method.as_str()
                ),
            ));
        }
    }

    let payload: UpsertSocialProviderRequest = parse_json(req)?;
    let provider = build_provider_metadata(&canonical, &payload)?;
    if payload
        .client_secret
        .as_deref()
        .is_some_and(|s| s.trim().is_empty())
    {
        return Err(IdpError::BadRequest(
            "client_secret must not be empty".into(),
        ));
    }
    let scope =
        VaultScope::tenant(tenant.as_str()).map_err(|e| IdpError::BadRequest(e.to_string()))?;
    let svc = vault_service(config, storage, ctx);
    let secret_configured = match store_provider_vault_secrets(
        &svc,
        &scope,
        &client_id_key,
        &client_secret_key,
        &provider.client_id,
        payload.client_secret.as_deref(),
        &caller.subject,
    )
    .await
    {
        Ok(flag) => flag,
        Err(err) => return map_vault_error(err),
    };
    let now = now_millis(ctx);
    upsert_tenant_provider_row(
        storage.query_store.as_ref(),
        tenant.as_str(),
        &canonical,
        &provider,
        payload.enabled,
        now,
    )
    .await?;
    if let Some(method) = SignInMethod::from_social_provider(&canonical) {
        policy_svc
            .set_tenant_method(tenant.as_str(), &caller.subject, method, payload.enabled)
            .await
            .map_err(|e| IdpError::Internal(e.to_string()))?;
    }
    provider_setup_response(ProviderResponseContext {
        scope: &scope,
        tenant_id: Some(tenant.as_str().to_string()),
        provider: canonical,
        client_id: provider.client_id,
        client_id_key,
        client_secret_key,
        secret_configured,
        enabled: payload.enabled,
        updated_at: now,
    })
}

/// Handle `DELETE /api/auth/tenants/{tenant_id}/providers/{provider}`.
///
/// # Errors
///
/// Returns [`IdpError`] if authorization or storage fails.
#[instrument(skip_all)]
pub async fn tenant_delete_social_provider<KV: KeyValueStore + Clone>(
    config: &IdpConfig,
    storage: &HandlerStorage<KV>,
    email_sender: Option<&Arc<dyn EmailSender>>,
    caller: &CallerIdentity,
    ctx: &Ctx,
    req: &SimpleIncomingRequest,
) -> Result<HandlerResponse, IdpError> {
    let (tenant, raw_provider) = extract_tenant_provider_slug(&req.request_url.url)?;
    authorize_tenant_provider_admin(
        config,
        &storage.query_store,
        email_sender,
        caller,
        &tenant,
        ctx,
    )
    .await?;
    let (canonical, client_id_key, client_secret_key) =
        match social_provider_vault_keys(&raw_provider) {
            Ok(keys) => keys,
            Err(err) => return map_vault_error(err),
        };
    let scope = VaultScope::tenant(tenant.as_str()).map_err(|e| IdpError::BadRequest(e.to_string()))?;
    let svc = vault_service(config, storage, ctx);
    if let Err(err) = svc.delete_secret(&scope, &client_id_key).await {
        return map_vault_error(err);
    }
    if let Err(err) = svc.delete_secret(&scope, &client_secret_key).await {
        return map_vault_error(err);
    }
    storage
        .query_store
        .execute(
            "DELETE FROM tenant_upstream_providers WHERE tenant_id = ? AND provider_id = ?",
            &[
                DataValue::Text(tenant.as_str().to_string()),
                DataValue::Text(canonical.clone()),
            ],
        )
        .await
        .map_err(|e| IdpError::Internal(e.to_string()))?;
    if canonical == "x" {
        storage
            .query_store
            .execute(
                "DELETE FROM tenant_upstream_providers WHERE tenant_id = ? AND provider_id = 'twitter'",
                &[DataValue::Text(tenant.as_str().to_string())],
            )
            .await
            .map_err(|e| IdpError::Internal(e.to_string()))?;
    }
    if let Some(method) = SignInMethod::from_social_provider(&canonical) {
        let policy_svc = SignInPolicyService::new(Arc::clone(&storage.query_store), ctx.clone());
        policy_svc
            .set_tenant_method(tenant.as_str(), &caller.subject, method, false)
            .await
            .map_err(|e| IdpError::Internal(e.to_string()))?;
    }
    Ok(HandlerResponse::ok(serde_json::json!({
        "vault_scope": scope.as_str(),
        "tenant_id": tenant.as_str(),
        "provider": canonical,
        "deleted": true,
    })))
}
