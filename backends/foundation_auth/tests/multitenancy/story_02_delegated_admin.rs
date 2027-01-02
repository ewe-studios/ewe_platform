//! Executable specification for Story 02, Feature 03: Delegate multi-tenant administration.
//!
//! Covers all 70 scenarios from `03-delegated-multi-tenant-admin.md` against the real
//! SQLite + Cedar [`SqlDelegatedAdminService`], [`SqlTenantRoleService`], and
//! [`SqlOwnershipService`].

use core::future::Future;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use ewe_specs::{scenario, specification, AsyncFixture};
use foundation_auth::accept_company_invitation::{
    AccessDecision, AccountState, InvitationId, InvitationState, MailboxProof, ServiceId,
};
use foundation_auth::company_access::{
    AccountId, Role, RoleError, TenantId, TenantRoleService, TenantStatus,
};
use foundation_auth::delegated_admin::{
    DelegatedAdminError, DelegatedAdminRecord, DelegatedAdminService, DelegatedScope,
    PlatformAction, SqlDelegatedAdminService, TenantApp, TenantAppId, TenantMemberSummary,
    INSTANCE_ADMIN_APP_ID,
};
use foundation_auth::manage_company_members::{EmailAddress, Invitation, InvitationConfig};
use foundation_auth::ownership::{
    OwnershipConfig, OwnershipService, SetupState, SqlOwnershipService, UserId,
};
use foundation_auth::server::services::tenant_cedar::{
    is_super_admin, is_tenant_action_allowed, load_tenant_status,
};
use foundation_db::{DataValue, QueryStore};
use futures_lite::StreamExt;

use super::protocol_drivers::{seed_tenant_user_link, seed_user, SqlCompanyAccessProtocolDriver};
use super::valtron;

static SEED_COUNTER: AtomicU64 = AtomicU64::new(3_000);

fn next_seed() -> u64 {
    SEED_COUNTER.fetch_add(1, Ordering::Relaxed)
}

/// Concrete protocol driver for Story 02 Feature 03.
pub struct DelegatedAdminProtocolDriver {
    inner: SqlCompanyAccessProtocolDriver,
    gamma: Option<TenantId>,
    delta: Option<TenantId>,
    sam_user: Option<UserId>,
    sam_acme_account: Option<AccountId>,
    sam_beta_account: Option<AccountId>,
    alex_user: Option<UserId>,
    alex_account: Option<AccountId>,
    lee_account: Option<AccountId>,
    acme_app_id: Option<TenantAppId>,
    gamma_app_id: Option<TenantAppId>,
    pending_invitation_id: Option<InvitationId>,
    pending_invitation_proof: Option<String>,
    initial_local_rules: Option<String>,
    initial_tenant_count: usize,
    initial_provider_count: usize,
    initial_key_count: usize,
}

#[allow(clippy::ref_option)]
impl DelegatedAdminProtocolDriver {
    /// Provision a migrated SQLite store with a `SuperAdmin`, Acme, and Beta.
    pub async fn setup(seed: u64) -> Self {
        let inner = SqlCompanyAccessProtocolDriver::setup(seed).await;
        Self {
            inner,
            gamma: None,
            delta: None,
            sam_user: None,
            sam_acme_account: None,
            sam_beta_account: None,
            alex_user: None,
            alex_account: None,
            lee_account: None,
            acme_app_id: None,
            gamma_app_id: None,
            pending_invitation_id: None,
            pending_invitation_proof: None,
            initial_local_rules: None,
            initial_tenant_count: 2,
            initial_provider_count: 0,
            initial_key_count: 0,
        }
    }

    fn service(&self) -> SqlDelegatedAdminService<dyn QueryStore> {
        SqlDelegatedAdminService::new(
            Arc::clone(&self.inner.store),
            self.inner.email_stub.sender(),
            self.inner.ctx.clone(),
            InvitationConfig::default(),
        )
    }

    fn ownership_service(&self) -> SqlOwnershipService<dyn QueryStore> {
        SqlOwnershipService::new(
            Arc::clone(&self.inner.store),
            self.inner.email_stub.sender(),
            self.inner.ctx.clone(),
            "init-secret",
            "super@platform.test",
            OwnershipConfig::default(),
        )
    }

    fn super_admin_user(&self) -> UserId {
        UserId::new(self.inner.super_admin.as_str())
    }

    fn acme(&self) -> TenantId {
        self.inner.acme.clone()
    }

    fn beta(&self) -> TenantId {
        self.inner.beta.clone()
    }

    fn gamma(&self) -> TenantId {
        self.gamma.clone().expect("gamma tenant must be seeded")
    }

    fn delta(&self) -> TenantId {
        self.delta.clone().expect("delta tenant must be seeded")
    }

    fn sam_uid(&self) -> UserId {
        self.sam_user.clone().expect("sam user must be seeded")
    }

    fn alex_uid(&self) -> UserId {
        self.alex_user.clone().expect("alex user must be seeded")
    }

    fn next_unique_id(&self, prefix: &str) -> String {
        let id = self.inner.ctx.require_env().expect("env").ids().next_id();
        format!("{prefix}-{id}")
    }

    /// Seed an active main user account for Sam.
    pub async fn seed_active_sam(&mut self) -> UserId {
        if let Some(ref existing) = self.sam_user {
            return existing.clone();
        }
        let uid = self.next_unique_id("sam");
        let email = format!("{uid}@platform.test");
        seed_user(
            self.inner.store.as_ref(),
            &self.inner.ctx,
            &uid,
            &email,
            None,
        )
        .await;
        let user_id = UserId::new(&uid);
        self.sam_user = Some(user_id.clone());
        user_id
    }

    /// Seed a suspended main user account for Sam.
    pub async fn seed_suspended_sam(&mut self) -> UserId {
        let uid = self.seed_active_sam().await;
        self.suspend_user_account(&uid).await;
        uid
    }

    /// Set a missing user identifier for Sam without inserting a `users` row.
    pub fn set_missing_sam(&mut self) -> UserId {
        let uid = UserId::new(&self.next_unique_id("missing-sam"));
        self.sam_user = Some(uid.clone());
        uid
    }

    /// Suspend an existing main user account in `users.metadata`.
    pub async fn suspend_user_account(&self, user: &UserId) {
        self.inner
            .store
            .execute(
                "UPDATE users SET metadata = '{\"suspended\":true}' WHERE id = ?",
                &[DataValue::Text(user.as_str().to_string())],
            )
            .await
            .expect("suspend user account");
    }

    /// Suspend Sam's main user account.
    pub async fn suspend_sam_account(&self) {
        let sam = self.sam_uid();
        self.suspend_user_account(&sam).await;
    }

    /// Seed an active main user account for Alex.
    pub async fn seed_active_alex(&mut self) -> UserId {
        if let Some(ref existing) = self.alex_user {
            return existing.clone();
        }
        let uid = self.next_unique_id("alex");
        let email = format!("{uid}@platform.test");
        seed_user(
            self.inner.store.as_ref(),
            &self.inner.ctx,
            &uid,
            &email,
            None,
        )
        .await;
        let user_id = UserId::new(&uid);
        self.alex_user = Some(user_id.clone());
        user_id
    }

    /// Seed Gamma tenant as `SuperAdmin`.
    pub async fn seed_gamma(&mut self) -> TenantId {
        if let Some(ref existing) = self.gamma {
            return existing.clone();
        }
        let tid = TenantId::new(&self.next_unique_id("gamma"));
        self.inner
            .role_service()
            .create_tenant(&self.inner.super_admin, tid.clone(), tid.as_str(), "Gamma")
            .await
            .expect("create gamma");
        self.gamma = Some(tid.clone());
        tid
    }

    /// Seed Delta tenant as `SuperAdmin`.
    pub async fn seed_delta(&mut self) -> TenantId {
        let tid = TenantId::new(&self.next_unique_id("delta"));
        self.inner
            .role_service()
            .create_tenant(&self.inner.super_admin, tid.clone(), tid.as_str(), "Delta")
            .await
            .expect("create delta");
        self.delta = Some(tid.clone());
        tid
    }

    /// Seed Sam with a local role in Acme.
    pub async fn seed_sam_in_acme(&mut self, role: Role) -> AccountId {
        let sam = self.seed_active_sam().await;
        let account = AccountId::new(sam.as_str());
        let acme = self.acme();
        seed_tenant_user_link(
            self.inner.store.as_ref(),
            &self.inner.ctx,
            sam.as_str(),
            &acme,
            &account,
        )
        .await;
        self.inner
            .grant_role(&self.inner.super_admin.clone(), &acme, &account, role)
            .await
            .expect("grant sam acme role");
        self.sam_acme_account = Some(account.clone());
        account
    }

    /// Seed Sam with a local role in Beta.
    pub async fn seed_sam_in_beta(&mut self, role: Role) -> AccountId {
        let sam = self.seed_active_sam().await;
        let account = AccountId::new(sam.as_str());
        let beta = self.beta();
        seed_tenant_user_link(
            self.inner.store.as_ref(),
            &self.inner.ctx,
            sam.as_str(),
            &beta,
            &account,
        )
        .await;
        self.inner
            .grant_role(&self.inner.super_admin.clone(), &beta, &account, role)
            .await
            .expect("grant sam beta role");
        self.sam_beta_account = Some(account.clone());
        account
    }

    /// Seed Alex with a local role in a tenant.
    pub async fn seed_alex_in_tenant(&mut self, tenant: &TenantId, role: Role) -> AccountId {
        let alex = self.seed_active_alex().await;
        let account = AccountId::new(alex.as_str());
        seed_tenant_user_link(
            self.inner.store.as_ref(),
            &self.inner.ctx,
            alex.as_str(),
            tenant,
            &account,
        )
        .await;
        self.inner
            .grant_role(&self.inner.super_admin.clone(), tenant, &account, role)
            .await
            .expect("grant alex tenant role");
        self.alex_account = Some(account.clone());
        account
    }

    /// Seed Alex with a local role in Acme.
    pub async fn seed_alex_in_acme(&mut self, role: Role) -> AccountId {
        let acme = self.acme();
        self.seed_alex_in_tenant(&acme, role).await
    }

    /// Seed Alex with a local role in Gamma.
    pub async fn seed_alex_in_gamma(&mut self, role: Role) -> AccountId {
        let gamma = self.seed_gamma().await;
        self.seed_alex_in_tenant(&gamma, role).await
    }

    /// Seed Lee with a local role in Acme.
    pub async fn seed_lee_in_acme(&mut self, role: Role) -> AccountId {
        let acme = self.acme();
        let account = self.inner.seed_member(&acme, "lee", role, None).await;
        self.lee_account = Some(account.clone());
        account
    }

    /// Seed the `SuperAdmin` with a local role inside Acme.
    pub async fn seed_super_admin_in_acme(&self, role: Role) {
        let acme = self.acme();
        let sa = self.inner.super_admin.clone();
        seed_tenant_user_link(
            self.inner.store.as_ref(),
            &self.inner.ctx,
            sa.as_str(),
            &acme,
            &sa,
        )
        .await;
        self.inner
            .grant_role(&sa, &acme, &sa, role)
            .await
            .expect("grant super admin acme role");
    }

    /// Grant Sam `DelegatedAdmin` scope as `SuperAdmin`.
    pub async fn super_admin_grants_sam(
        &mut self,
        scope: DelegatedScope,
    ) -> Result<DelegatedAdminRecord, DelegatedAdminError> {
        let sam = self.sam_uid();
        let sa = self.super_admin_user();
        self.service().grant_delegated_admin(&sa, &sam, scope).await
    }

    /// Grant Alex `DelegatedAdmin` scope as `SuperAdmin`.
    pub async fn super_admin_grants_alex(
        &mut self,
        scope: DelegatedScope,
    ) -> Result<DelegatedAdminRecord, DelegatedAdminError> {
        let alex = self.seed_active_alex().await;
        let sa = self.super_admin_user();
        self.service()
            .grant_delegated_admin(&sa, &alex, scope)
            .await
    }

    /// Grant `SuperAdmin` self-assignment as `DelegatedAdmin`.
    pub async fn super_admin_grants_self_acme(
        &self,
    ) -> Result<DelegatedAdminRecord, DelegatedAdminError> {
        let sa = self.super_admin_user();
        self.service()
            .grant_delegated_admin(&sa, &sa, DelegatedScope::Tenants(vec![self.acme()]))
            .await
    }

    /// Update Sam's `DelegatedAdmin` scope as `SuperAdmin`.
    pub async fn super_admin_updates_sam(
        &self,
        scope: DelegatedScope,
    ) -> Result<DelegatedAdminRecord, DelegatedAdminError> {
        let sam = self.sam_uid();
        let sa = self.super_admin_user();
        self.service()
            .update_delegated_admin_scope(&sa, &sam, scope)
            .await
    }

    /// Revoke Sam's `DelegatedAdmin` assignment as `SuperAdmin`.
    pub async fn super_admin_revokes_sam(&self) -> Result<(), DelegatedAdminError> {
        let sam = self.sam_uid();
        let sa = self.super_admin_user();
        self.service().revoke_delegated_admin(&sa, &sam).await
    }

    /// List all `DelegatedAdmin` assignments as `SuperAdmin`.
    pub async fn super_admin_lists_delegated_admins(
        &self,
    ) -> Result<Vec<DelegatedAdminRecord>, DelegatedAdminError> {
        let sa = self.super_admin_user();
        self.service().list_delegated_admins(&sa).await
    }

    /// List all `DelegatedAdmin` assignments as Sam.
    pub async fn sam_lists_delegated_admins(
        &self,
    ) -> Result<Vec<DelegatedAdminRecord>, DelegatedAdminError> {
        let sam = self.sam_uid();
        self.service().list_delegated_admins(&sam).await
    }

    /// Attempt to grant Alex `DelegatedAdmin` for Acme as Sam.
    pub async fn sam_grants_alex_acme(&self) -> Result<DelegatedAdminRecord, DelegatedAdminError> {
        let sam = self.sam_uid();
        let alex = self.alex_uid();
        self.service()
            .grant_delegated_admin(&sam, &alex, DelegatedScope::Tenants(vec![self.acme()]))
            .await
    }

    /// Attempt to update Alex's scope to Acme and Beta as Sam.
    pub async fn sam_updates_alex_acme_and_beta(
        &self,
    ) -> Result<DelegatedAdminRecord, DelegatedAdminError> {
        let sam = self.sam_uid();
        let alex = self.alex_uid();
        self.service()
            .update_delegated_admin_scope(
                &sam,
                &alex,
                DelegatedScope::Tenants(vec![self.acme(), self.beta()]),
            )
            .await
    }

    /// Attempt to update Sam's own scope to Acme and Beta as Sam.
    pub async fn sam_updates_own_scope_acme_and_beta(
        &self,
    ) -> Result<DelegatedAdminRecord, DelegatedAdminError> {
        let sam = self.sam_uid();
        self.service()
            .update_delegated_admin_scope(
                &sam,
                &sam,
                DelegatedScope::Tenants(vec![self.acme(), self.beta()]),
            )
            .await
    }

    /// Attempt to revoke Alex's `DelegatedAdmin` assignment as Sam.
    pub async fn sam_revokes_alex(&self) -> Result<(), DelegatedAdminError> {
        let sam = self.sam_uid();
        let alex = self.alex_uid();
        self.service().revoke_delegated_admin(&sam, &alex).await
    }

    /// Check whether `user` holds `DelegatedAdmin` scope for `tenant`.
    pub async fn has_scope_for(&self, user: &UserId, tenant: &TenantId) -> bool {
        self.service()
            .has_delegated_scope_for(user, tenant)
            .await
            .expect("check delegated scope")
    }

    /// Inspect `user`'s `DelegatedAdmin` record as `SuperAdmin`.
    pub async fn get_assignment(&self, user: &UserId) -> Option<DelegatedAdminRecord> {
        let sa = self.super_admin_user();
        self.service()
            .get_delegated_admin(&sa, user)
            .await
            .expect("get delegated admin record")
    }

    /// Invite a recipient in `tenant` as Sam.
    pub async fn sam_invites(
        &mut self,
        tenant: &TenantId,
        email: &str,
        role: Option<Role>,
    ) -> Result<Invitation, DelegatedAdminError> {
        let sam = self.sam_uid();
        let res = self
            .service()
            .invite_tenant_member(tenant, &sam, EmailAddress::new(email), role)
            .await;
        if let Ok(ref inv) = res {
            self.pending_invitation_id = Some(inv.id.clone());
            self.pending_invitation_proof = self.inner.email_stub.last_invitation_proof();
        }
        res
    }

    /// List members in `tenant` as Sam.
    pub async fn sam_views_members(
        &self,
        tenant: &TenantId,
    ) -> Result<Vec<TenantMemberSummary>, DelegatedAdminError> {
        let sam = self.sam_uid();
        self.service().list_tenant_members(tenant, &sam).await
    }

