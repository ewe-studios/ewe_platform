//! Tenant role and ownership management backed by SQL and Cedar policies.
//!
//! Only the sole SuperAdmin creates tenants, suspends tenants, appoints or
//! transfers the sole TenantOwner, and grants or removes tenant roles directly.
//! Ownership transfers update tenant ownership, memberships, and Cedar policies
//! in one atomic transaction.

use std::sync::Arc;

use derive_more::{Display, Error};
use foundation_context::Ctx;
use foundation_db::{DataValue, QueryStore};
use futures_lite::StreamExt;
use serde::{Deserialize, Serialize};
use tracing::{info, instrument, warn};

use crate::server::services::tenant_cedar::{
    evaluate_tenant_policies, is_super_admin, load_active_members, load_tenant_local_rules,
    load_tenant_status, local_rules_namespace, render_tenant_policies, report_namespace,
    sync_tenant_policies, tenant_namespace, upsert_policy_statement, validate_tenant_policies,
    ActiveMemberPolicy, TENANT_CEDAR_SCHEMA,
};
use crate::shared::clock::now_millis;

/// Unique identifier for a tenant.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TenantId(String);

impl TenantId {
    /// Construct a tenant identifier from text.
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

impl core::fmt::Display for TenantId {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.0)
    }
}

/// Unique identifier for an account inside a tenant or platform instance.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct AccountId(String);

impl AccountId {
    /// Construct an account identifier from text.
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

impl core::fmt::Display for AccountId {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.0)
    }
}

/// Role assigned to a member inside one tenant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    /// Sole owner of the tenant.
    TenantOwner,
    /// Delegated administrator inside the tenant.
    Administrator,
    /// Standard member inside the tenant.
    OrdinaryMember,
}

impl Role {
    /// Convert this role into its SQL column value.
    #[must_use]
    pub const fn as_db_str(self) -> &'static str {
        match self {
            Self::TenantOwner => "tenant_owner",
            Self::Administrator => "administrator",
            Self::OrdinaryMember => "ordinary_member",
        }
    }

    /// Parse a SQL column value into a [`Role`].
    #[must_use]
    pub fn from_db_str(raw: &str) -> Option<Self> {
        match raw {
            "tenant_owner" => Some(Self::TenantOwner),
            "administrator" => Some(Self::Administrator),
            "ordinary_member" => Some(Self::OrdinaryMember),
            _ => None,
        }
    }
}

/// Tenant policy level evaluated through Cedar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TenantPolicy {
    /// Full owner policy for the tenant.
    Owner,
    /// Administrative policy for the tenant.
    Administration,
    /// Base membership policy for the tenant.
    Membership,
}

/// Lifecycle status of a provisioned tenant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TenantStatus {
    /// Tenant allows member access according to Cedar policies.
    Active,
    /// Tenant denies all tenant app access while preserving memberships.
    Suspended,
}

impl TenantStatus {
    /// Convert this status into its SQL column value.
    #[must_use]
    pub const fn as_db_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Suspended => "suspended",
        }
    }

    /// Parse a SQL column value into a [`TenantStatus`].
    #[must_use]
    pub fn from_db_str(raw: &str) -> Option<Self> {
        match raw {
            "active" => Some(Self::Active),
            "suspended" => Some(Self::Suspended),
            _ => None,
        }
    }
}

/// Provisioned tenant metadata stored in the `tenants` table.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TenantRecord {
    /// Unique tenant identifier.
    pub id: TenantId,
    /// Unique subdomain slug.
    pub subdomain: String,
    /// Display name of the tenant.
    pub name: String,
    /// Current lifecycle status.
    pub status: TenantStatus,
    /// Creation time in Unix milliseconds.
    pub created_at: i64,
    /// Last modification time in Unix milliseconds.
    pub updated_at: i64,
}

