//! Executable specification for Story 02, Feature 00: Manage tenant roles and ownership.
//!
//! Covers all 11 scenarios from `00-company-access.md` against the real
//! SQLite + Cedar [`SqlTenantRoleService`].

use core::future::Future;
use std::sync::atomic::{AtomicU64, Ordering};

use ewe_specs::{scenario, specification, AsyncFixture};
use foundation_auth::company_access::{AccountId, Role, RoleError, TenantPolicy};

use super::protocol_drivers::SqlCompanyAccessProtocolDriver;
use super::valtron;

static SEED_COUNTER: AtomicU64 = AtomicU64::new(200);

fn next_seed() -> u64 {
    SEED_COUNTER.fetch_add(1, Ordering::Relaxed)
}

/// Concrete protocol driver for Story 02 Feature 00.
pub struct TenantRoleProtocolDriver {
    inner: SqlCompanyAccessProtocolDriver,
    sam: Option<AccountId>,
    alex: Option<AccountId>,
}

impl TenantRoleProtocolDriver {
    pub async fn setup(seed: u64) -> Self {
        Self {
            inner: SqlCompanyAccessProtocolDriver::setup(seed).await,
            sam: None,
            alex: None,
        }
    }

    pub async fn seed_sam_in_acme(&mut self, role: Role) {
        let acme = self.inner.acme.clone();
        self.sam = Some(self.inner.seed_member(&acme, "sam", role, None).await);
    }

    pub async fn seed_sam_in_beta(&mut self, role: Role) {
        let beta = self.inner.beta.clone();
        self.sam = Some(self.inner.seed_member(&beta, "sam", role, None).await);
    }

    pub async fn seed_alex_in_acme(&mut self, role: Role) {
        let acme = self.inner.acme.clone();
        self.alex = Some(self.inner.seed_member(&acme, "alex", role, None).await);
    }

    pub fn set_ineligible_alex(&mut self) {
        let _ = &self.inner;
        self.alex = Some(AccountId::new("alex-ineligible"));
    }

    pub async fn verify_acme_has_no_owner(&self) -> bool {
        self.inner
            .tenant_owner(&self.inner.acme.clone())
            .await
            .is_none()
    }

    pub async fn verify_sam_is_sole_acme_owner(&self) -> bool {
        let owner = self.inner.tenant_owner(&self.inner.acme.clone()).await;
        owner == self.sam
    }

    pub async fn verify_alex_is_sole_acme_owner(&self) -> bool {
        let owner = self.inner.tenant_owner(&self.inner.acme.clone()).await;
        owner == self.alex
    }

    pub async fn verify_sam_has_acme_owner_policy(&self) -> bool {
        let sam = self.sam.as_ref().expect("sam");
        let policies = self.inner.policies_of(&self.inner.acme.clone(), sam).await;
        policies.contains(&TenantPolicy::Owner)
            && policies.contains(&TenantPolicy::Administration)
            && policies.contains(&TenantPolicy::Membership)
    }

    pub async fn verify_alex_has_acme_owner_policy(&self) -> bool {
        let alex = self.alex.as_ref().expect("alex");
        let policies = self.inner.policies_of(&self.inner.acme.clone(), alex).await;
        policies.contains(&TenantPolicy::Owner)
            && policies.contains(&TenantPolicy::Administration)
            && policies.contains(&TenantPolicy::Membership)
    }

    pub async fn verify_alex_has_no_acme_owner_policy(&self) -> bool {
        let alex = self.alex.as_ref().expect("alex");
        let policies = self.inner.policies_of(&self.inner.acme.clone(), alex).await;
        !policies.contains(&TenantPolicy::Owner)
    }

    pub async fn verify_sam_has_only_membership_policy(&self) -> bool {
        let sam = self.sam.as_ref().expect("sam");
        let policies = self.inner.policies_of(&self.inner.acme.clone(), sam).await;
        policies == vec![TenantPolicy::Membership]
    }

    pub async fn verify_sam_has_acme_role(&self, role: Role) -> bool {
        let sam = self.sam.as_ref().expect("sam");
        self.inner
            .has_role(&self.inner.acme.clone(), sam, role)
            .await
    }

    pub async fn verify_alex_has_acme_role(&self, role: Role) -> bool {
        let alex = self.alex.as_ref().expect("alex");
        self.inner
            .has_role(&self.inner.acme.clone(), alex, role)
            .await
    }

