//! HTTP/JSON handlers for platform ownership and multi-tenant management routes.

use std::sync::Arc;

use foundation_context::Ctx;
use foundation_db::{DataValue, KeyValueStore, QueryStore};
use foundation_email::EmailSender;
use foundation_http::SimpleIncomingRequest;
use futures_lite::StreamExt;
use serde::Deserialize;
use tracing::instrument;

use crate::accept_company_invitation::{
    AccessDecision, IdentityProvider, InvitationError, InvitationId, InvitationService,
    MailboxProof, Password, ServiceId, SignInMethod, SqlInvitationService,
};
use crate::application_sign_in::Report;
use crate::company_access::{
    AccountId, Role, RoleError, SqlTenantRoleService, TenantId, TenantRoleService,
};
use crate::delegated_admin::{
    DelegatedAdminError, DelegatedAdminService, DelegatedScope, SqlDelegatedAdminService,
    TenantAppId,
};
use crate::manage_company_members::{
    load_member_linked_methods, EmailAddress, InvitationConfig, MemberError,
    MemberManagementService, SqlMemberManagementService,
};
use crate::ownership::{
    OwnershipConfig, OwnershipService, SetupError, SqlOwnershipService, Token, UserId,
};
use crate::server::config::IdpConfig;
use crate::server::services::pending_sign_in_store::PendingSignInStore;
use crate::server::services::platform_setup::{
    self, DirectOwnershipSetupRequest,
};
use crate::server::services::tenant_cedar::{
    is_report_allowed, is_tenant_action_allowed, is_tenant_service_allowed,
};
use crate::server::services::{
    AuditSink, ProviderService, SessionService, UpstreamIdentityProvider,
};
use crate::server::storage::{self, HandlerStorage};
use crate::shared::credential_store::KvCredentialStore;

use super::core::{HandlerResponse, IdpError};
use super::policy::CallerIdentity;

#[derive(Debug, Deserialize)]
struct StartOwnershipRequest {
    secret: String,
}

#[derive(Debug, Deserialize)]
struct ClaimOwnershipRequest {
    token: String,
}

#[derive(Debug, Deserialize)]
struct CreateTenantRequest {
    id: Option<String>,
    subdomain: String,
    name: String,
}