/// Errors returned by [`TenantRoleService`].
#[derive(Debug, Display, Error, PartialEq, Eq)]
pub enum RoleError {
    /// The caller lacks `SuperAdmin` authority for this operation.
    #[display("not authorized")]
    NotAuthorized,
    /// The tenant already has an assigned `TenantOwner`.
    #[display("the tenant already has an owner")]
    OwnerAlreadyExists,
    /// The ownership transfer failed and left current ownership intact.
    #[display("the transfer failed")]
    TransferFailed,
    /// The requested tenant does not exist.
    #[display("tenant not found")]
    TenantNotFound,
    /// Primary storage or Cedar policy storage failed.
    #[display("storage error: {_0}")]
    Storage(#[error(not(source))] String),
}

/// Production asynchronous interface for tenant lifecycle, ownership, and roles.
#[async_trait::async_trait]
pub trait TenantRoleService: Send + Sync {
    /// Provision a new active tenant and initialize its Cedar policy namespace.
    async fn create_tenant(
        &self,
        actor: &AccountId,
        id: TenantId,
        subdomain: &str,
        name: &str,
    ) -> Result<TenantRecord, RoleError>;

    /// List all provisioned tenants for the `SuperAdmin`.
    async fn list_tenants(&self, actor: &AccountId) -> Result<Vec<TenantRecord>, RoleError>;

    /// Suspend a tenant so Cedar forbids tenant app access while preserving memberships.
    async fn suspend_tenant(&self, actor: &AccountId, tenant: &TenantId) -> Result<(), RoleError>;

    /// Reactivate a suspended tenant as `SuperAdmin`.
    async fn reactivate_tenant(
        &self,
        actor: &AccountId,
        tenant: &TenantId,
    ) -> Result<(), RoleError>;

    /// Rename a tenant while preserving its immutable [`TenantId`] as `SuperAdmin`.
    async fn rename_tenant(
        &self,
        actor: &AccountId,
        tenant: &TenantId,
        new_name: &str,
    ) -> Result<TenantRecord, RoleError>;

    /// Delete a tenant and automatically revoke any explicit `DelegatedAdmin` whose last tenant was deleted.
    async fn delete_tenant(&self, actor: &AccountId, tenant: &TenantId) -> Result<(), RoleError>;

    /// Appoint the first sole `TenantOwner` for a tenant that has no owner.
    async fn appoint_tenant_owner(
        &self,
        actor: &AccountId,
        tenant: &TenantId,
        account: &AccountId,
    ) -> Result<(), RoleError>;

    /// Atomically transfer `TenantOwner` authority from `from` to `to`.
    async fn transfer_tenant_owner(
        &self,
        actor: &AccountId,
        tenant: &TenantId,
        from: &AccountId,
        to: &AccountId,
    ) -> Result<(), RoleError>;

    /// Directly grant a role inside `tenant` as `SuperAdmin`.
    async fn grant_role(
        &self,
        actor: &AccountId,
        tenant: &TenantId,
        account: &AccountId,
        role: Role,
    ) -> Result<(), RoleError>;

    /// Directly remove a role inside `tenant` as `SuperAdmin`.
    async fn remove_role(
        &self,
        actor: &AccountId,
        tenant: &TenantId,
        account: &AccountId,
        role: Role,
    ) -> Result<(), RoleError>;

    /// Return the current `TenantOwner` of `tenant`, if one is appointed.
    async fn tenant_owner(&self, tenant: &TenantId) -> Result<Option<AccountId>, RoleError>;

    /// Return `true` when `account` holds active `role` in `tenant`.
    async fn has_role(
        &self,
        tenant: &TenantId,
        account: &AccountId,
        role: Role,
    ) -> Result<bool, RoleError>;

    /// Evaluate the Cedar policies currently granted to `account` in `tenant`.
    async fn policies_of(
        &self,
        tenant: &TenantId,
        account: &AccountId,
    ) -> Result<Vec<TenantPolicy>, RoleError>;
}

/// SQL and Cedar implementation of [`TenantRoleService`].
pub struct SqlTenantRoleService<QS: QueryStore + ?Sized + 'static> {
    store: Arc<QS>,
    ctx: Ctx,
}