    pub async fn verify_sam_has_admin_access(&self) -> bool {
        let sam = self.sam.as_ref().expect("sam");
        let has = self
            .inner
            .has_role(&self.inner.acme.clone(), sam, Role::Administrator)
            .await;
        let policies = self.inner.policies_of(&self.inner.acme.clone(), sam).await;
        has && policies.contains(&TenantPolicy::Administration)
            && !policies.contains(&TenantPolicy::Owner)
    }

    pub async fn verify_sam_lacks_admin_access(&self) -> bool {
        let sam = self.sam.as_ref().expect("sam");
        let has = self
            .inner
            .has_role(&self.inner.acme.clone(), sam, Role::Administrator)
            .await;
        let policies = self.inner.policies_of(&self.inner.acme.clone(), sam).await;
        !has && !policies.contains(&TenantPolicy::Administration)
    }

    pub async fn super_admin_appoints_sam_owner(&self) -> Result<(), RoleError> {
        let sam = self.sam.as_ref().expect("sam");
        self.inner
            .appoint_owner(
                &self.inner.super_admin.clone(),
                &self.inner.acme.clone(),
                sam,
            )
            .await
    }

    pub async fn super_admin_appoints_alex_owner(&self) -> Result<(), RoleError> {
        let alex = self.alex.as_ref().expect("alex");
        self.inner
            .appoint_owner(
                &self.inner.super_admin.clone(),
                &self.inner.acme.clone(),
                alex,
            )
            .await
    }

    pub async fn sam_appoints_alex_owner(&mut self) -> Result<(), RoleError> {
        if self.alex.is_none() {
            self.seed_alex_in_acme(Role::OrdinaryMember).await;
        }
        let sam = self.sam.as_ref().expect("sam");
        let alex = self.alex.as_ref().expect("alex");
        self.inner
            .appoint_owner(sam, &self.inner.acme.clone(), alex)
            .await
    }

    pub async fn sam_transfers_acme_ownership_to_alex(&self) -> Result<(), RoleError> {
        let sam = self.sam.as_ref().expect("sam");
        let alex = self.alex.as_ref().expect("alex");
        self.inner
            .transfer_owner(sam, &self.inner.acme.clone(), sam, alex)
            .await
    }

    pub async fn super_admin_transfers_acme_ownership_sam_to_alex(&self) -> Result<(), RoleError> {
        let sam = self.sam.as_ref().expect("sam");
        let alex = self.alex.as_ref().expect("alex");
        self.inner
            .transfer_owner(
                &self.inner.super_admin.clone(),
                &self.inner.acme.clone(),
                sam,
                alex,
            )
            .await
    }

    pub async fn super_admin_grants_sam_admin(&self) -> Result<(), RoleError> {
        let sam = self.sam.as_ref().expect("sam");
        self.inner
            .grant_role(
                &self.inner.super_admin.clone(),
                &self.inner.acme.clone(),
                sam,
                Role::Administrator,
            )
            .await
    }

    pub async fn super_admin_removes_sam_admin(&self) -> Result<(), RoleError> {
        let sam = self.sam.as_ref().expect("sam");
        self.inner
            .remove_role(
                &self.inner.super_admin.clone(),
                &self.inner.acme.clone(),
                sam,
                Role::Administrator,
            )
            .await
    }

    pub async fn sam_grants_alex_admin(&self) -> Result<(), RoleError> {
        let sam = self.sam.as_ref().expect("sam");
        let alex = self.alex.as_ref().expect("alex");
        self.inner
            .grant_role(sam, &self.inner.acme.clone(), alex, Role::Administrator)
            .await
    }

    pub async fn sam_removes_alex_admin(&self) -> Result<(), RoleError> {
        let sam = self.sam.as_ref().expect("sam");
        let alex = self.alex.as_ref().expect("alex");
        self.inner
            .remove_role(sam, &self.inner.acme.clone(), alex, Role::Administrator)
            .await
    }
}

/// DSL state for Story 02 Feature 00 scenarios.
pub struct TenantRoleDsl {
    driver: TenantRoleProtocolDriver,
    last_result: Option<Result<(), RoleError>>,
}

/// Async fixture for Story 02 Feature 00.
pub struct SqlCompanyAccessFixture {
    dsl: TenantRoleDsl,
}

impl AsyncFixture for SqlCompanyAccessFixture {
    type ProtocolDriver = TenantRoleProtocolDriver;