#[allow(clippy::struct_field_names)]
#[derive(Debug, Deserialize)]
struct TenantOwnerRequest {
    account_id: Option<String>,
    from_account_id: Option<String>,
    to_account_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct TenantRoleRequest {
    action: String,
    account_id: String,
    role: Role,
}

#[derive(Debug, Deserialize)]
struct InviteMemberRequest {
    email: String,
    role: Option<Role>,
}

#[derive(Debug, Deserialize)]
struct AcceptInvitationRequest {
    invitation_id: String,
    proof: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ActivateInvitationRequest {
    account_id: String,
    password: Option<String>,
    google_auth_code: Option<String>,
    provider: Option<String>,
    auth_code: Option<String>,
    code_verifier: Option<String>,
    redirect_uri: Option<String>,
    nonce: Option<String>,
    state: Option<String>,
}

#[derive(Debug, Deserialize)]
struct AuthorizeTenantRequest {
    service: Option<String>,
    action: Option<String>,
    report: Option<Report>,
}

#[derive(Debug, Deserialize)]
struct RenameTenantRequest {
    name: String,
}

#[derive(Debug, Deserialize)]
struct GrantDelegatedAdminRequest {
    user_id: String,
    scope: DelegatedScope,
}

#[derive(Debug, Deserialize)]
struct UpdateDelegatedAdminScopeRequest {
    scope: DelegatedScope,
}

#[derive(Debug, Deserialize)]
struct TenantAppRequest {
    id: Option<String>,
    name: String,
    #[serde(default)]
    redirect_uris: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct LocalRulesRequest {
    policy_text: String,
}

fn parse_json_body<T: for<'de> Deserialize<'de>>(
    req: &SimpleIncomingRequest,
) -> Result<T, IdpError> {
    let text = match req.body.as_ref() {
        Some(foundation_netio::shared::http::SendSafeBody::Text(t)) => t.clone(),
        Some(foundation_netio::shared::http::SendSafeBody::Bytes(b)) => {
            String::from_utf8_lossy(b).to_string()
        }
        _ => String::new(),
    };
    serde_json::from_str(&text).map_err(|e| IdpError::BadRequest(format!("Invalid JSON: {e}")))
}

fn extract_tenant_id(url: &str) -> Result<TenantId, IdpError> {
    let path = url.split('?').next().unwrap_or(url);
    let rest = path
        .strip_prefix("/auth/v1/tenants/")
        .ok_or_else(|| IdpError::BadRequest("Missing tenant ID".into()))?;
    let id = rest.split('/').next().unwrap_or("");
    if id.is_empty() {
        return Err(IdpError::BadRequest("Missing tenant ID".into()));
    }
    Ok(TenantId::new(id))
}

fn map_setup_error(err: SetupError) -> IdpError {
    match err {
        SetupError::IncorrectSecret => IdpError::Forbidden(err.to_string()),
        SetupError::TokenInvalid => IdpError::BadRequest(err.to_string()),
        SetupError::OwnershipClosed => IdpError::Conflict(err.to_string()),
        SetupError::OwnershipUnknown => IdpError::ServiceUnavailable(err.to_string()),
    }
}

fn map_role_error(err: RoleError) -> IdpError {
    match err {
        RoleError::NotAuthorized => IdpError::Forbidden(err.to_string()),
        RoleError::OwnerAlreadyExists => IdpError::Conflict(err.to_string()),
        RoleError::TransferFailed => IdpError::BadRequest(err.to_string()),
        RoleError::TenantNotFound => IdpError::NotFound(err.to_string()),
        RoleError::Storage(msg) => IdpError::Internal(msg),
    }
}

fn map_member_error(err: MemberError) -> IdpError {
    match err {
        MemberError::NotAuthorized => IdpError::Forbidden(err.to_string()),
        MemberError::InvalidRole => IdpError::BadRequest(err.to_string()),
        MemberError::Storage(msg) => IdpError::Internal(msg),
    }
}

fn map_invitation_error(err: InvitationError) -> IdpError {
    match err {
        InvitationError::MailboxProofRequired | InvitationError::InvalidInvitation => {
            IdpError::BadRequest(err.to_string())
        }
        InvitationError::NotAuthorized => IdpError::Forbidden(err.to_string()),
        InvitationError::Storage(msg) => IdpError::Internal(msg),
    }
}

fn map_delegated_admin_error(err: DelegatedAdminError) -> IdpError {
    match err {
        DelegatedAdminError::NotAuthorized
        | DelegatedAdminError::TenantSuspended
        | DelegatedAdminError::ProtectedTarget => IdpError::Forbidden(err.to_string()),
        DelegatedAdminError::AccountNotFound
        | DelegatedAdminError::TenantNotFound(_)
        | DelegatedAdminError::NotDelegated
        | DelegatedAdminError::MemberNotFound
        | DelegatedAdminError::AppNotFound => IdpError::NotFound(err.to_string()),
        DelegatedAdminError::AlreadyDelegated => IdpError::Conflict(err.to_string()),
        DelegatedAdminError::AccountInactive
        | DelegatedAdminError::EmptyScope
        | DelegatedAdminError::DuplicateTenant(_)
        | DelegatedAdminError::SuperAdminSelfAssignment
        | DelegatedAdminError::InvalidPolicy(_) => IdpError::BadRequest(err.to_string()),
        DelegatedAdminError::Storage(msg) => IdpError::Internal(msg),
    }
}

fn extract_delegated_admin_user_id(url: &str) -> Result<UserId, IdpError> {
    let path = url.split('?').next().unwrap_or(url);
    let rest = path
        .strip_prefix("/auth/v1/admin/delegated-admins/")
        .ok_or_else(|| IdpError::BadRequest("Missing user ID".into()))?;
    let id = rest.split('/').next().unwrap_or("");
    if id.is_empty() {
        return Err(IdpError::BadRequest("Missing user ID".into()));
    }
    Ok(UserId::new(id))
}

fn extract_tenant_app_id(url: &str) -> Result<(TenantId, TenantAppId), IdpError> {
    let path = url.split('?').next().unwrap_or(url);
    let rest = path
        .strip_prefix("/auth/v1/tenants/")
        .ok_or_else(|| IdpError::BadRequest("Missing tenant ID".into()))?;
    let mut parts = rest.split('/');
    let tid = parts.next().unwrap_or("");
    let apps = parts.next().unwrap_or("");
    let aid = parts.next().unwrap_or("");
    if tid.is_empty() || apps != "apps" || aid.is_empty() {
        return Err(IdpError::BadRequest("Missing tenant or app ID".into()));
    }
    Ok((TenantId::new(tid), TenantAppId::new(aid)))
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

/// Handle `GET /auth/v1/platform/ownership`.
///
/// # Errors
///
/// Returns [`IdpError`] if serializing the ownership snapshot fails.
#[instrument(skip_all)]
pub async fn platform_ownership_status<KV: KeyValueStore + Clone>(
    config: &IdpConfig,
    storage: &HandlerStorage<KV>,
    email_sender: Option<&Arc<dyn EmailSender>>,
    ctx: &Ctx,
) -> Result<HandlerResponse, IdpError> {
    let sender: Arc<dyn EmailSender> = email_sender
        .cloned()
        .unwrap_or_else(|| Arc::new(foundation_email::MemoryEmailSender::new()));
    let ownership_cfg = OwnershipConfig::default()
        .with_proof_ttl_seconds(config.ownership_proof_ttl_seconds)
        .with_from_address(config.effective_email_from());
    let service = SqlOwnershipService::new(
        Arc::clone(&storage.query_store),
        sender,
        ctx.clone(),
        config.platform_setup_secret.clone().unwrap_or_default(),
        config.platform_owner_email.clone().unwrap_or_default(),
        ownership_cfg,
    );
    let ownership = service.read_ownership().await;
    let mut body =
        serde_json::to_value(ownership).map_err(|e| IdpError::Internal(e.to_string()))?;
    if body.get("state").and_then(serde_json::Value::as_str) == Some("open") {
        let setup_secret_configured = config
            .platform_setup_secret
            .as_deref()
            .is_some_and(|s| !s.is_empty());
        let owner_email = config
            .platform_owner_email
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_ascii_lowercase);
        if let Some(obj) = body.as_object_mut() {
            obj.insert(
                "owner_email".to_string(),
                owner_email.as_deref().map_or(serde_json::Value::Null, |v| {
                    serde_json::Value::String(v.to_string())
                }),
            );
            obj.insert(
                "setup_secret_configured".to_string(),
                serde_json::Value::Bool(setup_secret_configured),
            );
            obj.insert(
                "owner_email_configured".to_string(),
                serde_json::Value::Bool(owner_email.is_some()),
            );
        }
    }
    Ok(HandlerResponse::ok(body))
}

/// Handle `POST /auth/v1/platform/ownership/resend-setup-email`.
///
/// # Errors
///
/// Returns [`IdpError`] if ownership is already established or setup email
/// delivery is unavailable.
#[instrument(skip_all)]
pub async fn platform_ownership_resend_setup_email<KV: KeyValueStore + Clone>(
    config: &IdpConfig,
    storage: &HandlerStorage<KV>,
    email_sender: Option<&Arc<dyn EmailSender>>,
    ctx: &Ctx,
) -> Result<HandlerResponse, IdpError> {
    platform_setup::resend_setup_email(config, storage, email_sender, ctx).await
}

/// Handle `POST /auth/v1/platform/ownership/complete` and direct secret-mode
/// `POST /auth/v1/platform/ownership/claim`.
///
/// # Errors
///
/// Returns [`IdpError`] if the request body is invalid, ownership is already
/// established, secrets are missing or incorrect, or session creation fails.
#[instrument(skip_all)]
pub async fn platform_ownership_complete<KV: KeyValueStore + Clone>(
    config: &IdpConfig,
    storage: &HandlerStorage<KV>,
    session_service: &SessionService<KvCredentialStore<KV>>,
    audit_sink: &dyn AuditSink,
    ctx: &Ctx,
    req: &SimpleIncomingRequest,
) -> Result<HandlerResponse, IdpError> {
    let payload: DirectOwnershipSetupRequest = parse_json_body(req)?;
    platform_setup::complete_platform_ownership(
        config,
        storage,
        session_service,
        audit_sink,
        ctx,
        payload,
    )
    .await
}

/// Handle `POST /auth/v1/platform/ownership/start`.
///
/// # Errors
///
/// Returns [`IdpError`] if the caller is unauthenticated, email delivery is not configured,
/// the secret is invalid, or setup is closed.
#[instrument(skip_all)]
pub async fn platform_ownership_start<KV: KeyValueStore + Clone>(
    config: &IdpConfig,
    storage: &HandlerStorage<KV>,
    email_sender: Option<&Arc<dyn EmailSender>>,
    caller: &CallerIdentity,
    ctx: &Ctx,
    req: &SimpleIncomingRequest,
) -> Result<HandlerResponse, IdpError> {
    if caller.is_anonymous() || !caller.is_session() {
        return Err(IdpError::Unauthorized("Authentication required".into()));
    }
    let sender = email_sender
        .cloned()
        .ok_or_else(|| IdpError::ServiceUnavailable("Email sender is not configured".into()))?;
    let secret = config
        .platform_setup_secret
        .as_deref()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| IdpError::Forbidden("Platform setup secret is not configured".into()))?;
    let user = storage::find_user_by_id(storage.query_store.as_ref(), &caller.subject)
        .await?
        .ok_or_else(|| IdpError::Unauthorized("Account not found".into()))?;
    let configured = config
        .platform_owner_email
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| IdpError::Forbidden("Platform owner email is not configured".into()))?;
    if !user.email.eq_ignore_ascii_case(configured) {
        return Err(IdpError::Forbidden(
            "Signed-in user does not match configured owner email".into(),
        ));
    }
    let owner_email = configured.to_string();