impl<QS: QueryStore + ?Sized + 'static> SqlTenantRoleService<QS> {
    /// Create a SQL and Cedar tenant role service.
    #[must_use]
    pub fn new(store: Arc<QS>, ctx: Ctx) -> Self {
        Self { store, ctx }
    }

    async fn require_super_admin(&self, actor: &AccountId) -> Result<(), RoleError> {
        let allowed = is_super_admin(self.store.as_ref(), actor.as_str())
            .await
            .map_err(RoleError::Storage)?;
        if !allowed {
            warn!(actor = %actor.as_str(), "denied tenant role operation to non-SuperAdmin");
            return Err(RoleError::NotAuthorized);
        }
        Ok(())
    }

    async fn require_tenant_status(&self, tenant: &TenantId) -> Result<TenantStatus, RoleError> {
        load_tenant_status(self.store.as_ref(), tenant)
            .await
            .map_err(RoleError::Storage)?
            .ok_or(RoleError::TenantNotFound)
    }

    async fn find_membership_state(
        &self,
        tenant: &TenantId,
        account: &AccountId,
    ) -> Result<Option<(Role, String)>, RoleError> {
        let mut stream = self
            .store
            .query(
                "SELECT role, state FROM tenant_memberships WHERE tenant_id = ? AND account_id = ?",
                &[
                    DataValue::Text(tenant.as_str().to_string()),
                    DataValue::Text(account.as_str().to_string()),
                ],
            )
            .await
            .map_err(|e| RoleError::Storage(e.to_string()))?;

        match stream.next().await {
            Some(Ok(row)) => {
                let role_str: String = row
                    .get_by_name("role")
                    .map_err(|e| RoleError::Storage(e.to_string()))?;
                let state: String = row
                    .get_by_name("state")
                    .map_err(|e| RoleError::Storage(e.to_string()))?;
                let role = Role::from_db_str(&role_str)
                    .ok_or_else(|| RoleError::Storage(format!("unknown role: {role_str}")))?;
                Ok(Some((role, state)))
            }
            Some(Err(e)) => Err(RoleError::Storage(e.to_string())),
            None => Ok(None),
        }
    }

    async fn lookup_account_email(&self, account: &AccountId) -> Result<String, RoleError> {
        let mut stream = self
            .store
            .query(
                "SELECT email FROM users WHERE id = ?",
                &[DataValue::Text(account.as_str().to_string())],
            )
            .await
            .map_err(|e| RoleError::Storage(e.to_string()))?;

        match stream.next().await {
            Some(Ok(row)) => row
                .get_by_name("email")
                .map_err(|e| RoleError::Storage(e.to_string())),
            Some(Err(e)) => Err(RoleError::Storage(e.to_string())),
            None => Ok(format!("{}@tenant.local", account.as_str())),
        }
    }

    async fn build_tenant_policy_text(
        &self,
        tenant: &TenantId,
        status: TenantStatus,
        members: &[ActiveMemberPolicy],
    ) -> Result<String, RoleError> {
        let local_rules = load_tenant_local_rules(self.store.as_ref(), tenant)
            .await
            .map_err(RoleError::Storage)?;
        let mut policy_text = render_tenant_policies(tenant, status, members);
        if !local_rules.trim().is_empty() {
            policy_text.push('\n');
            policy_text.push_str(&local_rules);
            policy_text.push('\n');
        }
        Ok(policy_text)
    }
}