    /// Remove a member from `tenant` as Sam.
    pub async fn sam_removes_member(
        &self,
        tenant: &TenantId,
        target: &AccountId,
    ) -> Result<(), DelegatedAdminError> {
        let sam = self.sam_uid();
        self.service()
            .remove_tenant_member(tenant, &sam, target)
            .await
    }

    /// Suspend a member in `tenant` as Sam.
    pub async fn sam_suspends_member(
        &self,
        tenant: &TenantId,
        target: &AccountId,
    ) -> Result<(), DelegatedAdminError> {
        let sam = self.sam_uid();
        self.service()
            .suspend_tenant_member(tenant, &sam, target)
            .await
    }

    /// Change a member role in `tenant` as Sam.
    pub async fn sam_changes_member_role(
        &self,
        tenant: &TenantId,
        target: &AccountId,
        new_role: Role,
    ) -> Result<(), DelegatedAdminError> {
        let sam = self.sam_uid();
        self.service()
            .manage_tenant_member_role(tenant, &sam, target, new_role)
            .await
    }

    /// Seed an active tenant app in `tenant` as `SuperAdmin`.
    pub async fn seed_tenant_app(
        &self,
        tenant: &TenantId,
        app_id: &str,
        name: &str,
    ) -> TenantAppId {
        let sa = self.super_admin_user();
        let id = TenantAppId::new(app_id);
        self.service()
            .create_tenant_app(
                tenant,
                &sa,
                id.clone(),
                name,
                vec!["https://app.example.test/callback".to_string()],
            )
            .await
            .expect("seed tenant app");
        id
    }

    /// Read a tenant app as `SuperAdmin`.
    pub async fn read_app_as_super_admin(
        &self,
        tenant: &TenantId,
        app_id: &TenantAppId,
    ) -> Result<TenantApp, DelegatedAdminError> {
        let sa = self.super_admin_user();
        self.service().read_tenant_app(tenant, &sa, app_id).await
    }

    /// Execute full tenant app create, read, update, and delete lifecycle in Acme as Sam.
    pub async fn sam_runs_acme_app_lifecycle(&mut self) -> Result<(), DelegatedAdminError> {
        let acme = self.acme();
        let sam = self.sam_uid();
        let app_id = TenantAppId::new(&self.next_unique_id("acme-app"));
        let created = self
            .service()
            .create_tenant_app(
                &acme,
                &sam,
                app_id.clone(),
                "Acme Portal",
                vec!["https://portal.acme.test/cb".to_string()],
            )
            .await?;
        assert_eq!(created.name, "Acme Portal");

        let fetched = self.service().read_tenant_app(&acme, &sam, &app_id).await?;
        assert_eq!(fetched.id, app_id);

        let updated = self
            .service()
            .update_tenant_app(
                &acme,
                &sam,
                &app_id,
                "Acme Portal v2",
                vec!["https://portal.acme.test/cb2".to_string()],
            )
            .await?;
        assert_eq!(updated.name, "Acme Portal v2");

        self.service()
            .delete_tenant_app(&acme, &sam, &app_id)
            .await?;
        self.acme_app_id = Some(app_id);
        Ok(())
    }

    /// Set Acme local Cedar access rules blocking app updates as `SuperAdmin`.
    pub async fn seed_acme_local_rules_blocking_app_updates(&mut self) {
        let acme = self.acme();
        let sa = self.super_admin_user();
        let rule = format!(
            "forbid(principal, action == Action::\"update_tenant_app\", resource == Tenant::\"{}\");",
            acme.as_str()
        );
        self.service()
            .set_tenant_local_rules(&acme, &sa, &rule)
            .await
            .expect("set acme local rules");
        self.initial_local_rules = Some(rule);
        let app_id = self
            .seed_tenant_app(&acme, &self.next_unique_id("acme-app"), "Acme Original App")
            .await;
        self.acme_app_id = Some(app_id);
    }

    /// Attempt to update an Acme tenant app as Sam.
    pub async fn sam_updates_acme_app(&self) -> Result<TenantApp, DelegatedAdminError> {
        let acme = self.acme();
        let sam = self.sam_uid();
        let app_id = self.acme_app_id.as_ref().expect("acme app seeded");
        self.service()
            .update_tenant_app(
                &acme,
                &sam,
                app_id,
                "Acme Tampered App",
                vec!["https://tampered.acme.test/cb".to_string()],
            )
            .await
    }

    /// Attempt to update a Gamma tenant app as Sam.
    pub async fn sam_updates_gamma_app(&self) -> Result<TenantApp, DelegatedAdminError> {
        let gamma = self.gamma();
        let sam = self.sam_uid();
        let app_id = self.gamma_app_id.as_ref().expect("gamma app seeded");
        self.service()
            .update_tenant_app(
                &gamma,
                &sam,
                app_id,
                "Gamma Tampered App",
                vec!["https://tampered.gamma.test/cb".to_string()],
            )
            .await
    }

    /// Attempt to edit Acme local access rules as Sam.
    pub async fn sam_edits_acme_local_rules(&self) -> Result<(), DelegatedAdminError> {
        let acme = self.acme();
        let sam = self.sam_uid();
        self.service().set_tenant_local_rules(&acme, &sam, "").await
    }

    /// Read Acme local access rules as `SuperAdmin`.
    pub async fn read_acme_local_rules(&self) -> String {
        let acme = self.acme();
        let sa = self.super_admin_user();
        self.service()
            .get_tenant_local_rules(&acme, &sa)
            .await
            .expect("read acme local rules")
    }

    /// Rename Acme to a new display name as `SuperAdmin`.
    pub async fn super_admin_renames_acme(&self, new_name: &str) -> String {
        let acme = self.acme();
        let rec = self
            .inner
            .role_service()
            .rename_tenant(&self.inner.super_admin, &acme, new_name)
            .await
            .expect("rename acme");
        rec.name
    }

    /// Delete a tenant as `SuperAdmin`.
    pub async fn super_admin_deletes_tenant(&self, tenant: &TenantId) {
        self.inner
            .role_service()
            .delete_tenant(&self.inner.super_admin, tenant)
            .await
            .expect("delete tenant");
    }

    /// Suspend a tenant as `SuperAdmin`.
    pub async fn super_admin_suspends_tenant(&self, tenant: &TenantId) {
        self.inner
            .role_service()
            .suspend_tenant(&self.inner.super_admin, tenant)
            .await
            .expect("suspend tenant");
    }

    /// Attempt to appoint Alex as Acme `TenantOwner` as Sam.
    pub async fn sam_appoints_alex_owner(&self) -> Result<(), RoleError> {
        let sam = AccountId::new(self.sam_uid().as_str());
        let alex = self.alex_account.as_ref().expect("alex account");
        self.inner.appoint_owner(&sam, &self.acme(), alex).await
    }

    /// Attempt to transfer Acme `TenantOwner` from Lee to Alex as Sam.
    pub async fn sam_transfers_owner_lee_to_alex(&self) -> Result<(), RoleError> {
        let sam = AccountId::new(self.sam_uid().as_str());
        let lee = self.lee_account.as_ref().expect("lee account");
        let alex = self.alex_account.as_ref().expect("alex account");
        self.inner
            .transfer_owner(&sam, &self.acme(), lee, alex)
            .await
    }

    /// Attempt to create a new tenant as Sam.
    pub async fn sam_creates_tenant(&self) -> Result<(), RoleError> {
        let sam = AccountId::new(self.sam_uid().as_str());
        let tid = TenantId::new(&self.next_unique_id("unauth-tenant"));
        self.inner
            .role_service()
            .create_tenant(&sam, tid.clone(), tid.as_str(), "Unauthorized")
            .await
            .map(|_| ())
    }

    /// Attempt to delete Acme as Sam.
    pub async fn sam_deletes_acme(&self) -> Result<(), RoleError> {
        let sam = AccountId::new(self.sam_uid().as_str());
        self.inner
            .role_service()
            .delete_tenant(&sam, &self.acme())
            .await
    }

    /// Attempt to suspend Acme as Sam.
    pub async fn sam_suspends_acme(&self) -> Result<(), RoleError> {
        let sam = AccountId::new(self.sam_uid().as_str());
        self.inner
            .role_service()
            .suspend_tenant(&sam, &self.acme())
            .await
    }

    /// Attempt to reactivate Acme as Sam.
    pub async fn sam_reactivates_acme(&self) -> Result<(), RoleError> {
        let sam = AccountId::new(self.sam_uid().as_str());
        self.inner
            .role_service()
            .reactivate_tenant(&sam, &self.acme())
            .await
    }

    /// Attempt a `SuperAdmin`-only platform action as Sam.
    pub async fn sam_attempts_platform_action(
        &self,
        action: PlatformAction,
    ) -> Result<(), DelegatedAdminError> {
        let sam = self.sam_uid();
        self.service().authorize_platform_action(&sam, action).await
    }

    /// Attempt to access the instance administration application as Sam.
    pub async fn sam_accesses_instance_admin_app(&self) -> Result<(), DelegatedAdminError> {
        let sam = self.sam_uid();
        let central = self.inner.request_central_admin_access(&sam).await;
        assert_eq!(central, AccessDecision::Denied);
        let app_res = self
            .service()
            .read_tenant_app(&self.acme(), &sam, &TenantAppId::new(INSTANCE_ADMIN_APP_ID))
            .await;
        assert_eq!(app_res, Err(DelegatedAdminError::NotAuthorized));
        self.service()
            .authorize_platform_action(&sam, PlatformAction::AccessInstanceAdminApp)
            .await
    }

    /// Count pending invitations in `tenant`.
    pub async fn count_invitations(&self, tenant: &TenantId) -> usize {
        let mut stream = self
            .inner
            .store
            .query(
                "SELECT COUNT(*) AS cnt FROM tenant_invitations WHERE tenant_id = ?",
                &[DataValue::Text(tenant.as_str().to_string())],
            )
            .await
            .expect("count invitations");
        match stream.next().await {
            Some(Ok(row)) => {
                let cnt: i64 = row.get_by_name("cnt").expect("cnt");
                usize::try_from(cnt).unwrap_or(0)
            }
            _ => 0,
        }
    }

    /// Count rows in a named table.
    pub async fn count_table_rows(&self, table: &str) -> usize {
        let sql = format!("SELECT COUNT(*) AS cnt FROM {table}");
        let mut stream = self.inner.store.query(&sql, &[]).await.expect("count rows");
        match stream.next().await {
            Some(Ok(row)) => {
                let cnt: i64 = row.get_by_name("cnt").expect("cnt");
                usize::try_from(cnt).unwrap_or(0)
            }
            _ => 0,
        }
    }

    /// Snapshot counts of tenants, global identity providers, and signing keys.
    pub async fn snapshot_platform_counts(&mut self) {
        self.initial_tenant_count = self.count_table_rows("tenants").await;
        self.initial_provider_count = self.count_table_rows("upstream_providers").await;
        self.initial_key_count = self.count_table_rows("jwks_keys").await;
    }

    /// Check whether `user` is the `SuperAdmin`.
    pub async fn verify_is_super_admin(&self, user: &UserId) -> bool {
        is_super_admin(self.inner.store.as_ref(), user.as_str())
            .await
            .expect("check super admin")
    }

    /// Read current status of a tenant.
    pub async fn tenant_status(&self, tenant: &TenantId) -> Option<TenantStatus> {
        load_tenant_status(self.inner.store.as_ref(), tenant)
            .await
            .expect("load tenant status")
    }

    /// Verify pending invitation stays valid and acceptable after revocation.
    pub async fn verify_pending_invitation_still_valid(&self) -> bool {
        let inv_id = self
            .pending_invitation_id
            .as_ref()
            .expect("pending invitation id");
        let state = self.inner.invitation_state(inv_id).await;
        if state != InvitationState::Pending {
            return false;
        }
        let proof = MailboxProof::new(
            self.pending_invitation_proof
                .as_ref()
                .expect("mailbox proof"),
        );
        self.inner
            .accept_invitation(inv_id, Some(&proof))
            .await
            .is_ok()
    }

    /// Verify that a `list_delegated_admins` result shows Sam with Acme and Alex with all tenants.
    pub fn verify_list_has_sam_acme_and_alex_all(
        &self,
        list_res: &Option<Result<Vec<DelegatedAdminRecord>, DelegatedAdminError>>,
    ) -> bool {
        let Some(Ok(list)) = list_res else {
            return false;
        };
        let sam_ok = list.iter().any(|r| {
            r.user_id == self.sam_uid() && r.scope == DelegatedScope::Tenants(vec![self.acme()])
        });
        let alex_ok = list
            .iter()
            .any(|r| r.user_id == self.alex_uid() && r.scope == DelegatedScope::AllTenants);
        sam_ok && alex_ok
    }

    /// Verify that a grant result rejected an unknown or deleted tenant atomically.
    pub fn verify_tenant_not_found(
        &self,
        rec: &Option<Result<DelegatedAdminRecord, DelegatedAdminError>>,
    ) -> bool {
        let _ = &self.inner;
        matches!(rec, Some(Err(DelegatedAdminError::TenantNotFound(_))))
    }

    /// Verify that a member list result includes Alex.
    pub fn verify_members_contain_alex(
        &self,
        members_res: &Option<Result<Vec<TenantMemberSummary>, DelegatedAdminError>>,
    ) -> bool {
        let Some(Ok(members)) = members_res else {
            return false;
        };
        let Some(ref alex) = self.alex_account else {
            return false;
        };
        members.iter().any(|m| &m.account_id == alex)
    }

    /// Verify that Acme no longer lists Lee as a member.
    pub async fn verify_acme_members_exclude_lee(&self) -> bool {
        let Ok(members) = self.sam_views_members(&self.acme()).await else {
            return false;
        };
        let Some(ref lee) = self.lee_account else {
            return false;
        };
        !members.iter().any(|m| &m.account_id == lee)
    }

    /// Verify that an invitation request was denied.
    pub fn verify_invitation_denied(
        &self,
        inv: &Option<Result<Invitation, DelegatedAdminError>>,
    ) -> bool {
        let _ = &self.inner;
        matches!(
            inv,
            Some(Err(
                DelegatedAdminError::TenantSuspended | DelegatedAdminError::NotAuthorized
            ))
        )
    }

    /// Verify that an unassigned Gamma request was denied.
    pub fn verify_gamma_request_denied(
        &self,
        members: &Option<Result<Vec<TenantMemberSummary>, DelegatedAdminError>>,
        inv: &Option<Result<Invitation, DelegatedAdminError>>,
        unit: &Option<Result<(), DelegatedAdminError>>,
        app: &Option<Result<TenantApp, DelegatedAdminError>>,
    ) -> bool {
        let _ = &self.inner;
        matches!(members, Some(Err(DelegatedAdminError::NotAuthorized)))
            || matches!(inv, Some(Err(DelegatedAdminError::NotAuthorized)))
            || matches!(unit, Some(Err(DelegatedAdminError::NotAuthorized)))
            || matches!(app, Some(Err(DelegatedAdminError::NotAuthorized)))
    }

    /// Verify that a role change request was denied.
    pub fn verify_role_change_denied(
        &self,
        unit: &Option<Result<(), DelegatedAdminError>>,
    ) -> bool {
        let _ = &self.inner;
        matches!(
            unit,
            Some(Err(
                DelegatedAdminError::ProtectedTarget | DelegatedAdminError::NotAuthorized
            ))
        )
    }

    /// Verify that a grant or update record result succeeded.
    pub fn verify_record_ok(
        &self,
        rec: &Option<Result<DelegatedAdminRecord, DelegatedAdminError>>,
    ) -> bool {
        let _ = &self.inner;
        matches!(rec, Some(Ok(_)))
    }

    /// Verify that a grant or update record result failed.
    pub fn verify_record_err(
        &self,
        rec: &Option<Result<DelegatedAdminRecord, DelegatedAdminError>>,
    ) -> bool {
        let _ = &self.inner;
        matches!(rec, Some(Err(_)))
    }

    /// Verify that Acme was renamed to Acme Corp.
    pub fn verify_renamed_acme_corp(&self, name: &Option<String>) -> bool {
        let _ = &self.inner;
        name.as_deref() == Some("Acme Corp")
    }

    /// Remove Lee from Acme as Sam.
    pub async fn sam_removes_lee_from_acme(&self) -> Result<(), DelegatedAdminError> {
        let acme = self.acme();
        let lee = self.lee_account.as_ref().expect("lee account");
        self.sam_removes_member(&acme, lee).await
    }

