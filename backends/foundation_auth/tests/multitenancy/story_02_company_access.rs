//! Executable specifications for Story 02: Company access, member management,
//! and invitation acceptance.
//!
//! Covers:
//! - Feature 00 (`00-company-access.md`): 11 scenarios
//! - Feature 01 (`01-manage-company-members.md`): 17 scenarios
//! - Feature 02 (`02-accept-a-company-invitation.md`): 13 scenarios

use core::future::Future;
use core::ops::{Deref, DerefMut};
use std::sync::atomic::{AtomicU64, Ordering};

use ewe_specs::{scenario, specification, AsyncFixture};
use foundation_auth::accept_company_invitation::{
    AccessDecision, AccountState, InvitationError, InvitationState, MailboxProof, ServiceId,
    SignInMethod,
};
use foundation_auth::company_access::{AccountId, Role, RoleError, TenantPolicy};
use foundation_auth::manage_company_members::{EmailAddress, LinkedMethod, MemberError};
use foundation_auth::ownership::UserId;

use super::protocol_drivers::SqlCompanyAccessProtocolDriver;
use super::valtron;

static SEED_COUNTER: AtomicU64 = AtomicU64::new(200);

fn next_seed() -> u64 {
    SEED_COUNTER.fetch_add(1, Ordering::Relaxed)
}

/// Shared async fixture providing a migrated SQLite + Cedar driver for Story 02.
pub struct SqlCompanyAccessFixture {
    driver: SqlCompanyAccessProtocolDriver,
}

impl AsyncFixture for SqlCompanyAccessFixture {
    type ProtocolDriver = SqlCompanyAccessProtocolDriver;

    async fn setup() -> Self {
        let driver = SqlCompanyAccessProtocolDriver::setup(next_seed()).await;
        Self { driver }
    }

    fn protocol_driver(&mut self) -> &mut Self::ProtocolDriver {
        &mut self.driver
    }

    fn shutdown(self) -> impl Future<Output = ()> {
        core::future::ready(())
    }
}

// ============================================================================
// Feature 00: Manage tenant roles and ownership (11 scenarios)
// ============================================================================

/// Executable specification for Feature 00 of Story 02.
pub struct TenantRoleSpec<'a> {
    driver: &'a mut SqlCompanyAccessProtocolDriver,
}

impl Deref for TenantRoleSpec<'_> {
    type Target = SqlCompanyAccessProtocolDriver;

    fn deref(&self) -> &Self::Target {
        self.driver
    }
}

impl DerefMut for TenantRoleSpec<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.driver
    }
}

#[specification(tests = tenant_role_cases, async_fixture)]
impl<'a> TenantRoleSpec<'a> {
    pub(crate) fn new(fixture: &'a mut SqlCompanyAccessFixture) -> Self {
        Self {
            driver: &mut fixture.driver,
        }
    }

    /// Scenario 1: The `SuperAdmin` appoints Sam as the Acme `TenantOwner`.
    #[scenario]
    #[valtron::test]
    pub async fn super_admin_appoints_sam_as_acme_tenant_owner(&mut self) {
        let sam = self
            .seed_member(&self.acme.clone(), "sam", Role::OrdinaryMember, None)
            .await;
        assert_eq!(self.tenant_owner(&self.acme.clone()).await, None);

        self.appoint_owner(&self.super_admin.clone(), &self.acme.clone(), &sam)
            .await
            .expect("SuperAdmin appoints Sam");

        assert_eq!(
            self.tenant_owner(&self.acme.clone()).await,
            Some(sam.clone())
        );
        assert!(
            self.has_role(&self.acme.clone(), &sam, Role::TenantOwner)
                .await
        );
        let policies = self.policies_of(&self.acme.clone(), &sam).await;
        assert!(policies.contains(&TenantPolicy::Owner));
        assert!(policies.contains(&TenantPolicy::Administration));
        assert!(policies.contains(&TenantPolicy::Membership));
    }

    /// Scenario 2: Acme denies a `TenantOwner`'s request to transfer ownership.
    #[scenario]
    #[valtron::test]
    pub async fn acme_denies_tenant_owner_request_to_transfer_ownership(&mut self) {
        let sam = self
            .seed_member(&self.acme.clone(), "sam", Role::TenantOwner, None)
            .await;
        let alex = self
            .seed_member(&self.acme.clone(), "alex", Role::OrdinaryMember, None)
            .await;

        let res = self
            .transfer_owner(&sam, &self.acme.clone(), &sam, &alex)
            .await;
        assert_eq!(res, Err(RoleError::NotAuthorized));
        assert_eq!(self.tenant_owner(&self.acme.clone()).await, Some(sam));
        assert!(
            self.has_role(&self.acme.clone(), &alex, Role::OrdinaryMember)
                .await
        );
    }