    let body: StartOwnershipRequest = parse_json_body(req)?;
    let ownership_cfg = OwnershipConfig::default()
        .with_proof_ttl_seconds(config.ownership_proof_ttl_seconds)
        .with_from_address(config.effective_email_from());
    let service = SqlOwnershipService::new(
        Arc::clone(&storage.query_store),
        sender,
        ctx.clone(),
        secret,
        owner_email,
        ownership_cfg,
    );
    let started = service
        .start_setup(UserId::new(&caller.subject), &body.secret)
        .await
        .map_err(map_setup_error)?;
    Ok(HandlerResponse::ok(serde_json::json!({
        "status": "verification_sent",
        "recipient": started.recipient,
    })))
}

/// Handle `POST /auth/v1/platform/ownership/claim`.
///
/// # Errors
///
/// Returns [`IdpError`] if the caller is unauthenticated, the token is invalid,
/// or ownership is already closed.
#[instrument(skip_all)]
pub async fn platform_ownership_claim<KV: KeyValueStore + Clone>(
    config: &IdpConfig,
    storage: &HandlerStorage<KV>,
    email_sender: Option<&Arc<dyn EmailSender>>,
    caller: &CallerIdentity,
    ctx: &Ctx,
    req: &SimpleIncomingRequest,
) -> Result<HandlerResponse, IdpError> {
    if caller.is_anonymous() || !caller.is_session() {
        return Err(IdpError::Unauthorized("Authentication required".into()));
    }
    let sender: Arc<dyn EmailSender> = email_sender
        .cloned()
        .unwrap_or_else(|| Arc::new(foundation_email::MemoryEmailSender::new()));
    let user = storage::find_user_by_id(storage.query_store.as_ref(), &caller.subject)
        .await?
        .ok_or_else(|| IdpError::Unauthorized("Account not found".into()))?;
    let configured = config
        .platform_owner_email
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| IdpError::Forbidden("Platform owner email is not configured".into()))?;
    if !user.email.eq_ignore_ascii_case(configured) {
        return Err(IdpError::Forbidden(
            "Signed-in user does not match configured owner email".into(),
        ));
    }
    let owner_email = configured.to_string();

    let body: ClaimOwnershipRequest = parse_json_body(req)?;
    let ownership_cfg = OwnershipConfig::default()
        .with_proof_ttl_seconds(config.ownership_proof_ttl_seconds)
        .with_from_address(config.effective_email_from());
    let service = SqlOwnershipService::new(
        Arc::clone(&storage.query_store),
        sender,
        ctx.clone(),
        config.platform_setup_secret.clone().unwrap_or_default(),
        owner_email,
        ownership_cfg,
    );
    let established = service
        .establish_owner(UserId::new(&caller.subject), &Token::new(&body.token))
        .await
        .map_err(map_setup_error)?;
    Ok(HandlerResponse::ok(serde_json::json!({
        "status": "established",
        "owner": established.owner.as_str(),
    })))
}

/// Handle `GET /auth/v1/tenants`.
///
/// # Errors
///
/// Returns [`IdpError`] if the caller is not the `SuperAdmin` or storage fails.
#[instrument(skip_all)]
pub async fn tenants_list<KV: KeyValueStore + Clone>(
    storage: &HandlerStorage<KV>,
    caller: &CallerIdentity,
    ctx: &Ctx,
) -> Result<HandlerResponse, IdpError> {
    let service = SqlTenantRoleService::new(Arc::clone(&storage.query_store), ctx.clone());
    let tenants = service
        .list_tenants(&AccountId::new(&caller.subject))
        .await
        .map_err(map_role_error)?;
    Ok(HandlerResponse::ok(serde_json::json!({
        "tenants": tenants,
    })))
}

/// Handle `POST /auth/v1/tenants`.
///
/// # Errors
///
/// Returns [`IdpError`] if the request is malformed, the caller is not the `SuperAdmin`,
/// or storage fails.
#[instrument(skip_all)]
pub async fn tenants_create<KV: KeyValueStore + Clone>(
    storage: &HandlerStorage<KV>,
    caller: &CallerIdentity,
    ctx: &Ctx,
    req: &SimpleIncomingRequest,
) -> Result<HandlerResponse, IdpError> {
    let body: CreateTenantRequest = parse_json_body(req)?;
    let tenant_id = if let Some(id) = body.id.filter(|s| !s.trim().is_empty()) {
        TenantId::new(id.trim())
    } else {
        let env = ctx
            .require_env()
            .map_err(|e| IdpError::Internal(e.to_string()))?;
        TenantId::new(&env.ids().next_id().to_string())
    };
    let service = SqlTenantRoleService::new(Arc::clone(&storage.query_store), ctx.clone());
    let record = service
        .create_tenant(
            &AccountId::new(&caller.subject),
            tenant_id,
            &body.subdomain,
            &body.name,
        )
        .await
        .map_err(map_role_error)?;
    let json = serde_json::to_value(record).map_err(|e| IdpError::Internal(e.to_string()))?;
    Ok(HandlerResponse::ok(json))
}

/// Handle `POST /auth/v1/tenants/{id}/suspend`.
///
/// # Errors
///
/// Returns [`IdpError`] if the caller is not the `SuperAdmin` or the tenant is missing.
#[instrument(skip_all)]
pub async fn tenant_suspend<KV: KeyValueStore + Clone>(
    storage: &HandlerStorage<KV>,
    caller: &CallerIdentity,
    ctx: &Ctx,
    req: &SimpleIncomingRequest,
) -> Result<HandlerResponse, IdpError> {
    let tenant_id = extract_tenant_id(&req.request_url.url)?;
    let service = SqlTenantRoleService::new(Arc::clone(&storage.query_store), ctx.clone());
    service
        .suspend_tenant(&AccountId::new(&caller.subject), &tenant_id)
        .await
        .map_err(map_role_error)?;
    Ok(HandlerResponse::ok(serde_json::json!({
        "tenant_id": tenant_id.as_str(),
        "status": "suspended",
    })))
}