    /// Suspend Lee in Acme as Sam.
    pub async fn sam_suspends_lee_in_acme(&self) -> Result<(), DelegatedAdminError> {
        let acme = self.acme();
        let lee = self.lee_account.as_ref().expect("lee account");
        self.sam_suspends_member(&acme, lee).await
    }

    /// Demote Lee to Member in Acme as Sam.
    pub async fn sam_demotes_lee_in_acme(&self) -> Result<(), DelegatedAdminError> {
        let acme = self.acme();
        let lee = self.lee_account.as_ref().expect("lee account");
        self.sam_changes_member_role(&acme, lee, Role::OrdinaryMember)
            .await
    }

    /// Grant Alex the Admin role in Acme as Sam.
    pub async fn sam_grants_alex_acme_admin(&self) -> Result<(), DelegatedAdminError> {
        let acme = self.acme();
        let alex = self.alex_account.as_ref().expect("alex account");
        self.sam_changes_member_role(&acme, alex, Role::Administrator)
            .await
    }

    /// Grant Alex the Admin role in Gamma as Sam.
    pub async fn sam_grants_alex_gamma_admin(&self) -> Result<(), DelegatedAdminError> {
        let gamma = self.gamma();
        let alex = self.alex_account.as_ref().expect("alex account");
        self.sam_changes_member_role(&gamma, alex, Role::Administrator)
            .await
    }

    /// Remove the `SuperAdmin` from Acme as Sam.
    pub async fn sam_removes_super_admin_from_acme(&self) -> Result<(), DelegatedAdminError> {
        let acme = self.acme();
        self.sam_removes_member(&acme, &self.inner.super_admin)
            .await
    }

    /// Demote the `SuperAdmin` to Member in Acme as Sam.
    pub async fn sam_demotes_super_admin_in_acme(&self) -> Result<(), DelegatedAdminError> {
        let acme = self.acme();
        self.sam_changes_member_role(&acme, &self.inner.super_admin, Role::OrdinaryMember)
            .await
    }

    /// Remove Alex from Acme as Sam.
    pub async fn sam_removes_alex_from_acme(&self) -> Result<(), DelegatedAdminError> {
        let acme = self.acme();
        let alex = self.alex_account.as_ref().expect("alex account");
        self.sam_removes_member(&acme, alex).await
    }

    /// Demote Alex to Member in Acme as Sam.
    pub async fn sam_demotes_alex_in_acme(&self) -> Result<(), DelegatedAdminError> {
        let acme = self.acme();
        let alex = self.alex_account.as_ref().expect("alex account");
        self.sam_changes_member_role(&acme, alex, Role::OrdinaryMember)
            .await
    }

    /// Verify that the Acme tenant app was deleted.
    pub async fn verify_acme_app_deleted(&self) -> bool {
        let app_id = self.acme_app_id.as_ref().expect("acme app id");
        self.read_app_as_super_admin(&self.acme(), app_id).await
            == Err(DelegatedAdminError::AppNotFound)
    }

    /// Verify that the Acme tenant app name stayed unchanged.
    pub async fn verify_acme_app_unchanged(&self) -> bool {
        let app_id = self.acme_app_id.as_ref().expect("acme app id");
        match self.read_app_as_super_admin(&self.acme(), app_id).await {
            Ok(app) => app.name == "Acme Original App",
            Err(_) => false,
        }
    }

    /// Verify that the Gamma tenant app name stayed unchanged.
    pub async fn verify_gamma_app_unchanged(&self) -> bool {
        let app_id = self.gamma_app_id.as_ref().expect("gamma app id");
        match self.read_app_as_super_admin(&self.gamma(), app_id).await {
            Ok(app) => app.name == "Gamma App",
            Err(_) => false,
        }
    }

    /// Verify that Acme local access rules stayed unchanged.
    pub async fn verify_acme_local_rules_unchanged(&self) -> bool {
        let expected = self.initial_local_rules.as_ref().expect("initial rules");
        &self.read_acme_local_rules().await == expected
    }

    /// Verify that Sam stays an active Acme Member.
    pub async fn verify_sam_is_active_acme_member(&self) -> bool {
        let sam = self.sam_acme_account.as_ref().expect("sam acme");
        let has_role = self
            .inner
            .has_role(&self.acme(), sam, Role::OrdinaryMember)
            .await;
        let state = self.inner.account_state(&self.acme(), sam).await;
        has_role && state == AccountState::Active
    }

    /// Verify that Sam keeps active Beta Member access.
    pub async fn verify_sam_keeps_active_beta_member_access(&self) -> bool {
        let beta = self.beta();
        let sam = self.sam_beta_account.as_ref().expect("sam beta");
        let has_role = self.inner.has_role(&beta, sam, Role::OrdinaryMember).await;
        let decision = self
            .inner
            .request_access(&beta, sam, &ServiceId::new(beta.as_str()))
            .await;
        has_role && decision == AccessDecision::Allowed
    }

    /// Verify that Acme has no `TenantOwner`.
    pub async fn verify_acme_has_no_owner(&self) -> bool {
        self.inner.tenant_owner(&self.acme()).await.is_none()
    }

    /// Verify that Lee remains the sole Acme `TenantOwner`.
    pub async fn verify_lee_is_sole_acme_owner(&self) -> bool {
        self.inner.tenant_owner(&self.acme()).await == self.lee_account
    }

    /// Verify that Lee remains an active Acme `TenantOwner`.
    pub async fn verify_lee_is_active_acme_owner(&self) -> bool {
        let lee = self.lee_account.as_ref().expect("lee");
        let is_owner = self.inner.tenant_owner(&self.acme()).await == Some(lee.clone());
        let state = self.inner.account_state(&self.acme(), lee).await;
        is_owner && state == AccountState::Active
    }

    /// Verify that Alex holds the Acme Admin role.
    pub async fn verify_alex_is_acme_admin(&self) -> bool {
        let alex = self.alex_account.as_ref().expect("alex");
        self.inner
            .has_role(&self.acme(), alex, Role::Administrator)
            .await
    }

    /// Verify that Alex holds the Gamma Member role.
    pub async fn verify_alex_is_gamma_member(&self) -> bool {
        let alex = self.alex_account.as_ref().expect("alex");
        self.inner
            .has_role(&self.gamma(), alex, Role::OrdinaryMember)
            .await
    }

    /// Verify that the `SuperAdmin` holds `role` in Acme.
    pub async fn verify_super_admin_has_acme_role(&self, role: Role) -> bool {
        self.inner
            .has_role(&self.acme(), &self.inner.super_admin, role)
            .await
    }

    /// Verify that platform ownership stayed established with the `SuperAdmin`.
    pub async fn verify_ownership_unchanged(&self) -> bool {
        let snap = self.ownership_service().read_ownership().await;
        snap.state == SetupState::Closed && snap.owner == Some(self.super_admin_user())
    }

    /// Verify that the tenant count stayed unchanged.
    pub async fn verify_tenant_count_unchanged(&self) -> bool {
        self.count_table_rows("tenants").await == self.initial_tenant_count
    }

    /// Verify that the signing key count stayed unchanged.
    pub async fn verify_key_count_unchanged(&self) -> bool {
        self.count_table_rows("jwks_keys").await == self.initial_key_count
    }

    /// Verify that the global identity provider count stayed unchanged.
    pub async fn verify_provider_count_unchanged(&self) -> bool {
        self.count_table_rows("upstream_providers").await == self.initial_provider_count
    }

    /// Seed an active Gamma tenant app and store its identifier.
    pub async fn seed_gamma_tenant_app(&mut self) {
        let gamma = self.seed_gamma().await;
        let app_id = self
            .seed_tenant_app(&gamma, &self.next_unique_id("gamma-app"), "Gamma App")
            .await;
        self.gamma_app_id = Some(app_id);
    }
}

/// DSL state for Story 02 Feature 03 scenarios.
pub struct DelegatedAdminDsl {
    driver: DelegatedAdminProtocolDriver,
    last_record: Option<Result<DelegatedAdminRecord, DelegatedAdminError>>,
    last_unit: Option<Result<(), DelegatedAdminError>>,
    last_list: Option<Result<Vec<DelegatedAdminRecord>, DelegatedAdminError>>,
    last_members: Option<Result<Vec<TenantMemberSummary>, DelegatedAdminError>>,
    last_invitation: Option<Result<Invitation, DelegatedAdminError>>,
    last_app: Option<Result<TenantApp, DelegatedAdminError>>,
    last_role_result: Option<Result<(), RoleError>>,
    renamed_acme_name: Option<String>,
}

/// Async fixture for Story 02 Feature 03.
pub struct SqlDelegatedAdminFixture {
    dsl: DelegatedAdminDsl,
}

impl AsyncFixture for SqlDelegatedAdminFixture {
    type ProtocolDriver = DelegatedAdminProtocolDriver;

    async fn setup() -> Self {
        let driver = DelegatedAdminProtocolDriver::setup(next_seed()).await;
        let dsl = DelegatedAdminDsl {
            driver,
            last_record: None,
            last_unit: None,
            last_list: None,
            last_members: None,
            last_invitation: None,
            last_app: None,
            last_role_result: None,
            renamed_acme_name: None,
        };
        Self { dsl }
    }

    fn protocol_driver(&mut self) -> &mut Self::ProtocolDriver {
        &mut self.dsl.driver
    }

    fn shutdown(self) -> impl Future<Output = ()> {
        core::future::ready(())
    }
}

/// Executable specification for Feature 03 of Story 02.
pub struct DelegatedAdminSpec<'a> {
    dsl: &'a mut DelegatedAdminDsl,
}

#[allow(clippy::unused_async)]
impl DelegatedAdminDsl {
    // ------------------------------------------------------------------------
    // Given steps
    // ------------------------------------------------------------------------

    async fn given_sam_holds_active_user_account_and_acme_exists(&mut self) {
        self.driver.seed_active_sam().await;
    }

    async fn given_sam_holds_active_user_account_and_acme_beta_and_gamma_exist(&mut self) {
        self.driver.seed_active_sam().await;
        self.driver.seed_gamma().await;
    }

    async fn given_sam_holds_active_user_account_and_acme_and_beta_exist(&mut self) {
        self.driver.seed_active_sam().await;
    }

    async fn given_super_admin_grants_sam_delegated_admin_role_for_all_tenants(&mut self) {
        self.driver.seed_active_sam().await;
        self.driver
            .super_admin_grants_sam(DelegatedScope::AllTenants)
            .await
            .expect("grant all tenants");
    }

    async fn and_super_admin_then_creates_delta(&mut self) {
        self.driver.seed_delta().await;
    }

    async fn given_sam_holds_delegated_admin_scope_for_acme(&mut self) {
        self.driver.seed_active_sam().await;
        let acme = self.driver.acme();
        self.driver
            .super_admin_grants_sam(DelegatedScope::Tenants(vec![acme]))
            .await
            .expect("grant acme");
    }

    async fn given_sam_holds_delegated_admin_scope_for_acme_and_beta(&mut self) {
        self.driver.seed_active_sam().await;
        self.driver.seed_gamma().await;
        let acme = self.driver.acme();
        let beta = self.driver.beta();
        self.driver
            .super_admin_grants_sam(DelegatedScope::Tenants(vec![acme, beta]))
            .await
            .expect("grant acme and beta");
    }

    async fn given_sam_holds_delegated_admin_scope_for_acme_and_beta_with_active_session(
        &mut self,
    ) {
        self.driver.seed_active_sam().await;
        let acme = self.driver.acme();
        let beta = self.driver.beta();
        self.driver
            .super_admin_grants_sam(DelegatedScope::Tenants(vec![acme, beta]))
            .await
            .expect("grant acme and beta");
        assert!(self
            .driver
            .sam_views_members(&self.driver.beta())
            .await
            .is_ok());
    }

    async fn given_sam_holds_delegated_admin_scope_for_all_tenants_with_active_session(&mut self) {
        self.driver.seed_active_sam().await;
        self.driver
            .super_admin_grants_sam(DelegatedScope::AllTenants)
            .await
            .expect("grant all tenants");
        assert!(self
            .driver
            .sam_views_members(&self.driver.beta())
            .await
            .is_ok());
    }

    async fn given_sam_holds_delegated_admin_scope_for_acme_with_active_session(&mut self) {
        self.driver.seed_active_sam().await;
        let acme = self.driver.acme();
        self.driver
            .super_admin_grants_sam(DelegatedScope::Tenants(vec![acme]))
            .await
            .expect("grant acme");
        assert!(self
            .driver
            .sam_views_members(&self.driver.acme())
            .await
            .is_ok());
    }

    async fn and_sam_invites_alex_as_acme_member_leaving_pending_invitation(&mut self) {
        let acme = self.driver.acme();
        self.driver
            .sam_invites(&acme, "alex-pending@acme.test", Some(Role::OrdinaryMember))
            .await
            .expect("invite alex");
    }

    async fn and_alex_holds_delegated_admin_scope_for_all_tenants(&mut self) {
        self.driver
            .super_admin_grants_alex(DelegatedScope::AllTenants)
            .await
            .expect("grant alex all tenants");
    }

    async fn given_sam_holds_suspended_user_account_and_acme_exists(&mut self) {
        self.driver.seed_suspended_sam().await;
    }

    async fn given_no_user_account_exists_for_sam_and_acme_exists(&mut self) {
        self.driver.set_missing_sam();
    }

    async fn and_super_admin_suspends_sam_user_account(&self) {
        self.driver.suspend_sam_account().await;
    }

    async fn given_sam_holds_active_user_account(&mut self) {
        self.driver.seed_active_sam().await;
    }

    async fn and_super_admin_has_deleted_beta(&self) {
        let beta = self.driver.beta();
        self.driver.super_admin_deletes_tenant(&beta).await;
    }

    async fn given_sam_holds_delegated_admin_scope_for_acme_bound_to_acme_immutable_tenant_id(
        &mut self,
    ) {
        self.given_sam_holds_delegated_admin_scope_for_acme().await;
    }

    async fn given_sam_holds_delegated_admin_scope_for_acme_only(&mut self) {
        self.given_sam_holds_delegated_admin_scope_for_acme().await;
    }

    async fn given_sam_holds_active_user_account_with_no_delegated_admin_scope(&mut self) {
        self.driver.seed_active_sam().await;
    }

    async fn given_super_admin_holds_sole_super_admin_role_and_acme_exists(&self) {
        assert!(
            self.driver
                .verify_is_super_admin(&self.driver.super_admin_user())
                .await
        );
    }

    async fn given_sam_is_sole_acme_tenant_owner_and_alex_is_acme_member(&mut self) {
        self.driver.seed_sam_in_acme(Role::TenantOwner).await;
        self.driver.seed_alex_in_acme(Role::OrdinaryMember).await;
    }

    async fn given_sam_is_sole_acme_tenant_owner_and_alex_holds_delegated_admin_scope_for_acme(
        &mut self,
    ) {
        self.driver.seed_sam_in_acme(Role::TenantOwner).await;
        let acme = self.driver.acme();
        self.driver
            .super_admin_grants_alex(DelegatedScope::Tenants(vec![acme]))
            .await
            .expect("grant alex acme");
    }

    async fn given_sam_is_acme_admin_and_alex_is_acme_member(&mut self) {
        self.driver.seed_sam_in_acme(Role::Administrator).await;
        self.driver.seed_alex_in_acme(Role::OrdinaryMember).await;
    }

    async fn given_sam_is_acme_member_and_alex_is_acme_member(&mut self) {
        self.driver.seed_sam_in_acme(Role::OrdinaryMember).await;
        self.driver.seed_alex_in_acme(Role::OrdinaryMember).await;
    }

    async fn given_sam_holds_delegated_admin_scope_for_acme_and_alex_is_acme_member(&mut self) {
        self.given_sam_holds_delegated_admin_scope_for_acme().await;
        self.driver.seed_alex_in_acme(Role::OrdinaryMember).await;
    }

    async fn given_sam_and_alex_hold_delegated_admin_scope_for_acme(&mut self) {
        self.given_sam_holds_delegated_admin_scope_for_acme().await;
        let acme = self.driver.acme();
        self.driver
            .super_admin_grants_alex(DelegatedScope::Tenants(vec![acme]))
            .await
            .expect("grant alex acme");
    }

    async fn given_sam_holds_delegated_admin_scope_for_all_tenants(&mut self) {
        self.driver.seed_active_sam().await;
        self.driver
            .super_admin_grants_sam(DelegatedScope::AllTenants)
            .await
            .expect("grant sam all tenants");
        self.driver.snapshot_platform_counts().await;
    }

    async fn given_sam_is_sole_acme_tenant_owner(&mut self) {
        self.driver.seed_sam_in_acme(Role::TenantOwner).await;
    }

    async fn and_alex_holds_delegated_admin_scope_for_acme(&mut self) {
        let acme = self.driver.acme();
        self.driver
            .super_admin_grants_alex(DelegatedScope::Tenants(vec![acme]))
            .await
            .expect("grant alex acme");
    }