    /// Scenario 3: Acme denies an Admin's request to appoint a `TenantOwner`.
    #[scenario]
    #[valtron::test]
    pub async fn acme_denies_admin_request_to_appoint_tenant_owner(&mut self) {
        let sam = self
            .seed_member(&self.acme.clone(), "sam", Role::Administrator, None)
            .await;
        let alex = self
            .seed_member(&self.acme.clone(), "alex", Role::OrdinaryMember, None)
            .await;

        let res = self.appoint_owner(&sam, &self.acme.clone(), &alex).await;
        assert_eq!(res, Err(RoleError::NotAuthorized));
        assert_eq!(self.tenant_owner(&self.acme.clone()).await, None);
    }

    /// Scenario 4: The `SuperAdmin` cannot appoint a second `TenantOwner`.
    #[scenario]
    #[valtron::test]
    pub async fn super_admin_cannot_appoint_second_tenant_owner(&mut self) {
        let sam = self
            .seed_member(&self.acme.clone(), "sam", Role::TenantOwner, None)
            .await;
        let alex = self
            .seed_member(&self.acme.clone(), "alex", Role::OrdinaryMember, None)
            .await;

        let res = self
            .appoint_owner(&self.super_admin.clone(), &self.acme.clone(), &alex)
            .await;
        assert_eq!(res, Err(RoleError::OwnerAlreadyExists));
        assert_eq!(self.tenant_owner(&self.acme.clone()).await, Some(sam));
    }

    /// Scenario 5: The `SuperAdmin` transfers Acme ownership from Sam to Alex.
    #[scenario]
    #[valtron::test]
    pub async fn super_admin_transfers_acme_ownership_from_sam_to_alex(&mut self) {
        let sam = self
            .seed_member(&self.acme.clone(), "sam", Role::TenantOwner, None)
            .await;
        let alex = self
            .seed_member(&self.acme.clone(), "alex", Role::OrdinaryMember, None)
            .await;

        self.transfer_owner(&self.super_admin.clone(), &self.acme.clone(), &sam, &alex)
            .await
            .expect("atomic transfer succeeds");

        assert_eq!(
            self.tenant_owner(&self.acme.clone()).await,
            Some(alex.clone())
        );
        let alex_policies = self.policies_of(&self.acme.clone(), &alex).await;
        assert!(alex_policies.contains(&TenantPolicy::Owner));
        assert!(alex_policies.contains(&TenantPolicy::Administration));
        assert!(alex_policies.contains(&TenantPolicy::Membership));

        assert!(
            self.has_role(&self.acme.clone(), &sam, Role::OrdinaryMember)
                .await
        );
        let sam_policies = self.policies_of(&self.acme.clone(), &sam).await;
        assert_eq!(sam_policies, vec![TenantPolicy::Membership]);
    }

    /// Scenario 6: A failed transfer leaves the current owner in place.
    #[scenario]
    #[valtron::test]
    pub async fn failed_transfer_leaves_current_owner_in_place(&mut self) {
        let sam = self
            .seed_member(&self.acme.clone(), "sam", Role::TenantOwner, None)
            .await;
        // Alex belongs to Beta, not Acme, so Alex cannot receive the Acme TenantOwner role.
        let alex_outside = AccountId::new("alex-ineligible");

        let res = self
            .transfer_owner(
                &self.super_admin.clone(),
                &self.acme.clone(),
                &sam,
                &alex_outside,
            )
            .await;
        assert_eq!(res, Err(RoleError::TransferFailed));
        assert_eq!(
            self.tenant_owner(&self.acme.clone()).await,
            Some(sam.clone())
        );
        let sam_policies = self.policies_of(&self.acme.clone(), &sam).await;
        assert!(sam_policies.contains(&TenantPolicy::Owner));
        assert!(sam_policies.contains(&TenantPolicy::Administration));
        assert!(sam_policies.contains(&TenantPolicy::Membership));
        assert_eq!(
            self.policies_of(&self.acme.clone(), &alex_outside).await,
            Vec::new()
        );
    }

    /// Scenario 7: The `SuperAdmin` appoints Sam as an Acme Admin.
    #[scenario]
    #[valtron::test]
    pub async fn super_admin_appoints_sam_as_acme_admin(&mut self) {
        let sam = self
            .seed_member(&self.acme.clone(), "sam", Role::OrdinaryMember, None)
            .await;

        self.grant_role(
            &self.super_admin.clone(),
            &self.acme.clone(),
            &sam,
            Role::Administrator,
        )
        .await
        .expect("grant admin");

        assert!(
            self.has_role(&self.acme.clone(), &sam, Role::Administrator)
                .await
        );
        let policies = self.policies_of(&self.acme.clone(), &sam).await;
        assert!(policies.contains(&TenantPolicy::Administration));
        assert!(!policies.contains(&TenantPolicy::Owner));
    }