/// Handle `POST /auth/v1/tenants/{id}/owner` (appoint or transfer).
///
/// # Errors
///
/// Returns [`IdpError`] if the caller is not the `SuperAdmin`, the request is invalid,
/// or the appointment or transfer fails.
#[instrument(skip_all)]
pub async fn tenant_owner<KV: KeyValueStore + Clone>(
    storage: &HandlerStorage<KV>,
    caller: &CallerIdentity,
    ctx: &Ctx,
    req: &SimpleIncomingRequest,
) -> Result<HandlerResponse, IdpError> {
    let tenant_id = extract_tenant_id(&req.request_url.url)?;
    let body: TenantOwnerRequest = parse_json_body(req)?;
    let service = SqlTenantRoleService::new(Arc::clone(&storage.query_store), ctx.clone());
    let actor = AccountId::new(&caller.subject);

    if let (Some(from), Some(to)) = (body.from_account_id, body.to_account_id) {
        service
            .transfer_tenant_owner(
                &actor,
                &tenant_id,
                &AccountId::new(&from),
                &AccountId::new(&to),
            )
            .await
            .map_err(map_role_error)?;
        return Ok(HandlerResponse::ok(serde_json::json!({
            "tenant_id": tenant_id.as_str(),
            "owner": to,
            "operation": "transferred",
        })));
    }

    let account = body
        .account_id
        .ok_or_else(|| IdpError::BadRequest("Missing account_id or transfer pair".into()))?;
    service
        .appoint_tenant_owner(&actor, &tenant_id, &AccountId::new(&account))
        .await
        .map_err(map_role_error)?;
    Ok(HandlerResponse::ok(serde_json::json!({
        "tenant_id": tenant_id.as_str(),
        "owner": account,
        "operation": "appointed",
    })))
}

/// Handle `POST /auth/v1/tenants/{id}/roles` (grant or remove).
///
/// # Errors
///
/// Returns [`IdpError`] if the caller is not the `SuperAdmin` or the role request is invalid.
#[instrument(skip_all)]
pub async fn tenant_roles<KV: KeyValueStore + Clone>(
    storage: &HandlerStorage<KV>,
    caller: &CallerIdentity,
    ctx: &Ctx,
    req: &SimpleIncomingRequest,
) -> Result<HandlerResponse, IdpError> {
    let tenant_id = extract_tenant_id(&req.request_url.url)?;
    let body: TenantRoleRequest = parse_json_body(req)?;
    let service = SqlTenantRoleService::new(Arc::clone(&storage.query_store), ctx.clone());
    let actor = AccountId::new(&caller.subject);
    let account = AccountId::new(&body.account_id);

    match body.action.as_str() {
        "grant" => {
            service
                .grant_role(&actor, &tenant_id, &account, body.role)
                .await
                .map_err(map_role_error)?;
        }
        "remove" => {
            service
                .remove_role(&actor, &tenant_id, &account, body.role)
                .await
                .map_err(map_role_error)?;
        }
        other => {
            return Err(IdpError::BadRequest(format!(
                "Unsupported role action: {other}"
            )));
        }
    }

    Ok(HandlerResponse::ok(serde_json::json!({
        "tenant_id": tenant_id.as_str(),
        "account_id": body.account_id,
        "role": body.role,
        "action": body.action,
    })))
}

/// Handle `POST /auth/v1/tenants/{id}/invitations`.
///
/// # Errors
///
/// Returns [`IdpError`] if email delivery is unconfigured, Cedar denies the invitation,
/// or storage fails.
#[instrument(skip_all)]
pub async fn tenant_invitations_create<KV: KeyValueStore + Clone>(
    config: &IdpConfig,
    storage: &HandlerStorage<KV>,
    email_sender: Option<&Arc<dyn EmailSender>>,
    caller: &CallerIdentity,
    ctx: &Ctx,
    req: &SimpleIncomingRequest,
) -> Result<HandlerResponse, IdpError> {
    let sender = email_sender
        .cloned()
        .ok_or_else(|| IdpError::ServiceUnavailable("Email sender is not configured".into()))?;
    let tenant_id = extract_tenant_id(&req.request_url.url)?;
    let body: InviteMemberRequest = parse_json_body(req)?;
    let actor =
        resolve_caller_tenant_account(storage.query_store.as_ref(), &caller.subject, &tenant_id)
            .await?;

    let inv_cfg = InvitationConfig::default()
        .with_ttl_seconds(config.tenant_invitation_ttl_seconds)
        .with_from_address(config.effective_email_from());
    let service = SqlMemberManagementService::new(
        Arc::clone(&storage.query_store),
        sender,
        ctx.clone(),
        inv_cfg,
    );
    let invitation = service
        .invite_member(
            &tenant_id,
            &actor,
            EmailAddress::new(&body.email),
            body.role,
        )
        .await
        .map_err(map_member_error)?;
    let json = serde_json::to_value(invitation).map_err(|e| IdpError::Internal(e.to_string()))?;
    Ok(HandlerResponse::ok(json))
}

/// Handle `POST /auth/v1/tenants/{id}/invitations/accept`.
///
/// # Errors
///
/// Returns [`IdpError`] if mailbox proof is missing or invalid, or the invitation is invalid.
#[instrument(skip_all)]
pub async fn tenant_invitations_accept<KV: KeyValueStore + Clone>(
    config: &IdpConfig,
    storage: &HandlerStorage<KV>,
    provider_service: Option<&Arc<ProviderService<dyn QueryStore>>>,
    ctx: &Ctx,
    req: &SimpleIncomingRequest,
) -> Result<HandlerResponse, IdpError> {
    let tenant_id = extract_tenant_id(&req.request_url.url)?;
    let body: AcceptInvitationRequest = parse_json_body(req)?;
    let identity_provider: Arc<dyn IdentityProvider> = Arc::new(UpstreamIdentityProvider::new(
        Arc::clone(&storage.query_store),
        provider_service.cloned(),
        config.issuer_url.clone(),
        ctx.clone(),
    ));
    let service = SqlInvitationService::new(
        Arc::clone(&storage.query_store),
        identity_provider,
        ctx.clone(),
    );
    let proof = body.proof.as_deref().map(MailboxProof::new);
    let account_id = service
        .request_acceptance(&InvitationId::new(&body.invitation_id), proof.as_ref())
        .await
        .map_err(map_invitation_error)?;
    Ok(HandlerResponse::ok(serde_json::json!({
        "tenant_id": tenant_id.as_str(),
        "invitation_id": body.invitation_id,
        "account_id": account_id.as_str(),
        "account_state": "inactive",
    })))
}