#[async_trait::async_trait]
impl<QS: QueryStore + ?Sized + 'static> TenantRoleService for SqlTenantRoleService<QS> {
    #[instrument(skip(self), fields(actor = %actor.as_str(), tenant = %id.as_str()))]
    async fn create_tenant(
        &self,
        actor: &AccountId,
        id: TenantId,
        subdomain: &str,
        name: &str,
    ) -> Result<TenantRecord, RoleError> {
        self.require_super_admin(actor).await?;
        let now = now_millis(&self.ctx);
        let policy_text = render_tenant_policies(&id, TenantStatus::Active, &[]);
        validate_tenant_policies(&policy_text).map_err(|e| RoleError::Storage(e.to_string()))?;

        let version = now.to_string();
        let ns = tenant_namespace(&id);
        let (policy_sql, policy_params) =
            upsert_policy_statement(&ns, &policy_text, TENANT_CEDAR_SCHEMA, None, &version);

        let statements = vec![
            (
                "INSERT INTO tenants (id, subdomain, name, status, db_ref, created_at, updated_at) \
                 VALUES (?, ?, ?, 'active', '', ?, ?)"
                    .to_string(),
                vec![
                    DataValue::Text(id.as_str().to_string()),
                    DataValue::Text(subdomain.trim().to_ascii_lowercase()),
                    DataValue::Text(name.trim().to_string()),
                    DataValue::Integer(now),
                    DataValue::Integer(now),
                ],
            ),
            (policy_sql, policy_params),
        ];

        self.store
            .execute_batch_statements(&statements)
            .await
            .map_err(|e| RoleError::Storage(e.to_string()))?;

        info!(tenant = %id.as_str(), "provisioned tenant");
        Ok(TenantRecord {
            id,
            subdomain: subdomain.trim().to_ascii_lowercase(),
            name: name.trim().to_string(),
            status: TenantStatus::Active,
            created_at: now,
            updated_at: now,
        })
    }

    #[instrument(skip(self), fields(actor = %actor.as_str()))]
    async fn list_tenants(&self, actor: &AccountId) -> Result<Vec<TenantRecord>, RoleError> {
        self.require_super_admin(actor).await?;
        let mut stream = self
            .store
            .query(
                "SELECT id, subdomain, name, status, created_at, updated_at \
                 FROM tenants ORDER BY created_at ASC, id ASC",
                &[],
            )
            .await
            .map_err(|e| RoleError::Storage(e.to_string()))?;

        let mut tenants = Vec::new();
        while let Some(row) = stream.next().await {
            let row = row.map_err(|e| RoleError::Storage(e.to_string()))?;
            let id: String = row
                .get_by_name("id")
                .map_err(|e| RoleError::Storage(e.to_string()))?;
            let subdomain: String = row
                .get_by_name("subdomain")
                .map_err(|e| RoleError::Storage(e.to_string()))?;
            let name: String = row
                .get_by_name("name")
                .map_err(|e| RoleError::Storage(e.to_string()))?;
            let status_raw: String = row
                .get_by_name("status")
                .map_err(|e| RoleError::Storage(e.to_string()))?;
            let status = TenantStatus::from_db_str(&status_raw)
                .ok_or_else(|| RoleError::Storage(format!("unknown status: {status_raw}")))?;
            let created_at: i64 = row
                .get_by_name("created_at")
                .map_err(|e| RoleError::Storage(e.to_string()))?;
            let updated_at: i64 = row
                .get_by_name("updated_at")
                .map_err(|e| RoleError::Storage(e.to_string()))?;
            tenants.push(TenantRecord {
                id: TenantId::new(&id),
                subdomain,
                name,
                status,
                created_at,
                updated_at,
            });
        }
        Ok(tenants)
    }

    #[instrument(skip(self), fields(actor = %actor.as_str(), tenant = %tenant.as_str()))]
    async fn suspend_tenant(&self, actor: &AccountId, tenant: &TenantId) -> Result<(), RoleError> {
        self.require_super_admin(actor).await?;
        let _ = self.require_tenant_status(tenant).await?;

        let now = now_millis(&self.ctx);
        let members = load_active_members(self.store.as_ref(), tenant)
            .await
            .map_err(RoleError::Storage)?;
        let policy_text = self
            .build_tenant_policy_text(tenant, TenantStatus::Suspended, &members)
            .await?;
        validate_tenant_policies(&policy_text).map_err(|e| RoleError::Storage(e.to_string()))?;

        let version = now.to_string();
        let ns = tenant_namespace(tenant);
        let (policy_sql, policy_params) =
            upsert_policy_statement(&ns, &policy_text, TENANT_CEDAR_SCHEMA, None, &version);

        let statements = vec![
            (
                "UPDATE tenants SET status = 'suspended', updated_at = ? WHERE id = ?".to_string(),
                vec![
                    DataValue::Integer(now),
                    DataValue::Text(tenant.as_str().to_string()),
                ],
            ),
            (policy_sql, policy_params),
        ];

        self.store
            .execute_batch_statements(&statements)
            .await
            .map_err(|e| RoleError::Storage(e.to_string()))?;

        info!(tenant = %tenant.as_str(), "suspended tenant while preserving memberships");
        Ok(())
    }

    #[instrument(skip(self), fields(actor = %actor.as_str(), tenant = %tenant.as_str()))]
    async fn reactivate_tenant(
        &self,
        actor: &AccountId,
        tenant: &TenantId,
    ) -> Result<(), RoleError> {
        self.require_super_admin(actor).await?;
        let _ = self.require_tenant_status(tenant).await?;

        let now = now_millis(&self.ctx);
        let members = load_active_members(self.store.as_ref(), tenant)
            .await
            .map_err(RoleError::Storage)?;
        let policy_text = self
            .build_tenant_policy_text(tenant, TenantStatus::Active, &members)
            .await?;
        validate_tenant_policies(&policy_text).map_err(|e| RoleError::Storage(e.to_string()))?;

        let version = now.to_string();
        let ns = tenant_namespace(tenant);
        let (policy_sql, policy_params) =
            upsert_policy_statement(&ns, &policy_text, TENANT_CEDAR_SCHEMA, None, &version);

        let statements = vec![
            (
                "UPDATE tenants SET status = 'active', updated_at = ? WHERE id = ?".to_string(),
                vec![
                    DataValue::Integer(now),
                    DataValue::Text(tenant.as_str().to_string()),
                ],
            ),
            (policy_sql, policy_params),
        ];

        self.store
            .execute_batch_statements(&statements)
            .await
            .map_err(|e| RoleError::Storage(e.to_string()))?;

        info!(tenant = %tenant.as_str(), "reactivated tenant");
        Ok(())
    }

    #[instrument(skip(self), fields(actor = %actor.as_str(), tenant = %tenant.as_str()))]
    async fn rename_tenant(
        &self,
        actor: &AccountId,
        tenant: &TenantId,
        new_name: &str,
    ) -> Result<TenantRecord, RoleError> {
        self.require_super_admin(actor).await?;
        let _ = self.require_tenant_status(tenant).await?;

        let trimmed = new_name.trim();
        let now = now_millis(&self.ctx);
        self.store
            .execute(
                "UPDATE tenants SET name = ?, updated_at = ? WHERE id = ?",
                &[
                    DataValue::Text(trimmed.to_string()),
                    DataValue::Integer(now),
                    DataValue::Text(tenant.as_str().to_string()),
                ],
            )
            .await
            .map_err(|e| RoleError::Storage(e.to_string()))?;

        let mut stream = self
            .store
            .query(
                "SELECT id, subdomain, name, status, created_at, updated_at FROM tenants WHERE id = ?",
                &[DataValue::Text(tenant.as_str().to_string())],
            )
            .await
            .map_err(|e| RoleError::Storage(e.to_string()))?;

        let Some(row) = stream.next().await else {
            return Err(RoleError::TenantNotFound);
        };
        let row = row.map_err(|e| RoleError::Storage(e.to_string()))?;
        let id: String = row
            .get_by_name("id")
            .map_err(|e| RoleError::Storage(e.to_string()))?;
        let subdomain: String = row
            .get_by_name("subdomain")
            .map_err(|e| RoleError::Storage(e.to_string()))?;
        let name: String = row
            .get_by_name("name")
            .map_err(|e| RoleError::Storage(e.to_string()))?;
        let status_raw: String = row
            .get_by_name("status")
            .map_err(|e| RoleError::Storage(e.to_string()))?;
        let status = TenantStatus::from_db_str(&status_raw)
            .ok_or_else(|| RoleError::Storage(format!("unknown status: {status_raw}")))?;
        let created_at: i64 = row
            .get_by_name("created_at")
            .map_err(|e| RoleError::Storage(e.to_string()))?;
        let updated_at: i64 = row
            .get_by_name("updated_at")
            .map_err(|e| RoleError::Storage(e.to_string()))?;

        info!(tenant = %tenant.as_str(), new_name = trimmed, "renamed tenant");
        Ok(TenantRecord {
            id: TenantId::new(&id),
            subdomain,
            name,
            status,
            created_at,
            updated_at,
        })
    }

    #[instrument(skip(self), fields(actor = %actor.as_str(), tenant = %tenant.as_str()))]
    async fn delete_tenant(&self, actor: &AccountId, tenant: &TenantId) -> Result<(), RoleError> {
        self.require_super_admin(actor).await?;
        let _ = self.require_tenant_status(tenant).await?;

        let tid = tenant.as_str().to_string();
        let ns_tenant = tenant_namespace(tenant);
        let ns_reports = report_namespace(tenant);
        let ns_local_rules = local_rules_namespace(tenant);

        let statements = vec![
            (
                "DELETE FROM delegated_admin_tenants WHERE tenant_id = ?".to_string(),
                vec![DataValue::Text(tid.clone())],
            ),
            (
                "DELETE FROM delegated_admins \
                 WHERE scope_kind = 'tenants' \
                 AND NOT EXISTS ( \
                     SELECT 1 FROM delegated_admin_tenants dat \
                     WHERE dat.user_id = delegated_admins.user_id \
                 )"
                .to_string(),
                Vec::new(),
            ),
            (
                "DELETE FROM tenant_apps WHERE tenant_id = ?".to_string(),
                vec![DataValue::Text(tid.clone())],
            ),
            (
                "DELETE FROM tenant_invitations WHERE tenant_id = ?".to_string(),
                vec![DataValue::Text(tid.clone())],
            ),
            (
                "DELETE FROM tenant_memberships WHERE tenant_id = ?".to_string(),
                vec![DataValue::Text(tid.clone())],
            ),
            (
                "DELETE FROM tenant_owner WHERE tenant_id = ?".to_string(),
                vec![DataValue::Text(tid.clone())],
            ),
            (
                "DELETE FROM tenant_user_links WHERE tenant_id = ?".to_string(),
                vec![DataValue::Text(tid.clone())],
            ),
            (
                "DELETE FROM cedar_policies WHERE namespace IN (?, ?, ?)".to_string(),
                vec![
                    DataValue::Text(ns_tenant),
                    DataValue::Text(ns_reports),
                    DataValue::Text(ns_local_rules),
                ],
            ),
            (
                "DELETE FROM tenants WHERE id = ?".to_string(),
                vec![DataValue::Text(tid)],
            ),
        ];

        self.store
            .execute_batch_statements(&statements)
            .await
            .map_err(|e| RoleError::Storage(e.to_string()))?;

        info!(tenant = %tenant.as_str(), "deleted tenant and auto-revoked empty explicit delegated admins");
        Ok(())
    }

    #[instrument(skip(self), fields(actor = %actor.as_str(), tenant = %tenant.as_str(), account = %account.as_str()))]
    async fn appoint_tenant_owner(
        &self,
        actor: &AccountId,
        tenant: &TenantId,
        account: &AccountId,
    ) -> Result<(), RoleError> {
        self.require_super_admin(actor).await?;
        let status = self.require_tenant_status(tenant).await?;

        if self.tenant_owner(tenant).await?.is_some() {
            return Err(RoleError::OwnerAlreadyExists);
        }

        let now = now_millis(&self.ctx);
        let email = self.lookup_account_email(account).await?;
        let mut members = load_active_members(self.store.as_ref(), tenant)
            .await
            .map_err(RoleError::Storage)?;
        if let Some(existing) = members
            .iter_mut()
            .find(|m| m.account_id == account.as_str())
        {
            existing.role = Role::TenantOwner;
        } else {
            members.push(ActiveMemberPolicy {
                account_id: account.as_str().to_string(),
                role: Role::TenantOwner,
            });
        }

        let policy_text = self
            .build_tenant_policy_text(tenant, status, &members)
            .await?;
        validate_tenant_policies(&policy_text).map_err(|e| RoleError::Storage(e.to_string()))?;
        let version = now.to_string();
        let ns = tenant_namespace(tenant);
        let (policy_sql, policy_params) =
            upsert_policy_statement(&ns, &policy_text, TENANT_CEDAR_SCHEMA, None, &version);

        let statements = vec![
            (
                "INSERT INTO tenant_owner (tenant_id, account_id, appointed_at, updated_at) \
                 VALUES (?, ?, ?, ?)"
                    .to_string(),
                vec![
                    DataValue::Text(tenant.as_str().to_string()),
                    DataValue::Text(account.as_str().to_string()),
                    DataValue::Integer(now),
                    DataValue::Integer(now),
                ],
            ),
            (
                "INSERT INTO tenant_memberships (tenant_id, account_id, email, role, state, created_at, updated_at) \
                 VALUES (?, ?, ?, 'tenant_owner', 'active', ?, ?) \
                 ON CONFLICT(tenant_id, account_id) DO UPDATE SET \
                 role = 'tenant_owner', state = 'active', updated_at = excluded.updated_at"
                    .to_string(),
                vec![
                    DataValue::Text(tenant.as_str().to_string()),
                    DataValue::Text(account.as_str().to_string()),
                    DataValue::Text(email),
                    DataValue::Integer(now),
                    DataValue::Integer(now),
                ],
            ),
            (policy_sql, policy_params),
        ];

        self.store
            .execute_batch_statements(&statements)
            .await
            .map_err(|e| {
                let msg = e.to_string();
                if msg.contains("UNIQUE") || msg.contains("PRIMARY KEY") {
                    RoleError::OwnerAlreadyExists
                } else {
                    RoleError::Storage(msg)
                }
            })?;

        info!(tenant = %tenant.as_str(), owner = %account.as_str(), "appointed sole TenantOwner");
        Ok(())
    }

    #[instrument(skip(self), fields(actor = %actor.as_str(), tenant = %tenant.as_str(), from = %from.as_str(), to = %to.as_str()))]
    async fn transfer_tenant_owner(
        &self,
        actor: &AccountId,
        tenant: &TenantId,
        from: &AccountId,
        to: &AccountId,
    ) -> Result<(), RoleError> {
        self.require_super_admin(actor).await?;
        let status = self.require_tenant_status(tenant).await?;

        if from == to {
            return Err(RoleError::TransferFailed);
        }

        let current_owner = self.tenant_owner(tenant).await?;
        if current_owner.as_ref() != Some(from) {
            return Err(RoleError::TransferFailed);
        }

        // Target account must already hold an active membership in this tenant.
        let Some((_target_role, target_state)) = self.find_membership_state(tenant, to).await?
        else {
            warn!(tenant = %tenant.as_str(), to = %to.as_str(), "transfer rejected: target has no tenant membership");
            return Err(RoleError::TransferFailed);
        };
        if target_state != "active" {
            warn!(tenant = %tenant.as_str(), to = %to.as_str(), "transfer rejected: target account is inactive");
            return Err(RoleError::TransferFailed);
        }

        let mut members = load_active_members(self.store.as_ref(), tenant)
            .await
            .map_err(RoleError::Storage)?;
        for member in &mut members {
            if member.account_id == from.as_str() {
                member.role = Role::OrdinaryMember;
            } else if member.account_id == to.as_str() {
                member.role = Role::TenantOwner;
            }
        }

        let policy_text = self
            .build_tenant_policy_text(tenant, status, &members)
            .await?;
        validate_tenant_policies(&policy_text).map_err(|_| RoleError::TransferFailed)?;

        let now = now_millis(&self.ctx);
        let version = now.to_string();
        let ns = tenant_namespace(tenant);
        let (policy_sql, policy_params) =
            upsert_policy_statement(&ns, &policy_text, TENANT_CEDAR_SCHEMA, None, &version);

        let statements = vec![
            (
                "UPDATE tenant_owner SET account_id = ?, updated_at = ? WHERE tenant_id = ? AND account_id = ?"
                    .to_string(),
                vec![
                    DataValue::Text(to.as_str().to_string()),
                    DataValue::Integer(now),
                    DataValue::Text(tenant.as_str().to_string()),
                    DataValue::Text(from.as_str().to_string()),
                ],
            ),
            (
                "UPDATE tenant_memberships SET role = 'ordinary_member', updated_at = ? \
                 WHERE tenant_id = ? AND account_id = ?"
                    .to_string(),
                vec![
                    DataValue::Integer(now),
                    DataValue::Text(tenant.as_str().to_string()),
                    DataValue::Text(from.as_str().to_string()),
                ],
            ),
            (
                "UPDATE tenant_memberships SET role = 'tenant_owner', state = 'active', updated_at = ? \
                 WHERE tenant_id = ? AND account_id = ?"
                    .to_string(),
                vec![
                    DataValue::Integer(now),
                    DataValue::Text(tenant.as_str().to_string()),
                    DataValue::Text(to.as_str().to_string()),
                ],
            ),
            (policy_sql, policy_params),
        ];

        self.store
            .execute_batch_statements(&statements)
            .await
            .map_err(|e| {
                warn!(error = %e, "atomic ownership transfer failed");
                RoleError::TransferFailed
            })?;

        info!(tenant = %tenant.as_str(), from = %from.as_str(), to = %to.as_str(), "transferred TenantOwner atomically");
        Ok(())
    }

    #[instrument(skip(self), fields(actor = %actor.as_str(), tenant = %tenant.as_str(), account = %account.as_str(), role = ?role))]
    async fn grant_role(
        &self,
        actor: &AccountId,
        tenant: &TenantId,
        account: &AccountId,
        role: Role,
    ) -> Result<(), RoleError> {
        self.require_super_admin(actor).await?;
        let _ = self.require_tenant_status(tenant).await?;

        if role == Role::TenantOwner {
            return self.appoint_tenant_owner(actor, tenant, account).await;
        }

        let now = now_millis(&self.ctx);
        let email = self.lookup_account_email(account).await?;

        self.store
            .execute(
                "INSERT INTO tenant_memberships (tenant_id, account_id, email, role, state, created_at, updated_at) \
                 VALUES (?, ?, ?, ?, 'active', ?, ?) \
                 ON CONFLICT(tenant_id, account_id) DO UPDATE SET \
                 role = excluded.role, state = 'active', updated_at = excluded.updated_at",
                &[
                    DataValue::Text(tenant.as_str().to_string()),
                    DataValue::Text(account.as_str().to_string()),
                    DataValue::Text(email),
                    DataValue::Text(role.as_db_str().to_string()),
                    DataValue::Integer(now),
                    DataValue::Integer(now),
                ],
            )
            .await
            .map_err(|e| RoleError::Storage(e.to_string()))?;

        sync_tenant_policies(self.store.as_ref(), tenant, &now.to_string())
            .await
            .map_err(RoleError::Storage)?;

        info!(tenant = %tenant.as_str(), account = %account.as_str(), role = ?role, "granted tenant role");
        Ok(())
    }

    #[instrument(skip(self), fields(actor = %actor.as_str(), tenant = %tenant.as_str(), account = %account.as_str(), role = ?role))]
    async fn remove_role(
        &self,
        actor: &AccountId,
        tenant: &TenantId,
        account: &AccountId,
        role: Role,
    ) -> Result<(), RoleError> {
        self.require_super_admin(actor).await?;
        let _ = self.require_tenant_status(tenant).await?;

        if role == Role::TenantOwner {
            return Err(RoleError::NotAuthorized);
        }

        let now = now_millis(&self.ctx);
        match role {
            Role::Administrator => {
                self.store
                    .execute(
                        "UPDATE tenant_memberships SET role = 'ordinary_member', updated_at = ? \
                         WHERE tenant_id = ? AND account_id = ? AND role = 'administrator'",
                        &[
                            DataValue::Integer(now),
                            DataValue::Text(tenant.as_str().to_string()),
                            DataValue::Text(account.as_str().to_string()),
                        ],
                    )
                    .await
                    .map_err(|e| RoleError::Storage(e.to_string()))?;
            }
            Role::OrdinaryMember => {
                self.store
                    .execute(
                        "DELETE FROM tenant_memberships WHERE tenant_id = ? AND account_id = ? AND role = 'ordinary_member'",
                        &[
                            DataValue::Text(tenant.as_str().to_string()),
                            DataValue::Text(account.as_str().to_string()),
                        ],
                    )
                    .await
                    .map_err(|e| RoleError::Storage(e.to_string()))?;
            }
            Role::TenantOwner => unreachable!(),
        }

        sync_tenant_policies(self.store.as_ref(), tenant, &now.to_string())
            .await
            .map_err(RoleError::Storage)?;

        info!(tenant = %tenant.as_str(), account = %account.as_str(), role = ?role, "removed tenant role");
        Ok(())
    }

    async fn tenant_owner(&self, tenant: &TenantId) -> Result<Option<AccountId>, RoleError> {
        let mut stream = self
            .store
            .query(
                "SELECT account_id FROM tenant_owner WHERE tenant_id = ?",
                &[DataValue::Text(tenant.as_str().to_string())],
            )
            .await
            .map_err(|e| RoleError::Storage(e.to_string()))?;

        match stream.next().await {
            Some(Ok(row)) => {
                let account_id: String = row
                    .get_by_name("account_id")
                    .map_err(|e| RoleError::Storage(e.to_string()))?;
                Ok(Some(AccountId::new(&account_id)))
            }
            Some(Err(e)) => Err(RoleError::Storage(e.to_string())),
            None => Ok(None),
        }
    }

    async fn has_role(
        &self,
        tenant: &TenantId,
        account: &AccountId,
        role: Role,
    ) -> Result<bool, RoleError> {
        let Some((stored_role, state)) = self.find_membership_state(tenant, account).await? else {
            return Ok(false);
        };
        Ok(state == "active" && stored_role == role)
    }

    async fn policies_of(
        &self,
        tenant: &TenantId,
        account: &AccountId,
    ) -> Result<Vec<TenantPolicy>, RoleError> {
        evaluate_tenant_policies(self.store.as_ref(), tenant, account)
            .await
            .map_err(RoleError::Storage)
    }
}
