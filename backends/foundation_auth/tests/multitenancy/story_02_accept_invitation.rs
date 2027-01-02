//! Executable specification for Story 02, Feature 02: Accept a tenant invitation.
//!
//! Covers all 13 scenarios from `02-accept-a-company-invitation.md` against the
//! real SQLite + Cedar [`SqlInvitationService`].

use core::future::Future;
use std::sync::atomic::{AtomicU64, Ordering};

use ewe_specs::{scenario, specification, AsyncFixture};
use foundation_auth::accept_company_invitation::{
    AccessDecision, AccountState, InvitationError, InvitationId, InvitationState, MailboxProof,
    ServiceId, SignInMethod,
};
use foundation_auth::company_access::{AccountId, Role};
use foundation_auth::manage_company_members::{EmailAddress, LinkedMethod};
use foundation_auth::ownership::UserId;

use super::protocol_drivers::SqlCompanyAccessProtocolDriver;
use super::valtron;

static SEED_COUNTER: AtomicU64 = AtomicU64::new(260);

fn next_seed() -> u64 {
    SEED_COUNTER.fetch_add(1, Ordering::Relaxed)
}

/// Concrete protocol driver for Story 02 Feature 02.
pub struct InvitationAcceptanceProtocolDriver {
    inner: SqlCompanyAccessProtocolDriver,
    sam: Option<AccountId>,
    alex: Option<AccountId>,
    invitation_id: Option<InvitationId>,
    mailbox_proof: Option<MailboxProof>,
}

impl InvitationAcceptanceProtocolDriver {
    pub async fn setup(seed: u64) -> Self {
        Self {
            inner: SqlCompanyAccessProtocolDriver::setup(seed).await,
            sam: None,
            alex: None,
            invitation_id: None,
            mailbox_proof: None,
        }
    }

    pub async fn sam_invites_alex(&mut self, sender_role: Role, target_role: Role, email: &str) {
        let acme = self.inner.acme.clone();
        let sam = self
            .inner
            .seed_member(&acme, "sam", sender_role, None)
            .await;
        let invite = self
            .inner
            .invite_member(&acme, &sam, EmailAddress::new(email), Some(target_role))
            .await
            .expect("invite");
        let proof = MailboxProof::new(
            &self
                .inner
                .email_stub
                .last_invitation_proof()
                .expect("mailbox proof"),
        );
        self.sam = Some(sam);
        self.invitation_id = Some(invite.id);
        self.mailbox_proof = Some(proof);
    }

    pub async fn seed_accepted_invitation_pending_setup(&mut self, email: &str) {
        self.sam_invites_alex(Role::Administrator, Role::OrdinaryMember, email)
            .await;
        let inv = self.invitation_id.as_ref().expect("invitation").clone();
        let proof = self.mailbox_proof.as_ref().expect("proof").clone();
        let alex = self
            .inner
            .accept_invitation(&inv, Some(&proof))
            .await
            .expect("accept invitation");
        self.alex = Some(alex);
    }

    pub async fn seed_active_alex_with_password(&mut self, email: &str) {
        let acme = self.inner.acme.clone();
        let sam = self
            .inner
            .seed_member(&acme, "sam", Role::Administrator, None)
            .await;
        let alex = self
            .inner
            .onboard_member(
                &acme,
                &sam,
                email,
                Some(Role::OrdinaryMember),
                SqlCompanyAccessProtocolDriver::password_method("ValidPass123!"),
            )
            .await;
        self.sam = Some(sam);
        self.alex = Some(alex);
    }

    pub async fn seed_active_alex_with_google(&mut self, email: &str) {
        let acme = self.inner.acme.clone();
        let sam = self
            .inner
            .seed_member(&acme, "sam", Role::Administrator, None)
            .await;
        self.inner.identity_stub.register(
            "google-code-linked",
            "google-sub-alex-linked",
            "alex.personal@gmail.test",
        );
        let alex = self
            .inner
            .onboard_member(
                &acme,
                &sam,
                email,
                Some(Role::OrdinaryMember),
                SignInMethod::google("google-code-linked"),
            )
            .await;
        self.sam = Some(sam);
        self.alex = Some(alex);
    }

    pub async fn seed_sam_as_sole_acme_owner(&mut self) {
        let acme = self.inner.acme.clone();
        let sam = self
            .inner
            .seed_member(&acme, "sam", Role::TenantOwner, None)
            .await;
        self.sam = Some(sam);
    }