    /// Scenario 8: The `SuperAdmin` removes Sam's Acme Admin role.
    #[scenario]
    #[valtron::test]
    pub async fn super_admin_removes_sam_acme_admin_role(&mut self) {
        let sam = self
            .seed_member(&self.acme.clone(), "sam", Role::Administrator, None)
            .await;

        self.remove_role(
            &self.super_admin.clone(),
            &self.acme.clone(),
            &sam,
            Role::Administrator,
        )
        .await
        .expect("remove admin");

        assert!(
            !self
                .has_role(&self.acme.clone(), &sam, Role::Administrator)
                .await
        );
        let policies = self.policies_of(&self.acme.clone(), &sam).await;
        assert!(!policies.contains(&TenantPolicy::Administration));
    }

    /// Scenario 9: Acme denies an Admin's request to grant a role.
    #[scenario]
    #[valtron::test]
    pub async fn acme_denies_admin_request_to_grant_role(&mut self) {
        let sam = self
            .seed_member(&self.acme.clone(), "sam", Role::Administrator, None)
            .await;
        let alex = self
            .seed_member(&self.acme.clone(), "alex", Role::OrdinaryMember, None)
            .await;

        let res = self
            .grant_role(&sam, &self.acme.clone(), &alex, Role::Administrator)
            .await;
        assert_eq!(res, Err(RoleError::NotAuthorized));
        assert!(
            self.has_role(&self.acme.clone(), &alex, Role::OrdinaryMember)
                .await
        );
    }

    /// Scenario 10: Acme denies an Admin's request to remove a role.
    #[scenario]
    #[valtron::test]
    pub async fn acme_denies_admin_request_to_remove_role(&mut self) {
        let sam = self
            .seed_member(&self.acme.clone(), "sam", Role::Administrator, None)
            .await;
        let alex = self
            .seed_member(&self.acme.clone(), "alex", Role::Administrator, None)
            .await;

        let res = self
            .remove_role(&sam, &self.acme.clone(), &alex, Role::Administrator)
            .await;
        assert_eq!(res, Err(RoleError::NotAuthorized));
        assert!(
            self.has_role(&self.acme.clone(), &alex, Role::Administrator)
                .await
        );
    }

    /// Scenario 11: Acme denies a Beta `TenantOwner`'s request to change an Acme role.
    #[scenario]
    #[valtron::test]
    pub async fn acme_denies_beta_tenant_owner_request_to_change_acme_role(&mut self) {
        let sam = self
            .seed_member(&self.beta.clone(), "sam", Role::TenantOwner, None)
            .await;
        let alex = self
            .seed_member(&self.acme.clone(), "alex", Role::OrdinaryMember, None)
            .await;

        let res = self
            .grant_role(&sam, &self.acme.clone(), &alex, Role::Administrator)
            .await;
        assert_eq!(res, Err(RoleError::NotAuthorized));
        assert!(
            self.has_role(&self.acme.clone(), &alex, Role::OrdinaryMember)
                .await
        );
    }
}

tenant_role_cases!(sql_tenant_roles, SqlCompanyAccessFixture);

// ============================================================================
// Feature 01: Manage members within one tenant (17 scenarios)
// ============================================================================

/// Executable specification for Feature 01 of Story 02.
pub struct MemberManagementSpec<'a> {
    driver: &'a mut SqlCompanyAccessProtocolDriver,
}

impl Deref for MemberManagementSpec<'_> {
    type Target = SqlCompanyAccessProtocolDriver;

    fn deref(&self) -> &Self::Target {
        self.driver
    }
}

impl DerefMut for MemberManagementSpec<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.driver
    }
}

#[specification(tests = member_management_cases, async_fixture)]
impl<'a> MemberManagementSpec<'a> {
    pub(crate) fn new(fixture: &'a mut SqlCompanyAccessFixture) -> Self {
        Self {
            driver: &mut fixture.driver,
        }
    }

    /// Scenario 1: An Acme Admin invites Alex as a Member (default role).
    #[scenario]
    #[valtron::test]
    pub async fn acme_admin_invites_alex_as_member_by_default(&mut self) {
        let sam = self
            .seed_member(&self.acme.clone(), "sam", Role::Administrator, None)
            .await;
        let invite = self
            .invite_member(
                &self.acme.clone(),
                &sam,
                EmailAddress::new("alex-invite@acme.test"),
                None,
            )
            .await
            .expect("invite succeeds");

        assert_eq!(invite.role, Role::OrdinaryMember);
        assert_eq!(self.email_stub.sent().len(), 1);
    }

    /// Scenario 2: The Acme `TenantOwner` invites Alex as an Admin.
    #[scenario]
    #[valtron::test]
    pub async fn acme_tenant_owner_invites_alex_as_admin(&mut self) {
        let sam = self
            .seed_member(&self.acme.clone(), "sam", Role::TenantOwner, None)
            .await;
        let invite = self
            .invite_member(
                &self.acme.clone(),
                &sam,
                EmailAddress::new("alex-admin@acme.test"),
                Some(Role::Administrator),
            )
            .await
            .expect("owner invites admin");

        assert_eq!(invite.role, Role::Administrator);
        assert_eq!(self.email_stub.sent().len(), 1);
    }