    async fn and_alex_holds_delegated_admin_scope_for_beta(&mut self) {
        let beta = self.driver.beta();
        self.driver
            .super_admin_grants_alex(DelegatedScope::Tenants(vec![beta]))
            .await
            .expect("grant alex beta");
    }

    async fn given_sam_holds_delegated_admin_scope_for_acme_and_lee_is_acme_admin(&mut self) {
        self.given_sam_holds_delegated_admin_scope_for_acme().await;
        self.driver.seed_lee_in_acme(Role::Administrator).await;
    }

    async fn and_acme_local_access_rules_block_app_updates(&mut self) {
        self.driver
            .seed_acme_local_rules_blocking_app_updates()
            .await;
    }

    async fn and_super_admin_has_suspended_acme(&self) {
        let acme = self.driver.acme();
        self.driver.super_admin_suspends_tenant(&acme).await;
    }

    async fn given_sam_is_acme_member_and_holds_delegated_admin_scope_for_acme(&mut self) {
        self.driver.seed_sam_in_acme(Role::OrdinaryMember).await;
        let acme = self.driver.acme();
        self.driver
            .super_admin_grants_sam(DelegatedScope::Tenants(vec![acme]))
            .await
            .expect("grant sam acme");
    }

    async fn and_sam_is_active_beta_member(&mut self) {
        self.driver.seed_sam_in_beta(Role::OrdinaryMember).await;
    }

    async fn and_alex_is_gamma_member(&mut self) {
        self.driver.seed_alex_in_gamma(Role::OrdinaryMember).await;
    }

    async fn and_gamma_has_active_tenant_app(&mut self) {
        self.driver.seed_gamma_tenant_app().await;
    }

    async fn and_acme_has_no_tenant_owner_and_alex_is_acme_member(&mut self) {
        self.driver.seed_alex_in_acme(Role::OrdinaryMember).await;
        assert!(self.driver.verify_acme_has_no_owner().await);
    }

    async fn and_lee_is_sole_acme_tenant_owner_and_alex_is_acme_member(&mut self) {
        self.driver.seed_lee_in_acme(Role::TenantOwner).await;
        self.driver.seed_alex_in_acme(Role::OrdinaryMember).await;
    }

    async fn and_lee_is_sole_acme_tenant_owner(&mut self) {
        self.driver.seed_lee_in_acme(Role::TenantOwner).await;
    }

    async fn and_super_admin_holds_active_acme_membership(&self) {
        self.driver
            .seed_super_admin_in_acme(Role::OrdinaryMember)
            .await;
    }

    async fn and_super_admin_holds_acme_admin_role(&self) {
        self.driver
            .seed_super_admin_in_acme(Role::Administrator)
            .await;
    }

    async fn and_alex_is_acme_admin(&mut self) {
        self.driver.seed_alex_in_acme(Role::Administrator).await;
    }

    // ------------------------------------------------------------------------
    // When steps
    // ------------------------------------------------------------------------

    async fn when_super_admin_grants_sam_delegated_admin_role_for_acme(&mut self) {
        let acme = self.driver.acme();
        self.last_record = Some(
            self.driver
                .super_admin_grants_sam(DelegatedScope::Tenants(vec![acme]))
                .await,
        );
    }

    async fn when_super_admin_grants_sam_delegated_admin_role_for_acme_and_beta(&mut self) {
        let acme = self.driver.acme();
        let beta = self.driver.beta();
        self.last_record = Some(
            self.driver
                .super_admin_grants_sam(DelegatedScope::Tenants(vec![acme, beta]))
                .await,
        );
    }

    async fn when_super_admin_grants_sam_delegated_admin_role_for_all_tenants(&mut self) {
        self.last_record = Some(
            self.driver
                .super_admin_grants_sam(DelegatedScope::AllTenants)
                .await,
        );
    }

    async fn when_sam_invites_alex_as_delta_member(&mut self) {
        let delta = self.driver.delta();
        self.last_invitation = Some(
            self.driver
                .sam_invites(&delta, "alex@delta.test", Some(Role::OrdinaryMember))
                .await,
        );
    }

    async fn when_super_admin_updates_sam_delegated_admin_scope_to_acme_and_beta(&mut self) {
        let acme = self.driver.acme();
        let beta = self.driver.beta();
        self.last_record = Some(
            self.driver
                .super_admin_updates_sam(DelegatedScope::Tenants(vec![acme, beta]))
                .await,
        );
    }

    async fn when_super_admin_updates_sam_delegated_admin_scope_to_acme(&mut self) {
        let acme = self.driver.acme();
        self.last_record = Some(
            self.driver
                .super_admin_updates_sam(DelegatedScope::Tenants(vec![acme]))
                .await,
        );
    }

    async fn when_super_admin_revokes_sam_delegated_admin_role(&mut self) {
        self.last_unit = Some(self.driver.super_admin_revokes_sam().await);
    }

    async fn when_super_admin_lists_all_delegated_admin_assignments(&mut self) {
        self.last_list = Some(self.driver.super_admin_lists_delegated_admins().await);
    }

    async fn when_super_admin_tries_to_grant_sam_delegated_admin_role_for_acme(&mut self) {
        let acme = self.driver.acme();
        self.last_record = Some(
            self.driver
                .super_admin_grants_sam(DelegatedScope::Tenants(vec![acme]))
                .await,
        );
    }

    async fn when_sam_tries_to_invite_alex_as_acme_member(&mut self) {
        let acme = self.driver.acme();
        self.last_invitation = Some(
            self.driver
                .sam_invites(&acme, "alex@acme.test", Some(Role::OrdinaryMember))
                .await,
        );
    }

    async fn when_super_admin_tries_to_grant_sam_delegated_admin_role_with_empty_tenant_list(
        &mut self,
    ) {
        self.last_record = Some(
            self.driver
                .super_admin_grants_sam(DelegatedScope::Tenants(vec![]))
                .await,
        );
    }

    async fn when_super_admin_tries_to_grant_sam_delegated_admin_role_for_acme_and_acme(&mut self) {
        let acme = self.driver.acme();
        self.last_record = Some(
            self.driver
                .super_admin_grants_sam(DelegatedScope::Tenants(vec![acme.clone(), acme]))
                .await,
        );
    }

    async fn when_super_admin_tries_to_grant_sam_delegated_admin_role_for_acme_and_unknown_tenant(
        &mut self,
    ) {
        let acme = self.driver.acme();
        self.last_record = Some(
            self.driver
                .super_admin_grants_sam(DelegatedScope::Tenants(vec![
                    acme,
                    TenantId::new("unknown-tenant-id"),
                ]))
                .await,
        );
    }

    async fn when_super_admin_tries_to_grant_sam_delegated_admin_role_for_acme_and_beta(&mut self) {
        let acme = self.driver.acme();
        let beta = self.driver.beta();
        self.last_record = Some(
            self.driver
                .super_admin_grants_sam(DelegatedScope::Tenants(vec![acme, beta]))
                .await,
        );
    }

    async fn when_super_admin_renames_acme_to_acme_corp(&mut self) {
        self.renamed_acme_name = Some(self.driver.super_admin_renames_acme("Acme Corp").await);
    }

    async fn when_super_admin_deletes_acme(&self) {
        let acme = self.driver.acme();
        self.driver.super_admin_deletes_tenant(&acme).await;
    }

    async fn when_super_admin_tries_to_grant_sam_delegated_admin_role_for_beta(&mut self) {
        let beta = self.driver.beta();
        self.last_record = Some(
            self.driver
                .super_admin_grants_sam(DelegatedScope::Tenants(vec![beta]))
                .await,
        );
    }

    async fn when_super_admin_tries_to_update_sam_delegated_admin_scope_to_acme(&mut self) {
        let acme = self.driver.acme();
        self.last_record = Some(
            self.driver
                .super_admin_updates_sam(DelegatedScope::Tenants(vec![acme]))
                .await,
        );
    }

    async fn when_super_admin_tries_to_revoke_sam_delegated_admin_role(&mut self) {
        self.last_unit = Some(self.driver.super_admin_revokes_sam().await);
    }

    async fn when_super_admin_tries_to_grant_delegated_admin_role_to_super_admin_for_acme(
        &mut self,
    ) {
        self.last_record = Some(self.driver.super_admin_grants_self_acme().await);
    }

    async fn when_sam_tries_to_grant_alex_delegated_admin_role_for_acme(&mut self) {
        self.last_record = Some(self.driver.sam_grants_alex_acme().await);
    }

    async fn when_sam_tries_to_update_alex_delegated_admin_scope_to_acme_and_beta(&mut self) {
        self.last_record = Some(self.driver.sam_updates_alex_acme_and_beta().await);
    }

    async fn when_sam_tries_to_revoke_alex_delegated_admin_role(&mut self) {
        self.last_unit = Some(self.driver.sam_revokes_alex().await);
    }

    async fn when_sam_tries_to_update_sam_delegated_admin_scope_to_acme_and_beta(&mut self) {
        self.last_record = Some(self.driver.sam_updates_own_scope_acme_and_beta().await);
    }

    async fn when_sam_tries_to_claim_super_admin_role(&mut self) {
        self.last_unit = Some(
            self.driver
                .sam_attempts_platform_action(PlatformAction::ClaimSuperAdmin)
                .await,
        );
    }

    async fn when_sam_tries_to_list_all_delegated_admin_assignments(&mut self) {
        self.last_list = Some(self.driver.sam_lists_delegated_admins().await);
    }

    async fn when_sam_requests_acme_member_list(&mut self) {
        let acme = self.driver.acme();
        self.last_members = Some(self.driver.sam_views_members(&acme).await);
    }

    async fn when_sam_invites_alex_as_acme_admin(&mut self) {
        let acme = self.driver.acme();
        self.last_invitation = Some(
            self.driver
                .sam_invites(&acme, "alex-admin@acme.test", Some(Role::Administrator))
                .await,
        );
    }

    async fn when_sam_removes_lee_from_acme(&mut self) {
        self.last_unit = Some(self.driver.sam_removes_lee_from_acme().await);
    }

    async fn when_sam_grants_alex_acme_admin_role(&mut self) {
        self.last_unit = Some(self.driver.sam_grants_alex_acme_admin().await);
    }

    async fn when_sam_creates_reads_updates_and_deletes_acme_tenant_app(&mut self) {
        self.last_unit = Some(self.driver.sam_runs_acme_app_lifecycle().await);
    }

    async fn when_sam_tries_to_update_acme_app(&mut self) {
        self.last_app = Some(self.driver.sam_updates_acme_app().await);
    }

    async fn when_sam_tries_to_edit_acme_local_access_rules(&mut self) {
        self.last_unit = Some(self.driver.sam_edits_acme_local_rules().await);
    }

    async fn when_sam_tries_to_invite_alex_as_beta_member(&mut self) {
        let beta = self.driver.beta();
        self.last_invitation = Some(
            self.driver
                .sam_invites(&beta, "alex@beta.test", Some(Role::OrdinaryMember))
                .await,
        );
    }

    async fn when_sam_tries_to_view_gamma_members(&mut self) {
        let gamma = self.driver.gamma();
        self.last_members = Some(self.driver.sam_views_members(&gamma).await);
    }

    async fn when_sam_tries_to_invite_alex_as_gamma_member(&mut self) {
        let gamma = self.driver.gamma();
        self.last_invitation = Some(
            self.driver
                .sam_invites(&gamma, "alex@gamma.test", Some(Role::OrdinaryMember))
                .await,
        );
    }

    async fn when_sam_tries_to_grant_alex_gamma_admin_role(&mut self) {
        self.last_unit = Some(self.driver.sam_grants_alex_gamma_admin().await);
    }

    async fn when_sam_tries_to_update_gamma_tenant_app(&mut self) {
        self.last_app = Some(self.driver.sam_updates_gamma_app().await);
    }

    async fn when_sam_tries_to_appoint_alex_as_acme_tenant_owner(&mut self) {
        self.last_role_result = Some(self.driver.sam_appoints_alex_owner().await);
    }

    async fn when_sam_tries_to_transfer_acme_tenant_owner_role_from_lee_to_alex(&mut self) {
        self.last_role_result = Some(self.driver.sam_transfers_owner_lee_to_alex().await);
    }

    async fn when_sam_tries_to_invite_alex_as_acme_tenant_owner(&mut self) {
        let acme = self.driver.acme();
        self.last_invitation = Some(
            self.driver
                .sam_invites(&acme, "alex-owner@acme.test", Some(Role::TenantOwner))
                .await,
        );
    }

    async fn when_sam_tries_to_remove_lee_from_acme(&mut self) {
        self.last_unit = Some(self.driver.sam_removes_lee_from_acme().await);
    }

    async fn when_sam_tries_to_suspend_lee_in_acme(&mut self) {
        self.last_unit = Some(self.driver.sam_suspends_lee_in_acme().await);
    }

    async fn when_sam_tries_to_demote_lee_to_acme_member(&mut self) {
        self.last_unit = Some(self.driver.sam_demotes_lee_in_acme().await);
    }

    async fn when_sam_tries_to_grant_sam_acme_tenant_owner_role(&mut self) {
        let acme = self.driver.acme();
        let sam_account = AccountId::new(self.driver.sam_uid().as_str());
        self.last_unit = Some(
            self.driver
                .sam_changes_member_role(&acme, &sam_account, Role::TenantOwner)
                .await,
        );
    }

    async fn when_sam_tries_to_remove_super_admin_from_acme(&mut self) {
        self.last_unit = Some(self.driver.sam_removes_super_admin_from_acme().await);
    }

    async fn when_sam_tries_to_demote_super_admin_to_acme_member(&mut self) {
        self.last_unit = Some(self.driver.sam_demotes_super_admin_in_acme().await);
    }

    async fn when_sam_tries_to_remove_alex_from_acme(&mut self) {
        self.last_unit = Some(self.driver.sam_removes_alex_from_acme().await);
    }

    async fn when_sam_tries_to_demote_alex_to_acme_member(&mut self) {
        self.last_unit = Some(self.driver.sam_demotes_alex_in_acme().await);
    }

    async fn when_sam_tries_to_access_instance_administration_app(&mut self) {
        self.last_unit = Some(self.driver.sam_accesses_instance_admin_app().await);
    }

    async fn when_sam_tries_to_change_platform_setup(&mut self) {
        self.last_unit = Some(
            self.driver
                .sam_attempts_platform_action(PlatformAction::ChangePlatformSetup)
                .await,
        );
    }

    async fn when_sam_tries_to_rotate_signing_keys(&mut self) {
        self.last_unit = Some(
            self.driver
                .sam_attempts_platform_action(PlatformAction::ManageSigningKeys)
                .await,
        );
    }

    async fn when_sam_tries_to_read_secret_from_secrets_vault(&mut self) {
        self.last_unit = Some(
            self.driver
                .sam_attempts_platform_action(PlatformAction::AccessSecretsVault)
                .await,
        );
    }

    async fn when_sam_tries_to_update_global_identity_provider(&mut self) {
        self.last_unit = Some(
            self.driver
                .sam_attempts_platform_action(PlatformAction::ManageGlobalProviders)
                .await,
        );
    }

    async fn when_sam_tries_to_create_new_tenant(&mut self) {
        self.last_role_result = Some(self.driver.sam_creates_tenant().await);
    }

    async fn when_sam_tries_to_delete_acme(&mut self) {
        self.last_role_result = Some(self.driver.sam_deletes_acme().await);
    }

    async fn when_sam_tries_to_suspend_acme(&mut self) {
        self.last_role_result = Some(self.driver.sam_suspends_acme().await);
    }

    async fn when_sam_tries_to_reactivate_acme(&mut self) {
        self.last_role_result = Some(self.driver.sam_reactivates_acme().await);
    }

    // ------------------------------------------------------------------------
    // Then / And steps
    // ------------------------------------------------------------------------

    async fn then_sam_holds_delegated_admin_scope_for_acme(&self) {
        assert!(self.driver.verify_record_ok(&self.last_record));
        assert!(
            self.driver
                .has_scope_for(&self.driver.sam_uid(), &self.driver.acme())
                .await
        );
    }

    async fn and_sam_holds_no_delegated_admin_scope_for_beta(&self) {
        assert!(
            !self
                .driver
                .has_scope_for(&self.driver.sam_uid(), &self.driver.beta())
                .await
        );
    }

    async fn then_sam_holds_delegated_admin_scope_for_acme_and_beta(&self) {
        assert!(self.driver.verify_record_ok(&self.last_record));
        let sam = self.driver.sam_uid();
        assert!(self.driver.has_scope_for(&sam, &self.driver.acme()).await);
        assert!(self.driver.has_scope_for(&sam, &self.driver.beta()).await);
    }