/// Handle `POST /auth/v1/tenants/{id}/invitations/activate`.
///
/// # Errors
///
/// Returns [`IdpError`] if the activation payload is invalid or setup fails.
#[instrument(skip_all)]
pub async fn tenant_invitations_activate<KV: KeyValueStore + Clone>(
    config: &IdpConfig,
    storage: &HandlerStorage<KV>,
    provider_service: Option<&Arc<ProviderService<dyn QueryStore>>>,
    pending_sign_in_store: &PendingSignInStore<KV>,
    ctx: &Ctx,
    req: &SimpleIncomingRequest,
) -> Result<HandlerResponse, IdpError> {
    let tenant_id = extract_tenant_id(&req.request_url.url)?;
    let body: ActivateInvitationRequest = parse_json_body(req)?;
    let has_password = body.password.as_deref().is_some_and(|pw| !pw.is_empty());
    let has_google = body
        .google_auth_code
        .as_deref()
        .is_some_and(|code| !code.is_empty());
    let has_external = body
        .provider
        .as_deref()
        .is_some_and(|p| !p.trim().is_empty())
        && body
            .auth_code
            .as_deref()
            .is_some_and(|code| !code.trim().is_empty());

    let method = if has_password && !has_google && !has_external {
        SignInMethod::Password(Password::new(body.password.as_deref().unwrap_or_default()))
    } else if !has_password && (has_google || has_external) {
        let (requested_provider, auth_code) = if has_external {
            (
                body.provider
                    .as_deref()
                    .unwrap_or_default()
                    .trim()
                    .to_ascii_lowercase(),
                body.auth_code.unwrap_or_default(),
            )
        } else {
            (
                "google".to_string(),
                body.google_auth_code.unwrap_or_default(),
            )
        };

        let (code_verifier, nonce) =
            if let Some(state) = body.state.as_deref().filter(|s| !s.trim().is_empty()) {
                let session = pending_sign_in_store
                    .take(state, ctx)
                    .await
                    .map_err(|e| IdpError::BadRequest(format!("session: {e}")))?;
                if !providers_equivalent(&session.provider_id, &requested_provider) {
                    return Err(IdpError::BadRequest(
                        "OAuth state does not match the requested provider".into(),
                    ));
                }
                (session.code_verifier, session.nonce)
            } else {
                (body.code_verifier, body.nonce)
            };

        SignInMethod::external(
            requested_provider,
            auth_code,
            code_verifier,
            body.redirect_uri,
            nonce,
        )
    } else {
        return Err(IdpError::BadRequest(
            "Provide either password, google_auth_code, or provider with auth_code".into(),
        ));
    };

    let identity_provider: Arc<dyn IdentityProvider> = Arc::new(UpstreamIdentityProvider::new(
        Arc::clone(&storage.query_store),
        provider_service.cloned(),
        config.issuer_url.clone(),
        ctx.clone(),
    ));
    let service = SqlInvitationService::new(
        Arc::clone(&storage.query_store),
        identity_provider,
        ctx.clone(),
    );
    service
        .complete_sign_in_setup(&tenant_id, &AccountId::new(&body.account_id), method)
        .await
        .map_err(map_invitation_error)?;
    Ok(HandlerResponse::ok(serde_json::json!({
        "tenant_id": tenant_id.as_str(),
        "account_id": body.account_id,
        "account_state": "active",
    })))
}

fn providers_equivalent(a: &str, b: &str) -> bool {
    let normalize = |raw: &str| {
        let lower = raw.trim().to_ascii_lowercase();
        if lower == "twitter" {
            "x".to_string()
        } else {
            lower
        }
    };
    normalize(a) == normalize(b)
}

/// Handle `GET /auth/v1/tenants/{id}/members`.
///
/// # Errors
///
/// Returns [`IdpError`] if Cedar denies viewing linked methods or storage fails.
#[instrument(skip_all)]
pub async fn tenant_members_list<KV: KeyValueStore + Clone>(
    storage: &HandlerStorage<KV>,
    caller: &CallerIdentity,
    req: &SimpleIncomingRequest,
) -> Result<HandlerResponse, IdpError> {
    let tenant_id = extract_tenant_id(&req.request_url.url)?;
    let actor =
        resolve_caller_tenant_account(storage.query_store.as_ref(), &caller.subject, &tenant_id)
            .await?;

    let allowed = is_tenant_action_allowed(
        storage.query_store.as_ref(),
        &tenant_id,
        &actor,
        "view_linked_methods",
    )
    .await
    .map_err(IdpError::Internal)?;
    if !allowed {
        return Err(IdpError::Forbidden("not authorized".into()));
    }

    let mut stream = storage
        .query_store
        .query(
            "SELECT account_id, email, role, state FROM tenant_memberships \
             WHERE tenant_id = ? ORDER BY created_at ASC, account_id ASC",
            &[DataValue::Text(tenant_id.as_str().to_string())],
        )
        .await
        .map_err(|e| IdpError::Internal(e.to_string()))?;

    let mut raw_members = Vec::new();
    while let Some(row) = stream.next().await {
        let row = row.map_err(|e| IdpError::Internal(e.to_string()))?;
        let account_id: String = row
            .get_by_name("account_id")
            .map_err(|e| IdpError::Internal(e.to_string()))?;
        let email: String = row
            .get_by_name("email")
            .map_err(|e| IdpError::Internal(e.to_string()))?;
        let role: String = row
            .get_by_name("role")
            .map_err(|e| IdpError::Internal(e.to_string()))?;
        let state: String = row
            .get_by_name("state")
            .map_err(|e| IdpError::Internal(e.to_string()))?;
        raw_members.push((account_id, email, role, state));
    }
    drop(stream);

    let mut members = Vec::with_capacity(raw_members.len());
    for (account_id, email, role, state) in raw_members {
        let methods = load_member_linked_methods(
            storage.query_store.as_ref(),
            &tenant_id,
            &actor,
            &AccountId::new(&account_id),
        )
        .await
        .map_err(map_member_error)?;
        members.push(serde_json::json!({
            "account_id": account_id,
            "email": email,
            "role": role,
            "state": state,
            "linked_methods": methods,
        }));
    }

    Ok(HandlerResponse::ok(serde_json::json!({
        "tenant_id": tenant_id.as_str(),
        "members": members,
    })))
}