    /// Scenario 3: The Acme `TenantOwner` invites Alex as a Member.
    #[scenario]
    #[valtron::test]
    pub async fn acme_tenant_owner_invites_alex_as_member(&mut self) {
        let sam = self
            .seed_member(&self.acme.clone(), "sam", Role::TenantOwner, None)
            .await;
        let invite = self
            .invite_member(
                &self.acme.clone(),
                &sam,
                EmailAddress::new("alex-member@acme.test"),
                Some(Role::OrdinaryMember),
            )
            .await
            .expect("owner invites member");

        assert_eq!(invite.role, Role::OrdinaryMember);
        assert_eq!(self.email_stub.sent().len(), 1);
    }

    /// Scenario 4: Acme allows a linked method request from an Acme Admin.
    #[scenario]
    #[valtron::test]
    pub async fn acme_allows_linked_method_request_from_acme_admin(&mut self) {
        let sam = self
            .seed_member(&self.acme.clone(), "sam", Role::Administrator, None)
            .await;
        let alex = self
            .seed_member(
                &self.acme.clone(),
                "alex",
                Role::OrdinaryMember,
                Some("AlexPass123!"),
            )
            .await;

        let methods = self
            .view_linked_methods(&self.acme.clone(), &sam, &alex)
            .await
            .expect("admin sees linked methods");
        assert_eq!(methods, vec![LinkedMethod::UsernamePassword]);
    }

    /// Scenario 5: Acme allows a linked method request from the Acme `TenantOwner`.
    #[scenario]
    #[valtron::test]
    pub async fn acme_allows_linked_method_request_from_acme_tenant_owner(&mut self) {
        let sam = self
            .seed_member(&self.acme.clone(), "sam", Role::TenantOwner, None)
            .await;
        let alex = self
            .seed_member(
                &self.acme.clone(),
                "alex",
                Role::OrdinaryMember,
                Some("AlexPass123!"),
            )
            .await;

        let methods = self
            .view_linked_methods(&self.acme.clone(), &sam, &alex)
            .await
            .expect("owner sees linked methods");
        assert_eq!(methods, vec![LinkedMethod::UsernamePassword]);
    }

    /// Scenario 6: Acme denies an invitation request from an Acme Member.
    #[scenario]
    #[valtron::test]
    pub async fn acme_denies_invitation_request_from_acme_member(&mut self) {
        let sam = self
            .seed_member(&self.acme.clone(), "sam", Role::OrdinaryMember, None)
            .await;
        let res = self
            .invite_member(
                &self.acme.clone(),
                &sam,
                EmailAddress::new("alex@acme.test"),
                Some(Role::OrdinaryMember),
            )
            .await;

        assert_eq!(res, Err(MemberError::NotAuthorized));
        assert_eq!(self.email_stub.sent().len(), 0);
    }

    /// Scenario 7: Acme denies a linked method request from an Acme Member.
    #[scenario]
    #[valtron::test]
    pub async fn acme_denies_linked_method_request_from_acme_member(&mut self) {
        let sam = self
            .seed_member(&self.acme.clone(), "sam", Role::OrdinaryMember, None)
            .await;
        let alex = self
            .seed_member(
                &self.acme.clone(),
                "alex",
                Role::OrdinaryMember,
                Some("AlexPass123!"),
            )
            .await;

        let res = self
            .view_linked_methods(&self.acme.clone(), &sam, &alex)
            .await;
        assert_eq!(res, Err(MemberError::NotAuthorized));
    }

    /// Scenario 8: Acme denies an invitation request from a former Acme Admin.
    #[scenario]
    #[valtron::test]
    pub async fn acme_denies_invitation_request_from_former_acme_admin(&mut self) {
        let sam = self
            .seed_member(&self.acme.clone(), "sam", Role::Administrator, None)
            .await;
        self.remove_role(
            &self.super_admin.clone(),
            &self.acme.clone(),
            &sam,
            Role::Administrator,
        )
        .await
        .expect("revoke admin");

        let res = self
            .invite_member(
                &self.acme.clone(),
                &sam,
                EmailAddress::new("alex@acme.test"),
                Some(Role::OrdinaryMember),
            )
            .await;
        assert_eq!(res, Err(MemberError::NotAuthorized));
        assert_eq!(self.email_stub.sent().len(), 0);
    }

