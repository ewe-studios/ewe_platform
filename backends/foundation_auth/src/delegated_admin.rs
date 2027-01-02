//! Delegated multi-tenant administration backed by SQL and Cedar policies.
//!
//! Only the sole `SuperAdmin` grants, updates, lists, or revokes a
//! `DelegatedAdmin` assignment. An explicit scope binds to immutable tenant
//! identifiers (IDs). `DelegatedAdmin` authority stays separate from local
//! tenant memberships and obeys each tenant's local Cedar access rules.

use std::collections::HashSet;
use std::sync::Arc;

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use derive_more::{Display, Error};
use foundation_context::Ctx;
use foundation_db::{DataValue, QueryStore};
use foundation_email::{EmailAddress as DeliveryEmailAddress, EmailMessage, EmailSender};
use futures_lite::StreamExt;
use serde::{Deserialize, Serialize};
use tracing::{info, instrument, warn};

use crate::accept_company_invitation::InvitationId;
use crate::company_access::{AccountId, Role, TenantId, TenantStatus};
use crate::manage_company_members::{
    resolve_main_user_id, EmailAddress, Invitation, InvitationConfig,
};
use crate::ownership::UserId;
use crate::server::models::client::hex_sha256;
use crate::server::services::tenant_cedar::{
    is_delegated_admin_action_allowed, is_super_admin, is_tenant_owner, load_tenant_local_rules,
    load_tenant_status, save_tenant_local_rules, sync_tenant_policies, validate_tenant_policies,
};
use crate::shared::clock::now_millis;

/// Reserved identifier for the central instance administration application.
pub const INSTANCE_ADMIN_APP_ID: &str = "instance_administration";

/// Tenant scope assigned to a `DelegatedAdmin`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "tenant_ids", rename_all = "snake_case")]
pub enum DelegatedScope {
    /// Explicit non-empty set of immutable tenant identifiers.
    Tenants(Vec<TenantId>),
    /// Dynamic scope covering every current and future active tenant.
    AllTenants,
}

impl DelegatedScope {
    /// Convert this scope variant into its SQL `scope_kind` column value.
    #[must_use]
    pub const fn kind_str(&self) -> &'static str {
        match self {
            Self::Tenants(_) => "tenants",
            Self::AllTenants => "all_tenants",
        }
    }
}

/// Persisted `DelegatedAdmin` assignment record.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DelegatedAdminRecord {
    /// Main user identifier holding the `DelegatedAdmin` assignment.
    pub user_id: UserId,
    /// Assigned tenant scope.
    pub scope: DelegatedScope,
    /// Main user identifier of the `SuperAdmin` who granted the assignment.
    pub granted_by: UserId,
    /// Creation timestamp in Unix milliseconds.
    pub created_at: i64,
    /// Last update timestamp in Unix milliseconds.
    pub updated_at: i64,
}

/// Summary of a member inside one tenant.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TenantMemberSummary {
    /// Local tenant account identifier.
    pub account_id: AccountId,
    /// Member email address.
    pub email: String,
    /// Current tenant role.
    pub role: Role,
    /// Membership state (`active` or `inactive`).
    pub state: String,
}

/// Unique identifier for a tenant application.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TenantAppId(String);

impl TenantAppId {
    /// Construct a tenant application identifier from text.
    #[must_use]
    pub fn new(id: &str) -> Self {
        Self(id.to_owned())
    }

    /// Return the identifier as a string slice.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl core::fmt::Display for TenantAppId {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.0)
    }
}

/// Application registered inside one tenant.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TenantApp {
    /// Unique application identifier.
    pub id: TenantAppId,
    /// Owning tenant identifier.
    pub tenant_id: TenantId,
    /// Application display name.
    pub name: String,
    /// Allowed redirect Uniform Resource Identifiers (URIs).
    pub redirect_uris: Vec<String>,
    /// True only for the central instance administration application.
    pub is_instance_admin: bool,
    /// Creation timestamp in Unix milliseconds.
    pub created_at: i64,
    /// Last update timestamp in Unix milliseconds.
    pub updated_at: i64,
}

/// SuperAdmin-only platform actions that a `DelegatedAdmin` can never execute.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlatformAction {
    /// Access the instance administration application.
    AccessInstanceAdminApp,
    /// Change platform setup configuration.
    ChangePlatformSetup,
    /// Rotate or manage signing keys.
    ManageSigningKeys,
    /// Read or manage secrets in the secrets vault.
    AccessSecretsVault,
    /// Manage global identity providers.
    ManageGlobalProviders,
    /// Claim or escalate to the `SuperAdmin` role.
    ClaimSuperAdmin,
}