/// Handle `POST /auth/v1/tenants/{id}/authorize`.
///
/// # Errors
///
/// Returns [`IdpError`] if the request body is invalid or Cedar evaluation fails.
#[instrument(skip_all)]
pub async fn tenant_authorize<KV: KeyValueStore + Clone>(
    storage: &HandlerStorage<KV>,
    caller: &CallerIdentity,
    req: &SimpleIncomingRequest,
) -> Result<HandlerResponse, IdpError> {
    let tenant_id = extract_tenant_id(&req.request_url.url)?;
    let body: AuthorizeTenantRequest = parse_json_body(req)?;
    let account =
        resolve_caller_tenant_account(storage.query_store.as_ref(), &caller.subject, &tenant_id)
            .await?;

    let allowed = if let Some(report) = body.report {
        let app_allowed = is_tenant_service_allowed(
            storage.query_store.as_ref(),
            &tenant_id,
            &account,
            tenant_id.as_str(),
        )
        .await
        .map_err(IdpError::Internal)?;
        if app_allowed {
            is_report_allowed(
                storage.query_store.as_ref(),
                &tenant_id,
                &account,
                report.as_cedar_id(),
            )
            .await
            .map_err(IdpError::Internal)?
        } else {
            false
        }
    } else if let Some(action) = body.action.as_deref() {
        is_tenant_action_allowed(storage.query_store.as_ref(), &tenant_id, &account, action)
            .await
            .map_err(IdpError::Internal)?
    } else {
        let service = body
            .service
            .as_deref()
            .unwrap_or_else(|| tenant_id.as_str());
        if service == ServiceId::CENTRAL_ADMIN || service != tenant_id.as_str() {
            false
        } else {
            is_tenant_service_allowed(storage.query_store.as_ref(), &tenant_id, &account, service)
                .await
                .map_err(IdpError::Internal)?
        }
    };

    let decision = if allowed {
        AccessDecision::Allowed
    } else {
        AccessDecision::Denied
    };

    Ok(HandlerResponse::ok(serde_json::json!({
        "tenant_id": tenant_id.as_str(),
        "account_id": account.as_str(),
        "decision": decision,
    })))
}

/// Handle `PUT /auth/v1/tenants/{id}` (rename tenant).
///
/// # Errors
///
/// Returns [`IdpError`] if the caller is not the `SuperAdmin` or the tenant is missing.
#[instrument(skip_all)]
pub async fn tenant_rename<KV: KeyValueStore + Clone>(
    storage: &HandlerStorage<KV>,
    caller: &CallerIdentity,
    ctx: &Ctx,
    req: &SimpleIncomingRequest,
) -> Result<HandlerResponse, IdpError> {
    let tenant_id = extract_tenant_id(&req.request_url.url)?;
    let body: RenameTenantRequest = parse_json_body(req)?;
    let service = SqlTenantRoleService::new(Arc::clone(&storage.query_store), ctx.clone());
    let record = service
        .rename_tenant(&AccountId::new(&caller.subject), &tenant_id, &body.name)
        .await
        .map_err(map_role_error)?;
    let json = serde_json::to_value(record).map_err(|e| IdpError::Internal(e.to_string()))?;
    Ok(HandlerResponse::ok(json))
}

/// Handle `DELETE /auth/v1/tenants/{id}`.
///
/// # Errors
///
/// Returns [`IdpError`] if the caller is not the `SuperAdmin` or the tenant is missing.
#[instrument(skip_all)]
pub async fn tenant_delete<KV: KeyValueStore + Clone>(
    storage: &HandlerStorage<KV>,
    caller: &CallerIdentity,
    ctx: &Ctx,
    req: &SimpleIncomingRequest,
) -> Result<HandlerResponse, IdpError> {
    let tenant_id = extract_tenant_id(&req.request_url.url)?;
    let service = SqlTenantRoleService::new(Arc::clone(&storage.query_store), ctx.clone());
    service
        .delete_tenant(&AccountId::new(&caller.subject), &tenant_id)
        .await
        .map_err(map_role_error)?;
    Ok(HandlerResponse::ok(serde_json::json!({
        "tenant_id": tenant_id.as_str(),
        "status": "deleted",
    })))
}

/// Handle `POST /auth/v1/tenants/{id}/reactivate`.
///
/// # Errors
///
/// Returns [`IdpError`] if the caller is not the `SuperAdmin` or the tenant is missing.
#[instrument(skip_all)]
pub async fn tenant_reactivate<KV: KeyValueStore + Clone>(
    storage: &HandlerStorage<KV>,
    caller: &CallerIdentity,
    ctx: &Ctx,
    req: &SimpleIncomingRequest,
) -> Result<HandlerResponse, IdpError> {
    let tenant_id = extract_tenant_id(&req.request_url.url)?;
    let service = SqlTenantRoleService::new(Arc::clone(&storage.query_store), ctx.clone());
    service
        .reactivate_tenant(&AccountId::new(&caller.subject), &tenant_id)
        .await
        .map_err(map_role_error)?;
    Ok(HandlerResponse::ok(serde_json::json!({
        "tenant_id": tenant_id.as_str(),
        "status": "active",
    })))
}

fn build_delegated_admin_service<KV: KeyValueStore + Clone>(
    config: &IdpConfig,
    storage: &HandlerStorage<KV>,
    email_sender: Option<&Arc<dyn EmailSender>>,
    ctx: &Ctx,
) -> SqlDelegatedAdminService<dyn QueryStore> {
    let sender: Arc<dyn EmailSender> = email_sender
        .cloned()
        .unwrap_or_else(|| Arc::new(foundation_email::MemoryEmailSender::new()));
    let inv_cfg = InvitationConfig::default()
        .with_ttl_seconds(config.tenant_invitation_ttl_seconds)
        .with_from_address(config.effective_email_from());
    SqlDelegatedAdminService::new(Arc::clone(&storage.query_store), sender, ctx.clone(), inv_cfg)
}

/// Handle `GET /auth/v1/admin/delegated-admins`.
///
/// # Errors
///
/// Returns [`IdpError`] if the caller is not the `SuperAdmin` or storage fails.
#[instrument(skip_all)]
pub async fn delegated_admins_list<KV: KeyValueStore + Clone>(
    config: &IdpConfig,
    storage: &HandlerStorage<KV>,
    email_sender: Option<&Arc<dyn EmailSender>>,
    caller: &CallerIdentity,
    ctx: &Ctx,
) -> Result<HandlerResponse, IdpError> {
    let service = build_delegated_admin_service(config, storage, email_sender, ctx);
    let list = service
        .list_delegated_admins(&UserId::new(&caller.subject))
        .await
        .map_err(map_delegated_admin_error)?;
    Ok(HandlerResponse::ok(serde_json::json!({
        "delegated_admins": list,
    })))
}