    async fn and_sam_holds_no_delegated_admin_scope_for_gamma(&self) {
        assert!(
            !self
                .driver
                .has_scope_for(&self.driver.sam_uid(), &self.driver.gamma())
                .await
        );
    }

    async fn and_sam_holds_delegated_admin_scope_for_all_tenants(&self) {
        let rec = self
            .driver
            .get_assignment(&self.driver.sam_uid())
            .await
            .expect("sam assignment");
        assert_eq!(rec.scope, DelegatedScope::AllTenants);
    }

    async fn then_delta_sends_alex_member_invitation(&self) {
        let inv = self
            .last_invitation
            .as_ref()
            .expect("invitation result")
            .as_ref()
            .expect("delta invitation ok");
        assert_eq!(inv.tenant, self.driver.delta());
        assert_eq!(inv.role, Role::OrdinaryMember);
    }

    async fn then_sam_holds_delegated_admin_scope_for_acme_only(&self) {
        assert!(self.driver.verify_record_ok(&self.last_record));
        let sam = self.driver.sam_uid();
        assert!(self.driver.has_scope_for(&sam, &self.driver.acme()).await);
        assert!(!self.driver.has_scope_for(&sam, &self.driver.beta()).await);
    }

    async fn and_beta_immediately_denies_sam_delegated_admin_actions_in_active_session(&self) {
        let beta = self.driver.beta();
        assert_eq!(
            self.driver.sam_views_members(&beta).await,
            Err(DelegatedAdminError::NotAuthorized)
        );
    }

    async fn then_sam_holds_no_delegated_admin_scope_for_acme(&self) {
        assert_eq!(self.last_unit, Some(Ok(())));
        assert!(
            !self
                .driver
                .has_scope_for(&self.driver.sam_uid(), &self.driver.acme())
                .await
        );
    }

    async fn and_acme_immediately_denies_sam_delegated_admin_actions_in_active_session(&self) {
        let acme = self.driver.acme();
        assert_eq!(
            self.driver.sam_views_members(&acme).await,
            Err(DelegatedAdminError::NotAuthorized)
        );
    }

    async fn then_sam_holds_no_delegated_admin_scope_for_acme_and_beta(&self) {
        assert_eq!(self.last_unit, Some(Ok(())));
        let sam = self.driver.sam_uid();
        assert!(!self.driver.has_scope_for(&sam, &self.driver.acme()).await);
        assert!(!self.driver.has_scope_for(&sam, &self.driver.beta()).await);
    }

    async fn and_acme_and_beta_immediately_deny_sam_delegated_admin_actions_in_active_session(
        &self,
    ) {
        assert_eq!(
            self.driver.sam_views_members(&self.driver.acme()).await,
            Err(DelegatedAdminError::NotAuthorized)
        );
        assert_eq!(
            self.driver.sam_views_members(&self.driver.beta()).await,
            Err(DelegatedAdminError::NotAuthorized)
        );
    }

    async fn then_sam_holds_no_delegated_admin_scope(&self) {
        assert_eq!(self.last_unit, Some(Ok(())));
        assert!(self
            .driver
            .get_assignment(&self.driver.sam_uid())
            .await
            .is_none());
    }

    async fn then_alex_pending_acme_invitation_stays_valid_until_cancelled_or_expired(&self) {
        assert_eq!(self.last_unit, Some(Ok(())));
        assert!(self.driver.verify_pending_invitation_still_valid().await);
    }

    async fn then_service_shows_sam_with_acme_scope_and_alex_with_all_tenants_scope(&self) {
        assert!(self
            .driver
            .verify_list_has_sam_acme_and_alex_all(&self.last_list));
    }

    async fn then_service_rejects_delegated_admin_grant(&self) {
        assert!(self.driver.verify_record_err(&self.last_record));
    }

    async fn and_sam_holds_no_delegated_admin_scope(&self) {
        assert!(self
            .driver
            .get_assignment(&self.driver.sam_uid())
            .await
            .is_none());
    }

    async fn and_no_delegated_admin_assignment_exists_for_sam(&self) {
        assert!(self
            .driver
            .get_assignment(&self.driver.sam_uid())
            .await
            .is_none());
    }

    async fn then_acme_denies_sam_request(&self) {
        assert_eq!(
            self.last_invitation,
            Some(Err(DelegatedAdminError::AccountInactive))
        );
    }

    async fn and_acme_sends_no_invitation(&self) {
        assert_eq!(self.driver.count_invitations(&self.driver.acme()).await, 0);
    }

    async fn then_service_rejects_delegated_admin_grant_atomically(&self) {
        assert!(self.driver.verify_tenant_not_found(&self.last_record));
    }

    async fn and_sam_holds_no_delegated_admin_scope_for_acme(&self) {
        assert!(
            !self
                .driver
                .has_scope_for(&self.driver.sam_uid(), &self.driver.acme())
                .await
        );
    }

    async fn then_sam_still_holds_delegated_admin_scope_for_acme_corp(&self) {
        assert!(self
            .driver
            .verify_renamed_acme_corp(&self.renamed_acme_name));
        assert!(
            self.driver
                .has_scope_for(&self.driver.sam_uid(), &self.driver.acme())
                .await
        );
        assert!(self
            .driver
            .sam_views_members(&self.driver.acme())
            .await
            .is_ok());
    }

    async fn then_service_automatically_revokes_sam_delegated_admin_assignment(&self) {
        assert!(self
            .driver
            .get_assignment(&self.driver.sam_uid())
            .await
            .is_none());
    }

    async fn then_service_rejects_duplicate_delegated_admin_grant(&self) {
        assert_eq!(
            self.last_record,
            Some(Err(DelegatedAdminError::AlreadyDelegated))
        );
    }

    async fn and_sam_still_holds_delegated_admin_scope_for_acme_only(&self) {
        let sam = self.driver.sam_uid();
        assert!(self.driver.has_scope_for(&sam, &self.driver.acme()).await);
        assert!(!self.driver.has_scope_for(&sam, &self.driver.beta()).await);
    }

    async fn then_service_rejects_scope_update(&self) {
        assert_eq!(
            self.last_record,
            Some(Err(DelegatedAdminError::NotDelegated))
        );
    }

    async fn and_sam_still_holds_no_delegated_admin_scope(&self) {
        assert!(self
            .driver
            .get_assignment(&self.driver.sam_uid())
            .await
            .is_none());
    }

    async fn then_service_rejects_revocation(&self) {
        assert_eq!(self.last_unit, Some(Err(DelegatedAdminError::NotDelegated)));
    }

    async fn then_service_rejects_self_assignment(&self) {
        assert_eq!(
            self.last_record,
            Some(Err(DelegatedAdminError::SuperAdminSelfAssignment))
        );
    }

    async fn and_super_admin_holds_no_delegated_admin_assignment(&self) {
        assert!(self
            .driver
            .get_assignment(&self.driver.super_admin_user())
            .await
            .is_none());
    }

    async fn then_service_denies_delegated_admin_grant(&self) {
        assert_eq!(
            self.last_record,
            Some(Err(DelegatedAdminError::NotAuthorized))
        );
    }

    async fn and_alex_holds_no_delegated_admin_scope(&self) {
        assert!(self
            .driver
            .get_assignment(&self.driver.alex_uid())
            .await
            .is_none());
    }

    async fn then_service_denies_scope_update(&self) {
        assert_eq!(
            self.last_record,
            Some(Err(DelegatedAdminError::NotAuthorized))
        );
    }

    async fn and_alex_still_holds_delegated_admin_scope_for_acme_only(&self) {
        let alex = self.driver.alex_uid();
        assert!(self.driver.has_scope_for(&alex, &self.driver.acme()).await);
        assert!(!self.driver.has_scope_for(&alex, &self.driver.beta()).await);
    }

    async fn then_service_denies_delegated_admin_revocation(&self) {
        assert_eq!(
            self.last_unit,
            Some(Err(DelegatedAdminError::NotAuthorized))
        );
    }

    async fn and_alex_still_holds_delegated_admin_scope_for_acme(&self) {
        assert!(
            self.driver
                .has_scope_for(&self.driver.alex_uid(), &self.driver.acme())
                .await
        );
    }

    async fn then_service_denies_role_escalation(&self) {
        assert_eq!(
            self.last_unit,
            Some(Err(DelegatedAdminError::NotAuthorized))
        );
    }

    async fn and_sam_still_holds_no_super_admin_authority(&self) {
        assert!(
            !self
                .driver
                .verify_is_super_admin(&self.driver.sam_uid())
                .await
        );
    }

    async fn then_service_denies_listing_request(&self) {
        assert_eq!(
            self.last_list,
            Some(Err(DelegatedAdminError::NotAuthorized))
        );
    }

    async fn then_acme_shows_alex_in_member_list(&self) {
        assert!(self.driver.verify_members_contain_alex(&self.last_members));
    }

    async fn then_acme_sends_alex_admin_invitation(&self) {
        let inv = self
            .last_invitation
            .as_ref()
            .expect("invitation")
            .as_ref()
            .expect("invitation ok");
        assert_eq!(inv.tenant, self.driver.acme());
        assert_eq!(inv.role, Role::Administrator);
    }

    async fn then_acme_removes_lee_from_acme(&self) {
        assert_eq!(self.last_unit, Some(Ok(())));
        assert!(self.driver.verify_acme_members_exclude_lee().await);
    }

    async fn then_acme_records_alex_as_acme_admin(&self) {
        assert_eq!(self.last_unit, Some(Ok(())));
        assert!(self.driver.verify_alex_is_acme_admin().await);
    }

    async fn then_acme_completes_tenant_app_lifecycle_actions(&self) {
        assert_eq!(self.last_unit, Some(Ok(())));
        assert!(self.driver.verify_acme_app_deleted().await);
    }

    async fn then_acme_denies_app_update_under_its_local_rule(&self) {
        assert_eq!(self.last_app, Some(Err(DelegatedAdminError::NotAuthorized)));
    }

    async fn and_acme_app_stays_unchanged(&self) {
        assert!(self.driver.verify_acme_app_unchanged().await);
    }

    async fn then_acme_denies_access_rule_change(&self) {
        assert_eq!(
            self.last_unit,
            Some(Err(DelegatedAdminError::NotAuthorized))
        );
    }

    async fn and_acme_local_access_rules_stay_unchanged(&self) {
        assert!(self.driver.verify_acme_local_rules_unchanged().await);
    }

    async fn then_acme_denies_invitation_request(&self) {
        assert!(self.driver.verify_invitation_denied(&self.last_invitation));
    }

    async fn then_sam_stays_active_acme_member(&self) {
        assert_eq!(self.last_unit, Some(Ok(())));
        assert!(self.driver.verify_sam_is_active_acme_member().await);
    }

    async fn and_acme_denies_sam_delegated_admin_actions(&self) {
        assert_eq!(
            self.driver.sam_views_members(&self.driver.acme()).await,
            Err(DelegatedAdminError::NotAuthorized)
        );
    }

    async fn then_beta_denies_sam_delegated_admin_action(&self) {
        assert_eq!(
            self.last_invitation,
            Some(Err(DelegatedAdminError::NotAuthorized))
        );
    }

    async fn and_sam_keeps_active_beta_member_access(&self) {
        assert!(
            self.driver
                .verify_sam_keeps_active_beta_member_access()
                .await
        );
    }

    async fn then_gamma_denies_sam_request(&self) {
        assert!(self.driver.verify_gamma_request_denied(
            &self.last_members,
            &self.last_invitation,
            &self.last_unit,
            &self.last_app
        ));
    }

    async fn and_gamma_sends_no_invitation(&self) {
        assert_eq!(self.driver.count_invitations(&self.driver.gamma()).await, 0);
    }

    async fn and_alex_remains_gamma_member(&self) {
        assert!(self.driver.verify_alex_is_gamma_member().await);
    }

    async fn and_gamma_tenant_app_stays_unchanged(&self) {
        assert!(self.driver.verify_gamma_app_unchanged().await);
    }

    async fn then_acme_denies_tenant_owner_appointment(&self) {
        assert_eq!(self.last_role_result, Some(Err(RoleError::NotAuthorized)));
    }

    async fn and_acme_still_has_no_tenant_owner(&self) {
        assert!(self.driver.verify_acme_has_no_owner().await);
    }

    async fn then_acme_denies_tenant_owner_transfer(&self) {
        assert_eq!(self.last_role_result, Some(Err(RoleError::NotAuthorized)));
    }

    async fn and_lee_remains_sole_acme_tenant_owner(&self) {
        assert!(self.driver.verify_lee_is_sole_acme_owner().await);
    }

    async fn then_acme_denies_removal_request(&self) {
        assert_eq!(
            self.last_unit,
            Some(Err(DelegatedAdminError::ProtectedTarget))
        );
    }

    async fn then_acme_denies_suspension_request(&self) {
        assert_eq!(
            self.last_unit,
            Some(Err(DelegatedAdminError::ProtectedTarget))
        );
    }

    async fn and_lee_remains_active_acme_tenant_owner(&self) {
        assert!(self.driver.verify_lee_is_active_acme_owner().await);
    }

    async fn then_acme_denies_role_change(&self) {
        assert!(self.driver.verify_role_change_denied(&self.last_unit));
    }

    async fn and_super_admin_keeps_acme_membership(&self) {
        assert!(
            self.driver
                .verify_super_admin_has_acme_role(Role::OrdinaryMember)
                .await
        );
    }

    async fn and_super_admin_keeps_acme_admin_role(&self) {
        assert!(
            self.driver
                .verify_super_admin_has_acme_role(Role::Administrator)
                .await
        );
    }

    async fn and_alex_remains_acme_admin(&self) {
        assert!(self.driver.verify_alex_is_acme_admin().await);
    }

    async fn then_service_denies_access_to_instance_administration_app(&self) {
        assert_eq!(
            self.last_unit,
            Some(Err(DelegatedAdminError::NotAuthorized))
        );
    }

    async fn then_service_denies_platform_setup_change(&self) {
        assert_eq!(
            self.last_unit,
            Some(Err(DelegatedAdminError::NotAuthorized))
        );
    }

    async fn and_platform_setup_stays_unchanged(&self) {
        assert!(self.driver.verify_ownership_unchanged().await);
    }

    async fn then_service_denies_signing_key_change(&self) {
        assert_eq!(
            self.last_unit,
            Some(Err(DelegatedAdminError::NotAuthorized))
        );
    }

    async fn and_signing_keys_stay_unchanged(&self) {
        assert!(self.driver.verify_key_count_unchanged().await);
    }

    async fn then_service_denies_secrets_vault_access(&self) {
        assert_eq!(
            self.last_unit,
            Some(Err(DelegatedAdminError::NotAuthorized))
        );
    }

    async fn then_service_denies_global_provider_change(&self) {
        assert_eq!(
            self.last_unit,
            Some(Err(DelegatedAdminError::NotAuthorized))
        );
    }

    async fn and_global_identity_providers_stay_unchanged(&self) {
        assert!(self.driver.verify_provider_count_unchanged().await);
    }

    async fn then_service_denies_tenant_creation(&self) {
        assert_eq!(self.last_role_result, Some(Err(RoleError::NotAuthorized)));
    }

    async fn and_no_new_tenant_exists(&self) {
        assert!(self.driver.verify_tenant_count_unchanged().await);
    }

    async fn then_service_denies_tenant_deletion(&self) {
        assert_eq!(self.last_role_result, Some(Err(RoleError::NotAuthorized)));
    }

    async fn and_acme_stays_active(&self) {
        assert_eq!(
            self.driver.tenant_status(&self.driver.acme()).await,
            Some(TenantStatus::Active)
        );
    }

    async fn then_service_denies_tenant_suspension(&self) {
        assert_eq!(self.last_role_result, Some(Err(RoleError::NotAuthorized)));
    }

    async fn then_service_denies_tenant_reactivation(&self) {
        assert_eq!(self.last_role_result, Some(Err(RoleError::NotAuthorized)));
    }

    async fn and_acme_stays_suspended(&self) {
        assert_eq!(
            self.driver.tenant_status(&self.driver.acme()).await,
            Some(TenantStatus::Suspended)
        );
    }
}

#[specification(tests = delegated_admin_cases, async_fixture)]
impl<'a> DelegatedAdminSpec<'a> {
    pub(crate) fn new(fixture: &'a mut SqlDelegatedAdminFixture) -> Self {
        Self {
            dsl: &mut fixture.dsl,
        }
    }

    // ------------------------------------------------------------------------
    // Rule 1: Only the SuperAdmin grants, updates, lists, or revokes a DelegatedAdmin assignment
    // ------------------------------------------------------------------------

