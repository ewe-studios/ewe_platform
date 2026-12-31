//! Executable specification for Story 02, Feature 01: Manage members within one tenant.
//!
//! Covers all 17 scenarios from `01-manage-company-members.md` against the real
//! SQLite + Cedar [`SqlMemberManagementService`].

use core::future::Future;
use std::sync::atomic::{AtomicU64, Ordering};

use ewe_specs::{scenario, specification, AsyncFixture};
use foundation_auth::accept_company_invitation::AccountState;
use foundation_auth::company_access::{AccountId, Role};
use foundation_auth::manage_company_members::{
    EmailAddress, Invitation, LinkedMethod, MemberError,
};

use super::protocol_drivers::SqlCompanyAccessProtocolDriver;
use super::valtron;

static SEED_COUNTER: AtomicU64 = AtomicU64::new(230);

fn next_seed() -> u64 {
    SEED_COUNTER.fetch_add(1, Ordering::Relaxed)
}

/// Concrete protocol driver for Story 02 Feature 01.
pub struct MemberManagementProtocolDriver {
    inner: SqlCompanyAccessProtocolDriver,
    sam: Option<AccountId>,
    alex: Option<AccountId>,
}

impl MemberManagementProtocolDriver {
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

    pub async fn seed_alex_with_password_in_acme(&mut self) {
        let acme = self.inner.acme.clone();
        self.alex = Some(
            self.inner
                .seed_member(&acme, "alex", Role::OrdinaryMember, Some("AlexPass123!"))
                .await,
        );
    }

    pub async fn revoke_sam_acme_admin(&self) {
        let sam = self.sam.as_ref().expect("sam");
        self.inner
            .remove_role(
                &self.inner.super_admin.clone(),
                &self.inner.acme.clone(),
                sam,
                Role::Administrator,
            )
            .await
            .expect("revoke admin");
    }

    pub async fn sam_invites_alex_to_acme(
        &self,
        email: &str,
        role: Option<Role>,
    ) -> Result<Invitation, MemberError> {
        let sam = self.sam.as_ref().expect("sam");
        self.inner
            .invite_member(
                &self.inner.acme.clone(),
                sam,
                EmailAddress::new(email),
                role,
            )
            .await
    }

    pub async fn sam_requests_alex_linked_methods(&self) -> Result<Vec<LinkedMethod>, MemberError> {
        let sam = self.sam.as_ref().expect("sam");
        let alex = self.alex.as_ref().expect("alex");
        self.inner
            .view_linked_methods(&self.inner.acme.clone(), sam, alex)
            .await
    }

    pub fn sent_invitation_count(&self) -> usize {
        self.inner.email_stub.sent().len()
    }

    pub async fn verify_alex_active_member(&self) -> bool {
        let alex = self.alex.as_ref().expect("alex");
        let has = self
            .inner
            .has_role(&self.inner.acme.clone(), alex, Role::OrdinaryMember)
            .await;
        let state = self
            .inner
            .account_state(&self.inner.acme.clone(), alex)
            .await;
        has && state == AccountState::Active
    }
}

/// DSL state for Story 02 Feature 01 scenarios.
pub struct MemberManagementDsl {
    driver: MemberManagementProtocolDriver,
    last_invite: Option<Result<Invitation, MemberError>>,
    last_methods: Option<Result<Vec<LinkedMethod>, MemberError>>,
}

/// Async fixture for Story 02 Feature 01.
pub struct SqlMemberManagementFixture {
    dsl: MemberManagementDsl,
}

impl AsyncFixture for SqlMemberManagementFixture {
    type ProtocolDriver = MemberManagementProtocolDriver;