/// Handle `POST /auth/v1/admin/delegated-admins`.
///
/// # Errors
///
/// Returns [`IdpError`] if the caller is not the `SuperAdmin` or validation fails.
#[instrument(skip_all)]
pub async fn delegated_admins_grant<KV: KeyValueStore + Clone>(
    config: &IdpConfig,
    storage: &HandlerStorage<KV>,
    email_sender: Option<&Arc<dyn EmailSender>>,
    caller: &CallerIdentity,
    ctx: &Ctx,
    req: &SimpleIncomingRequest,
) -> Result<HandlerResponse, IdpError> {
    let body: GrantDelegatedAdminRequest = parse_json_body(req)?;
    let service = build_delegated_admin_service(config, storage, email_sender, ctx);
    let record = service
        .grant_delegated_admin(
            &UserId::new(&caller.subject),
            &UserId::new(&body.user_id),
            body.scope,
        )
        .await
        .map_err(map_delegated_admin_error)?;
    let json = serde_json::to_value(record).map_err(|e| IdpError::Internal(e.to_string()))?;
    Ok(HandlerResponse::ok(json))
}

/// Handle `GET /auth/v1/admin/delegated-admins/{id}`.
///
/// # Errors
///
/// Returns [`IdpError`] if the caller is not the `SuperAdmin` or the assignment is missing.
#[instrument(skip_all)]
pub async fn delegated_admins_get<KV: KeyValueStore + Clone>(
    config: &IdpConfig,
    storage: &HandlerStorage<KV>,
    email_sender: Option<&Arc<dyn EmailSender>>,
    caller: &CallerIdentity,
    ctx: &Ctx,
    req: &SimpleIncomingRequest,
) -> Result<HandlerResponse, IdpError> {
    let target = extract_delegated_admin_user_id(&req.request_url.url)?;
    let service = build_delegated_admin_service(config, storage, email_sender, ctx);
    let record = service
        .get_delegated_admin(&UserId::new(&caller.subject), &target)
        .await
        .map_err(map_delegated_admin_error)?
        .ok_or_else(|| IdpError::NotFound("DelegatedAdmin assignment not found".into()))?;
    let json = serde_json::to_value(record).map_err(|e| IdpError::Internal(e.to_string()))?;
    Ok(HandlerResponse::ok(json))
}

/// Handle `PUT /auth/v1/admin/delegated-admins/{id}`.
///
/// # Errors
///
/// Returns [`IdpError`] if the caller is not the `SuperAdmin` or scope update fails.
#[instrument(skip_all)]
pub async fn delegated_admins_update<KV: KeyValueStore + Clone>(
    config: &IdpConfig,
    storage: &HandlerStorage<KV>,
    email_sender: Option<&Arc<dyn EmailSender>>,
    caller: &CallerIdentity,
    ctx: &Ctx,
    req: &SimpleIncomingRequest,
) -> Result<HandlerResponse, IdpError> {
    let target = extract_delegated_admin_user_id(&req.request_url.url)?;
    let body: UpdateDelegatedAdminScopeRequest = parse_json_body(req)?;
    let service = build_delegated_admin_service(config, storage, email_sender, ctx);
    let record = service
        .update_delegated_admin_scope(&UserId::new(&caller.subject), &target, body.scope)
        .await
        .map_err(map_delegated_admin_error)?;
    let json = serde_json::to_value(record).map_err(|e| IdpError::Internal(e.to_string()))?;
    Ok(HandlerResponse::ok(json))
}

/// Handle `DELETE /auth/v1/admin/delegated-admins/{id}`.
///
/// # Errors
///
/// Returns [`IdpError`] if the caller is not the `SuperAdmin` or revocation fails.
#[instrument(skip_all)]
pub async fn delegated_admins_revoke<KV: KeyValueStore + Clone>(
    config: &IdpConfig,
    storage: &HandlerStorage<KV>,
    email_sender: Option<&Arc<dyn EmailSender>>,
    caller: &CallerIdentity,
    ctx: &Ctx,
    req: &SimpleIncomingRequest,
) -> Result<HandlerResponse, IdpError> {
    let target = extract_delegated_admin_user_id(&req.request_url.url)?;
    let service = build_delegated_admin_service(config, storage, email_sender, ctx);
    service
        .revoke_delegated_admin(&UserId::new(&caller.subject), &target)
        .await
        .map_err(map_delegated_admin_error)?;
    Ok(HandlerResponse::ok(serde_json::json!({
        "user_id": target.as_str(),
        "status": "revoked",
    })))
}

/// Handle `GET /auth/v1/tenants/{id}/apps`.
///
/// # Errors
///
/// Returns [`IdpError`] if the caller is not authorized or storage fails.
#[instrument(skip_all)]
pub async fn tenant_apps_list<KV: KeyValueStore + Clone>(
    config: &IdpConfig,
    storage: &HandlerStorage<KV>,
    email_sender: Option<&Arc<dyn EmailSender>>,
    caller: &CallerIdentity,
    ctx: &Ctx,
    req: &SimpleIncomingRequest,
) -> Result<HandlerResponse, IdpError> {
    let tenant_id = extract_tenant_id(&req.request_url.url)?;
    let service = build_delegated_admin_service(config, storage, email_sender, ctx);
    let apps = service
        .list_tenant_apps(&tenant_id, &UserId::new(&caller.subject))
        .await
        .map_err(map_delegated_admin_error)?;
    Ok(HandlerResponse::ok(serde_json::json!({
        "tenant_id": tenant_id.as_str(),
        "apps": apps,
    })))
}