    pub async fn suspend_acme(&self) {
        let acme = self.inner.acme.clone();
        let acme_service = ServiceId::for_tenant(&acme);
        if let Some(actor) = self.alex.as_ref().or(self.sam.as_ref()) {
            assert_eq!(
                self.inner.request_access(&acme, actor, &acme_service).await,
                AccessDecision::Allowed
            );
        }
        self.inner
            .suspend_tenant(&self.inner.super_admin.clone(), &acme)
            .await
            .expect("suspend acme");
    }

    pub async fn verify_alex_has_no_beta_membership(&self) -> bool {
        let alex = self.alex.as_ref().expect("alex");
        !self
            .inner
            .has_role(&self.inner.beta.clone(), alex, Role::OrdinaryMember)
            .await
    }

    pub async fn accept_with_mailbox_proof(&mut self) -> Result<AccountId, InvitationError> {
        let inv = self.invitation_id.as_ref().expect("invitation").clone();
        let proof = self.mailbox_proof.as_ref().expect("proof").clone();
        let res = self.inner.accept_invitation(&inv, Some(&proof)).await;
        if let Ok(ref acc) = res {
            self.alex = Some(acc.clone());
        }
        res
    }

    pub async fn accept_without_mailbox_proof(&self) -> Result<AccountId, InvitationError> {
        let inv = self.invitation_id.as_ref().expect("invitation");
        self.inner.accept_invitation(inv, None).await
    }

    pub async fn accept_and_complete_with_password(&mut self) -> Result<(), InvitationError> {
        let inv = self.invitation_id.as_ref().expect("invitation").clone();
        let proof = self.mailbox_proof.as_ref().expect("proof").clone();
        let alex = self.inner.accept_invitation(&inv, Some(&proof)).await?;
        self.alex = Some(alex.clone());
        self.inner
            .complete_setup(
                &self.inner.acme.clone(),
                &alex,
                SqlCompanyAccessProtocolDriver::password_method("ValidPass123!"),
            )
            .await
    }

    pub async fn complete_password_setup(&self) -> Result<(), InvitationError> {
        let alex = self.alex.as_ref().expect("alex");
        self.inner
            .complete_setup(
                &self.inner.acme.clone(),
                alex,
                SqlCompanyAccessProtocolDriver::password_method("ValidPass123!"),
            )
            .await
    }

    pub async fn complete_google_oidc_setup(&self) -> Result<(), InvitationError> {
        let alex = self.alex.as_ref().expect("alex");
        self.inner.identity_stub.register(
            "google-code-oidc",
            "google-sub-alex-oidc",
            "alex.personal@gmail.test",
        );
        self.inner
            .complete_setup(
                &self.inner.acme.clone(),
                alex,
                SignInMethod::google("google-code-oidc"),
            )
            .await
    }

    pub async fn sam_reads_alex_linked_methods(&self) -> Vec<LinkedMethod> {
        let sam = self.sam.as_ref().expect("sam");
        let alex = self.alex.as_ref().expect("alex");
        self.inner
            .view_linked_methods(&self.inner.acme.clone(), sam, alex)
            .await
            .expect("view methods")
    }

    pub async fn alex_requests_beta_access(&self) -> AccessDecision {
        let alex = self.alex.as_ref().expect("alex");
        self.inner
            .request_access(
                &self.inner.acme.clone(),
                alex,
                &ServiceId::for_tenant(&self.inner.beta.clone()),
            )
            .await
    }

    pub async fn alex_requests_central_admin_access(&self) -> AccessDecision {
        let alex = self.alex.as_ref().expect("alex");
        self.inner
            .request_access(
                &self.inner.acme.clone(),
                alex,
                &ServiceId::central_administration(),
            )
            .await
    }

    pub async fn alex_requests_acme_app_access(&self) -> AccessDecision {
        let alex = self.alex.as_ref().expect("alex");
        let acme = self.inner.acme.clone();
        self.inner
            .request_access(&acme, alex, &ServiceId::for_tenant(&acme))
            .await
    }

    pub async fn sam_requests_acme_app_access(&self) -> AccessDecision {
        let sam = self.sam.as_ref().expect("sam");
        let acme = self.inner.acme.clone();
        self.inner
            .request_access(&acme, sam, &ServiceId::for_tenant(&acme))
            .await
    }