    async fn setup() -> Self {
        let driver = MemberManagementProtocolDriver::setup(next_seed()).await;
        let dsl = MemberManagementDsl {
            driver,
            last_invite: None,
            last_methods: None,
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

/// Executable specification for Feature 01 of Story 02.
pub struct MemberManagementSpec<'a> {
    dsl: &'a mut MemberManagementDsl,
}

#[allow(clippy::unused_async)]
impl MemberManagementDsl {
    async fn given_sam_is_acme_admin(&mut self) {
        self.driver.seed_sam_in_acme(Role::Administrator).await;
    }

    async fn given_sam_is_sole_acme_tenant_owner(&mut self) {
        self.driver.seed_sam_in_acme(Role::TenantOwner).await;
    }

    async fn given_sam_is_acme_member(&mut self) {
        self.driver.seed_sam_in_acme(Role::OrdinaryMember).await;
    }

    async fn given_sam_is_acme_admin_and_alex_has_password_linked_to_acme_account(&mut self) {
        self.driver.seed_sam_in_acme(Role::Administrator).await;
        self.driver.seed_alex_with_password_in_acme().await;
    }

    async fn given_sam_is_sole_acme_tenant_owner_and_alex_has_password_linked_to_acme_account(
        &mut self,
    ) {
        self.driver.seed_sam_in_acme(Role::TenantOwner).await;
        self.driver.seed_alex_with_password_in_acme().await;
    }

    async fn given_sam_is_acme_member_and_alex_has_password_linked_to_acme_account(&mut self) {
        self.driver.seed_sam_in_acme(Role::OrdinaryMember).await;
        self.driver.seed_alex_with_password_in_acme().await;
    }

    async fn given_sam_has_lost_acme_admin_role(&mut self) {
        self.driver.seed_sam_in_acme(Role::Administrator).await;
        self.driver.revoke_sam_acme_admin().await;
    }

    async fn given_sam_has_lost_acme_admin_role_and_alex_has_password_linked_to_acme_account(
        &mut self,
    ) {
        self.driver.seed_sam_in_acme(Role::Administrator).await;
        self.driver.seed_alex_with_password_in_acme().await;
        self.driver.revoke_sam_acme_admin().await;
    }

    async fn given_sam_is_beta_admin_with_no_acme_admin_role(&mut self) {
        self.driver.seed_sam_in_beta(Role::Administrator).await;
    }

    async fn given_sam_is_sole_beta_tenant_owner(&mut self) {
        self.driver.seed_sam_in_beta(Role::TenantOwner).await;
    }

    async fn given_sam_is_beta_admin_with_no_acme_admin_role_and_alex_has_password_linked_to_acme_account(
        &mut self,
    ) {
        self.driver.seed_sam_in_beta(Role::Administrator).await;
        self.driver.seed_alex_with_password_in_acme().await;
    }

    async fn given_sam_is_sole_beta_tenant_owner_and_alex_has_password_linked_to_acme_account(
        &mut self,
    ) {
        self.driver.seed_sam_in_beta(Role::TenantOwner).await;
        self.driver.seed_alex_with_password_in_acme().await;
    }

    async fn and_alex_has_active_acme_member_account_with_password_linked_to_it(&mut self) {
        self.driver.seed_alex_with_password_in_acme().await;
    }

    async fn when_sam_invites_alex_at_invited_address_to_acme_without_choosing_role(&mut self) {
        self.last_invite = Some(
            self.driver
                .sam_invites_alex_to_acme("alex-invite@acme.test", None)
                .await,
        );
    }

    async fn when_sam_invites_alex_at_invited_address_to_acme_as_admin(&mut self) {
        self.last_invite = Some(
            self.driver
                .sam_invites_alex_to_acme("alex-admin@acme.test", Some(Role::Administrator))
                .await,
        );
    }

    async fn when_sam_invites_alex_at_invited_address_to_acme_as_member(&mut self) {
        self.last_invite = Some(
            self.driver
                .sam_invites_alex_to_acme("alex-member@acme.test", Some(Role::OrdinaryMember))
                .await,
        );
    }

    async fn when_sam_invites_alex_at_invited_address_to_acme_as_tenant_owner(&mut self) {
        self.last_invite = Some(
            self.driver
                .sam_invites_alex_to_acme("alex-owner@acme.test", Some(Role::TenantOwner))
                .await,
        );
    }

    async fn when_sam_requests_alex_linked_methods_in_acme(&mut self) {
        self.last_methods = Some(self.driver.sam_requests_alex_linked_methods().await);
    }

    async fn then_alex_receives_email_invitation_for_acme_member_access(&self) {
        let invite = self
            .last_invite
            .as_ref()
            .expect("invite result")
            .as_ref()
            .expect("invite succeeds");
        assert_eq!(invite.role, Role::OrdinaryMember);
        assert_eq!(self.driver.sent_invitation_count(), 1);
    }

    async fn then_alex_receives_email_invitation_for_acme_admin_access(&self) {
        let invite = self
            .last_invite
            .as_ref()
            .expect("invite result")
            .as_ref()
            .expect("invite succeeds");
        assert_eq!(invite.role, Role::Administrator);
        assert_eq!(self.driver.sent_invitation_count(), 1);
    }

    async fn then_acme_shows_alex_username_and_password_method(&self) {
        assert_eq!(
            self.last_methods,
            Some(Ok(vec![LinkedMethod::UsernamePassword]))
        );
    }

    async fn then_acme_denies_invitation_request(&self) {
        assert_eq!(self.last_invite, Some(Err(MemberError::NotAuthorized)));
    }

    async fn and_acme_sends_no_invitation(&self) {
        assert_eq!(self.driver.sent_invitation_count(), 0);
    }

    async fn then_acme_denies_linked_method_request(&self) {
        assert_eq!(self.last_methods, Some(Err(MemberError::NotAuthorized)));
    }

    async fn and_alex_is_still_active_acme_member_with_same_role(&self) {
        assert!(self.driver.verify_alex_active_member().await);
    }
}

#[specification(tests = member_management_cases, async_fixture)]
impl<'a> MemberManagementSpec<'a> {
    pub(crate) fn new(fixture: &'a mut SqlMemberManagementFixture) -> Self {
        Self {
            dsl: &mut fixture.dsl,
        }
    }

    /// Scenario 1: An Acme Admin invites Alex as a Member.
    #[scenario]
    #[valtron::test]
    pub async fn acme_admin_invites_alex_as_member(&mut self) {
        self.dsl.given_sam_is_acme_admin().await;
        self.dsl
            .when_sam_invites_alex_at_invited_address_to_acme_without_choosing_role()
            .await;
        self.dsl
            .then_alex_receives_email_invitation_for_acme_member_access()
            .await;
    }

    /// Scenario 2: The Acme `TenantOwner` invites Alex as an Admin.
    #[scenario]
    #[valtron::test]
    pub async fn acme_tenant_owner_invites_alex_as_admin(&mut self) {
        self.dsl.given_sam_is_sole_acme_tenant_owner().await;
        self.dsl
            .when_sam_invites_alex_at_invited_address_to_acme_as_admin()
            .await;
        self.dsl
            .then_alex_receives_email_invitation_for_acme_admin_access()
            .await;
    }

    /// Scenario 3: The Acme `TenantOwner` invites Alex as a Member.
    #[scenario]
    #[valtron::test]
    pub async fn acme_tenant_owner_invites_alex_as_member(&mut self) {
        self.dsl.given_sam_is_sole_acme_tenant_owner().await;
        self.dsl
            .when_sam_invites_alex_at_invited_address_to_acme_as_member()
            .await;
        self.dsl
            .then_alex_receives_email_invitation_for_acme_member_access()
            .await;
    }

    /// Scenario 4: Acme allows a linked method request from an Acme Admin.
    #[scenario]
    #[valtron::test]
    pub async fn acme_allows_linked_method_request_from_acme_admin(&mut self) {
        self.dsl
            .given_sam_is_acme_admin_and_alex_has_password_linked_to_acme_account()
            .await;
        self.dsl
            .when_sam_requests_alex_linked_methods_in_acme()
            .await;
        self.dsl
            .then_acme_shows_alex_username_and_password_method()
            .await;
    }

    /// Scenario 5: Acme allows a linked method request from the Acme `TenantOwner`.
    #[scenario]
    #[valtron::test]
    pub async fn acme_allows_linked_method_request_from_acme_tenant_owner(&mut self) {
        self.dsl
            .given_sam_is_sole_acme_tenant_owner_and_alex_has_password_linked_to_acme_account()
            .await;
        self.dsl
            .when_sam_requests_alex_linked_methods_in_acme()
            .await;
        self.dsl
            .then_acme_shows_alex_username_and_password_method()
            .await;
    }

    /// Scenario 6: Acme denies an invitation request from an Acme Member.
    #[scenario]
    #[valtron::test]
    pub async fn acme_denies_invitation_request_from_acme_member(&mut self) {
        self.dsl.given_sam_is_acme_member().await;
        self.dsl
            .when_sam_invites_alex_at_invited_address_to_acme_as_member()
            .await;
        self.dsl.then_acme_denies_invitation_request().await;
        self.dsl.and_acme_sends_no_invitation().await;
    }

    /// Scenario 7: Acme denies a linked method request from an Acme Member.
    #[scenario]
    #[valtron::test]
    pub async fn acme_denies_linked_method_request_from_acme_member(&mut self) {
        self.dsl
            .given_sam_is_acme_member_and_alex_has_password_linked_to_acme_account()
            .await;
        self.dsl
            .when_sam_requests_alex_linked_methods_in_acme()
            .await;
        self.dsl.then_acme_denies_linked_method_request().await;
    }

    /// Scenario 8: Acme denies an invitation request from a former Acme Admin.
    #[scenario]
    #[valtron::test]
    pub async fn acme_denies_invitation_request_from_former_acme_admin(&mut self) {
        self.dsl.given_sam_has_lost_acme_admin_role().await;
        self.dsl
            .when_sam_invites_alex_at_invited_address_to_acme_as_member()
            .await;
        self.dsl.then_acme_denies_invitation_request().await;
        self.dsl.and_acme_sends_no_invitation().await;
    }

    /// Scenario 9: Acme denies a linked method request from a former Acme Admin.
    #[scenario]
    #[valtron::test]
    pub async fn acme_denies_linked_method_request_from_former_acme_admin(&mut self) {
        self.dsl
            .given_sam_has_lost_acme_admin_role_and_alex_has_password_linked_to_acme_account()
            .await;
        self.dsl
            .when_sam_requests_alex_linked_methods_in_acme()
            .await;
        self.dsl.then_acme_denies_linked_method_request().await;
    }

    /// Scenario 10: Acme denies an Admin's invitation for an Admin.
    #[scenario]
    #[valtron::test]
    pub async fn acme_denies_admin_invitation_for_admin(&mut self) {
        self.dsl.given_sam_is_acme_admin().await;
        self.dsl
            .when_sam_invites_alex_at_invited_address_to_acme_as_admin()
            .await;
        self.dsl.then_acme_denies_invitation_request().await;
        self.dsl.and_acme_sends_no_invitation().await;
    }

    /// Scenario 11: Acme denies an Admin's invitation for the `TenantOwner`.
    #[scenario]
    #[valtron::test]
    pub async fn acme_denies_admin_invitation_for_tenant_owner(&mut self) {
        self.dsl.given_sam_is_acme_admin().await;
        self.dsl
            .when_sam_invites_alex_at_invited_address_to_acme_as_tenant_owner()
            .await;
        self.dsl.then_acme_denies_invitation_request().await;
        self.dsl.and_acme_sends_no_invitation().await;
    }

    /// Scenario 12: Acme denies a `TenantOwner`'s invitation for a second `TenantOwner`.
    #[scenario]
    #[valtron::test]
    pub async fn acme_denies_tenant_owner_invitation_for_second_tenant_owner(&mut self) {
        self.dsl.given_sam_is_sole_acme_tenant_owner().await;
        self.dsl
            .when_sam_invites_alex_at_invited_address_to_acme_as_tenant_owner()
            .await;
        self.dsl.then_acme_denies_invitation_request().await;
        self.dsl.and_acme_sends_no_invitation().await;
    }

    /// Scenario 13: Acme denies an invitation request from a Beta Admin.
    #[scenario]
    #[valtron::test]
    pub async fn acme_denies_invitation_request_from_beta_admin(&mut self) {
        self.dsl
            .given_sam_is_beta_admin_with_no_acme_admin_role()
            .await;
        self.dsl
            .when_sam_invites_alex_at_invited_address_to_acme_as_member()
            .await;
        self.dsl.then_acme_denies_invitation_request().await;
    }

    /// Scenario 14: Acme denies an invitation request from the Beta `TenantOwner`.
    #[scenario]
    #[valtron::test]
    pub async fn acme_denies_invitation_request_from_beta_tenant_owner(&mut self) {
        self.dsl.given_sam_is_sole_beta_tenant_owner().await;
        self.dsl
            .when_sam_invites_alex_at_invited_address_to_acme_as_member()
            .await;
        self.dsl.then_acme_denies_invitation_request().await;
    }

    /// Scenario 15: Acme denies a linked method request from a Beta Admin.
    #[scenario]
    #[valtron::test]
    pub async fn acme_denies_linked_method_request_from_beta_admin(&mut self) {
        self.dsl
            .given_sam_is_beta_admin_with_no_acme_admin_role_and_alex_has_password_linked_to_acme_account()
            .await;
        self.dsl
            .when_sam_requests_alex_linked_methods_in_acme()
            .await;
        self.dsl.then_acme_denies_linked_method_request().await;
    }

    /// Scenario 16: Acme denies a linked method request from the Beta `TenantOwner`.
    #[scenario]
    #[valtron::test]
    pub async fn acme_denies_linked_method_request_from_beta_tenant_owner(&mut self) {
        self.dsl
            .given_sam_is_sole_beta_tenant_owner_and_alex_has_password_linked_to_acme_account()
            .await;
        self.dsl
            .when_sam_requests_alex_linked_methods_in_acme()
            .await;
        self.dsl.then_acme_denies_linked_method_request().await;
    }

    /// Scenario 17: Alex's membership does not change when Sam reads the linked methods.
    #[scenario]
    #[valtron::test]
    pub async fn alex_membership_does_not_change_when_sam_reads_linked_methods(&mut self) {
        self.dsl.given_sam_is_acme_admin().await;
        self.dsl
            .and_alex_has_active_acme_member_account_with_password_linked_to_it()
            .await;
        self.dsl
            .when_sam_requests_alex_linked_methods_in_acme()
            .await;
        self.dsl
            .then_acme_shows_alex_username_and_password_method()
            .await;
        self.dsl
            .and_alex_is_still_active_acme_member_with_same_role()
            .await;
    }
}

member_management_cases!(sql_member_management, SqlMemberManagementFixture);