/// Handle `POST /auth/v1/tenants/{id}/apps`.
///
/// # Errors
///
/// Returns [`IdpError`] if the caller is not authorized or storage fails.
#[instrument(skip_all)]
pub async fn tenant_apps_create<KV: KeyValueStore + Clone>(
    config: &IdpConfig,
    storage: &HandlerStorage<KV>,
    email_sender: Option<&Arc<dyn EmailSender>>,
    caller: &CallerIdentity,
    ctx: &Ctx,
    req: &SimpleIncomingRequest,
) -> Result<HandlerResponse, IdpError> {
    let tenant_id = extract_tenant_id(&req.request_url.url)?;
    let body: TenantAppRequest = parse_json_body(req)?;
    let app_id = if let Some(id) = body.id.filter(|s| !s.trim().is_empty()) {
        TenantAppId::new(id.trim())
    } else {
        let env = ctx
            .require_env()
            .map_err(|e| IdpError::Internal(e.to_string()))?;
        TenantAppId::new(&env.ids().next_id().to_string())
    };
    let service = build_delegated_admin_service(config, storage, email_sender, ctx);
    let app = service
        .create_tenant_app(
            &tenant_id,
            &UserId::new(&caller.subject),
            app_id,
            &body.name,
            body.redirect_uris,
        )
        .await
        .map_err(map_delegated_admin_error)?;
    let json = serde_json::to_value(app).map_err(|e| IdpError::Internal(e.to_string()))?;
    Ok(HandlerResponse::ok(json))
}

/// Handle `GET /auth/v1/tenants/{id}/apps/{app_id}`.
///
/// # Errors
///
/// Returns [`IdpError`] if the caller is not authorized or the app is missing.
#[instrument(skip_all)]
pub async fn tenant_apps_read<KV: KeyValueStore + Clone>(
    config: &IdpConfig,
    storage: &HandlerStorage<KV>,
    email_sender: Option<&Arc<dyn EmailSender>>,
    caller: &CallerIdentity,
    ctx: &Ctx,
    req: &SimpleIncomingRequest,
) -> Result<HandlerResponse, IdpError> {
    let (tenant_id, app_id) = extract_tenant_app_id(&req.request_url.url)?;
    let service = build_delegated_admin_service(config, storage, email_sender, ctx);
    let app = service
        .read_tenant_app(&tenant_id, &UserId::new(&caller.subject), &app_id)
        .await
        .map_err(map_delegated_admin_error)?;
    let json = serde_json::to_value(app).map_err(|e| IdpError::Internal(e.to_string()))?;
    Ok(HandlerResponse::ok(json))
}

/// Handle `PUT /auth/v1/tenants/{id}/apps/{app_id}`.
///
/// # Errors
///
/// Returns [`IdpError`] if the caller is not authorized or the app is missing.
#[instrument(skip_all)]
pub async fn tenant_apps_update<KV: KeyValueStore + Clone>(
    config: &IdpConfig,
    storage: &HandlerStorage<KV>,
    email_sender: Option<&Arc<dyn EmailSender>>,
    caller: &CallerIdentity,
    ctx: &Ctx,
    req: &SimpleIncomingRequest,
) -> Result<HandlerResponse, IdpError> {
    let (tenant_id, app_id) = extract_tenant_app_id(&req.request_url.url)?;
    let body: TenantAppRequest = parse_json_body(req)?;
    let service = build_delegated_admin_service(config, storage, email_sender, ctx);
    let app = service
        .update_tenant_app(
            &tenant_id,
            &UserId::new(&caller.subject),
            &app_id,
            &body.name,
            body.redirect_uris,
        )
        .await
        .map_err(map_delegated_admin_error)?;
    let json = serde_json::to_value(app).map_err(|e| IdpError::Internal(e.to_string()))?;
    Ok(HandlerResponse::ok(json))
}

/// Handle `DELETE /auth/v1/tenants/{id}/apps/{app_id}`.
///
/// # Errors
///
/// Returns [`IdpError`] if the caller is not authorized or the app is missing.
#[instrument(skip_all)]
pub async fn tenant_apps_delete<KV: KeyValueStore + Clone>(
    config: &IdpConfig,
    storage: &HandlerStorage<KV>,
    email_sender: Option<&Arc<dyn EmailSender>>,
    caller: &CallerIdentity,
    ctx: &Ctx,
    req: &SimpleIncomingRequest,
) -> Result<HandlerResponse, IdpError> {
    let (tenant_id, app_id) = extract_tenant_app_id(&req.request_url.url)?;
    let service = build_delegated_admin_service(config, storage, email_sender, ctx);
    service
        .delete_tenant_app(&tenant_id, &UserId::new(&caller.subject), &app_id)
        .await
        .map_err(map_delegated_admin_error)?;
    Ok(HandlerResponse::ok(serde_json::json!({
        "tenant_id": tenant_id.as_str(),
        "app_id": app_id.as_str(),
        "status": "deleted",
    })))
}

/// Handle `GET /auth/v1/tenants/{id}/local-rules`.
///
/// # Errors
///
/// Returns [`IdpError`] if the caller is neither `SuperAdmin` nor `TenantOwner`.
#[instrument(skip_all)]
pub async fn tenant_local_rules_get<KV: KeyValueStore + Clone>(
    config: &IdpConfig,
    storage: &HandlerStorage<KV>,
    email_sender: Option<&Arc<dyn EmailSender>>,
    caller: &CallerIdentity,
    ctx: &Ctx,
    req: &SimpleIncomingRequest,
) -> Result<HandlerResponse, IdpError> {
    let tenant_id = extract_tenant_id(&req.request_url.url)?;
    let service = build_delegated_admin_service(config, storage, email_sender, ctx);
    let policy_text = service
        .get_tenant_local_rules(&tenant_id, &UserId::new(&caller.subject))
        .await
        .map_err(map_delegated_admin_error)?;
    Ok(HandlerResponse::ok(serde_json::json!({
        "tenant_id": tenant_id.as_str(),
        "policy_text": policy_text,
    })))
}

/// Handle `PUT /auth/v1/tenants/{id}/local-rules`.
///
/// # Errors
///
/// Returns [`IdpError`] if the caller is neither `SuperAdmin` nor `TenantOwner` or policy is invalid.
#[instrument(skip_all)]
pub async fn tenant_local_rules_set<KV: KeyValueStore + Clone>(
    config: &IdpConfig,
    storage: &HandlerStorage<KV>,
    email_sender: Option<&Arc<dyn EmailSender>>,
    caller: &CallerIdentity,
    ctx: &Ctx,
    req: &SimpleIncomingRequest,
) -> Result<HandlerResponse, IdpError> {
    let tenant_id = extract_tenant_id(&req.request_url.url)?;
    let body: LocalRulesRequest = parse_json_body(req)?;
    let service = build_delegated_admin_service(config, storage, email_sender, ctx);
    service
        .set_tenant_local_rules(&tenant_id, &UserId::new(&caller.subject), &body.policy_text)
        .await
        .map_err(map_delegated_admin_error)?;
    Ok(HandlerResponse::ok(serde_json::json!({
        "tenant_id": tenant_id.as_str(),
        "status": "updated",
    })))
}