    async fn setup() -> Self {
        let driver = TenantRoleProtocolDriver::setup(next_seed()).await;
        let dsl = TenantRoleDsl {
            driver,
            last_result: None,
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

/// Executable specification for Feature 00 of Story 02.
pub struct TenantRoleSpec<'a> {
    dsl: &'a mut TenantRoleDsl,
}

#[allow(clippy::unused_async)]
impl TenantRoleDsl {
    async fn given_sam_is_acme_member(&mut self) {
        self.driver.seed_sam_in_acme(Role::OrdinaryMember).await;
    }

    async fn and_acme_has_no_tenant_owner(&self) {
        assert!(self.driver.verify_acme_has_no_owner().await);
    }

    async fn given_sam_is_sole_acme_tenant_owner(&mut self) {
        self.driver.seed_sam_in_acme(Role::TenantOwner).await;
    }

    async fn given_sam_is_sole_beta_tenant_owner(&mut self) {
        self.driver.seed_sam_in_beta(Role::TenantOwner).await;
    }

    async fn given_sam_is_acme_admin(&mut self) {
        self.driver.seed_sam_in_acme(Role::Administrator).await;
    }

    async fn given_sam_and_alex_are_acme_admins(&mut self) {
        self.driver.seed_sam_in_acme(Role::Administrator).await;
        self.driver.seed_alex_in_acme(Role::Administrator).await;
    }

    async fn and_alex_is_acme_member(&mut self) {
        self.driver.seed_alex_in_acme(Role::OrdinaryMember).await;
    }

    async fn and_alex_cannot_receive_acme_tenant_owner_role(&mut self) {
        self.driver.set_ineligible_alex();
    }

    async fn when_super_admin_appoints_sam_as_acme_tenant_owner(&mut self) {
        self.last_result = Some(self.driver.super_admin_appoints_sam_owner().await);
    }

    async fn when_sam_transfers_acme_ownership_to_alex(&mut self) {
        self.last_result = Some(self.driver.sam_transfers_acme_ownership_to_alex().await);
    }

    async fn when_sam_appoints_alex_as_acme_tenant_owner(&mut self) {
        self.last_result = Some(self.driver.sam_appoints_alex_owner().await);
    }

    async fn when_super_admin_appoints_alex_as_acme_tenant_owner(&mut self) {
        self.last_result = Some(self.driver.super_admin_appoints_alex_owner().await);
    }

    async fn when_super_admin_transfers_acme_ownership_from_sam_to_alex(&mut self) {
        self.last_result = Some(
            self.driver
                .super_admin_transfers_acme_ownership_sam_to_alex()
                .await,
        );
    }

    async fn when_super_admin_grants_sam_acme_admin_role(&mut self) {
        self.last_result = Some(self.driver.super_admin_grants_sam_admin().await);
    }

    async fn when_super_admin_removes_sam_acme_admin_role(&mut self) {
        self.last_result = Some(self.driver.super_admin_removes_sam_admin().await);
    }

    async fn when_sam_tries_to_grant_alex_acme_admin_role(&mut self) {
        self.last_result = Some(self.driver.sam_grants_alex_admin().await);
    }

    async fn when_sam_tries_to_remove_alex_acme_admin_role(&mut self) {
        self.last_result = Some(self.driver.sam_removes_alex_admin().await);
    }

    async fn then_sam_is_sole_acme_tenant_owner(&self) {
        assert_eq!(self.last_result, Some(Ok(())));
        assert!(self.driver.verify_sam_is_sole_acme_owner().await);
        assert!(
            self.driver
                .verify_sam_has_acme_role(Role::TenantOwner)
                .await
        );
    }

    async fn and_sam_has_acme_owner_policy(&self) {
        assert!(self.driver.verify_sam_has_acme_owner_policy().await);
    }

    async fn then_acme_denies_transfer(&self) {
        assert_eq!(self.last_result, Some(Err(RoleError::NotAuthorized)));
    }

    async fn and_sam_is_still_sole_acme_tenant_owner(&self) {
        assert!(self.driver.verify_sam_is_sole_acme_owner().await);
    }

    async fn and_alex_is_still_acme_member(&self) {
        assert!(
            self.driver
                .verify_alex_has_acme_role(Role::OrdinaryMember)
                .await
        );
    }

    async fn then_acme_denies_appointment(&self) {
        assert_eq!(self.last_result, Some(Err(RoleError::NotAuthorized)));
    }

    async fn and_acme_still_has_no_tenant_owner(&self) {
        assert!(self.driver.verify_acme_has_no_owner().await);
    }

    async fn then_acme_rejects_appointment(&self) {
        assert_eq!(self.last_result, Some(Err(RoleError::OwnerAlreadyExists)));
    }

    async fn then_alex_is_sole_acme_tenant_owner(&self) {
        assert_eq!(self.last_result, Some(Ok(())));
        assert!(self.driver.verify_alex_is_sole_acme_owner().await);
    }

    async fn and_alex_has_acme_owner_policy(&self) {
        assert!(self.driver.verify_alex_has_acme_owner_policy().await);
    }

    async fn and_sam_is_acme_member(&self) {
        assert!(
            self.driver
                .verify_sam_has_acme_role(Role::OrdinaryMember)
                .await
        );
    }

    async fn and_sam_has_only_acme_membership_policy(&self) {
        assert!(self.driver.verify_sam_has_only_membership_policy().await);
    }

    async fn then_transfer_fails(&self) {
        assert_eq!(self.last_result, Some(Err(RoleError::TransferFailed)));
    }

    async fn and_sam_keeps_every_acme_owner_policy(&self) {
        assert!(self.driver.verify_sam_is_sole_acme_owner().await);
        assert!(self.driver.verify_sam_has_acme_owner_policy().await);
    }

    async fn and_alex_gains_no_acme_owner_policy(&self) {
        assert!(self.driver.verify_alex_has_no_acme_owner_policy().await);
    }

    async fn then_sam_gains_acme_admin_access(&self) {
        assert_eq!(self.last_result, Some(Ok(())));
        assert!(self.driver.verify_sam_has_admin_access().await);
    }

    async fn then_sam_loses_acme_admin_access(&self) {
        assert_eq!(self.last_result, Some(Ok(())));
        assert!(self.driver.verify_sam_lacks_admin_access().await);
    }

    async fn then_acme_denies_role_change(&self) {
        assert_eq!(self.last_result, Some(Err(RoleError::NotAuthorized)));
    }

    async fn and_alex_remains_acme_member(&self) {
        assert!(
            self.driver
                .verify_alex_has_acme_role(Role::OrdinaryMember)
                .await
        );
    }

    async fn and_alex_remains_acme_admin(&self) {
        assert!(
            self.driver
                .verify_alex_has_acme_role(Role::Administrator)
                .await
        );
    }
}

#[specification(tests = tenant_role_cases, async_fixture)]
impl<'a> TenantRoleSpec<'a> {
    pub(crate) fn new(fixture: &'a mut SqlCompanyAccessFixture) -> Self {
        Self {
            dsl: &mut fixture.dsl,
        }
    }

    /// Scenario 1: The `SuperAdmin` appoints Sam as the Acme `TenantOwner`.
    #[scenario]
    #[valtron::test]
    pub async fn super_admin_appoints_sam_as_acme_tenant_owner(&mut self) {
        self.dsl.given_sam_is_acme_member().await;
        self.dsl.and_acme_has_no_tenant_owner().await;
        self.dsl
            .when_super_admin_appoints_sam_as_acme_tenant_owner()
            .await;
        self.dsl.then_sam_is_sole_acme_tenant_owner().await;
        self.dsl.and_sam_has_acme_owner_policy().await;
    }

    /// Scenario 2: Acme denies a `TenantOwner`'s request to transfer ownership.
    #[scenario]
    #[valtron::test]
    pub async fn acme_denies_tenant_owner_request_to_transfer_ownership(&mut self) {
        self.dsl.given_sam_is_sole_acme_tenant_owner().await;
        self.dsl.and_alex_is_acme_member().await;
        self.dsl.when_sam_transfers_acme_ownership_to_alex().await;
        self.dsl.then_acme_denies_transfer().await;
        self.dsl.and_sam_is_still_sole_acme_tenant_owner().await;
        self.dsl.and_alex_is_still_acme_member().await;
    }

    /// Scenario 3: Acme denies an Admin's request to appoint a `TenantOwner`.
    #[scenario]
    #[valtron::test]
    pub async fn acme_denies_admin_request_to_appoint_tenant_owner(&mut self) {
        self.dsl.given_sam_is_acme_admin().await;
        self.dsl.and_acme_has_no_tenant_owner().await;
        self.dsl.when_sam_appoints_alex_as_acme_tenant_owner().await;
        self.dsl.then_acme_denies_appointment().await;
        self.dsl.and_acme_still_has_no_tenant_owner().await;
    }

    /// Scenario 4: The `SuperAdmin` cannot appoint a second `TenantOwner`.
    #[scenario]
    #[valtron::test]
    pub async fn super_admin_cannot_appoint_second_tenant_owner(&mut self) {
        self.dsl.given_sam_is_sole_acme_tenant_owner().await;
        self.dsl.and_alex_is_acme_member().await;
        self.dsl
            .when_super_admin_appoints_alex_as_acme_tenant_owner()
            .await;
        self.dsl.then_acme_rejects_appointment().await;
        self.dsl.and_sam_is_still_sole_acme_tenant_owner().await;
    }

    /// Scenario 5: The `SuperAdmin` transfers Acme ownership from Sam to Alex.
    #[scenario]
    #[valtron::test]
    pub async fn super_admin_transfers_acme_ownership_from_sam_to_alex(&mut self) {
        self.dsl.given_sam_is_sole_acme_tenant_owner().await;
        self.dsl.and_alex_is_acme_member().await;
        self.dsl
            .when_super_admin_transfers_acme_ownership_from_sam_to_alex()
            .await;
        self.dsl.then_alex_is_sole_acme_tenant_owner().await;
        self.dsl.and_alex_has_acme_owner_policy().await;
        self.dsl.and_sam_is_acme_member().await;
        self.dsl.and_sam_has_only_acme_membership_policy().await;
    }

    /// Scenario 6: A failed transfer leaves the current owner in place.
    #[scenario]
    #[valtron::test]
    pub async fn failed_transfer_leaves_current_owner_in_place(&mut self) {
        self.dsl.given_sam_is_sole_acme_tenant_owner().await;
        self.dsl
            .and_alex_cannot_receive_acme_tenant_owner_role()
            .await;
        self.dsl
            .when_super_admin_transfers_acme_ownership_from_sam_to_alex()
            .await;
        self.dsl.then_transfer_fails().await;
        self.dsl.and_sam_keeps_every_acme_owner_policy().await;
        self.dsl.and_alex_gains_no_acme_owner_policy().await;
    }

    /// Scenario 7: The `SuperAdmin` appoints Sam as an Acme Admin.
    #[scenario]
    #[valtron::test]
    pub async fn super_admin_appoints_sam_as_acme_admin(&mut self) {
        self.dsl.given_sam_is_acme_member().await;
        self.dsl.when_super_admin_grants_sam_acme_admin_role().await;
        self.dsl.then_sam_gains_acme_admin_access().await;
    }

    /// Scenario 8: The `SuperAdmin` removes Sam's Acme Admin role.
    #[scenario]
    #[valtron::test]
    pub async fn super_admin_removes_sam_acme_admin_role(&mut self) {
        self.dsl.given_sam_is_acme_admin().await;
        self.dsl
            .when_super_admin_removes_sam_acme_admin_role()
            .await;
        self.dsl.then_sam_loses_acme_admin_access().await;
    }

    /// Scenario 9: Acme denies an Admin's request to grant a role.
    #[scenario]
    #[valtron::test]
    pub async fn acme_denies_admin_request_to_grant_role(&mut self) {
        self.dsl.given_sam_is_acme_admin().await;
        self.dsl.and_alex_is_acme_member().await;
        self.dsl
            .when_sam_tries_to_grant_alex_acme_admin_role()
            .await;
        self.dsl.then_acme_denies_role_change().await;
        self.dsl.and_alex_remains_acme_member().await;
    }

    /// Scenario 10: Acme denies an Admin's request to remove a role.
    #[scenario]
    #[valtron::test]
    pub async fn acme_denies_admin_request_to_remove_role(&mut self) {
        self.dsl.given_sam_and_alex_are_acme_admins().await;
        self.dsl
            .when_sam_tries_to_remove_alex_acme_admin_role()
            .await;
        self.dsl.then_acme_denies_role_change().await;
        self.dsl.and_alex_remains_acme_admin().await;
    }

    /// Scenario 11: Acme denies a Beta `TenantOwner`'s request to change an Acme role.
    #[scenario]
    #[valtron::test]
    pub async fn acme_denies_beta_tenant_owner_request_to_change_acme_role(&mut self) {
        self.dsl.given_sam_is_sole_beta_tenant_owner().await;
        self.dsl.and_alex_is_acme_member().await;
        self.dsl
            .when_sam_tries_to_grant_alex_acme_admin_role()
            .await;
        self.dsl.then_acme_denies_role_change().await;
        self.dsl.and_alex_remains_acme_member().await;
    }
}

tenant_role_cases!(sql_tenant_roles, SqlCompanyAccessFixture);