    /// Scenario 9: Acme denies a linked method request from a former Acme Admin.
    #[scenario]
    #[valtron::test]
    pub async fn acme_denies_linked_method_request_from_former_acme_admin(&mut self) {
        let sam = self
            .seed_member(&self.acme.clone(), "sam", Role::Administrator, None)
            .await;
        let alex = self
            .seed_member(
                &self.acme.clone(),
                "alex",
                Role::OrdinaryMember,
                Some("AlexPass123!"),
            )
            .await;
        self.remove_role(
            &self.super_admin.clone(),
            &self.acme.clone(),
            &sam,
            Role::Administrator,
        )
        .await
        .expect("revoke admin");

        let res = self
            .view_linked_methods(&self.acme.clone(), &sam, &alex)
            .await;
        assert_eq!(res, Err(MemberError::NotAuthorized));
    }

    /// Scenario 10: Acme denies an Admin's invitation for an Admin.
    #[scenario]
    #[valtron::test]
    pub async fn acme_denies_admin_invitation_for_admin(&mut self) {
        let sam = self
            .seed_member(&self.acme.clone(), "sam", Role::Administrator, None)
            .await;
        let res = self
            .invite_member(
                &self.acme.clone(),
                &sam,
                EmailAddress::new("alex@acme.test"),
                Some(Role::Administrator),
            )
            .await;
        assert_eq!(res, Err(MemberError::NotAuthorized));
        assert_eq!(self.email_stub.sent().len(), 0);
    }

    /// Scenario 11: Acme denies an Admin's invitation for the `TenantOwner`.
    #[scenario]
    #[valtron::test]
    pub async fn acme_denies_admin_invitation_for_tenant_owner(&mut self) {
        let sam = self
            .seed_member(&self.acme.clone(), "sam", Role::Administrator, None)
            .await;
        let res = self
            .invite_member(
                &self.acme.clone(),
                &sam,
                EmailAddress::new("alex@acme.test"),
                Some(Role::TenantOwner),
            )
            .await;
        assert_eq!(res, Err(MemberError::NotAuthorized));
        assert_eq!(self.email_stub.sent().len(), 0);
    }

    /// Scenario 12: Acme denies a `TenantOwner`'s invitation for a second `TenantOwner`.
    #[scenario]
    #[valtron::test]
    pub async fn acme_denies_tenant_owner_invitation_for_second_tenant_owner(&mut self) {
        let sam = self
            .seed_member(&self.acme.clone(), "sam", Role::TenantOwner, None)
            .await;
        let res = self
            .invite_member(
                &self.acme.clone(),
                &sam,
                EmailAddress::new("alex@acme.test"),
                Some(Role::TenantOwner),
            )
            .await;
        assert_eq!(res, Err(MemberError::NotAuthorized));
        assert_eq!(self.email_stub.sent().len(), 0);
    }

    /// Scenario 13: Acme denies an invitation request from a Beta Admin.
    #[scenario]
    #[valtron::test]
    pub async fn acme_denies_invitation_request_from_beta_admin(&mut self) {
        let sam = self
            .seed_member(&self.beta.clone(), "sam", Role::Administrator, None)
            .await;
        let res = self
            .invite_member(
                &self.acme.clone(),
                &sam,
                EmailAddress::new("alex@acme.test"),
                Some(Role::OrdinaryMember),
            )
            .await;
        assert_eq!(res, Err(MemberError::NotAuthorized));
    }

    /// Scenario 14: Acme denies an invitation request from the Beta `TenantOwner`.
    #[scenario]
    #[valtron::test]
    pub async fn acme_denies_invitation_request_from_beta_tenant_owner(&mut self) {
        let sam = self
            .seed_member(&self.beta.clone(), "sam", Role::TenantOwner, None)
            .await;
        let res = self
            .invite_member(
                &self.acme.clone(),
                &sam,
                EmailAddress::new("alex@acme.test"),
                Some(Role::OrdinaryMember),
            )
            .await;
        assert_eq!(res, Err(MemberError::NotAuthorized));
    }

    /// Scenario 15: Acme denies a linked method request from a Beta Admin.
    #[scenario]
    #[valtron::test]
    pub async fn acme_denies_linked_method_request_from_beta_admin(&mut self) {
        let sam = self
            .seed_member(&self.beta.clone(), "sam", Role::Administrator, None)
            .await;
        let alex = self
            .seed_member(
                &self.acme.clone(),
                "alex",
                Role::OrdinaryMember,
                Some("AlexPass123!"),
            )
            .await;

        let res = self
            .view_linked_methods(&self.acme.clone(), &sam, &alex)
            .await;
        assert_eq!(res, Err(MemberError::NotAuthorized));
    }

    /// Scenario 16: Acme denies a linked method request from the Beta `TenantOwner`.
    #[scenario]
    #[valtron::test]
    pub async fn acme_denies_linked_method_request_from_beta_tenant_owner(&mut self) {
        let sam = self
            .seed_member(&self.beta.clone(), "sam", Role::TenantOwner, None)
            .await;
        let alex = self
            .seed_member(
                &self.acme.clone(),
                "alex",
                Role::OrdinaryMember,
                Some("AlexPass123!"),
            )
            .await;

        let res = self
            .view_linked_methods(&self.acme.clone(), &sam, &alex)
            .await;
        assert_eq!(res, Err(MemberError::NotAuthorized));
    }