    /// Scenario 1: The `SuperAdmin` grants a `DelegatedAdmin` scope for one tenant.
    #[scenario]
    #[valtron::test]
    pub async fn super_admin_grants_delegated_admin_scope_for_one_tenant(&mut self) {
        self.dsl
            .given_sam_holds_active_user_account_and_acme_exists()
            .await;
        self.dsl
            .when_super_admin_grants_sam_delegated_admin_role_for_acme()
            .await;
        self.dsl
            .then_sam_holds_delegated_admin_scope_for_acme()
            .await;
        self.dsl
            .and_sam_holds_no_delegated_admin_scope_for_beta()
            .await;
    }

    /// Scenario 2: The `SuperAdmin` grants a `DelegatedAdmin` scope for several tenants.
    #[scenario]
    #[valtron::test]
    pub async fn super_admin_grants_delegated_admin_scope_for_several_tenants(&mut self) {
        self.dsl
            .given_sam_holds_active_user_account_and_acme_beta_and_gamma_exist()
            .await;
        self.dsl
            .when_super_admin_grants_sam_delegated_admin_role_for_acme_and_beta()
            .await;
        self.dsl
            .then_sam_holds_delegated_admin_scope_for_acme_and_beta()
            .await;
        self.dsl
            .and_sam_holds_no_delegated_admin_scope_for_gamma()
            .await;
    }

    /// Scenario 3: The `SuperAdmin` grants a `DelegatedAdmin` scope for all tenants.
    #[scenario]
    #[valtron::test]
    pub async fn super_admin_grants_delegated_admin_scope_for_all_tenants(&mut self) {
        self.dsl
            .given_sam_holds_active_user_account_and_acme_and_beta_exist()
            .await;
        self.dsl
            .when_super_admin_grants_sam_delegated_admin_role_for_all_tenants()
            .await;
        self.dsl
            .then_sam_holds_delegated_admin_scope_for_acme_and_beta()
            .await;
        self.dsl
            .and_sam_holds_delegated_admin_scope_for_all_tenants()
            .await;
    }

    /// Scenario 4: A `DelegatedAdmin` with all tenants scope manages a member in a newly created tenant.
    #[scenario]
    #[valtron::test]
    pub async fn delegated_admin_with_all_tenants_scope_manages_member_in_newly_created_tenant(
        &mut self,
    ) {
        self.dsl
            .given_super_admin_grants_sam_delegated_admin_role_for_all_tenants()
            .await;
        self.dsl.and_super_admin_then_creates_delta().await;
        self.dsl.when_sam_invites_alex_as_delta_member().await;
        self.dsl.then_delta_sends_alex_member_invitation().await;
    }

    /// Scenario 5: The `SuperAdmin` expands a `DelegatedAdmin` scope.
    #[scenario]
    #[valtron::test]
    pub async fn super_admin_expands_delegated_admin_scope(&mut self) {
        self.dsl
            .given_sam_holds_delegated_admin_scope_for_acme()
            .await;
        self.dsl
            .when_super_admin_updates_sam_delegated_admin_scope_to_acme_and_beta()
            .await;
        self.dsl
            .then_sam_holds_delegated_admin_scope_for_acme_and_beta()
            .await;
    }

    /// Scenario 6: The `SuperAdmin` narrows an explicit `DelegatedAdmin` scope with immediate denial.
    #[scenario]
    #[valtron::test]
    pub async fn super_admin_narrows_explicit_scope_with_immediate_denial(&mut self) {
        self.dsl
            .given_sam_holds_delegated_admin_scope_for_acme_and_beta_with_active_session()
            .await;
        self.dsl
            .when_super_admin_updates_sam_delegated_admin_scope_to_acme()
            .await;
        self.dsl
            .then_sam_holds_delegated_admin_scope_for_acme_only()
            .await;
        self.dsl
            .and_beta_immediately_denies_sam_delegated_admin_actions_in_active_session()
            .await;
    }

    /// Scenario 7: The `SuperAdmin` narrows an all tenants scope to one explicit tenant.
    #[scenario]
    #[valtron::test]
    pub async fn super_admin_narrows_all_tenants_scope_to_one_explicit_tenant(&mut self) {
        self.dsl
            .given_sam_holds_delegated_admin_scope_for_all_tenants_with_active_session()
            .await;
        self.dsl
            .when_super_admin_updates_sam_delegated_admin_scope_to_acme()
            .await;
        self.dsl
            .then_sam_holds_delegated_admin_scope_for_acme_only()
            .await;
        self.dsl
            .and_beta_immediately_denies_sam_delegated_admin_actions_in_active_session()
            .await;
    }

    /// Scenario 8: The `SuperAdmin` revokes a single-tenant `DelegatedAdmin` assignment.
    #[scenario]
    #[valtron::test]
    pub async fn super_admin_revokes_single_tenant_delegated_admin(&mut self) {
        self.dsl
            .given_sam_holds_delegated_admin_scope_for_acme_with_active_session()
            .await;
        self.dsl
            .when_super_admin_revokes_sam_delegated_admin_role()
            .await;
        self.dsl
            .then_sam_holds_no_delegated_admin_scope_for_acme()
            .await;
        self.dsl
            .and_acme_immediately_denies_sam_delegated_admin_actions_in_active_session()
            .await;
    }

    /// Scenario 9: The `SuperAdmin` revokes a multi-tenant `DelegatedAdmin` assignment.
    #[scenario]
    #[valtron::test]
    pub async fn super_admin_revokes_multi_tenant_delegated_admin(&mut self) {
        self.dsl
            .given_sam_holds_delegated_admin_scope_for_acme_and_beta_with_active_session()
            .await;
        self.dsl
            .when_super_admin_revokes_sam_delegated_admin_role()
            .await;
        self.dsl
            .then_sam_holds_no_delegated_admin_scope_for_acme_and_beta()
            .await;
        self.dsl
            .and_acme_and_beta_immediately_deny_sam_delegated_admin_actions_in_active_session()
            .await;
    }

    /// Scenario 10: The `SuperAdmin` revokes an all tenants `DelegatedAdmin` assignment.
    #[scenario]
    #[valtron::test]
    pub async fn super_admin_revokes_all_tenants_delegated_admin(&mut self) {
        self.dsl
            .given_sam_holds_delegated_admin_scope_for_all_tenants_with_active_session()
            .await;
        self.dsl
            .when_super_admin_revokes_sam_delegated_admin_role()
            .await;
        self.dsl.then_sam_holds_no_delegated_admin_scope().await;
        self.dsl
            .and_acme_and_beta_immediately_deny_sam_delegated_admin_actions_in_active_session()
            .await;
    }

    /// Scenario 11: Earlier pending invitations stay valid after revocation.
    #[scenario]
    #[valtron::test]
    pub async fn earlier_pending_invitations_stay_valid_after_revocation(&mut self) {
        self.dsl
            .given_sam_holds_delegated_admin_scope_for_acme()
            .await;
        self.dsl
            .and_sam_invites_alex_as_acme_member_leaving_pending_invitation()
            .await;
        self.dsl
            .when_super_admin_revokes_sam_delegated_admin_role()
            .await;
        self.dsl
            .then_alex_pending_acme_invitation_stays_valid_until_cancelled_or_expired()
            .await;
    }

    /// Scenario 12: The `SuperAdmin` lists all `DelegatedAdmin` assignments.
    #[scenario]
    #[valtron::test]
    pub async fn super_admin_lists_all_delegated_admin_assignments(&mut self) {
        self.dsl
            .given_sam_holds_delegated_admin_scope_for_acme()
            .await;
        self.dsl
            .and_alex_holds_delegated_admin_scope_for_all_tenants()
            .await;
        self.dsl
            .when_super_admin_lists_all_delegated_admin_assignments()
            .await;
        self.dsl
            .then_service_shows_sam_with_acme_scope_and_alex_with_all_tenants_scope()
            .await;
    }

    // ------------------------------------------------------------------------
    // Rule 2: DelegatedAdmin lifecycle requires active accounts, valid immutable scopes, and explicit transitions
    // ------------------------------------------------------------------------

    /// Scenario 13: The service rejects a `DelegatedAdmin` grant to an inactive account.
    #[scenario]
    #[valtron::test]
    pub async fn rejects_delegated_admin_grant_to_inactive_account(&mut self) {
        self.dsl
            .given_sam_holds_suspended_user_account_and_acme_exists()
            .await;
        self.dsl
            .when_super_admin_tries_to_grant_sam_delegated_admin_role_for_acme()
            .await;
        self.dsl.then_service_rejects_delegated_admin_grant().await;
        self.dsl.and_sam_holds_no_delegated_admin_scope().await;
    }

    /// Scenario 14: The service rejects a `DelegatedAdmin` grant to a missing account.
    #[scenario]
    #[valtron::test]
    pub async fn rejects_delegated_admin_grant_to_missing_account(&mut self) {
        self.dsl
            .given_no_user_account_exists_for_sam_and_acme_exists()
            .await;
        self.dsl
            .when_super_admin_tries_to_grant_sam_delegated_admin_role_for_acme()
            .await;
        self.dsl.then_service_rejects_delegated_admin_grant().await;
        self.dsl
            .and_no_delegated_admin_assignment_exists_for_sam()
            .await;
    }

    /// Scenario 15: The service denies actions from a suspended `DelegatedAdmin` account.
    #[scenario]
    #[valtron::test]
    pub async fn denies_actions_from_suspended_delegated_admin_account(&mut self) {
        self.dsl
            .given_sam_holds_delegated_admin_scope_for_acme()
            .await;
        self.dsl.and_super_admin_suspends_sam_user_account().await;
        self.dsl
            .when_sam_tries_to_invite_alex_as_acme_member()
            .await;
        self.dsl.then_acme_denies_sam_request().await;
        self.dsl.and_acme_sends_no_invitation().await;
    }

    /// Scenario 16: The service rejects a `DelegatedAdmin` grant with an empty tenant list.
    #[scenario]
    #[valtron::test]
    pub async fn rejects_delegated_admin_grant_with_empty_tenant_list(&mut self) {
        self.dsl.given_sam_holds_active_user_account().await;
        self.dsl
            .when_super_admin_tries_to_grant_sam_delegated_admin_role_with_empty_tenant_list()
            .await;
        self.dsl.then_service_rejects_delegated_admin_grant().await;
        self.dsl.and_sam_holds_no_delegated_admin_scope().await;
    }

    /// Scenario 17: The service rejects a `DelegatedAdmin` grant with duplicate tenants.
    #[scenario]
    #[valtron::test]
    pub async fn rejects_delegated_admin_grant_with_duplicate_tenants(&mut self) {
        self.dsl
            .given_sam_holds_active_user_account_and_acme_exists()
            .await;
        self.dsl
            .when_super_admin_tries_to_grant_sam_delegated_admin_role_for_acme_and_acme()
            .await;
        self.dsl.then_service_rejects_delegated_admin_grant().await;
        self.dsl.and_sam_holds_no_delegated_admin_scope().await;
    }

    /// Scenario 18: The service rejects a `DelegatedAdmin` grant with an unknown tenant.
    #[scenario]
    #[valtron::test]
    pub async fn rejects_delegated_admin_grant_with_unknown_tenant(&mut self) {
        self.dsl
            .given_sam_holds_active_user_account_and_acme_exists()
            .await;
        self.dsl
            .when_super_admin_tries_to_grant_sam_delegated_admin_role_for_acme_and_unknown_tenant()
            .await;
        self.dsl
            .then_service_rejects_delegated_admin_grant_atomically()
            .await;
        self.dsl
            .and_sam_holds_no_delegated_admin_scope_for_acme()
            .await;
    }

    /// Scenario 19: The service rejects a `DelegatedAdmin` grant with a deleted tenant.
    #[scenario]
    #[valtron::test]
    pub async fn rejects_delegated_admin_grant_with_deleted_tenant(&mut self) {
        self.dsl
            .given_sam_holds_active_user_account_and_acme_exists()
            .await;
        self.dsl.and_super_admin_has_deleted_beta().await;
        self.dsl
            .when_super_admin_tries_to_grant_sam_delegated_admin_role_for_acme_and_beta()
            .await;
        self.dsl
            .then_service_rejects_delegated_admin_grant_atomically()
            .await;
        self.dsl
            .and_sam_holds_no_delegated_admin_scope_for_acme()
            .await;
    }

    /// Scenario 20: A tenant rename preserves an existing `DelegatedAdmin` scope.
    #[scenario]
    #[valtron::test]
    pub async fn tenant_rename_preserves_existing_delegated_admin_scope(&mut self) {
        self.dsl
            .given_sam_holds_delegated_admin_scope_for_acme_bound_to_acme_immutable_tenant_id()
            .await;
        self.dsl.when_super_admin_renames_acme_to_acme_corp().await;
        self.dsl
            .then_sam_still_holds_delegated_admin_scope_for_acme_corp()
            .await;
    }

    /// Scenario 21: Deleting the last explicit tenant automatically revokes the `DelegatedAdmin` assignment.
    #[scenario]
    #[valtron::test]
    pub async fn deleting_last_explicit_tenant_auto_revokes_delegated_admin(&mut self) {
        self.dsl
            .given_sam_holds_delegated_admin_scope_for_acme_only()
            .await;
        self.dsl.when_super_admin_deletes_acme().await;
        self.dsl
            .then_service_automatically_revokes_sam_delegated_admin_assignment()
            .await;
        self.dsl.and_sam_holds_no_delegated_admin_scope().await;
    }

    /// Scenario 22: The service rejects a duplicate `DelegatedAdmin` grant.
    #[scenario]
    #[valtron::test]
    pub async fn rejects_duplicate_delegated_admin_grant(&mut self) {
        self.dsl
            .given_sam_holds_delegated_admin_scope_for_acme()
            .await;
        self.dsl
            .when_super_admin_tries_to_grant_sam_delegated_admin_role_for_beta()
            .await;
        self.dsl
            .then_service_rejects_duplicate_delegated_admin_grant()
            .await;
        self.dsl
            .and_sam_still_holds_delegated_admin_scope_for_acme_only()
            .await;
    }

    /// Scenario 23: The service rejects a scope update without an existing `DelegatedAdmin` assignment.
    #[scenario]
    #[valtron::test]
    pub async fn rejects_scope_update_without_existing_delegated_admin_assignment(&mut self) {
        self.dsl
            .given_sam_holds_active_user_account_with_no_delegated_admin_scope()
            .await;
        self.dsl
            .when_super_admin_tries_to_update_sam_delegated_admin_scope_to_acme()
            .await;
        self.dsl.then_service_rejects_scope_update().await;
        self.dsl
            .and_sam_still_holds_no_delegated_admin_scope()
            .await;
    }

    /// Scenario 24: The service rejects revoking a user without a `DelegatedAdmin` assignment.
    #[scenario]
    #[valtron::test]
    pub async fn rejects_revoking_user_without_delegated_admin_assignment(&mut self) {
        self.dsl
            .given_sam_holds_active_user_account_with_no_delegated_admin_scope()
            .await;
        self.dsl
            .when_super_admin_tries_to_revoke_sam_delegated_admin_role()
            .await;
        self.dsl.then_service_rejects_revocation().await;
        self.dsl
            .and_sam_still_holds_no_delegated_admin_scope()
            .await;
    }

    /// Scenario 25: The service rejects `SuperAdmin` self-assignment as `DelegatedAdmin`.
    #[scenario]
    #[valtron::test]
    pub async fn rejects_super_admin_self_assignment(&mut self) {
        self.dsl
            .given_super_admin_holds_sole_super_admin_role_and_acme_exists()
            .await;
        self.dsl
            .when_super_admin_tries_to_grant_delegated_admin_role_to_super_admin_for_acme()
            .await;
        self.dsl.then_service_rejects_self_assignment().await;
        self.dsl
            .and_super_admin_holds_no_delegated_admin_assignment()
            .await;
    }

    // ------------------------------------------------------------------------
    // Rule 3: Non-SuperAdmin users cannot grant, update, list, or revoke DelegatedAdmin
    // ------------------------------------------------------------------------

    /// Scenario 26: The service denies a `TenantOwner` granting `DelegatedAdmin`.
    #[scenario]
    #[valtron::test]
    pub async fn denies_tenant_owner_granting_delegated_admin(&mut self) {
        self.dsl
            .given_sam_is_sole_acme_tenant_owner_and_alex_is_acme_member()
            .await;
        self.dsl
            .when_sam_tries_to_grant_alex_delegated_admin_role_for_acme()
            .await;
        self.dsl.then_service_denies_delegated_admin_grant().await;
        self.dsl.and_alex_holds_no_delegated_admin_scope().await;
    }