    pub async fn verify_invitation_state(&self, expected: InvitationState) -> bool {
        let inv = self.invitation_id.as_ref().expect("invitation");
        self.inner.invitation_state(inv).await == expected
    }

    pub async fn verify_alex_account_state(&self, expected: AccountState) -> bool {
        let alex = self.alex.as_ref().expect("alex");
        self.inner
            .account_state(&self.inner.acme.clone(), alex)
            .await
            == expected
    }

    pub async fn verify_alex_has_acme_role(&self, role: Role) -> bool {
        let alex = self.alex.as_ref().expect("alex");
        self.inner
            .has_role(&self.inner.acme.clone(), alex, role)
            .await
    }

    pub async fn verify_alex_has_no_acme_membership(&self) -> bool {
        let Some(alex) = self.alex.as_ref() else {
            return true;
        };
        let acme = self.inner.acme.clone();
        let has_member = self.inner.has_role(&acme, alex, Role::OrdinaryMember).await;
        let denied = self
            .inner
            .request_access(&acme, alex, &ServiceId::for_tenant(&acme))
            .await
            == AccessDecision::Denied;
        !has_member && denied
    }

    pub async fn verify_sam_is_still_sole_acme_owner(&self) -> bool {
        let owner = self.inner.tenant_owner(&self.inner.acme.clone()).await;
        owner == self.sam
    }

    pub async fn verify_super_admin_retains_central_access(&self) -> bool {
        let super_uid = UserId::new(self.inner.super_admin.as_str());
        self.inner.request_central_admin_access(&super_uid).await == AccessDecision::Allowed
    }
}

/// DSL state for Story 02 Feature 02 scenarios.
pub struct InvitationAcceptanceDsl {
    driver: InvitationAcceptanceProtocolDriver,
    last_accept: Option<Result<AccountId, InvitationError>>,
    last_setup: Option<Result<(), InvitationError>>,
    last_methods: Option<Vec<LinkedMethod>>,
    last_access: Option<AccessDecision>,
}

/// Async fixture for Story 02 Feature 02.
pub struct SqlInvitationAcceptanceFixture {
    dsl: InvitationAcceptanceDsl,
}

impl AsyncFixture for SqlInvitationAcceptanceFixture {
    type ProtocolDriver = InvitationAcceptanceProtocolDriver;