    /// Scenario 17: Alex's membership does not change when Sam reads the linked methods.
    #[scenario]
    #[valtron::test]
    pub async fn reading_linked_methods_changes_no_membership(&mut self) {
        let sam = self
            .seed_member(&self.acme.clone(), "sam", Role::Administrator, None)
            .await;
        let alex = self
            .seed_member(
                &self.acme.clone(),
                "alex",
                Role::OrdinaryMember,
                Some("AlexPass123!"),
            )
            .await;

        let methods = self
            .view_linked_methods(&self.acme.clone(), &sam, &alex)
            .await
            .expect("view linked methods");
        assert_eq!(methods, vec![LinkedMethod::UsernamePassword]);
        assert!(
            self.has_role(&self.acme.clone(), &alex, Role::OrdinaryMember)
                .await
        );
        assert_eq!(
            self.account_state(&self.acme.clone(), &alex).await,
            AccountState::Active
        );
    }
}

member_management_cases!(sql_member_management, SqlCompanyAccessFixture);

// ============================================================================
// Feature 02: Accept a tenant invitation (13 scenarios)
// ============================================================================

/// Executable specification for Feature 02 of Story 02.
pub struct InvitationAcceptanceSpec<'a> {
    driver: &'a mut SqlCompanyAccessProtocolDriver,
}

impl Deref for InvitationAcceptanceSpec<'_> {
    type Target = SqlCompanyAccessProtocolDriver;

    fn deref(&self) -> &Self::Target {
        self.driver
    }
}

impl DerefMut for InvitationAcceptanceSpec<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.driver
    }
}

#[specification(tests = invitation_acceptance_cases, async_fixture)]
impl<'a> InvitationAcceptanceSpec<'a> {
    pub(crate) fn new(fixture: &'a mut SqlCompanyAccessFixture) -> Self {
        Self {
            driver: &mut fixture.driver,
        }
    }

    /// Scenario 1: Alex accepts the invitation by proving mailbox control.
    #[scenario]
    #[valtron::test]
    pub async fn alex_accepts_invitation_by_proving_mailbox_control(&mut self) {
        let sam = self
            .seed_member(&self.acme.clone(), "sam", Role::Administrator, None)
            .await;
        let invite = self
            .invite_member(
                &self.acme.clone(),
                &sam,
                EmailAddress::new("alex1@acme.test"),
                Some(Role::OrdinaryMember),
            )
            .await
            .expect("invite");
        let proof = MailboxProof::new(
            &self
                .email_stub
                .last_invitation_proof()
                .expect("mailbox proof"),
        );

        let _account = self
            .accept_invitation(&invite.id, Some(&proof))
            .await
            .expect("accept invitation");
        assert_eq!(
            self.invitation_state(&invite.id).await,
            InvitationState::Accepted
        );
    }

    /// Scenario 2: Acme denies invitation acceptance without mailbox proof.
    #[scenario]
    #[valtron::test]
    pub async fn acme_denies_invitation_acceptance_without_mailbox_proof(&mut self) {
        let sam = self
            .seed_member(&self.acme.clone(), "sam", Role::Administrator, None)
            .await;
        let invite = self
            .invite_member(
                &self.acme.clone(),
                &sam,
                EmailAddress::new("alex2@acme.test"),
                Some(Role::OrdinaryMember),
            )
            .await
            .expect("invite");

        let res = self.accept_invitation(&invite.id, None).await;
        assert_eq!(res, Err(InvitationError::MailboxProofRequired));
        assert_eq!(
            self.invitation_state(&invite.id).await,
            InvitationState::Pending
        );
    }

    /// Scenario 3: Alex accepts a Member invitation.
    #[scenario]
    #[valtron::test]
    pub async fn alex_accepts_member_invitation(&mut self) {
        let sam = self
            .seed_member(&self.acme.clone(), "sam", Role::Administrator, None)
            .await;
        let alex = self
            .onboard_member(
                &self.acme.clone(),
                &sam,
                "alex3@acme.test",
                Some(Role::OrdinaryMember),
                SqlCompanyAccessProtocolDriver::password_method("ValidPass123!"),
            )
            .await;

        assert_eq!(
            self.account_state(&self.acme.clone(), &alex).await,
            AccountState::Active
        );
        assert!(
            self.has_role(&self.acme.clone(), &alex, Role::OrdinaryMember)
                .await
        );
        assert!(
            !self
                .has_role(&self.acme.clone(), &alex, Role::Administrator)
                .await
        );
    }