    /// Scenario 27: The service denies a `TenantOwner` updating `DelegatedAdmin` scope.
    #[scenario]
    #[valtron::test]
    pub async fn denies_tenant_owner_updating_delegated_admin_scope(&mut self) {
        self.dsl
            .given_sam_is_sole_acme_tenant_owner_and_alex_holds_delegated_admin_scope_for_acme()
            .await;
        self.dsl
            .when_sam_tries_to_update_alex_delegated_admin_scope_to_acme_and_beta()
            .await;
        self.dsl.then_service_denies_scope_update().await;
        self.dsl
            .and_alex_still_holds_delegated_admin_scope_for_acme_only()
            .await;
    }

    /// Scenario 28: The service denies a `TenantOwner` revoking `DelegatedAdmin`.
    #[scenario]
    #[valtron::test]
    pub async fn denies_tenant_owner_revoking_delegated_admin(&mut self) {
        self.dsl
            .given_sam_is_sole_acme_tenant_owner_and_alex_holds_delegated_admin_scope_for_acme()
            .await;
        self.dsl
            .when_sam_tries_to_revoke_alex_delegated_admin_role()
            .await;
        self.dsl
            .then_service_denies_delegated_admin_revocation()
            .await;
        self.dsl
            .and_alex_still_holds_delegated_admin_scope_for_acme()
            .await;
    }

    /// Scenario 29: The service denies an Admin granting `DelegatedAdmin`.
    #[scenario]
    #[valtron::test]
    pub async fn service_denies_admin_granting_delegated_admin(&mut self) {
        self.dsl
            .given_sam_is_acme_admin_and_alex_is_acme_member()
            .await;
        self.dsl
            .when_sam_tries_to_grant_alex_delegated_admin_role_for_acme()
            .await;
        self.dsl.then_service_denies_delegated_admin_grant().await;
        self.dsl.and_alex_holds_no_delegated_admin_scope().await;
    }

    /// Scenario 30: The service denies a Member granting `DelegatedAdmin`.
    #[scenario]
    #[valtron::test]
    pub async fn denies_member_granting_delegated_admin(&mut self) {
        self.dsl
            .given_sam_is_acme_member_and_alex_is_acme_member()
            .await;
        self.dsl
            .when_sam_tries_to_grant_alex_delegated_admin_role_for_acme()
            .await;
        self.dsl.then_service_denies_delegated_admin_grant().await;
        self.dsl.and_alex_holds_no_delegated_admin_scope().await;
    }

    /// Scenario 31: The service denies a `DelegatedAdmin` granting `DelegatedAdmin`.
    #[scenario]
    #[valtron::test]
    pub async fn denies_delegated_admin_granting_delegated_admin(&mut self) {
        self.dsl
            .given_sam_holds_delegated_admin_scope_for_acme_and_alex_is_acme_member()
            .await;
        self.dsl
            .when_sam_tries_to_grant_alex_delegated_admin_role_for_acme()
            .await;
        self.dsl.then_service_denies_delegated_admin_grant().await;
        self.dsl.and_alex_holds_no_delegated_admin_scope().await;
    }

    /// Scenario 32: The service denies a `DelegatedAdmin` revoking another `DelegatedAdmin`.
    #[scenario]
    #[valtron::test]
    pub async fn denies_delegated_admin_revoking_another_delegated_admin(&mut self) {
        self.dsl
            .given_sam_and_alex_hold_delegated_admin_scope_for_acme()
            .await;
        self.dsl
            .when_sam_tries_to_revoke_alex_delegated_admin_role()
            .await;
        self.dsl
            .then_service_denies_delegated_admin_revocation()
            .await;
        self.dsl
            .and_alex_still_holds_delegated_admin_scope_for_acme()
            .await;
    }

    /// Scenario 33: The service denies a `DelegatedAdmin` self-escalating tenant scope.
    #[scenario]
    #[valtron::test]
    pub async fn denies_delegated_admin_self_escalating_scope(&mut self) {
        self.dsl
            .given_sam_holds_delegated_admin_scope_for_acme()
            .await;
        self.dsl
            .when_sam_tries_to_update_sam_delegated_admin_scope_to_acme_and_beta()
            .await;
        self.dsl.then_service_denies_scope_update().await;
        self.dsl
            .and_sam_still_holds_delegated_admin_scope_for_acme_only()
            .await;
    }

    /// Scenario 34: The service denies a `DelegatedAdmin` claiming `SuperAdmin`.
    #[scenario]
    #[valtron::test]
    pub async fn denies_delegated_admin_claiming_super_admin(&mut self) {
        self.dsl
            .given_sam_holds_delegated_admin_scope_for_all_tenants()
            .await;
        self.dsl.when_sam_tries_to_claim_super_admin_role().await;
        self.dsl.then_service_denies_role_escalation().await;
        self.dsl
            .and_sam_still_holds_no_super_admin_authority()
            .await;
    }

    /// Scenario 35: The service denies a `TenantOwner` listing `DelegatedAdmin` assignments.
    #[scenario]
    #[valtron::test]
    pub async fn denies_tenant_owner_listing_delegated_admins(&mut self) {
        self.dsl.given_sam_is_sole_acme_tenant_owner().await;
        self.dsl
            .and_alex_holds_delegated_admin_scope_for_acme()
            .await;
        self.dsl
            .when_sam_tries_to_list_all_delegated_admin_assignments()
            .await;
        self.dsl.then_service_denies_listing_request().await;
    }

    /// Scenario 36: The service denies a `DelegatedAdmin` listing `DelegatedAdmin` assignments.
    #[scenario]
    #[valtron::test]
    pub async fn denies_delegated_admin_listing_delegated_admin_assignments(&mut self) {
        self.dsl
            .given_sam_holds_delegated_admin_scope_for_acme()
            .await;
        self.dsl
            .and_alex_holds_delegated_admin_scope_for_beta()
            .await;
        self.dsl
            .when_sam_tries_to_list_all_delegated_admin_assignments()
            .await;
        self.dsl.then_service_denies_listing_request().await;
    }

    // ------------------------------------------------------------------------
    // Rule 4: A DelegatedAdmin manages members, roles, and apps inside assigned active tenants
    // ------------------------------------------------------------------------

    /// Scenario 37: A `DelegatedAdmin` views members in an assigned tenant.
    #[scenario]
    #[valtron::test]
    pub async fn delegated_admin_views_members_in_assigned_tenant(&mut self) {
        self.dsl
            .given_sam_holds_delegated_admin_scope_for_acme_and_alex_is_acme_member()
            .await;
        self.dsl.when_sam_requests_acme_member_list().await;
        self.dsl.then_acme_shows_alex_in_member_list().await;
    }

    /// Scenario 38: A `DelegatedAdmin` invites an Admin in an assigned tenant.
    #[scenario]
    #[valtron::test]
    pub async fn delegated_admin_invites_admin_in_assigned_tenant(&mut self) {
        self.dsl
            .given_sam_holds_delegated_admin_scope_for_acme()
            .await;
        self.dsl.when_sam_invites_alex_as_acme_admin().await;
        self.dsl.then_acme_sends_alex_admin_invitation().await;
    }

    /// Scenario 39: A `DelegatedAdmin` removes an Admin in an assigned tenant.
    #[scenario]
    #[valtron::test]
    pub async fn delegated_admin_removes_admin_in_assigned_tenant(&mut self) {
        self.dsl
            .given_sam_holds_delegated_admin_scope_for_acme_and_lee_is_acme_admin()
            .await;
        self.dsl.when_sam_removes_lee_from_acme().await;
        self.dsl.then_acme_removes_lee_from_acme().await;
    }

    /// Scenario 40: A `DelegatedAdmin` changes a Member role to Admin in an assigned tenant.
    #[scenario]
    #[valtron::test]
    pub async fn delegated_admin_changes_member_role_to_admin(&mut self) {
        self.dsl
            .given_sam_holds_delegated_admin_scope_for_acme_and_alex_is_acme_member()
            .await;
        self.dsl.when_sam_grants_alex_acme_admin_role().await;
        self.dsl.then_acme_records_alex_as_acme_admin().await;
    }

    /// Scenario 41: A `DelegatedAdmin` reads, creates, updates, and deletes a tenant app.
    #[scenario]
    #[valtron::test]
    pub async fn delegated_admin_reads_creates_updates_and_deletes_tenant_app(&mut self) {
        self.dsl
            .given_sam_holds_delegated_admin_scope_for_acme()
            .await;
        self.dsl
            .when_sam_creates_reads_updates_and_deletes_acme_tenant_app()
            .await;
        self.dsl
            .then_acme_completes_tenant_app_lifecycle_actions()
            .await;
    }

    /// Scenario 42: Local tenant access rules govern `DelegatedAdmin` actions.
    #[scenario]
    #[valtron::test]
    pub async fn local_tenant_access_rules_govern_delegated_admin_actions(&mut self) {
        self.dsl
            .given_sam_holds_delegated_admin_scope_for_all_tenants()
            .await;
        self.dsl
            .and_acme_local_access_rules_block_app_updates()
            .await;
        self.dsl.when_sam_tries_to_update_acme_app().await;
        self.dsl
            .then_acme_denies_app_update_under_its_local_rule()
            .await;
        self.dsl.and_acme_app_stays_unchanged().await;
    }

    /// Scenario 43: A `DelegatedAdmin` cannot edit local tenant access rules.
    #[scenario]
    #[valtron::test]
    pub async fn delegated_admin_cannot_edit_local_tenant_access_rules(&mut self) {
        self.dsl
            .given_sam_holds_delegated_admin_scope_for_all_tenants()
            .await;
        self.dsl
            .and_acme_local_access_rules_block_app_updates()
            .await;
        self.dsl
            .when_sam_tries_to_edit_acme_local_access_rules()
            .await;
        self.dsl.then_acme_denies_access_rule_change().await;
        self.dsl.and_acme_local_access_rules_stay_unchanged().await;
    }

    /// Scenario 44: A `DelegatedAdmin` cannot act inside a suspended tenant.
    #[scenario]
    #[valtron::test]
    pub async fn delegated_admin_cannot_act_inside_suspended_tenant(&mut self) {
        self.dsl
            .given_sam_holds_delegated_admin_scope_for_all_tenants()
            .await;
        self.dsl.and_super_admin_has_suspended_acme().await;
        self.dsl
            .when_sam_tries_to_invite_alex_as_acme_member()
            .await;
        self.dsl.then_acme_denies_invitation_request().await;
        self.dsl.and_acme_sends_no_invitation().await;
    }

    // ------------------------------------------------------------------------
    // Rule 5: DelegatedAdmin authority stays separate from local memberships and unassigned tenants
    // ------------------------------------------------------------------------

    /// Scenario 45: Revoking `DelegatedAdmin` preserves existing local tenant memberships.
    #[scenario]
    #[valtron::test]
    pub async fn revoking_delegated_admin_preserves_local_memberships(&mut self) {
        self.dsl
            .given_sam_is_acme_member_and_holds_delegated_admin_scope_for_acme()
            .await;
        self.dsl
            .when_super_admin_revokes_sam_delegated_admin_role()
            .await;
        self.dsl.then_sam_stays_active_acme_member().await;
        self.dsl.and_acme_denies_sam_delegated_admin_actions().await;
    }

    /// Scenario 46: A `DelegatedAdmin` keeps local membership access in an unassigned tenant.
    #[scenario]
    #[valtron::test]
    pub async fn delegated_admin_keeps_local_membership_in_unassigned_tenant(&mut self) {
        self.dsl
            .given_sam_holds_delegated_admin_scope_for_acme_only()
            .await;
        self.dsl.and_sam_is_active_beta_member().await;
        self.dsl
            .when_sam_tries_to_invite_alex_as_beta_member()
            .await;
        self.dsl.then_beta_denies_sam_delegated_admin_action().await;
        self.dsl.and_sam_keeps_active_beta_member_access().await;
    }

    /// Scenario 47: A `DelegatedAdmin` cannot view members in an unassigned tenant.
    #[scenario]
    #[valtron::test]
    pub async fn delegated_admin_cannot_view_members_in_unassigned_tenant(&mut self) {
        self.dsl
            .given_sam_holds_delegated_admin_scope_for_acme_and_beta()
            .await;
        self.dsl.and_alex_is_gamma_member().await;
        self.dsl.when_sam_tries_to_view_gamma_members().await;
        self.dsl.then_gamma_denies_sam_request().await;
    }

    /// Scenario 48: A `DelegatedAdmin` cannot invite a member in an unassigned tenant.
    #[scenario]
    #[valtron::test]
    pub async fn delegated_admin_cannot_invite_in_unassigned_tenant(&mut self) {
        self.dsl
            .given_sam_holds_delegated_admin_scope_for_acme_and_beta()
            .await;
        self.dsl
            .when_sam_tries_to_invite_alex_as_gamma_member()
            .await;
        self.dsl.then_gamma_denies_sam_request().await;
        self.dsl.and_gamma_sends_no_invitation().await;
    }

    /// Scenario 49: A `DelegatedAdmin` cannot change a role in an unassigned tenant.
    #[scenario]
    #[valtron::test]
    pub async fn delegated_admin_cannot_change_role_in_unassigned_tenant(&mut self) {
        self.dsl
            .given_sam_holds_delegated_admin_scope_for_acme()
            .await;
        self.dsl.and_alex_is_gamma_member().await;
        self.dsl
            .when_sam_tries_to_grant_alex_gamma_admin_role()
            .await;
        self.dsl.then_gamma_denies_sam_request().await;
        self.dsl.and_alex_remains_gamma_member().await;
    }

    /// Scenario 50: A `DelegatedAdmin` cannot update a tenant app in an unassigned tenant.
    #[scenario]
    #[valtron::test]
    pub async fn delegated_admin_cannot_update_app_in_unassigned_tenant(&mut self) {
        self.dsl
            .given_sam_holds_delegated_admin_scope_for_acme()
            .await;
        self.dsl.and_gamma_has_active_tenant_app().await;
        self.dsl.when_sam_tries_to_update_gamma_tenant_app().await;
        self.dsl.then_gamma_denies_sam_request().await;
        self.dsl.and_gamma_tenant_app_stays_unchanged().await;
    }

    // ------------------------------------------------------------------------
    // Rule 6: A DelegatedAdmin cannot harm a TenantOwner, a SuperAdmin, or a peer DelegatedAdmin
    // ------------------------------------------------------------------------

    /// Scenario 51: A `DelegatedAdmin` cannot appoint a `TenantOwner`.
    #[scenario]
    #[valtron::test]
    pub async fn delegated_admin_cannot_appoint_tenant_owner(&mut self) {
        self.dsl
            .given_sam_holds_delegated_admin_scope_for_acme()
            .await;
        self.dsl
            .and_acme_has_no_tenant_owner_and_alex_is_acme_member()
            .await;
        self.dsl
            .when_sam_tries_to_appoint_alex_as_acme_tenant_owner()
            .await;
        self.dsl.then_acme_denies_tenant_owner_appointment().await;
        self.dsl.and_acme_still_has_no_tenant_owner().await;
    }

    /// Scenario 52: A `DelegatedAdmin` cannot transfer a `TenantOwner`.
    #[scenario]
    #[valtron::test]
    pub async fn delegated_admin_cannot_transfer_tenant_owner(&mut self) {
        self.dsl
            .given_sam_holds_delegated_admin_scope_for_acme()
            .await;
        self.dsl
            .and_lee_is_sole_acme_tenant_owner_and_alex_is_acme_member()
            .await;
        self.dsl
            .when_sam_tries_to_transfer_acme_tenant_owner_role_from_lee_to_alex()
            .await;
        self.dsl.then_acme_denies_tenant_owner_transfer().await;
        self.dsl.and_lee_remains_sole_acme_tenant_owner().await;
    }

    /// Scenario 53: A `DelegatedAdmin` cannot invite a `TenantOwner`.
    #[scenario]
    #[valtron::test]
    pub async fn delegated_admin_cannot_invite_tenant_owner(&mut self) {
        self.dsl
            .given_sam_holds_delegated_admin_scope_for_acme()
            .await;
        self.dsl
            .when_sam_tries_to_invite_alex_as_acme_tenant_owner()
            .await;
        self.dsl.then_acme_denies_invitation_request().await;
        self.dsl.and_acme_sends_no_invitation().await;
    }

    /// Scenario 54: A `DelegatedAdmin` cannot remove a `TenantOwner`.
    #[scenario]
    #[valtron::test]
    pub async fn delegated_admin_cannot_remove_tenant_owner(&mut self) {
        self.dsl
            .given_sam_holds_delegated_admin_scope_for_acme()
            .await;
        self.dsl.and_lee_is_sole_acme_tenant_owner().await;
        self.dsl.when_sam_tries_to_remove_lee_from_acme().await;
        self.dsl.then_acme_denies_removal_request().await;
        self.dsl.and_lee_remains_sole_acme_tenant_owner().await;
    }

