//! HTTP/JSON handlers for instance and per-tenant sign-in method and registration policies.

use std::sync::Arc;

use foundation_context::Ctx;
use foundation_db::{DataValue, KeyValueStore, QueryStore};
use foundation_email::EmailSender;
use foundation_http::SimpleIncomingRequest;
use futures_lite::StreamExt;
use tracing::instrument;

use crate::company_access::{AccountId, TenantId, TenantStatus};
use crate::delegated_admin::{DelegatedAdminService, SqlDelegatedAdminService};
use crate::manage_company_members::InvitationConfig;
use crate::ownership::UserId;
use crate::server::config::IdpConfig;
use crate::server::models::sign_in_policy::{SignInPolicyError, UpdateSignInPolicyRequest};
use crate::server::services::tenant_cedar::{
    is_delegated_admin_action_allowed, is_super_admin, is_tenant_action_allowed, is_tenant_owner,
    load_tenant_status,
};
use crate::server::services::SignInPolicyService;
use crate::server::storage::HandlerStorage;

use super::core::{HandlerResponse, IdpError};
use super::policy::CallerIdentity;

fn parse_update_body(req: &SimpleIncomingRequest) -> Result<UpdateSignInPolicyRequest, IdpError> {
    let text = match req.body.as_ref() {
        Some(foundation_netio::shared::http::SendSafeBody::Text(t)) => t.clone(),
        Some(foundation_netio::shared::http::SendSafeBody::Bytes(b)) => {
            String::from_utf8_lossy(b).to_string()
        }
        _ => String::new(),
    };
    serde_json::from_str(&text).map_err(|e| IdpError::BadRequest(format!("Invalid JSON: {e}")))
}