    /// Scenario 4: Alex accepts an Admin invitation.
    #[scenario]
    #[valtron::test]
    pub async fn alex_accepts_admin_invitation(&mut self) {
        let sam = self
            .seed_member(&self.acme.clone(), "sam", Role::TenantOwner, None)
            .await;
        let alex = self
            .onboard_member(
                &self.acme.clone(),
                &sam,
                "alex4@acme.test",
                Some(Role::Administrator),
                SqlCompanyAccessProtocolDriver::password_method("ValidPass123!"),
            )
            .await;

        assert_eq!(
            self.account_state(&self.acme.clone(), &alex).await,
            AccountState::Active
        );
        assert!(
            self.has_role(&self.acme.clone(), &alex, Role::Administrator)
                .await
        );
        assert!(
            !self
                .has_role(&self.acme.clone(), &alex, Role::TenantOwner)
                .await
        );
    }

    /// Scenario 5: Acceptance alone leaves Alex's account inactive.
    #[scenario]
    #[valtron::test]
    pub async fn acceptance_alone_leaves_alex_account_inactive(&mut self) {
        let sam = self
            .seed_member(&self.acme.clone(), "sam", Role::Administrator, None)
            .await;
        let invite = self
            .invite_member(
                &self.acme.clone(),
                &sam,
                EmailAddress::new("alex5@acme.test"),
                Some(Role::OrdinaryMember),
            )
            .await
            .expect("invite");
        let proof = MailboxProof::new(
            &self
                .email_stub
                .last_invitation_proof()
                .expect("mailbox proof"),
        );

        let alex = self
            .accept_invitation(&invite.id, Some(&proof))
            .await
            .expect("accept");
        assert_eq!(
            self.account_state(&self.acme.clone(), &alex).await,
            AccountState::Inactive
        );
        assert!(
            !self
                .has_role(&self.acme.clone(), &alex, Role::OrdinaryMember)
                .await
        );
        assert_eq!(
            self.request_access(
                &self.acme.clone(),
                &alex,
                &ServiceId::for_tenant(&self.acme.clone()),
            )
            .await,
            AccessDecision::Denied
        );
    }

    /// Scenario 6: Alex activates the account by setting a password.
    #[scenario]
    #[valtron::test]
    pub async fn alex_activates_account_by_setting_password(&mut self) {
        let sam = self
            .seed_member(&self.acme.clone(), "sam", Role::Administrator, None)
            .await;
        let invite = self
            .invite_member(
                &self.acme.clone(),
                &sam,
                EmailAddress::new("alex6@acme.test"),
                Some(Role::OrdinaryMember),
            )
            .await
            .expect("invite");
        let proof = MailboxProof::new(
            &self
                .email_stub
                .last_invitation_proof()
                .expect("mailbox proof"),
        );
        let alex = self
            .accept_invitation(&invite.id, Some(&proof))
            .await
            .expect("accept");

        self.complete_setup(
            &self.acme.clone(),
            &alex,
            SqlCompanyAccessProtocolDriver::password_method("ValidPass123!"),
        )
        .await
        .expect("complete password setup");

        assert_eq!(
            self.account_state(&self.acme.clone(), &alex).await,
            AccountState::Active
        );
    }

    /// Scenario 7: Alex activates the account through `OpenID` Connect with a different email.
    #[scenario]
    #[valtron::test]
    pub async fn alex_activates_account_through_oidc(&mut self) {
        let sam = self
            .seed_member(&self.acme.clone(), "sam", Role::Administrator, None)
            .await;
        self.identity_stub.register(
            "google-code-7",
            "google-sub-alex-7",
            "alex.personal@gmail.test",
        );

        let alex = self
            .onboard_member(
                &self.acme.clone(),
                &sam,
                "alex.work@acme.test",
                Some(Role::OrdinaryMember),
                SignInMethod::google("google-code-7"),
            )
            .await;

        assert_eq!(
            self.account_state(&self.acme.clone(), &alex).await,
            AccountState::Active
        );
        assert!(
            self.has_role(&self.acme.clone(), &alex, Role::OrdinaryMember)
                .await
        );
    }

    /// Scenario 8: Sam sees Alex's linked username and password method.
    #[scenario]
    #[valtron::test]
    pub async fn sam_sees_alex_linked_username_and_password_method(&mut self) {
        let sam = self
            .seed_member(&self.acme.clone(), "sam", Role::Administrator, None)
            .await;
        let alex = self
            .onboard_member(
                &self.acme.clone(),
                &sam,
                "alex8@acme.test",
                Some(Role::OrdinaryMember),
                SqlCompanyAccessProtocolDriver::password_method("ValidPass123!"),
            )
            .await;

        let methods = self
            .view_linked_methods(&self.acme.clone(), &sam, &alex)
            .await
            .expect("view methods");
        assert_eq!(methods, vec![LinkedMethod::UsernamePassword]);
    }