    async fn setup() -> Self {
        let driver = InvitationAcceptanceProtocolDriver::setup(next_seed()).await;
        let dsl = InvitationAcceptanceDsl {
            driver,
            last_accept: None,
            last_setup: None,
            last_methods: None,
            last_access: None,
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

/// Executable specification for Feature 02 of Story 02.
pub struct InvitationAcceptanceSpec<'a> {
    dsl: &'a mut InvitationAcceptanceDsl,
}

#[allow(clippy::unused_async)]
impl InvitationAcceptanceDsl {
    async fn given_sam_has_invited_alex_at_invited_address_to_acme_as_member(&mut self) {
        self.driver
            .sam_invites_alex(Role::Administrator, Role::OrdinaryMember, "alex@acme.test")
            .await;
    }

    async fn given_sam_has_invited_alex_at_invited_address_to_acme_as_admin(&mut self) {
        self.driver
            .sam_invites_alex(Role::TenantOwner, Role::Administrator, "alex@acme.test")
            .await;
    }

    async fn given_alex_has_accepted_acme_invitation_and_sign_in_setup_is_pending(&mut self) {
        self.driver
            .seed_accepted_invitation_pending_setup("alex@acme.test")
            .await;
    }

    async fn given_alex_has_accepted_acme_invitation_at_invited_address_and_setup_is_pending(
        &mut self,
    ) {
        self.driver
            .seed_accepted_invitation_pending_setup("alex.work@acme.test")
            .await;
    }

    async fn given_alex_has_active_acme_member_account_linked_to_username_and_password_method(
        &mut self,
    ) {
        self.driver
            .seed_active_alex_with_password("alex@acme.test")
            .await;
    }

    async fn given_alex_has_active_acme_member_account_linked_to_google_through_openid_connect(
        &mut self,
    ) {
        self.driver
            .seed_active_alex_with_google("alex@acme.test")
            .await;
    }

    async fn given_alex_has_active_acme_member_account(&mut self) {
        self.driver
            .seed_active_alex_with_password("alex@acme.test")
            .await;
    }

    async fn and_alex_has_no_beta_membership(&self) {
        assert!(self.driver.verify_alex_has_no_beta_membership().await);
    }

    async fn given_sam_is_sole_acme_tenant_owner(&mut self) {
        self.driver.seed_sam_as_sole_acme_owner().await;
    }

    async fn and_acme_is_suspended(&self) {
        self.driver.suspend_acme().await;
    }

    async fn when_alex_accepts_acme_invitation_with_proof_of_control_of_invited_address(&mut self) {
        self.last_accept = Some(self.driver.accept_with_mailbox_proof().await);
    }

    async fn when_alex_requests_invitation_acceptance_without_proof_of_mailbox_control(&mut self) {
        self.last_accept = Some(self.driver.accept_without_mailbox_proof().await);
    }

    async fn when_alex_accepts_invitation_and_completes_sign_in_setup_with_password(&mut self) {
        self.last_setup = Some(self.driver.accept_and_complete_with_password().await);
    }

    async fn when_alex_accepts_acme_invitation_with_mailbox_proof(&mut self) {
        self.last_accept = Some(self.driver.accept_with_mailbox_proof().await);
    }

    async fn when_alex_completes_username_and_password_setup_by_setting_password(&mut self) {
        self.last_setup = Some(self.driver.complete_password_setup().await);
    }

    async fn when_alex_completes_setup_with_google_account_at_different_address_through_openid_connect(
        &mut self,
    ) {
        self.last_setup = Some(self.driver.complete_google_oidc_setup().await);
    }

    async fn when_sam_as_acme_administrator_reads_alex_entry_in_member_list(&mut self) {
        self.last_methods = Some(self.driver.sam_reads_alex_linked_methods().await);
    }

    async fn when_alex_requests_access_to_beta_with_acme_account(&mut self) {
        self.last_access = Some(self.driver.alex_requests_beta_access().await);
    }

    async fn when_alex_requests_access_to_central_administration_app_with_acme_account(&mut self) {
        self.last_access = Some(self.driver.alex_requests_central_admin_access().await);
    }

    async fn when_alex_requests_access_to_acme_app(&mut self) {
        self.last_access = Some(self.driver.alex_requests_acme_app_access().await);
    }

    async fn when_sam_requests_access_to_acme_app(&mut self) {
        self.last_access = Some(self.driver.sam_requests_acme_app_access().await);
    }

    async fn then_acme_accepts_invitation(&self) {
        assert!(self.last_accept.as_ref().expect("accept result").is_ok());
        assert!(
            self.driver
                .verify_invitation_state(InvitationState::Accepted)
                .await
        );
    }

    async fn then_acme_denies_acceptance_without_offering_setup_or_granting_membership(&self) {
        assert_eq!(
            self.last_accept,
            Some(Err(InvitationError::MailboxProofRequired))
        );
    }

    async fn and_invitation_remains_pending(&self) {
        assert!(
            self.driver
                .verify_invitation_state(InvitationState::Pending)
                .await
        );
    }

    async fn and_alex_has_no_acme_membership(&self) {
        assert!(self.driver.verify_alex_has_no_acme_membership().await);
    }

    async fn then_acme_activates_alex_acme_member_account(&self) {
        assert_eq!(self.last_setup, Some(Ok(())));
        assert!(
            self.driver
                .verify_alex_account_state(AccountState::Active)
                .await
        );
        assert!(
            self.driver
                .verify_alex_has_acme_role(Role::OrdinaryMember)
                .await
        );
    }

    async fn and_alex_has_no_acme_admin_role(&self) {
        assert!(
            !self
                .driver
                .verify_alex_has_acme_role(Role::Administrator)
                .await
        );
    }

    async fn then_acme_activates_alex_acme_admin_account(&self) {
        assert_eq!(self.last_setup, Some(Ok(())));
        assert!(
            self.driver
                .verify_alex_account_state(AccountState::Active)
                .await
        );
        assert!(
            self.driver
                .verify_alex_has_acme_role(Role::Administrator)
                .await
        );
    }

    async fn and_alex_has_no_acme_tenant_owner_role(&self) {
        assert!(
            !self
                .driver
                .verify_alex_has_acme_role(Role::TenantOwner)
                .await
        );
    }

    async fn then_alex_acme_account_remains_inactive(&self) {
        assert!(self.last_accept.as_ref().expect("accept result").is_ok());
        assert!(
            self.driver
                .verify_alex_account_state(AccountState::Inactive)
                .await
        );
    }

    async fn then_acme_activates_alex_invited_account(&self) {
        assert_eq!(self.last_setup, Some(Ok(())));
        assert!(
            self.driver
                .verify_alex_account_state(AccountState::Active)
                .await
        );
        assert!(
            self.driver
                .verify_alex_has_acme_role(Role::OrdinaryMember)
                .await
        );
    }

    async fn then_acme_shows_alex_linked_username_and_password_method(&self) {
        assert_eq!(
            self.last_methods,
            Some(vec![LinkedMethod::UsernamePassword])
        );
    }

    async fn then_acme_shows_alex_linked_google_method(&self) {
        assert_eq!(self.last_methods, Some(vec![LinkedMethod::Google]));
    }

    async fn then_beta_denies_access(&self) {
        assert_eq!(self.last_access, Some(AccessDecision::Denied));
    }

    async fn then_central_administration_app_denies_access(&self) {
        assert_eq!(self.last_access, Some(AccessDecision::Denied));
    }

    async fn then_acme_app_denies_access(&self) {
        assert_eq!(self.last_access, Some(AccessDecision::Denied));
    }

    async fn and_alex_still_has_acme_member_role(&self) {
        assert!(
            self.driver
                .verify_alex_has_acme_role(Role::OrdinaryMember)
                .await
        );
        assert!(
            self.driver
                .verify_super_admin_retains_central_access()
                .await
        );
    }

    async fn and_sam_still_is_sole_acme_tenant_owner(&self) {
        assert!(self.driver.verify_sam_is_still_sole_acme_owner().await);
    }
}

#[specification(tests = invitation_acceptance_cases, async_fixture)]
impl<'a> InvitationAcceptanceSpec<'a> {
    pub(crate) fn new(fixture: &'a mut SqlInvitationAcceptanceFixture) -> Self {
        Self {
            dsl: &mut fixture.dsl,
        }
    }

    /// Scenario 1: Alex accepts the invitation by proving mailbox control.
    #[scenario]
    #[valtron::test]
    pub async fn alex_accepts_invitation_by_proving_mailbox_control(&mut self) {
        self.dsl
            .given_sam_has_invited_alex_at_invited_address_to_acme_as_member()
            .await;
        self.dsl
            .when_alex_accepts_acme_invitation_with_proof_of_control_of_invited_address()
            .await;
        self.dsl.then_acme_accepts_invitation().await;
    }

    /// Scenario 2: Acme denies invitation acceptance without mailbox proof.
    #[scenario]
    #[valtron::test]
    pub async fn acme_denies_invitation_acceptance_without_mailbox_proof(&mut self) {
        self.dsl
            .given_sam_has_invited_alex_at_invited_address_to_acme_as_member()
            .await;
        self.dsl
            .when_alex_requests_invitation_acceptance_without_proof_of_mailbox_control()
            .await;
        self.dsl
            .then_acme_denies_acceptance_without_offering_setup_or_granting_membership()
            .await;
        self.dsl.and_invitation_remains_pending().await;
        self.dsl.and_alex_has_no_acme_membership().await;
    }

    /// Scenario 3: Alex accepts a Member invitation.
    #[scenario]
    #[valtron::test]
    pub async fn alex_accepts_member_invitation(&mut self) {
        self.dsl
            .given_sam_has_invited_alex_at_invited_address_to_acme_as_member()
            .await;
        self.dsl
            .when_alex_accepts_invitation_and_completes_sign_in_setup_with_password()
            .await;
        self.dsl
            .then_acme_activates_alex_acme_member_account()
            .await;
        self.dsl.and_alex_has_no_acme_admin_role().await;
    }

    /// Scenario 4: Alex accepts an Admin invitation.
    #[scenario]
    #[valtron::test]
    pub async fn alex_accepts_admin_invitation(&mut self) {
        self.dsl
            .given_sam_has_invited_alex_at_invited_address_to_acme_as_admin()
            .await;
        self.dsl
            .when_alex_accepts_invitation_and_completes_sign_in_setup_with_password()
            .await;
        self.dsl.then_acme_activates_alex_acme_admin_account().await;
        self.dsl.and_alex_has_no_acme_tenant_owner_role().await;
    }

    /// Scenario 5: Acceptance alone leaves Alex's account inactive.
    #[scenario]
    #[valtron::test]
    pub async fn acceptance_alone_leaves_alex_account_inactive(&mut self) {
        self.dsl
            .given_sam_has_invited_alex_at_invited_address_to_acme_as_member()
            .await;
        self.dsl
            .when_alex_accepts_acme_invitation_with_mailbox_proof()
            .await;
        self.dsl.then_alex_acme_account_remains_inactive().await;
        self.dsl.and_alex_has_no_acme_membership().await;
    }

    /// Scenario 6: Alex activates the account by setting a password.
    #[scenario]
    #[valtron::test]
    pub async fn alex_activates_account_by_setting_password(&mut self) {
        self.dsl
            .given_alex_has_accepted_acme_invitation_and_sign_in_setup_is_pending()
            .await;
        self.dsl
            .when_alex_completes_username_and_password_setup_by_setting_password()
            .await;
        self.dsl.then_acme_activates_alex_invited_account().await;
    }

    /// Scenario 7: Alex activates the account through `OpenID` Connect.
    #[scenario]
    #[valtron::test]
    pub async fn alex_activates_account_through_open_id_connect(&mut self) {
        self.dsl
            .given_alex_has_accepted_acme_invitation_at_invited_address_and_setup_is_pending()
            .await;
        self.dsl
            .when_alex_completes_setup_with_google_account_at_different_address_through_openid_connect()
            .await;
        self.dsl.then_acme_activates_alex_invited_account().await;
    }

    /// Scenario 8: Sam sees Alex's linked username and password method.
    #[scenario]
    #[valtron::test]
    pub async fn sam_sees_alex_linked_username_and_password_method(&mut self) {
        self.dsl
            .given_alex_has_active_acme_member_account_linked_to_username_and_password_method()
            .await;
        self.dsl
            .when_sam_as_acme_administrator_reads_alex_entry_in_member_list()
            .await;
        self.dsl
            .then_acme_shows_alex_linked_username_and_password_method()
            .await;
    }

    /// Scenario 9: Sam sees Alex's linked Google method.
    #[scenario]
    #[valtron::test]
    pub async fn sam_sees_alex_linked_google_method(&mut self) {
        self.dsl
            .given_alex_has_active_acme_member_account_linked_to_google_through_openid_connect()
            .await;
        self.dsl
            .when_sam_as_acme_administrator_reads_alex_entry_in_member_list()
            .await;
        self.dsl.then_acme_shows_alex_linked_google_method().await;
    }

    /// Scenario 10: Acme membership gives Alex no access to Beta.
    #[scenario]
    #[valtron::test]
    pub async fn acme_membership_gives_alex_no_access_to_beta(&mut self) {
        self.dsl.given_alex_has_active_acme_member_account().await;
        self.dsl.and_alex_has_no_beta_membership().await;
        self.dsl
            .when_alex_requests_access_to_beta_with_acme_account()
            .await;
        self.dsl.then_beta_denies_access().await;
    }

    /// Scenario 11: Acme membership gives Alex no central administration access.
    #[scenario]
    #[valtron::test]
    pub async fn acme_membership_gives_alex_no_central_administration_access(&mut self) {
        self.dsl.given_alex_has_active_acme_member_account().await;
        self.dsl
            .when_alex_requests_access_to_central_administration_app_with_acme_account()
            .await;
        self.dsl
            .then_central_administration_app_denies_access()
            .await;
    }

    /// Scenario 12: A suspended tenant denies a Member's app access.
    #[scenario]
    #[valtron::test]
    pub async fn suspended_tenant_denies_member_app_access(&mut self) {
        self.dsl.given_alex_has_active_acme_member_account().await;
        self.dsl.and_acme_is_suspended().await;
        self.dsl.when_alex_requests_access_to_acme_app().await;
        self.dsl.then_acme_app_denies_access().await;
        self.dsl.and_alex_still_has_acme_member_role().await;
    }

    /// Scenario 13: A suspended tenant denies the `TenantOwner`'s app access.
    #[scenario]
    #[valtron::test]
    pub async fn suspended_tenant_denies_tenant_owner_app_access(&mut self) {
        self.dsl.given_sam_is_sole_acme_tenant_owner().await;
        self.dsl.and_acme_is_suspended().await;
        self.dsl.when_sam_requests_access_to_acme_app().await;
        self.dsl.then_acme_app_denies_access().await;
        self.dsl.and_sam_still_is_sole_acme_tenant_owner().await;
    }
}

invitation_acceptance_cases!(sql_invitation_acceptance, SqlInvitationAcceptanceFixture);