/// Errors returned by [`DelegatedAdminService`].
#[derive(Debug, Display, Error, PartialEq, Eq)]
pub enum DelegatedAdminError {
    /// The caller lacks authority for this operation.
    #[display("not authorized")]
    NotAuthorized,
    /// The target user account does not exist.
    #[display("account not found")]
    AccountNotFound,
    /// The user account is suspended, disabled, locked, or deleted.
    #[display("account is inactive")]
    AccountInactive,
    /// An explicit tenant scope list is empty.
    #[display("delegated admin scope cannot be empty")]
    EmptyScope,
    /// An explicit tenant scope list contains a duplicate tenant ID.
    #[display("duplicate tenant in scope: {_0}")]
    DuplicateTenant(#[error(not(source))] String),
    /// A requested tenant does not exist or has been deleted.
    #[display("tenant not found: {_0}")]
    TenantNotFound(#[error(not(source))] String),
    /// The target tenant is suspended and denies delegated administration.
    #[display("tenant is suspended")]
    TenantSuspended,
    /// The target user already holds a `DelegatedAdmin` assignment.
    #[display("user already holds a delegated admin assignment")]
    AlreadyDelegated,
    /// The target user does not hold a `DelegatedAdmin` assignment.
    #[display("user does not hold a delegated admin assignment")]
    NotDelegated,
    /// The `SuperAdmin` cannot self-assign as a `DelegatedAdmin`.
    #[display("SuperAdmin cannot self-assign as DelegatedAdmin")]
    SuperAdminSelfAssignment,
    /// The target account is a `TenantOwner`, `SuperAdmin`, or peer `DelegatedAdmin`.
    #[display("target account is protected from this action")]
    ProtectedTarget,
    /// The target member does not exist in the tenant.
    #[display("target member not found")]
    MemberNotFound,
    /// The requested tenant application does not exist.
    #[display("tenant app not found")]
    AppNotFound,
    /// The supplied Cedar policy text failed validation.
    #[display("invalid policy: {_0}")]
    InvalidPolicy(#[error(not(source))] String),
    /// Primary storage, Cedar evaluation, or email delivery failed.
    #[display("storage error: {_0}")]
    Storage(#[error(not(source))] String),
}

/// Production asynchronous interface for `DelegatedAdmin` lifecycle and tenant operations.
#[async_trait::async_trait]
pub trait DelegatedAdminService: Send + Sync {
    /// Grant `DelegatedAdmin` authority to an active non-`SuperAdmin` user (`SuperAdmin` only).
    async fn grant_delegated_admin(
        &self,
        actor: &UserId,
        target_user: &UserId,
        scope: DelegatedScope,
    ) -> Result<DelegatedAdminRecord, DelegatedAdminError>;

    /// Replace the scope of an existing `DelegatedAdmin` atomically (`SuperAdmin` only).
    async fn update_delegated_admin_scope(
        &self,
        actor: &UserId,
        target_user: &UserId,
        scope: DelegatedScope,
    ) -> Result<DelegatedAdminRecord, DelegatedAdminError>;

    /// Revoke an existing `DelegatedAdmin` assignment immediately (`SuperAdmin` only).
    async fn revoke_delegated_admin(
        &self,
        actor: &UserId,
        target_user: &UserId,
    ) -> Result<(), DelegatedAdminError>;

    /// List all `DelegatedAdmin` assignments (`SuperAdmin` only).
    async fn list_delegated_admins(
        &self,
        actor: &UserId,
    ) -> Result<Vec<DelegatedAdminRecord>, DelegatedAdminError>;

    /// Inspect one `DelegatedAdmin` assignment (`SuperAdmin` only).
    async fn get_delegated_admin(
        &self,
        actor: &UserId,
        target_user: &UserId,
    ) -> Result<Option<DelegatedAdminRecord>, DelegatedAdminError>;

    /// Return `true` when `user` currently holds active `DelegatedAdmin` scope for `tenant`.
    async fn has_delegated_scope_for(
        &self,
        user: &UserId,
        tenant: &TenantId,
    ) -> Result<bool, DelegatedAdminError>;

    /// List members inside an assigned active tenant.
    async fn list_tenant_members(
        &self,
        tenant: &TenantId,
        actor: &UserId,
    ) -> Result<Vec<TenantMemberSummary>, DelegatedAdminError>;

    /// Invite a `Member` or `Admin` inside an assigned active tenant.
    async fn invite_tenant_member(
        &self,
        tenant: &TenantId,
        actor: &UserId,
        recipient: EmailAddress,
        role: Option<Role>,
    ) -> Result<Invitation, DelegatedAdminError>;

    /// Remove a `Member` or `Admin` inside an assigned active tenant.
    async fn remove_tenant_member(
        &self,
        tenant: &TenantId,
        actor: &UserId,
        target: &AccountId,
    ) -> Result<(), DelegatedAdminError>;

    /// Suspend a `Member` or `Admin` inside an assigned active tenant.
    async fn suspend_tenant_member(
        &self,
        tenant: &TenantId,
        actor: &UserId,
        target: &AccountId,
    ) -> Result<(), DelegatedAdminError>;

    /// Change a `Member` or `Admin` role inside an assigned active tenant.
    async fn manage_tenant_member_role(
        &self,
        tenant: &TenantId,
        actor: &UserId,
        target: &AccountId,
        new_role: Role,
    ) -> Result<(), DelegatedAdminError>;

    /// Create a tenant application inside an assigned active tenant.
    async fn create_tenant_app(
        &self,
        tenant: &TenantId,
        actor: &UserId,
        app_id: TenantAppId,
        name: &str,
        redirect_uris: Vec<String>,
    ) -> Result<TenantApp, DelegatedAdminError>;

    /// Read one tenant application inside an assigned active tenant.
    async fn read_tenant_app(
        &self,
        tenant: &TenantId,
        actor: &UserId,
        app_id: &TenantAppId,
    ) -> Result<TenantApp, DelegatedAdminError>;

    /// List tenant applications inside an assigned active tenant.
    async fn list_tenant_apps(
        &self,
        tenant: &TenantId,
        actor: &UserId,
    ) -> Result<Vec<TenantApp>, DelegatedAdminError>;

    /// Update one tenant application inside an assigned active tenant.
    async fn update_tenant_app(
        &self,
        tenant: &TenantId,
        actor: &UserId,
        app_id: &TenantAppId,
        name: &str,
        redirect_uris: Vec<String>,
    ) -> Result<TenantApp, DelegatedAdminError>;

    /// Delete one tenant application inside an assigned active tenant.
    async fn delete_tenant_app(
        &self,
        tenant: &TenantId,
        actor: &UserId,
        app_id: &TenantAppId,
    ) -> Result<(), DelegatedAdminError>;

    /// Set local Cedar access rules for `tenant` (`SuperAdmin` or `TenantOwner` only).
    async fn set_tenant_local_rules(
        &self,
        tenant: &TenantId,
        actor: &UserId,
        policy_text: &str,
    ) -> Result<(), DelegatedAdminError>;

    /// Read local Cedar access rules for `tenant` (`SuperAdmin` or `TenantOwner` only).
    async fn get_tenant_local_rules(
        &self,
        tenant: &TenantId,
        actor: &UserId,
    ) -> Result<String, DelegatedAdminError>;

    /// Verify whether `actor` may perform a `SuperAdmin`-only platform action.
    async fn authorize_platform_action(
        &self,
        actor: &UserId,
        action: PlatformAction,
    ) -> Result<(), DelegatedAdminError>;
}

/// Return `true` when `actor` owns `tenant` directly or through a linked local account.
async fn is_actor_tenant_owner<QS: QueryStore + ?Sized>(
    store: &QS,
    tenant: &TenantId,
    actor: &UserId,
) -> Result<bool, String> {
    if is_tenant_owner(store, tenant, &AccountId::new(actor.as_str())).await? {
        return Ok(true);
    }

    let mut stream = store
        .query(
            "SELECT local_account_id FROM tenant_user_links \
             WHERE main_user_id = ? AND tenant_id = ?",
            &[
                DataValue::Text(actor.as_str().to_string()),
                DataValue::Text(tenant.as_str().to_string()),
            ],
        )
        .await
        .map_err(|e| e.to_string())?;

    let mut linked_accounts = Vec::new();
    while let Some(row) = stream.next().await {
        let row = row.map_err(|e| e.to_string())?;
        let local_id: String = row
            .get_by_name("local_account_id")
            .map_err(|e| e.to_string())?;
        linked_accounts.push(AccountId::new(&local_id));
    }
    drop(stream);

    for account_id in linked_accounts {
        if is_tenant_owner(store, tenant, &account_id).await? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Return `true` when `user_id` holds an active `DelegatedAdmin` assignment covering `tenant`
/// and both the user account and the tenant are active.
///
/// # Errors
///
/// Returns a storage error description if SQL queries fail.
pub async fn is_active_delegated_admin_for_tenant<QS: QueryStore + ?Sized>(
    store: &QS,
    ctx: &Ctx,
    user_id: &str,
    tenant: &TenantId,
) -> Result<bool, String> {
    if !check_user_active_bool(store, ctx, user_id).await? {
        return Ok(false);
    }
    let Some(status) = load_tenant_status(store, tenant).await? else {
        return Ok(false);
    };
    if status != TenantStatus::Active {
        return Ok(false);
    }
    user_has_scope_row(store, user_id, tenant).await
}

async fn check_user_active_bool<QS: QueryStore + ?Sized>(
    store: &QS,
    ctx: &Ctx,
    user_id: &str,
) -> Result<bool, String> {
    match verify_user_active(store, ctx, user_id).await {
        Ok(()) => Ok(true),
        Err(DelegatedAdminError::AccountNotFound | DelegatedAdminError::AccountInactive) => {
            Ok(false)
        }
        Err(e) => Err(e.to_string()),
    }
}

async fn verify_user_active<QS: QueryStore + ?Sized>(
    store: &QS,
    ctx: &Ctx,
    user_id: &str,
) -> Result<(), DelegatedAdminError> {
    let mut stream = store
        .query(
            "SELECT metadata, locked_until, deleted_at FROM users WHERE id = ?",
            &[DataValue::Text(user_id.to_string())],
        )
        .await
        .map_err(|e| DelegatedAdminError::Storage(e.to_string()))?;

    let Some(row) = stream.next().await else {
        return Err(DelegatedAdminError::AccountNotFound);
    };
    let row = row.map_err(|e| DelegatedAdminError::Storage(e.to_string()))?;

    let deleted_at: Option<i64> = row
        .get_by_name("deleted_at")
        .map_err(|e| DelegatedAdminError::Storage(e.to_string()))?;
    if deleted_at.is_some() {
        return Err(DelegatedAdminError::AccountInactive);
    }

    let locked_until: Option<i64> = row
        .get_by_name("locked_until")
        .map_err(|e| DelegatedAdminError::Storage(e.to_string()))?;
    if locked_until.is_some_and(|until| now_millis(ctx) < until) {
        return Err(DelegatedAdminError::AccountInactive);
    }

    let metadata_raw: Option<String> = row
        .get_by_name("metadata")
        .map_err(|e| DelegatedAdminError::Storage(e.to_string()))?;
    if let Some(raw) = metadata_raw {
        if let Ok(meta) = serde_json::from_str::<serde_json::Value>(&raw) {
            let disabled = meta.get("disabled_at").is_some_and(|v| !v.is_null());
            let suspended = meta
                .get("suspended")
                .and_then(serde_json::Value::as_bool)
                .unwrap_or(false);
            let status_suspended = meta
                .get("status")
                .and_then(serde_json::Value::as_str)
                .is_some_and(|s| s.eq_ignore_ascii_case("suspended"));
            if disabled || suspended || status_suspended {
                return Err(DelegatedAdminError::AccountInactive);
            }
        }
    }

    Ok(())
}

async fn user_has_scope_row<QS: QueryStore + ?Sized>(
    store: &QS,
    user_id: &str,
    tenant: &TenantId,
) -> Result<bool, String> {
    let mut stream = store
        .query(
            "SELECT scope_kind FROM delegated_admins WHERE user_id = ?",
            &[DataValue::Text(user_id.to_string())],
        )
        .await
        .map_err(|e| e.to_string())?;

    let scope_kind: String = match stream.next().await {
        Some(Ok(row)) => row.get_by_name("scope_kind").map_err(|e| e.to_string())?,
        Some(Err(e)) => return Err(e.to_string()),
        None => return Ok(false),
    };
    drop(stream);

    if scope_kind == "all_tenants" {
        return Ok(true);
    }

    let mut tstream = store
        .query(
            "SELECT 1 AS ok FROM delegated_admin_tenants WHERE user_id = ? AND tenant_id = ?",
            &[
                DataValue::Text(user_id.to_string()),
                DataValue::Text(tenant.as_str().to_string()),
            ],
        )
        .await
        .map_err(|e| e.to_string())?;

    match tstream.next().await {
        Some(Ok(_)) => Ok(true),
        Some(Err(e)) => Err(e.to_string()),
        None => Ok(false),
    }
}

async fn has_any_delegated_admin_record<QS: QueryStore + ?Sized>(
    store: &QS,
    user_id: &str,
) -> Result<bool, String> {
    let mut stream = store
        .query(
            "SELECT 1 AS ok FROM delegated_admins WHERE user_id = ?",
            &[DataValue::Text(user_id.to_string())],
        )
        .await
        .map_err(|e| e.to_string())?;

    match stream.next().await {
        Some(Ok(_)) => Ok(true),
        Some(Err(e)) => Err(e.to_string()),
        None => Ok(false),
    }
}

/// SQL, Cedar, and email implementation of [`DelegatedAdminService`].
pub struct SqlDelegatedAdminService<QS: QueryStore + ?Sized + 'static> {
    store: Arc<QS>,
    email_sender: Arc<dyn EmailSender>,
    ctx: Ctx,
    invitation_config: InvitationConfig,
}

impl<QS: QueryStore + ?Sized + 'static> SqlDelegatedAdminService<QS> {
    /// Create a SQL, Cedar, and email `DelegatedAdmin` service.
    #[must_use]
    pub fn new(
        store: Arc<QS>,
        email_sender: Arc<dyn EmailSender>,
        ctx: Ctx,
        invitation_config: InvitationConfig,
    ) -> Self {
        Self {
            store,
            email_sender,
            ctx,
            invitation_config,
        }
    }

    async fn require_super_admin(&self, actor: &UserId) -> Result<(), DelegatedAdminError> {
        let allowed = is_super_admin(self.store.as_ref(), actor.as_str())
            .await
            .map_err(DelegatedAdminError::Storage)?;
        if !allowed {
            warn!(actor = %actor.as_str(), "denied SuperAdmin-only delegated admin action");
            return Err(DelegatedAdminError::NotAuthorized);
        }
        Ok(())
    }

    async fn validate_scope(&self, scope: &DelegatedScope) -> Result<(), DelegatedAdminError> {
        match scope {
            DelegatedScope::AllTenants => Ok(()),
            DelegatedScope::Tenants(tenants) => {
                if tenants.is_empty() {
                    return Err(DelegatedAdminError::EmptyScope);
                }
                let mut seen = HashSet::with_capacity(tenants.len());
                for tenant in tenants {
                    if !seen.insert(tenant.as_str()) {
                        return Err(DelegatedAdminError::DuplicateTenant(
                            tenant.as_str().to_string(),
                        ));
                    }
                }
                for tenant in tenants {
                    let exists = load_tenant_status(self.store.as_ref(), tenant)
                        .await
                        .map_err(DelegatedAdminError::Storage)?
                        .is_some();
                    if !exists {
                        return Err(DelegatedAdminError::TenantNotFound(
                            tenant.as_str().to_string(),
                        ));
                    }
                }
                Ok(())
            }
        }
    }

    async fn load_record(
        &self,
        user_id: &UserId,
    ) -> Result<Option<DelegatedAdminRecord>, DelegatedAdminError> {
        let mut stream = self
            .store
            .query(
                "SELECT user_id, scope_kind, granted_by, created_at, updated_at \
                 FROM delegated_admins WHERE user_id = ?",
                &[DataValue::Text(user_id.as_str().to_string())],
            )
            .await
            .map_err(|e| DelegatedAdminError::Storage(e.to_string()))?;

        let Some(row) = stream.next().await else {
            return Ok(None);
        };
        let row = row.map_err(|e| DelegatedAdminError::Storage(e.to_string()))?;
        let uid: String = row
            .get_by_name("user_id")
            .map_err(|e| DelegatedAdminError::Storage(e.to_string()))?;
        let scope_kind: String = row
            .get_by_name("scope_kind")
            .map_err(|e| DelegatedAdminError::Storage(e.to_string()))?;
        let granted_by: String = row
            .get_by_name("granted_by")
            .map_err(|e| DelegatedAdminError::Storage(e.to_string()))?;
        let created_at: i64 = row
            .get_by_name("created_at")
            .map_err(|e| DelegatedAdminError::Storage(e.to_string()))?;
        let updated_at: i64 = row
            .get_by_name("updated_at")
            .map_err(|e| DelegatedAdminError::Storage(e.to_string()))?;
        drop(stream);

        let scope = if scope_kind == "all_tenants" {
            DelegatedScope::AllTenants
        } else {
            let tenants = self.load_assigned_tenants(&uid).await?;
            DelegatedScope::Tenants(tenants)
        };

        Ok(Some(DelegatedAdminRecord {
            user_id: UserId::new(&uid),
            scope,
            granted_by: UserId::new(&granted_by),
            created_at,
            updated_at,
        }))
    }

    async fn load_assigned_tenants(
        &self,
        user_id: &str,
    ) -> Result<Vec<TenantId>, DelegatedAdminError> {
        let mut stream = self
            .store
            .query(
                "SELECT tenant_id FROM delegated_admin_tenants \
                 WHERE user_id = ? ORDER BY tenant_id ASC",
                &[DataValue::Text(user_id.to_string())],
            )
            .await
            .map_err(|e| DelegatedAdminError::Storage(e.to_string()))?;

        let mut tenants = Vec::new();
        while let Some(row) = stream.next().await {
            let row = row.map_err(|e| DelegatedAdminError::Storage(e.to_string()))?;
            let tid: String = row
                .get_by_name("tenant_id")
                .map_err(|e| DelegatedAdminError::Storage(e.to_string()))?;
            tenants.push(TenantId::new(&tid));
        }
        Ok(tenants)
    }

    /// Authorize `actor` to execute `cedar_action` inside `tenant`.
    ///
    /// Returns `Ok(true)` when `actor` is the `SuperAdmin`, or `Ok(false)` when
    /// `actor` is an authorized active `DelegatedAdmin` in scope for active `tenant`.
    async fn authorize_tenant_operation(
        &self,
        tenant: &TenantId,
        actor: &UserId,
        cedar_action: &str,
    ) -> Result<bool, DelegatedAdminError> {
        let status = load_tenant_status(self.store.as_ref(), tenant)
            .await
            .map_err(DelegatedAdminError::Storage)?
            .ok_or_else(|| DelegatedAdminError::TenantNotFound(tenant.as_str().to_string()))?;

        if is_super_admin(self.store.as_ref(), actor.as_str())
            .await
            .map_err(DelegatedAdminError::Storage)?
        {
            return Ok(true);
        }

        // DelegatedAdmin must hold an active user account.
        verify_user_active(self.store.as_ref(), &self.ctx, actor.as_str()).await?;

        // DelegatedAdmin cannot act inside a suspended tenant.
        if status != TenantStatus::Active {
            warn!(
                tenant = %tenant.as_str(),
                actor = %actor.as_str(),
                action = cedar_action,
                "denied delegated admin action inside suspended tenant"
            );
            return Err(DelegatedAdminError::TenantSuspended);
        }

        // DelegatedAdmin must hold active scope covering this tenant.
        let in_scope = user_has_scope_row(self.store.as_ref(), actor.as_str(), tenant)
            .await
            .map_err(DelegatedAdminError::Storage)?;
        if !in_scope {
            warn!(
                tenant = %tenant.as_str(),
                actor = %actor.as_str(),
                action = cedar_action,
                "denied delegated admin action outside assigned scope"
            );
            return Err(DelegatedAdminError::NotAuthorized);
        }

        // Local tenant Cedar access rules govern the action.
        let allowed = is_delegated_admin_action_allowed(
            self.store.as_ref(),
            tenant,
            &AccountId::new(actor.as_str()),
            cedar_action,
        )
        .await
        .map_err(DelegatedAdminError::Storage)?;
        if !allowed {
            warn!(
                tenant = %tenant.as_str(),
                actor = %actor.as_str(),
                action = cedar_action,
                "local tenant Cedar rule denied delegated admin action"
            );
            return Err(DelegatedAdminError::NotAuthorized);
        }

        Ok(false)
    }

    async fn check_target_not_protected(
        &self,
        tenant: &TenantId,
        target: &AccountId,
        actor_is_super_admin: bool,
    ) -> Result<Role, DelegatedAdminError> {
        let mut stream = self
            .store
            .query(
                "SELECT role FROM tenant_memberships WHERE tenant_id = ? AND account_id = ?",
                &[
                    DataValue::Text(tenant.as_str().to_string()),
                    DataValue::Text(target.as_str().to_string()),
                ],
            )
            .await
            .map_err(|e| DelegatedAdminError::Storage(e.to_string()))?;

        let current_role_str: String = match stream.next().await {
            Some(Ok(row)) => row
                .get_by_name("role")
                .map_err(|e| DelegatedAdminError::Storage(e.to_string()))?,
            Some(Err(e)) => return Err(DelegatedAdminError::Storage(e.to_string())),
            None => return Err(DelegatedAdminError::MemberNotFound),
        };
        drop(stream);

        let current_role = Role::from_db_str(&current_role_str).ok_or_else(|| {
            DelegatedAdminError::Storage(format!("unknown role: {current_role_str}"))
        })?;

        if actor_is_super_admin {
            return Ok(current_role);
        }

        // Protect TenantOwner.
        if current_role == Role::TenantOwner
            || is_tenant_owner(self.store.as_ref(), tenant, target)
                .await
                .map_err(DelegatedAdminError::Storage)?
        {
            return Err(DelegatedAdminError::ProtectedTarget);
        }

        // Resolve backing main user ID to protect SuperAdmin and peer DelegatedAdmin.
        let target_main_id = resolve_main_user_id(self.store.as_ref(), tenant, target)
            .await
            .map_err(DelegatedAdminError::Storage)?;

        if is_super_admin(self.store.as_ref(), &target_main_id)
            .await
            .map_err(DelegatedAdminError::Storage)?
            || is_super_admin(self.store.as_ref(), target.as_str())
                .await
                .map_err(DelegatedAdminError::Storage)?
        {
            return Err(DelegatedAdminError::ProtectedTarget);
        }

        if has_any_delegated_admin_record(self.store.as_ref(), &target_main_id)
            .await
            .map_err(DelegatedAdminError::Storage)?
            || has_any_delegated_admin_record(self.store.as_ref(), target.as_str())
                .await
                .map_err(DelegatedAdminError::Storage)?
        {
            return Err(DelegatedAdminError::ProtectedTarget);
        }

        Ok(current_role)
    }

    async fn load_tenant_app_row(
        &self,
        tenant: &TenantId,
        app_id: &TenantAppId,
    ) -> Result<TenantApp, DelegatedAdminError> {
        let mut stream = self
            .store
            .query(
                "SELECT id, tenant_id, name, redirect_uris, is_instance_admin, created_at, updated_at \
                 FROM tenant_apps WHERE id = ? AND tenant_id = ?",
                &[
                    DataValue::Text(app_id.as_str().to_string()),
                    DataValue::Text(tenant.as_str().to_string()),
                ],
            )
            .await
            .map_err(|e| DelegatedAdminError::Storage(e.to_string()))?;

        let Some(row) = stream.next().await else {
            return Err(DelegatedAdminError::AppNotFound);
        };
        let row = row.map_err(|e| DelegatedAdminError::Storage(e.to_string()))?;
        row_to_tenant_app(&row)
    }
}

fn row_to_tenant_app(
    row: &foundation_db::core::storage_provider::SqlRow,
) -> Result<TenantApp, DelegatedAdminError> {
    let id: String = row
        .get_by_name("id")
        .map_err(|e| DelegatedAdminError::Storage(e.to_string()))?;
    let tenant_id: String = row
        .get_by_name("tenant_id")
        .map_err(|e| DelegatedAdminError::Storage(e.to_string()))?;
    let name: String = row
        .get_by_name("name")
        .map_err(|e| DelegatedAdminError::Storage(e.to_string()))?;
    let uris_raw: String = row
        .get_by_name("redirect_uris")
        .map_err(|e| DelegatedAdminError::Storage(e.to_string()))?;
    let redirect_uris: Vec<String> = serde_json::from_str(&uris_raw)
        .map_err(|e| DelegatedAdminError::Storage(format!("invalid redirect_uris JSON: {e}")))?;
    let is_admin_int: i64 = row
        .get_by_name("is_instance_admin")
        .map_err(|e| DelegatedAdminError::Storage(e.to_string()))?;
    let created_at: i64 = row
        .get_by_name("created_at")
        .map_err(|e| DelegatedAdminError::Storage(e.to_string()))?;
    let updated_at: i64 = row
        .get_by_name("updated_at")
        .map_err(|e| DelegatedAdminError::Storage(e.to_string()))?;

    Ok(TenantApp {
        id: TenantAppId::new(&id),
        tenant_id: TenantId::new(&tenant_id),
        name,
        redirect_uris,
        is_instance_admin: is_admin_int != 0,
        created_at,
        updated_at,
    })
}

#[async_trait::async_trait]
impl<QS: QueryStore + ?Sized + 'static> DelegatedAdminService for SqlDelegatedAdminService<QS> {
    #[instrument(skip(self), fields(actor = %actor.as_str(), target = %target_user.as_str(), scope_kind = scope.kind_str()))]
    async fn grant_delegated_admin(
        &self,
        actor: &UserId,
        target_user: &UserId,
        scope: DelegatedScope,
    ) -> Result<DelegatedAdminRecord, DelegatedAdminError> {
        self.require_super_admin(actor).await?;

        if target_user == actor
            || is_super_admin(self.store.as_ref(), target_user.as_str())
                .await
                .map_err(DelegatedAdminError::Storage)?
        {
            return Err(DelegatedAdminError::SuperAdminSelfAssignment);
        }

        verify_user_active(self.store.as_ref(), &self.ctx, target_user.as_str()).await?;

        if has_any_delegated_admin_record(self.store.as_ref(), target_user.as_str())
            .await
            .map_err(DelegatedAdminError::Storage)?
        {
            return Err(DelegatedAdminError::AlreadyDelegated);
        }

        self.validate_scope(&scope).await?;

        let now = now_millis(&self.ctx);
        let mut statements = vec![(
            "INSERT INTO delegated_admins (user_id, scope_kind, granted_by, created_at, updated_at) \
             VALUES (?, ?, ?, ?, ?)"
                .to_string(),
            vec![
                DataValue::Text(target_user.as_str().to_string()),
                DataValue::Text(scope.kind_str().to_string()),
                DataValue::Text(actor.as_str().to_string()),
                DataValue::Integer(now),
                DataValue::Integer(now),
            ],
        )];

        if let DelegatedScope::Tenants(ref tenants) = scope {
            for tenant in tenants {
                statements.push((
                    "INSERT INTO delegated_admin_tenants (user_id, tenant_id) VALUES (?, ?)"
                        .to_string(),
                    vec![
                        DataValue::Text(target_user.as_str().to_string()),
                        DataValue::Text(tenant.as_str().to_string()),
                    ],
                ));
            }
        }

        self.store
            .execute_batch_statements(&statements)
            .await
            .map_err(|e| {
                let msg = e.to_string();
                if msg.contains("UNIQUE") || msg.contains("PRIMARY KEY") {
                    DelegatedAdminError::AlreadyDelegated
                } else {
                    DelegatedAdminError::Storage(msg)
                }
            })?;

        info!(target = %target_user.as_str(), scope_kind = scope.kind_str(), "granted DelegatedAdmin assignment");
        self.load_record(target_user)
            .await?
            .ok_or_else(|| DelegatedAdminError::Storage("inserted record missing".into()))
    }

    #[instrument(skip(self), fields(actor = %actor.as_str(), target = %target_user.as_str(), scope_kind = scope.kind_str()))]
    async fn update_delegated_admin_scope(
        &self,
        actor: &UserId,
        target_user: &UserId,
        scope: DelegatedScope,
    ) -> Result<DelegatedAdminRecord, DelegatedAdminError> {
        self.require_super_admin(actor).await?;

        if !has_any_delegated_admin_record(self.store.as_ref(), target_user.as_str())
            .await
            .map_err(DelegatedAdminError::Storage)?
        {
            return Err(DelegatedAdminError::NotDelegated);
        }

        self.validate_scope(&scope).await?;

        let now = now_millis(&self.ctx);
        let mut statements = vec![
            (
                "UPDATE delegated_admins SET scope_kind = ?, updated_at = ? WHERE user_id = ?"
                    .to_string(),
                vec![
                    DataValue::Text(scope.kind_str().to_string()),
                    DataValue::Integer(now),
                    DataValue::Text(target_user.as_str().to_string()),
                ],
            ),
            (
                "DELETE FROM delegated_admin_tenants WHERE user_id = ?".to_string(),
                vec![DataValue::Text(target_user.as_str().to_string())],
            ),
        ];

        if let DelegatedScope::Tenants(ref tenants) = scope {
            for tenant in tenants {
                statements.push((
                    "INSERT INTO delegated_admin_tenants (user_id, tenant_id) VALUES (?, ?)"
                        .to_string(),
                    vec![
                        DataValue::Text(target_user.as_str().to_string()),
                        DataValue::Text(tenant.as_str().to_string()),
                    ],
                ));
            }
        }

        self.store
            .execute_batch_statements(&statements)
            .await
            .map_err(|e| DelegatedAdminError::Storage(e.to_string()))?;

        info!(target = %target_user.as_str(), scope_kind = scope.kind_str(), "updated DelegatedAdmin scope");
        self.load_record(target_user)
            .await?
            .ok_or_else(|| DelegatedAdminError::Storage("updated record missing".into()))
    }

    #[instrument(skip(self), fields(actor = %actor.as_str(), target = %target_user.as_str()))]
    async fn revoke_delegated_admin(
        &self,
        actor: &UserId,
        target_user: &UserId,
    ) -> Result<(), DelegatedAdminError> {
        self.require_super_admin(actor).await?;

        if !has_any_delegated_admin_record(self.store.as_ref(), target_user.as_str())
            .await
            .map_err(DelegatedAdminError::Storage)?
        {
            return Err(DelegatedAdminError::NotDelegated);
        }

        let statements = vec![
            (
                "DELETE FROM delegated_admin_tenants WHERE user_id = ?".to_string(),
                vec![DataValue::Text(target_user.as_str().to_string())],
            ),
            (
                "DELETE FROM delegated_admins WHERE user_id = ?".to_string(),
                vec![DataValue::Text(target_user.as_str().to_string())],
            ),
        ];

        self.store
            .execute_batch_statements(&statements)
            .await
            .map_err(|e| DelegatedAdminError::Storage(e.to_string()))?;

        info!(target = %target_user.as_str(), "revoked DelegatedAdmin assignment");
        Ok(())
    }

    #[instrument(skip(self), fields(actor = %actor.as_str()))]
    async fn list_delegated_admins(
        &self,
        actor: &UserId,
    ) -> Result<Vec<DelegatedAdminRecord>, DelegatedAdminError> {
        self.require_super_admin(actor).await?;

        let mut stream = self
            .store
            .query(
                "SELECT user_id, scope_kind, granted_by, created_at, updated_at \
                 FROM delegated_admins ORDER BY created_at ASC, user_id ASC",
                &[],
            )
            .await
            .map_err(|e| DelegatedAdminError::Storage(e.to_string()))?;

        let mut raw_rows = Vec::new();
        while let Some(row) = stream.next().await {
            let row = row.map_err(|e| DelegatedAdminError::Storage(e.to_string()))?;
            let user_id: String = row
                .get_by_name("user_id")
                .map_err(|e| DelegatedAdminError::Storage(e.to_string()))?;
            let scope_kind: String = row
                .get_by_name("scope_kind")
                .map_err(|e| DelegatedAdminError::Storage(e.to_string()))?;
            let granted_by: String = row
                .get_by_name("granted_by")
                .map_err(|e| DelegatedAdminError::Storage(e.to_string()))?;
            let created_at: i64 = row
                .get_by_name("created_at")
                .map_err(|e| DelegatedAdminError::Storage(e.to_string()))?;
            let updated_at: i64 = row
                .get_by_name("updated_at")
                .map_err(|e| DelegatedAdminError::Storage(e.to_string()))?;
            raw_rows.push((user_id, scope_kind, granted_by, created_at, updated_at));
        }
        drop(stream);

        let mut records = Vec::with_capacity(raw_rows.len());
        for (uid, scope_kind, granted_by, created_at, updated_at) in raw_rows {
            let scope = if scope_kind == "all_tenants" {
                DelegatedScope::AllTenants
            } else {
                DelegatedScope::Tenants(self.load_assigned_tenants(&uid).await?)
            };
            records.push(DelegatedAdminRecord {
                user_id: UserId::new(&uid),
                scope,
                granted_by: UserId::new(&granted_by),
                created_at,
                updated_at,
            });
        }
        Ok(records)
    }

    #[instrument(skip(self), fields(actor = %actor.as_str(), target = %target_user.as_str()))]
    async fn get_delegated_admin(
        &self,
        actor: &UserId,
        target_user: &UserId,
    ) -> Result<Option<DelegatedAdminRecord>, DelegatedAdminError> {
        self.require_super_admin(actor).await?;
        self.load_record(target_user).await
    }

    async fn has_delegated_scope_for(
        &self,
        user: &UserId,
        tenant: &TenantId,
    ) -> Result<bool, DelegatedAdminError> {
        is_active_delegated_admin_for_tenant(self.store.as_ref(), &self.ctx, user.as_str(), tenant)
            .await
            .map_err(DelegatedAdminError::Storage)
    }

    #[instrument(skip(self), fields(tenant = %tenant.as_str(), actor = %actor.as_str()))]
    async fn list_tenant_members(
        &self,
        tenant: &TenantId,
        actor: &UserId,
    ) -> Result<Vec<TenantMemberSummary>, DelegatedAdminError> {
        let _ = self
            .authorize_tenant_operation(tenant, actor, "view_members")
            .await?;

        let mut stream = self
            .store
            .query(
                "SELECT account_id, email, role, state FROM tenant_memberships \
                 WHERE tenant_id = ? ORDER BY created_at ASC, account_id ASC",
                &[DataValue::Text(tenant.as_str().to_string())],
            )
            .await
            .map_err(|e| DelegatedAdminError::Storage(e.to_string()))?;

        let mut members = Vec::new();
        while let Some(row) = stream.next().await {
            let row = row.map_err(|e| DelegatedAdminError::Storage(e.to_string()))?;
            let account_id: String = row
                .get_by_name("account_id")
                .map_err(|e| DelegatedAdminError::Storage(e.to_string()))?;
            let email: String = row
                .get_by_name("email")
                .map_err(|e| DelegatedAdminError::Storage(e.to_string()))?;
            let role_raw: String = row
                .get_by_name("role")
                .map_err(|e| DelegatedAdminError::Storage(e.to_string()))?;
            let state: String = row
                .get_by_name("state")
                .map_err(|e| DelegatedAdminError::Storage(e.to_string()))?;
            let role = Role::from_db_str(&role_raw)
                .ok_or_else(|| DelegatedAdminError::Storage(format!("unknown role: {role_raw}")))?;
            members.push(TenantMemberSummary {
                account_id: AccountId::new(&account_id),
                email,
                role,
                state,
            });
        }
        Ok(members)
    }

    #[instrument(skip(self), fields(tenant = %tenant.as_str(), actor = %actor.as_str(), role = ?role))]
    async fn invite_tenant_member(
        &self,
        tenant: &TenantId,
        actor: &UserId,
        recipient: EmailAddress,
        role: Option<Role>,
    ) -> Result<Invitation, DelegatedAdminError> {
        let target_role = role.unwrap_or(Role::OrdinaryMember);
        let cedar_action = match target_role {
            Role::OrdinaryMember => "invite_member",
            Role::Administrator => "invite_admin",
            Role::TenantOwner => {
                warn!(tenant = %tenant.as_str(), actor = %actor.as_str(), "denied TenantOwner invitation");
                return Err(DelegatedAdminError::NotAuthorized);
            }
        };

        let _ = self
            .authorize_tenant_operation(tenant, actor, cedar_action)
            .await?;

        let env = self
            .ctx
            .require_env()
            .map_err(|e| DelegatedAdminError::Storage(e.to_string()))?;
        let invitation_id = InvitationId::new(&env.ids().next_id().to_string());
        let mut raw_proof = [0u8; 32];
        env.entropy()
            .fill(&mut raw_proof)
            .map_err(|e| DelegatedAdminError::Storage(e.to_string()))?;
        let proof_token = URL_SAFE_NO_PAD.encode(raw_proof);
        let proof_hash = hex_sha256(&proof_token);

        let now = now_millis(&self.ctx);
        let ttl_ms = i64::try_from(self.invitation_config.ttl_seconds)
            .unwrap_or(i64::MAX / 1000)
            .saturating_mul(1000);
        let expires_at = now.saturating_add(ttl_ms);

        self.store
            .execute(
                "INSERT INTO tenant_invitations \
                 (id, tenant_id, recipient_email, target_role, state, proof_token_hash, invited_by, account_id, expires_at, created_at, accepted_at) \
                 VALUES (?, ?, ?, ?, 'pending', ?, ?, NULL, ?, ?, NULL)",
                &[
                    DataValue::Text(invitation_id.as_str().to_string()),
                    DataValue::Text(tenant.as_str().to_string()),
                    DataValue::Text(recipient.as_str().to_string()),
                    DataValue::Text(target_role.as_db_str().to_string()),
                    DataValue::Text(proof_hash),
                    DataValue::Text(actor.as_str().to_string()),
                    DataValue::Integer(expires_at),
                    DataValue::Integer(now),
                ],
            )
            .await
            .map_err(|e| DelegatedAdminError::Storage(e.to_string()))?;

        let message = EmailMessage::new(
            DeliveryEmailAddress::new(self.invitation_config.from_address.clone()),
            [DeliveryEmailAddress::new(recipient.as_str().to_string())],
            format!("Invitation to join {}", tenant.as_str()),
        )
        .with_text(format!(
            "You are invited to tenant {} as {}.\nInvitation ID: {}\nMailbox proof: {}\n",
            tenant.as_str(),
            target_role.as_db_str(),
            invitation_id.as_str(),
            proof_token
        ));

        self.email_sender
            .send(&message, &self.ctx)
            .await
            .map_err(|e| DelegatedAdminError::Storage(format!("email delivery failed: {e}")))?;

        info!(
            tenant = %tenant.as_str(),
            invitation_id = %invitation_id.as_str(),
            role = ?target_role,
            "delegated admin created pending invitation"
        );
        Ok(Invitation {
            id: invitation_id,
            tenant: tenant.clone(),
            recipient,
            role: target_role,
        })
    }

    #[instrument(skip(self), fields(tenant = %tenant.as_str(), actor = %actor.as_str(), target = %target.as_str()))]
    async fn remove_tenant_member(
        &self,
        tenant: &TenantId,
        actor: &UserId,
        target: &AccountId,
    ) -> Result<(), DelegatedAdminError> {
        let is_sa = self
            .authorize_tenant_operation(tenant, actor, "remove_member")
            .await?;
        let _ = self
            .check_target_not_protected(tenant, target, is_sa)
            .await?;

        let now = now_millis(&self.ctx);
        self.store
            .execute(
                "DELETE FROM tenant_memberships WHERE tenant_id = ? AND account_id = ?",
                &[
                    DataValue::Text(tenant.as_str().to_string()),
                    DataValue::Text(target.as_str().to_string()),
                ],
            )
            .await
            .map_err(|e| DelegatedAdminError::Storage(e.to_string()))?;

        sync_tenant_policies(self.store.as_ref(), tenant, &now.to_string())
            .await
            .map_err(DelegatedAdminError::Storage)?;

        info!(tenant = %tenant.as_str(), target = %target.as_str(), "removed tenant member");
        Ok(())
    }

    #[instrument(skip(self), fields(tenant = %tenant.as_str(), actor = %actor.as_str(), target = %target.as_str()))]
    async fn suspend_tenant_member(
        &self,
        tenant: &TenantId,
        actor: &UserId,
        target: &AccountId,
    ) -> Result<(), DelegatedAdminError> {
        let is_sa = self
            .authorize_tenant_operation(tenant, actor, "remove_member")
            .await?;
        let _ = self
            .check_target_not_protected(tenant, target, is_sa)
            .await?;

        let now = now_millis(&self.ctx);
        self.store
            .execute(
                "UPDATE tenant_memberships SET state = 'inactive', updated_at = ? \
                 WHERE tenant_id = ? AND account_id = ?",
                &[
                    DataValue::Integer(now),
                    DataValue::Text(tenant.as_str().to_string()),
                    DataValue::Text(target.as_str().to_string()),
                ],
            )
            .await
            .map_err(|e| DelegatedAdminError::Storage(e.to_string()))?;

        sync_tenant_policies(self.store.as_ref(), tenant, &now.to_string())
            .await
            .map_err(DelegatedAdminError::Storage)?;

        info!(tenant = %tenant.as_str(), target = %target.as_str(), "suspended tenant member");
        Ok(())
    }

    #[instrument(skip(self), fields(tenant = %tenant.as_str(), actor = %actor.as_str(), target = %target.as_str(), new_role = ?new_role))]
    async fn manage_tenant_member_role(
        &self,
        tenant: &TenantId,
        actor: &UserId,
        target: &AccountId,
        new_role: Role,
    ) -> Result<(), DelegatedAdminError> {
        let is_sa = self
            .authorize_tenant_operation(tenant, actor, "manage_member_role")
            .await?;

        if !is_sa && new_role == Role::TenantOwner {
            warn!(tenant = %tenant.as_str(), actor = %actor.as_str(), "denied TenantOwner role assignment by DelegatedAdmin");
            return Err(DelegatedAdminError::NotAuthorized);
        }

        let _ = self
            .check_target_not_protected(tenant, target, is_sa)
            .await?;

        let now = now_millis(&self.ctx);
        self.store
            .execute(
                "UPDATE tenant_memberships SET role = ?, updated_at = ? \
                 WHERE tenant_id = ? AND account_id = ?",
                &[
                    DataValue::Text(new_role.as_db_str().to_string()),
                    DataValue::Integer(now),
                    DataValue::Text(tenant.as_str().to_string()),
                    DataValue::Text(target.as_str().to_string()),
                ],
            )
            .await
            .map_err(|e| DelegatedAdminError::Storage(e.to_string()))?;

        sync_tenant_policies(self.store.as_ref(), tenant, &now.to_string())
            .await
            .map_err(DelegatedAdminError::Storage)?;

        info!(tenant = %tenant.as_str(), target = %target.as_str(), new_role = ?new_role, "updated tenant member role");
        Ok(())
    }

    #[instrument(skip(self), fields(tenant = %tenant.as_str(), actor = %actor.as_str(), app_id = %app_id.as_str()))]
    async fn create_tenant_app(
        &self,
        tenant: &TenantId,
        actor: &UserId,
        app_id: TenantAppId,
        name: &str,
        redirect_uris: Vec<String>,
    ) -> Result<TenantApp, DelegatedAdminError> {
        let is_sa = self
            .authorize_tenant_operation(tenant, actor, "create_tenant_app")
            .await?;
        if !is_sa && app_id.as_str() == INSTANCE_ADMIN_APP_ID {
            return Err(DelegatedAdminError::NotAuthorized);
        }

        let now = now_millis(&self.ctx);
        let uris_json = serde_json::to_string(&redirect_uris)
            .map_err(|e| DelegatedAdminError::Storage(e.to_string()))?;
        let trimmed_name = name.trim().to_string();

        self.store
            .execute(
                "INSERT INTO tenant_apps (id, tenant_id, name, redirect_uris, is_instance_admin, created_at, updated_at) \
                 VALUES (?, ?, ?, ?, 0, ?, ?)",
                &[
                    DataValue::Text(app_id.as_str().to_string()),
                    DataValue::Text(tenant.as_str().to_string()),
                    DataValue::Text(trimmed_name.clone()),
                    DataValue::Text(uris_json),
                    DataValue::Integer(now),
                    DataValue::Integer(now),
                ],
            )
            .await
            .map_err(|e| DelegatedAdminError::Storage(e.to_string()))?;

        info!(tenant = %tenant.as_str(), app_id = %app_id.as_str(), "created tenant app");
        Ok(TenantApp {
            id: app_id,
            tenant_id: tenant.clone(),
            name: trimmed_name,
            redirect_uris,
            is_instance_admin: false,
            created_at: now,
            updated_at: now,
        })
    }

    #[instrument(skip(self), fields(tenant = %tenant.as_str(), actor = %actor.as_str(), app_id = %app_id.as_str()))]
    async fn read_tenant_app(
        &self,
        tenant: &TenantId,
        actor: &UserId,
        app_id: &TenantAppId,
    ) -> Result<TenantApp, DelegatedAdminError> {
        let is_sa = self
            .authorize_tenant_operation(tenant, actor, "read_tenant_app")
            .await?;
        if !is_sa && app_id.as_str() == INSTANCE_ADMIN_APP_ID {
            return Err(DelegatedAdminError::NotAuthorized);
        }

        let app = self.load_tenant_app_row(tenant, app_id).await?;
        if !is_sa && app.is_instance_admin {
            return Err(DelegatedAdminError::NotAuthorized);
        }
        Ok(app)
    }

    #[instrument(skip(self), fields(tenant = %tenant.as_str(), actor = %actor.as_str()))]
    async fn list_tenant_apps(
        &self,
        tenant: &TenantId,
        actor: &UserId,
    ) -> Result<Vec<TenantApp>, DelegatedAdminError> {
        let is_sa = self
            .authorize_tenant_operation(tenant, actor, "read_tenant_app")
            .await?;

        let sql = if is_sa {
            "SELECT id, tenant_id, name, redirect_uris, is_instance_admin, created_at, updated_at \
             FROM tenant_apps WHERE tenant_id = ? ORDER BY created_at ASC, id ASC"
        } else {
            "SELECT id, tenant_id, name, redirect_uris, is_instance_admin, created_at, updated_at \
             FROM tenant_apps WHERE tenant_id = ? AND is_instance_admin = 0 ORDER BY created_at ASC, id ASC"
        };

        let mut stream = self
            .store
            .query(sql, &[DataValue::Text(tenant.as_str().to_string())])
            .await
            .map_err(|e| DelegatedAdminError::Storage(e.to_string()))?;

        let mut apps = Vec::new();
        while let Some(row) = stream.next().await {
            let row = row.map_err(|e| DelegatedAdminError::Storage(e.to_string()))?;
            apps.push(row_to_tenant_app(&row)?);
        }
        Ok(apps)
    }

    #[instrument(skip(self), fields(tenant = %tenant.as_str(), actor = %actor.as_str(), app_id = %app_id.as_str()))]
    async fn update_tenant_app(
        &self,
        tenant: &TenantId,
        actor: &UserId,
        app_id: &TenantAppId,
        name: &str,
        redirect_uris: Vec<String>,
    ) -> Result<TenantApp, DelegatedAdminError> {
        let is_sa = self
            .authorize_tenant_operation(tenant, actor, "update_tenant_app")
            .await?;
        if !is_sa && app_id.as_str() == INSTANCE_ADMIN_APP_ID {
            return Err(DelegatedAdminError::NotAuthorized);
        }

        let existing = self.load_tenant_app_row(tenant, app_id).await?;
        if !is_sa && existing.is_instance_admin {
            return Err(DelegatedAdminError::NotAuthorized);
        }

        let now = now_millis(&self.ctx);
        let uris_json = serde_json::to_string(&redirect_uris)
            .map_err(|e| DelegatedAdminError::Storage(e.to_string()))?;
        let trimmed_name = name.trim().to_string();

        self.store
            .execute(
                "UPDATE tenant_apps SET name = ?, redirect_uris = ?, updated_at = ? \
                 WHERE id = ? AND tenant_id = ?",
                &[
                    DataValue::Text(trimmed_name.clone()),
                    DataValue::Text(uris_json),
                    DataValue::Integer(now),
                    DataValue::Text(app_id.as_str().to_string()),
                    DataValue::Text(tenant.as_str().to_string()),
                ],
            )
            .await
            .map_err(|e| DelegatedAdminError::Storage(e.to_string()))?;

        info!(tenant = %tenant.as_str(), app_id = %app_id.as_str(), "updated tenant app");
        Ok(TenantApp {
            id: existing.id,
            tenant_id: existing.tenant_id,
            name: trimmed_name,
            redirect_uris,
            is_instance_admin: existing.is_instance_admin,
            created_at: existing.created_at,
            updated_at: now,
        })
    }

    #[instrument(skip(self), fields(tenant = %tenant.as_str(), actor = %actor.as_str(), app_id = %app_id.as_str()))]
    async fn delete_tenant_app(
        &self,
        tenant: &TenantId,
        actor: &UserId,
        app_id: &TenantAppId,
    ) -> Result<(), DelegatedAdminError> {
        let is_sa = self
            .authorize_tenant_operation(tenant, actor, "delete_tenant_app")
            .await?;
        if !is_sa && app_id.as_str() == INSTANCE_ADMIN_APP_ID {
            return Err(DelegatedAdminError::NotAuthorized);
        }

        let existing = self.load_tenant_app_row(tenant, app_id).await?;
        if !is_sa && existing.is_instance_admin {
            return Err(DelegatedAdminError::NotAuthorized);
        }

        self.store
            .execute(
                "DELETE FROM tenant_apps WHERE id = ? AND tenant_id = ?",
                &[
                    DataValue::Text(app_id.as_str().to_string()),
                    DataValue::Text(tenant.as_str().to_string()),
                ],
            )
            .await
            .map_err(|e| DelegatedAdminError::Storage(e.to_string()))?;

        info!(tenant = %tenant.as_str(), app_id = %app_id.as_str(), "deleted tenant app");
        Ok(())
    }

    #[instrument(skip(self, policy_text), fields(tenant = %tenant.as_str(), actor = %actor.as_str()))]
    async fn set_tenant_local_rules(
        &self,
        tenant: &TenantId,
        actor: &UserId,
        policy_text: &str,
    ) -> Result<(), DelegatedAdminError> {
        let _ = load_tenant_status(self.store.as_ref(), tenant)
            .await
            .map_err(DelegatedAdminError::Storage)?
            .ok_or_else(|| DelegatedAdminError::TenantNotFound(tenant.as_str().to_string()))?;

        let is_sa = is_super_admin(self.store.as_ref(), actor.as_str())
            .await
            .map_err(DelegatedAdminError::Storage)?;
        let is_owner = if is_sa {
            false
        } else {
            is_actor_tenant_owner(self.store.as_ref(), tenant, actor)
                .await
                .map_err(DelegatedAdminError::Storage)?
        };

        if !is_sa && !is_owner {
            warn!(tenant = %tenant.as_str(), actor = %actor.as_str(), "denied local tenant rule edit");
            return Err(DelegatedAdminError::NotAuthorized);
        }

        validate_tenant_policies(policy_text)
            .map_err(|e| DelegatedAdminError::InvalidPolicy(e.to_string()))?;

        let now = now_millis(&self.ctx);
        save_tenant_local_rules(self.store.as_ref(), tenant, policy_text, &now.to_string())
            .await
            .map_err(DelegatedAdminError::Storage)?;

        info!(tenant = %tenant.as_str(), actor = %actor.as_str(), "updated local tenant Cedar access rules");
        Ok(())
    }

    #[instrument(skip(self), fields(tenant = %tenant.as_str(), actor = %actor.as_str()))]
    async fn get_tenant_local_rules(
        &self,
        tenant: &TenantId,
        actor: &UserId,
    ) -> Result<String, DelegatedAdminError> {
        let _ = load_tenant_status(self.store.as_ref(), tenant)
            .await
            .map_err(DelegatedAdminError::Storage)?
            .ok_or_else(|| DelegatedAdminError::TenantNotFound(tenant.as_str().to_string()))?;

        let is_sa = is_super_admin(self.store.as_ref(), actor.as_str())
            .await
            .map_err(DelegatedAdminError::Storage)?;
        let is_owner = if is_sa {
            false
        } else {
            is_actor_tenant_owner(self.store.as_ref(), tenant, actor)
                .await
                .map_err(DelegatedAdminError::Storage)?
        };

        if !is_sa && !is_owner {
            return Err(DelegatedAdminError::NotAuthorized);
        }

        load_tenant_local_rules(self.store.as_ref(), tenant)
            .await
            .map_err(DelegatedAdminError::Storage)
    }

    #[instrument(skip(self), fields(actor = %actor.as_str(), action = ?action))]
    async fn authorize_platform_action(
        &self,
        actor: &UserId,
        action: PlatformAction,
    ) -> Result<(), DelegatedAdminError> {
        let allowed = is_super_admin(self.store.as_ref(), actor.as_str())
            .await
            .map_err(DelegatedAdminError::Storage)?;
        if !allowed {
            warn!(actor = %actor.as_str(), action = ?action, "denied SuperAdmin-only platform action");
            return Err(DelegatedAdminError::NotAuthorized);
        }
        Ok(())
    }
}