    /// Scenario 9: Sam sees Alex's linked Google method.
    #[scenario]
    #[valtron::test]
    pub async fn sam_sees_alex_linked_google_method(&mut self) {
        let sam = self
            .seed_member(&self.acme.clone(), "sam", Role::Administrator, None)
            .await;
        self.identity_stub.register(
            "google-code-9",
            "google-sub-alex-9",
            "alex9.personal@gmail.test",
        );
        let alex = self
            .onboard_member(
                &self.acme.clone(),
                &sam,
                "alex9@acme.test",
                Some(Role::OrdinaryMember),
                SignInMethod::google("google-code-9"),
            )
            .await;

        let methods = self
            .view_linked_methods(&self.acme.clone(), &sam, &alex)
            .await
            .expect("view methods");
        assert_eq!(methods, vec![LinkedMethod::Google]);
    }

    /// Scenario 10: Acme membership gives Alex no access to Beta.
    #[scenario]
    #[valtron::test]
    pub async fn acme_membership_gives_alex_no_access_to_beta(&mut self) {
        let sam = self
            .seed_member(&self.acme.clone(), "sam", Role::Administrator, None)
            .await;
        let alex = self
            .onboard_member(
                &self.acme.clone(),
                &sam,
                "alex10@acme.test",
                Some(Role::OrdinaryMember),
                SqlCompanyAccessProtocolDriver::password_method("ValidPass123!"),
            )
            .await;

        let decision = self
            .request_access(
                &self.acme.clone(),
                &alex,
                &ServiceId::for_tenant(&self.beta.clone()),
            )
            .await;
        assert_eq!(decision, AccessDecision::Denied);
    }

    /// Scenario 11: Acme membership gives Alex no central administration access.
    #[scenario]
    #[valtron::test]
    pub async fn acme_membership_gives_alex_no_central_administration_access(&mut self) {
        let sam = self
            .seed_member(&self.acme.clone(), "sam", Role::Administrator, None)
            .await;
        let alex = self
            .onboard_member(
                &self.acme.clone(),
                &sam,
                "alex11@acme.test",
                Some(Role::OrdinaryMember),
                SqlCompanyAccessProtocolDriver::password_method("ValidPass123!"),
            )
            .await;

        let decision = self
            .request_access(
                &self.acme.clone(),
                &alex,
                &ServiceId::central_administration(),
            )
            .await;
        assert_eq!(decision, AccessDecision::Denied);
    }

    /// Scenario 12: A suspended tenant denies a Member's app access and keeps membership.
    #[scenario]
    #[valtron::test]
    pub async fn suspended_tenant_denies_member_app_access(&mut self) {
        let sam = self
            .seed_member(&self.acme.clone(), "sam", Role::Administrator, None)
            .await;
        let alex = self
            .onboard_member(
                &self.acme.clone(),
                &sam,
                "alex12@acme.test",
                Some(Role::OrdinaryMember),
                SqlCompanyAccessProtocolDriver::password_method("ValidPass123!"),
            )
            .await;
        let acme_service = ServiceId::for_tenant(&self.acme.clone());
        assert_eq!(
            self.request_access(&self.acme.clone(), &alex, &acme_service)
                .await,
            AccessDecision::Allowed
        );

        self.suspend_tenant(&self.super_admin.clone(), &self.acme.clone())
            .await
            .expect("suspend acme");

        assert_eq!(
            self.request_access(&self.acme.clone(), &alex, &acme_service)
                .await,
            AccessDecision::Denied
        );
        assert!(
            self.has_role(&self.acme.clone(), &alex, Role::OrdinaryMember)
                .await
        );

        // SuperAdmin central administration access stays allowed while Acme is suspended.
        let super_uid = UserId::new(self.super_admin.as_str());
        assert_eq!(
            self.request_central_admin_access(&super_uid).await,
            AccessDecision::Allowed
        );
    }

    /// Scenario 13: A suspended tenant denies the `TenantOwner`'s app access and keeps ownership.
    #[scenario]
    #[valtron::test]
    pub async fn suspended_tenant_denies_tenant_owner_app_access(&mut self) {
        let sam = self
            .seed_member(&self.acme.clone(), "sam", Role::TenantOwner, None)
            .await;
        let acme_service = ServiceId::for_tenant(&self.acme.clone());
        assert_eq!(
            self.request_access(&self.acme.clone(), &sam, &acme_service)
                .await,
            AccessDecision::Allowed
        );

        self.suspend_tenant(&self.super_admin.clone(), &self.acme.clone())
            .await
            .expect("suspend acme");

        assert_eq!(
            self.request_access(&self.acme.clone(), &sam, &acme_service)
                .await,
            AccessDecision::Denied
        );
        assert_eq!(self.tenant_owner(&self.acme.clone()).await, Some(sam));
    }
}

invitation_acceptance_cases!(sql_invitation_acceptance, SqlCompanyAccessFixture);