fn extract_policy_tenant_id(url: &str) -> Result<TenantId, IdpError> {
    let path = url.split('?').next().unwrap_or(url);
    let rest = path
        .strip_prefix("/api/auth/tenants/")
        .ok_or_else(|| IdpError::BadRequest("Missing tenant ID".into()))?;
    let id = rest.split('/').next().unwrap_or("");
    if id.is_empty() {
        return Err(IdpError::BadRequest("Missing tenant ID".into()));
    }
    Ok(TenantId::new(id))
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

fn map_policy_error(err: SignInPolicyError) -> Result<HandlerResponse, IdpError> {
    let (status, code) = err.http_status_and_code();
    match err {
        SignInPolicyError::Storage(msg) => Err(IdpError::Internal(msg)),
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

async fn is_instance_security_admin(
    store: &dyn QueryStore,
    caller: &CallerIdentity,
) -> Result<bool, IdpError> {
    if is_super_admin(store, &caller.subject)
        .await
        .map_err(IdpError::Internal)?
    {
        return Ok(true);
    }
    // When no SuperAdmin record is bootstrapped yet, honor platform admin callers.
    if caller.is_admin && !has_super_admin_record(store).await? {
        return Ok(true);
    }
    Ok(false)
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

async fn authorize_tenant_policy_admin(
    config: &IdpConfig,
    store: &Arc<dyn QueryStore>,
    email_sender: Option<&Arc<dyn EmailSender>>,
    caller: &CallerIdentity,
    tenant: &TenantId,
    ctx: &Ctx,
) -> Result<(), IdpError> {
    if is_instance_security_admin(store.as_ref(), caller).await? {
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

    let sender: Arc<dyn EmailSender> = email_sender
        .cloned()
        .unwrap_or_else(|| Arc::new(foundation_email::MemoryEmailSender::new()));
    let inv_cfg = InvitationConfig::default()
        .with_ttl_seconds(config.tenant_invitation_ttl_seconds)
        .with_from_address(config.effective_email_from());
    let delegated =
        SqlDelegatedAdminService::new(Arc::clone(store), sender, ctx.clone(), inv_cfg);
    let user_id = UserId::new(&caller.subject);
    let has_scope = delegated
        .has_delegated_scope_for(&user_id, tenant)
        .await
        .map_err(|e| IdpError::Internal(e.to_string()))?;
    if has_scope {
        let status = load_tenant_status(store.as_ref(), tenant)
            .await
            .map_err(IdpError::Internal)?;
        if status == Some(TenantStatus::Active) {
            let allowed = is_delegated_admin_action_allowed(
                store.as_ref(),
                tenant,
                &AccountId::new(&caller.subject),
                "manage_sign_in_methods",
            )
            .await
            .map_err(IdpError::Internal)?;
            if allowed {
                return Ok(());
            }
        }
    }

    Err(IdpError::Forbidden(
        "not authorized to manage sign-in methods for this tenant".into(),
    ))
}

/// Handle `GET /api/auth/admin/security/sign-in-methods`.
///
/// # Errors
///
/// Returns [`IdpError`] if authorization or storage fails.
#[instrument(skip_all)]
pub async fn admin_get_sign_in_methods<KV: KeyValueStore + Clone>(
    storage: &HandlerStorage<KV>,
    caller: &CallerIdentity,
    ctx: &Ctx,
) -> Result<HandlerResponse, IdpError> {
    if !is_instance_security_admin(storage.query_store.as_ref(), caller).await? {
        return Err(IdpError::Forbidden("SuperAdmin privilege required".into()));
    }
    let service = SignInPolicyService::new(Arc::clone(&storage.query_store), ctx.clone());
    match service.get_instance_policy().await {
        Ok(policy) => {
            let body =
                serde_json::to_value(policy).map_err(|e| IdpError::Internal(e.to_string()))?;
            Ok(HandlerResponse::ok(body))
        }
        Err(err) => map_policy_error(err),
    }
}

/// Handle `PUT /api/auth/admin/security/sign-in-methods`.
///
/// # Errors
///
/// Returns [`IdpError`] if authorization, JSON parsing, or storage fails.
#[instrument(skip_all)]
pub async fn admin_put_sign_in_methods<KV: KeyValueStore + Clone>(
    storage: &HandlerStorage<KV>,
    caller: &CallerIdentity,
    ctx: &Ctx,
    req: &SimpleIncomingRequest,
) -> Result<HandlerResponse, IdpError> {
    if !is_instance_security_admin(storage.query_store.as_ref(), caller).await? {
        return Err(IdpError::Forbidden("SuperAdmin privilege required".into()));
    }
    let payload = parse_update_body(req)?;
    let service = SignInPolicyService::new(Arc::clone(&storage.query_store), ctx.clone());
    match service
        .update_instance_policy(&caller.subject, &payload)
        .await
    {
        Ok(policy) => {
            let body =
                serde_json::to_value(policy).map_err(|e| IdpError::Internal(e.to_string()))?;
            Ok(HandlerResponse::ok(body))
        }
        Err(err) => map_policy_error(err),
    }
}

/// Handle `GET /api/auth/tenants/{tenant_id}/sign-in-methods`.
///
/// # Errors
///
/// Returns [`IdpError`] if authorization or storage fails.
#[instrument(skip_all)]
pub async fn tenant_get_sign_in_methods<KV: KeyValueStore + Clone>(
    config: &IdpConfig,
    storage: &HandlerStorage<KV>,
    email_sender: Option<&Arc<dyn EmailSender>>,
    caller: &CallerIdentity,
    ctx: &Ctx,
    req: &SimpleIncomingRequest,
) -> Result<HandlerResponse, IdpError> {
    let tenant = extract_policy_tenant_id(&req.request_url.url)?;
    authorize_tenant_policy_admin(
        config,
        &storage.query_store,
        email_sender,
        caller,
        &tenant,
        ctx,
    )
    .await?;
    let service = SignInPolicyService::new(Arc::clone(&storage.query_store), ctx.clone());
    match service.get_tenant_policy(tenant.as_str()).await {
        Ok(policy) => {
            let body =
                serde_json::to_value(policy).map_err(|e| IdpError::Internal(e.to_string()))?;
            Ok(HandlerResponse::ok(body))
        }
        Err(err) => map_policy_error(err),
    }
}

/// Handle `PUT /api/auth/tenants/{tenant_id}/sign-in-methods`.
///
/// # Errors
///
/// Returns [`IdpError`] if authorization, JSON parsing, or storage fails.
#[instrument(skip_all)]
pub async fn tenant_put_sign_in_methods<KV: KeyValueStore + Clone>(
    config: &IdpConfig,
    storage: &HandlerStorage<KV>,
    email_sender: Option<&Arc<dyn EmailSender>>,
    caller: &CallerIdentity,
    ctx: &Ctx,
    req: &SimpleIncomingRequest,
) -> Result<HandlerResponse, IdpError> {
    let tenant = extract_policy_tenant_id(&req.request_url.url)?;
    authorize_tenant_policy_admin(
        config,
        &storage.query_store,
        email_sender,
        caller,
        &tenant,
        ctx,
    )
    .await?;
    let payload = parse_update_body(req)?;
    let service = SignInPolicyService::new(Arc::clone(&storage.query_store), ctx.clone());
    match service
        .update_tenant_policy(tenant.as_str(), &caller.subject, &payload)
        .await
    {
        Ok(policy) => {
            let body =
                serde_json::to_value(policy).map_err(|e| IdpError::Internal(e.to_string()))?;
            Ok(HandlerResponse::ok(body))
        }
        Err(err) => map_policy_error(err),
    }
}

/// Handle `GET /api/auth/sign-in-methods`.
///
/// # Errors
///
/// Returns [`IdpError`] if storage or serialization fails.
#[instrument(skip_all)]
pub async fn discover_sign_in_methods<KV: KeyValueStore + Clone>(
    storage: &HandlerStorage<KV>,
    ctx: &Ctx,
    req: &SimpleIncomingRequest,
) -> Result<HandlerResponse, IdpError> {
    let tenant = extract_query_param(&req.request_url.url, "tenant");
    let client_id = extract_query_param(&req.request_url.url, "client_id");
    let service = SignInPolicyService::new(Arc::clone(&storage.query_store), ctx.clone());
    match service.discover(tenant.as_deref(), client_id.as_deref()).await {
        Ok(discovery) => {
            let body =
                serde_json::to_value(discovery).map_err(|e| IdpError::Internal(e.to_string()))?;
            Ok(HandlerResponse::ok(body))
        }
        Err(err) => map_policy_error(err),
    }
}