    /// Scenario 55: A `DelegatedAdmin` cannot suspend a `TenantOwner`.
    #[scenario]
    #[valtron::test]
    pub async fn delegated_admin_cannot_suspend_tenant_owner(&mut self) {
        self.dsl
            .given_sam_holds_delegated_admin_scope_for_acme()
            .await;
        self.dsl.and_lee_is_sole_acme_tenant_owner().await;
        self.dsl.when_sam_tries_to_suspend_lee_in_acme().await;
        self.dsl.then_acme_denies_suspension_request().await;
        self.dsl.and_lee_remains_active_acme_tenant_owner().await;
    }

    /// Scenario 56: A `DelegatedAdmin` cannot demote a `TenantOwner`.
    #[scenario]
    #[valtron::test]
    pub async fn delegated_admin_cannot_demote_tenant_owner(&mut self) {
        self.dsl
            .given_sam_holds_delegated_admin_scope_for_acme()
            .await;
        self.dsl.and_lee_is_sole_acme_tenant_owner().await;
        self.dsl.when_sam_tries_to_demote_lee_to_acme_member().await;
        self.dsl.then_acme_denies_role_change().await;
        self.dsl.and_lee_remains_sole_acme_tenant_owner().await;
    }

    /// Scenario 57: A `DelegatedAdmin` cannot self-grant the `TenantOwner` role.
    #[scenario]
    #[valtron::test]
    pub async fn delegated_admin_cannot_self_grant_tenant_owner(&mut self) {
        self.dsl
            .given_sam_holds_delegated_admin_scope_for_acme()
            .await;
        self.dsl.and_lee_is_sole_acme_tenant_owner().await;
        self.dsl
            .when_sam_tries_to_grant_sam_acme_tenant_owner_role()
            .await;
        self.dsl.then_acme_denies_role_change().await;
        self.dsl.and_lee_remains_sole_acme_tenant_owner().await;
    }

    /// Scenario 58: A `DelegatedAdmin` cannot remove a `SuperAdmin` from an assigned tenant.
    #[scenario]
    #[valtron::test]
    pub async fn delegated_admin_cannot_remove_super_admin(&mut self) {
        self.dsl
            .given_sam_holds_delegated_admin_scope_for_acme()
            .await;
        self.dsl
            .and_super_admin_holds_active_acme_membership()
            .await;
        self.dsl
            .when_sam_tries_to_remove_super_admin_from_acme()
            .await;
        self.dsl.then_acme_denies_removal_request().await;
        self.dsl.and_super_admin_keeps_acme_membership().await;
    }

    /// Scenario 59: A `DelegatedAdmin` cannot demote a `SuperAdmin` inside an assigned tenant.
    #[scenario]
    #[valtron::test]
    pub async fn delegated_admin_cannot_demote_super_admin_inside_assigned_tenant(&mut self) {
        self.dsl
            .given_sam_holds_delegated_admin_scope_for_acme()
            .await;
        self.dsl.and_super_admin_holds_acme_admin_role().await;
        self.dsl
            .when_sam_tries_to_demote_super_admin_to_acme_member()
            .await;
        self.dsl.then_acme_denies_role_change().await;
        self.dsl.and_super_admin_keeps_acme_admin_role().await;
    }

    /// Scenario 60: A `DelegatedAdmin` cannot remove a peer `DelegatedAdmin` from an assigned tenant.
    #[scenario]
    #[valtron::test]
    pub async fn delegated_admin_cannot_remove_peer_delegated_admin(&mut self) {
        self.dsl
            .given_sam_and_alex_hold_delegated_admin_scope_for_acme()
            .await;
        self.dsl.and_alex_is_acme_admin().await;
        self.dsl.when_sam_tries_to_remove_alex_from_acme().await;
        self.dsl.then_acme_denies_removal_request().await;
        self.dsl.and_alex_remains_acme_admin().await;
    }

    /// Scenario 61: A `DelegatedAdmin` cannot demote a peer `DelegatedAdmin` inside an assigned tenant.
    #[scenario]
    #[valtron::test]
    pub async fn delegated_admin_cannot_demote_peer_delegated_admin_inside_assigned_tenant(
        &mut self,
    ) {
        self.dsl
            .given_sam_and_alex_hold_delegated_admin_scope_for_acme()
            .await;
        self.dsl.and_alex_is_acme_admin().await;
        self.dsl
            .when_sam_tries_to_demote_alex_to_acme_member()
            .await;
        self.dsl.then_acme_denies_role_change().await;
        self.dsl.and_alex_remains_acme_admin().await;
    }

    // ------------------------------------------------------------------------
    // Rule 7: A DelegatedAdmin cannot perform SuperAdmin-only platform or tenant lifecycle actions
    // ------------------------------------------------------------------------

    /// Scenario 62: A `DelegatedAdmin` cannot access the instance administration app.
    #[scenario]
    #[valtron::test]
    pub async fn delegated_admin_cannot_access_instance_admin_app(&mut self) {
        self.dsl
            .given_sam_holds_delegated_admin_scope_for_all_tenants()
            .await;
        self.dsl
            .when_sam_tries_to_access_instance_administration_app()
            .await;
        self.dsl
            .then_service_denies_access_to_instance_administration_app()
            .await;
    }

    /// Scenario 63: A `DelegatedAdmin` cannot change platform setup.
    #[scenario]
    #[valtron::test]
    pub async fn delegated_admin_cannot_change_platform_setup(&mut self) {
        self.dsl
            .given_sam_holds_delegated_admin_scope_for_all_tenants()
            .await;
        self.dsl.when_sam_tries_to_change_platform_setup().await;
        self.dsl.then_service_denies_platform_setup_change().await;
        self.dsl.and_platform_setup_stays_unchanged().await;
    }

    /// Scenario 64: A `DelegatedAdmin` cannot manage signing keys.
    #[scenario]
    #[valtron::test]
    pub async fn delegated_admin_cannot_manage_signing_keys(&mut self) {
        self.dsl
            .given_sam_holds_delegated_admin_scope_for_all_tenants()
            .await;
        self.dsl.when_sam_tries_to_rotate_signing_keys().await;
        self.dsl.then_service_denies_signing_key_change().await;
        self.dsl.and_signing_keys_stay_unchanged().await;
    }

    /// Scenario 65: A `DelegatedAdmin` cannot access the secrets vault.
    #[scenario]
    #[valtron::test]
    pub async fn delegated_admin_cannot_access_secrets_vault(&mut self) {
        self.dsl
            .given_sam_holds_delegated_admin_scope_for_all_tenants()
            .await;
        self.dsl
            .when_sam_tries_to_read_secret_from_secrets_vault()
            .await;
        self.dsl.then_service_denies_secrets_vault_access().await;
    }

    /// Scenario 66: A `DelegatedAdmin` cannot manage global identity providers.
    #[scenario]
    #[valtron::test]
    pub async fn delegated_admin_cannot_manage_global_providers(&mut self) {
        self.dsl
            .given_sam_holds_delegated_admin_scope_for_all_tenants()
            .await;
        self.dsl
            .when_sam_tries_to_update_global_identity_provider()
            .await;
        self.dsl.then_service_denies_global_provider_change().await;
        self.dsl
            .and_global_identity_providers_stay_unchanged()
            .await;
    }

    /// Scenario 67: A `DelegatedAdmin` cannot create a tenant.
    #[scenario]
    #[valtron::test]
    pub async fn delegated_admin_cannot_create_tenant(&mut self) {
        self.dsl
            .given_sam_holds_delegated_admin_scope_for_all_tenants()
            .await;
        self.dsl.when_sam_tries_to_create_new_tenant().await;
        self.dsl.then_service_denies_tenant_creation().await;
        self.dsl.and_no_new_tenant_exists().await;
    }

    /// Scenario 68: A `DelegatedAdmin` cannot delete a tenant.
    #[scenario]
    #[valtron::test]
    pub async fn delegated_admin_cannot_delete_tenant(&mut self) {
        self.dsl
            .given_sam_holds_delegated_admin_scope_for_all_tenants()
            .await;
        self.dsl.when_sam_tries_to_delete_acme().await;
        self.dsl.then_service_denies_tenant_deletion().await;
        self.dsl.and_acme_stays_active().await;
    }

    /// Scenario 69: A `DelegatedAdmin` cannot suspend a tenant.
    #[scenario]
    #[valtron::test]
    pub async fn delegated_admin_cannot_suspend_tenant(&mut self) {
        self.dsl
            .given_sam_holds_delegated_admin_scope_for_all_tenants()
            .await;
        self.dsl.when_sam_tries_to_suspend_acme().await;
        self.dsl.then_service_denies_tenant_suspension().await;
        self.dsl.and_acme_stays_active().await;
    }

    /// Scenario 70: A `DelegatedAdmin` cannot reactivate a suspended tenant.
    #[scenario]
    #[valtron::test]
    pub async fn delegated_admin_cannot_reactivate_tenant(&mut self) {
        self.dsl
            .given_sam_holds_delegated_admin_scope_for_all_tenants()
            .await;
        self.dsl.and_super_admin_has_suspended_acme().await;
        self.dsl.when_sam_tries_to_reactivate_acme().await;
        self.dsl.then_service_denies_tenant_reactivation().await;
        self.dsl.and_acme_stays_suspended().await;
    }
}

delegated_admin_cases!(sql_delegated_admin, SqlDelegatedAdminFixture);

#[valtron::test]
async fn local_cedar_forbid_rule_survives_suspend_and_reactivate_tenant() {
    let mut driver = DelegatedAdminProtocolDriver::setup(next_seed()).await;
    let acme = driver.acme();
    let sa = driver.super_admin_user();
    let sam = driver.seed_active_sam().await;
    driver
        .service()
        .grant_delegated_admin(&sa, &sam, DelegatedScope::Tenants(vec![acme.clone()]))
        .await
        .expect("grant delegated admin scope");
    driver.seed_acme_local_rules_blocking_app_updates().await;

    let before_err = driver
        .sam_updates_acme_app()
        .await
        .expect_err("local forbid rule must deny update before suspend");
    assert_eq!(before_err, DelegatedAdminError::NotAuthorized);

    driver
        .inner
        .role_service()
        .suspend_tenant(&driver.inner.super_admin, &acme)
        .await
        .expect("suspend acme");
    driver
        .inner
        .role_service()
        .reactivate_tenant(&driver.inner.super_admin, &acme)
        .await
        .expect("reactivate acme");

    let after_err = driver
        .sam_updates_acme_app()
        .await
        .expect_err("local forbid rule must still deny update after reactivate");
    assert_eq!(after_err, DelegatedAdminError::NotAuthorized);

    let saved_rules = driver.read_acme_local_rules().await;
    assert!(
        saved_rules.contains("update_tenant_app"),
        "local rules must stay persisted across suspend and reactivate"
    );
}

#[valtron::test]
async fn linked_tenant_owner_can_set_and_get_tenant_local_rules() {
    let driver = DelegatedAdminProtocolDriver::setup(next_seed()).await;
    let acme = driver.acme();
    let main_owner_id = driver.next_unique_id("linked-owner-main");
    seed_user(
        driver.inner.store.as_ref(),
        &driver.inner.ctx,
        &main_owner_id,
        "linked-owner@platform.test",
        None,
    )
    .await;
    let local_owner_id = driver.next_unique_id("linked-owner-local");
    seed_user(
        driver.inner.store.as_ref(),
        &driver.inner.ctx,
        &local_owner_id,
        "linked-owner-local@acme.test",
        None,
    )
    .await;
    let local_owner_account = AccountId::new(&local_owner_id);
    driver
        .inner
        .role_service()
        .grant_role(
            &driver.inner.super_admin,
            &acme,
            &local_owner_account,
            Role::OrdinaryMember,
        )
        .await
        .expect("grant ordinary member role to local account");
    driver
        .inner
        .appoint_owner(&driver.inner.super_admin, &acme, &local_owner_account)
        .await
        .expect("appoint local account as tenant owner");
    seed_tenant_user_link(
        driver.inner.store.as_ref(),
        &driver.inner.ctx,
        &main_owner_id,
        &acme,
        &local_owner_account,
    )
    .await;

    let actor = UserId::new(&main_owner_id);
    let rule = format!(
        "forbid(principal, action == Action::\"update_tenant_app\", resource == Tenant::\"{}\");",
        acme.as_str()
    );
    driver
        .service()
        .set_tenant_local_rules(&acme, &actor, &rule)
        .await
        .expect("linked tenant owner must be allowed to set local rules");

    let fetched = driver
        .service()
        .get_tenant_local_rules(&acme, &actor)
        .await
        .expect("linked tenant owner must be allowed to read local rules");
    assert_eq!(fetched, rule);

    let outsider_id = driver.next_unique_id("outsider");
    seed_user(
        driver.inner.store.as_ref(),
        &driver.inner.ctx,
        &outsider_id,
        "outsider@platform.test",
        None,
    )
    .await;
    let outsider = UserId::new(&outsider_id);
    let denied_set = driver
        .service()
        .set_tenant_local_rules(&acme, &outsider, "")
        .await
        .expect_err("non-owner must be denied setting local rules");
    assert_eq!(denied_set, DelegatedAdminError::NotAuthorized);
    let denied_get = driver
        .service()
        .get_tenant_local_rules(&acme, &outsider)
        .await
        .expect_err("non-owner must be denied reading local rules");
    assert_eq!(denied_get, DelegatedAdminError::NotAuthorized);
}

#[valtron::test]
async fn has_delegated_scope_for_returns_false_for_inactive_user_and_suspended_tenant() {
    let mut driver = DelegatedAdminProtocolDriver::setup(next_seed()).await;
    let acme = driver.acme();
    let beta = driver.beta();
    let sa = driver.super_admin_user();
    let sam = driver.seed_active_sam().await;
    driver
        .service()
        .grant_delegated_admin(
            &sa,
            &sam,
            DelegatedScope::Tenants(vec![acme.clone(), beta.clone()]),
        )
        .await
        .expect("grant delegated admin scope");

    assert!(driver.has_scope_for(&sam, &acme).await);
    assert!(driver.has_scope_for(&sam, &beta).await);

    driver.super_admin_suspends_tenant(&acme).await;
    assert!(
        !driver.has_scope_for(&sam, &acme).await,
        "suspended tenant must return false for has_delegated_scope_for"
    );
    assert!(
        driver.has_scope_for(&sam, &beta).await,
        "active beta tenant must still return true"
    );

    driver.suspend_sam_account().await;
    assert!(
        !driver.has_scope_for(&sam, &beta).await,
        "inactive user must return false for has_delegated_scope_for"
    );
}

#[valtron::test]
async fn local_cedar_forbid_rules_survive_appoint_and_transfer_tenant_owner() {
    let mut driver = DelegatedAdminProtocolDriver::setup(next_seed()).await;
    let acme = driver.acme();
    let sa = driver.super_admin_user();
    let lee = driver.seed_lee_in_acme(Role::OrdinaryMember).await;
    let alex = driver.seed_alex_in_acme(Role::OrdinaryMember).await;

    let forbid_rule = format!(
        "forbid(principal, action == Action::\"invite_member\", resource == Tenant::\"{}\");",
        acme.as_str()
    );
    driver
        .service()
        .set_tenant_local_rules(&acme, &sa, &forbid_rule)
        .await
        .expect("set local Cedar forbid rule");

    // Appoint Lee as TenantOwner and verify the local Cedar forbid rule survives.
    driver
        .inner
        .appoint_owner(&driver.inner.super_admin, &acme, &lee)
        .await
        .expect("appoint lee as tenant owner");

    assert!(
        is_tenant_action_allowed(driver.inner.store.as_ref(), &acme, &lee, "tenant_owner")
            .await
            .expect("evaluate tenant_owner for lee"),
        "appointed owner must hold tenant_owner permission"
    );
    assert!(
        !is_tenant_action_allowed(driver.inner.store.as_ref(), &acme, &lee, "invite_member")
            .await
            .expect("evaluate invite_member for lee"),
        "local Cedar forbid rule must survive appoint_tenant_owner"
    );

    // Transfer TenantOwner from Lee to Alex and verify the local Cedar forbid rule still survives.
    driver
        .inner
        .transfer_owner(&driver.inner.super_admin, &acme, &lee, &alex)
        .await
        .expect("transfer tenant owner from lee to alex");

    assert!(
        is_tenant_action_allowed(driver.inner.store.as_ref(), &acme, &alex, "tenant_owner")
            .await
            .expect("evaluate tenant_owner for alex"),
        "new owner must hold tenant_owner permission"
    );
    assert!(
        !is_tenant_action_allowed(driver.inner.store.as_ref(), &acme, &alex, "invite_member")
            .await
            .expect("evaluate invite_member for alex"),
        "local Cedar forbid rule must survive transfer_tenant_owner"
    );
}
