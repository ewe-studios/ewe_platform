# Feature: Manage members within one tenant

## Context

A tenant administrator manages member access in a selected tenant.
An invitation offers a target role in one tenant. Member is the default target role.
The TenantOwner can invite a Member or an Admin. An Admin can invite a Member.
A linked sign-in method is a method associated with a tenant account. A member list shows these methods to an administrator.

## Scenarios

```gherkin
Feature: Manage members within one tenant

  Background:
    Given a ready sign-in instance with Acme and Beta tenants

  Rule: Member management requires tenant authority in the selected tenant

    Scenario: An Acme Admin invites Alex as a Member
      Given Sam is an Acme Admin
      When Sam invites Alex at the invited address to Acme without choosing a role
      Then Alex receives an email invitation for Acme Member access

    Scenario: The Acme TenantOwner invites Alex as an Admin
      Given Sam is the sole Acme TenantOwner
      When Sam invites Alex at the invited address to Acme as an Admin
      Then Alex receives an email invitation for Acme Admin access

    Scenario: The Acme TenantOwner invites Alex as a Member
      Given Sam is the sole Acme TenantOwner
      When Sam invites Alex at the invited address to Acme as a Member
      Then Alex receives an email invitation for Acme Member access

    Scenario: Acme allows a linked method request from an Acme Admin
      Given Sam is an Acme Admin and Alex has a password linked to an Acme account
      When Sam requests Alex's linked methods in Acme
      Then Acme shows Alex's username and password method

    Scenario: Acme allows a linked method request from the Acme TenantOwner
      Given Sam is the sole Acme TenantOwner and Alex has a password linked to an Acme account
      When Sam requests Alex's linked methods in Acme
      Then Acme shows Alex's username and password method

    Scenario: Acme denies an invitation request from an Acme Member
      Given Sam is an Acme Member
      When Sam invites Alex at the invited address to Acme as a Member
      Then Acme denies the invitation request
      And Acme sends no invitation

    Scenario: Acme denies a linked method request from an Acme Member
      Given Sam is an Acme Member and Alex has a password linked to an Acme account
      When Sam requests Alex's linked methods in Acme
      Then Acme denies the linked method request

    Scenario: Acme denies an invitation request from a former Acme Admin
      Given Sam has lost the Acme Admin role
      When Sam invites Alex at the invited address to Acme as a Member
      Then Acme denies the invitation request
      And Acme sends no invitation

    Scenario: Acme denies a linked method request from a former Acme Admin
      Given Sam has lost the Acme Admin role and Alex has a password linked to an Acme account
      When Sam requests Alex's linked methods in Acme
      Then Acme denies the linked method request

  Rule: An invitation offers only a role that the inviter may grant

    Scenario: Acme denies an Admin's invitation for an Admin
      Given Sam is an Acme Admin
      When Sam invites Alex at the invited address to Acme as an Admin
      Then Acme denies the invitation request
      And Acme sends no invitation

    Scenario: Acme denies an Admin's invitation for the TenantOwner
      Given Sam is an Acme Admin
      When Sam invites Alex at the invited address to Acme as the TenantOwner
      Then Acme denies the invitation request
      And Acme sends no invitation

    Scenario: Acme denies a TenantOwner's invitation for a second TenantOwner
      Given Sam is the sole Acme TenantOwner
      When Sam invites Alex at the invited address to Acme as the TenantOwner
      Then Acme denies the invitation request
      And Acme sends no invitation

  Rule: Authority in one tenant gives no member management access in another tenant

    Scenario: Acme denies an invitation request from a Beta Admin
      Given Sam is a Beta Admin with no Acme Admin role
      When Sam invites Alex at the invited address to Acme as a Member
      Then Acme denies the invitation request

    Scenario: Acme denies an invitation request from the Beta TenantOwner
      Given Sam is the sole Beta TenantOwner
      When Sam invites Alex at the invited address to Acme as a Member
      Then Acme denies the invitation request

    Scenario: Acme denies a linked method request from a Beta Admin
      Given Sam is a Beta Admin with no Acme Admin role and Alex has a password linked to an Acme account
      When Sam requests Alex's linked methods in Acme
      Then Acme denies the linked method request

    Scenario: Acme denies a linked method request from the Beta TenantOwner
      Given Sam is the sole Beta TenantOwner and Alex has a password linked to an Acme account
      When Sam requests Alex's linked methods in Acme
      Then Acme denies the linked method request

  Rule: I2 Reading linked methods changes no membership

    Scenario: Alex's membership does not change when Sam reads the linked methods
      Given Sam is an Acme Admin
      And Alex has an active Acme Member account with a password linked to it
      When Sam requests Alex's linked methods in Acme
      Then Acme shows Alex's username and password method
      And Alex is still an active Acme Member with the same role
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| `invite_member` | Behaviour | An administrator requests membership for a recipient with an optional target role | The service resolves the target role. Member is the default. The service sends an email invitation by default. |
| `view_linked_methods` | Entity | An administrator reads a member's linked methods | The service returns the methods linked to that tenant account. |

## Scope

**Inside.** Member management owns requests to invite a person with a target role and read linked methods. It creates the invitation offer.

**Outside.** The role feature appoints the TenantOwner and changes roles directly. Invitation acceptance completes the membership and links the sign-in method.

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Bound | Member management requires tenant authority in the selected tenant. |
| L2 | Linkage | An invitation offers only a role that the inviter may grant. |
| L3 | Bound | Authority in one tenant gives no member management access in another tenant. |

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | An invitation offers a target role that the inviter may grant. |
| I2 | Reading linked methods changes no membership. |
| I3 | Member is the default invitation role. |
| I4 | An invitation grants no membership before acceptance. |

## Verification

**Deterministic checks.**

We run these commands locally before we push:

```bash
cargo check -p <crate> --profile uat
cargo clippy -p <crate> --profile uat --no-deps -- -D warnings
cargo test -p <crate> --profile uat
cargo hack check -p <crate> --profile uat --feature-powerset
cargo hack test -p <crate> --profile uat --feature-powerset
```

`cargo hack` runs every feature combination. A combination can expose a bug that one build hides.

We run the crate's CI command:

```bash
make ci-package PACKAGE=<crate>
```

CI runs `cargo hack` through `foundation_ci`. CI must not catch a bug we can catch locally.

We run the executable specification tests in the Implementation section with each driver.
We assessed Lean and Bend. We do not add a formal proof. The laws are tenant access and role authority rules. The executable specification checks every decision against the Acme and Beta tenants.

**Agentic checks.** An agent runs the scenarios against the page. It checks the invitation email, the target role, and the member list.

## Code layout

| Item | Where |
| --- | --- |
| Domain types, errors, service trait | `src/` |
| Spec, scenarios, test values | `tests/` |
| Protocol driver | `tests/protocol_drivers/` |

`src/` holds production code. `tests/` holds the executable specification.
The protocol driver lives in `tests/protocol_drivers/`.

## Implementation

The implementation must meet these expectations:

1. Every scenario is in this feature's specification. Confirm it.
2. Every scenario passes.
3. Every scenario tests the verbs.

The executable specification below shows every scenario and its test.
Review it against the scenarios and the laws.

The driver constructor creates the ready sign-in instance with Acme and Beta.
The ready world has an Acme Admin, the Acme TenantOwner, an Acme Member, a former Acme Admin, a Beta Admin, and the Beta TenantOwner.
Alex has a password linked to an Acme account.

### `src/manage_company_members.rs`

```rust
use derive_more::{Display, Error};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    TenantOwner,
    Administrator,
    OrdinaryMember,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkedMethod {
    UsernamePassword,
    Google,
}

#[derive(Debug, Display, Error, PartialEq, Eq)]
pub enum MemberError {
    #[display("not authorized")]
    NotAuthorized,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Invitation {
    pub tenant: TenantId,
    pub recipient: EmailAddress,
    pub role: Role,
}

pub trait MemberManagementService {
    /// `None` selects the default role, Member.
    fn invite_member(
        &mut self,
        tenant: TenantId,
        actor: AccountId,
        recipient: EmailAddress,
        role: Option<Role>,
    ) -> Result<Invitation, MemberError>;

    fn view_linked_methods(
        &self,
        tenant: TenantId,
        actor: AccountId,
        member: AccountId,
    ) -> Result<Vec<LinkedMethod>, MemberError>;

    fn invitations(&self, tenant: TenantId) -> Vec<Invitation>;

    fn has_membership(&self, tenant: TenantId, account: AccountId, role: Role) -> bool;
}
```

### `tests/protocol_drivers/manage_company_members.rs`

`AcmeMemberManagementDriver` implements `MemberManagementService` here.

### `tests/protocol_drivers/mod.rs`

```rust
pub mod manage_company_members;
```

### `tests/manage_company_members_spec.rs`

```rust
mod protocol_drivers;

use ewe_specs::{scenario, specification};

use crate::manage_company_members::*;
use protocol_drivers::manage_company_members::AcmeMemberManagementDriver;

pub struct MemberManagementSpec<D> {
    driver: D,
}

#[specification(tests = member_management_spec_tests)]
impl<D> MemberManagementSpec<D>
where
    D: MemberManagementService,
{
    pub fn new(driver: D) -> Self {
        Self { driver }
    }

    fn acme() -> TenantId {
        TenantId::new("Acme")
    }

    fn alex() -> AccountId {
        AccountId::new("Alex")
    }

    #[scenario]
    pub fn an_acme_admin_invites_alex_as_a_member(&mut self) {
        let result = self.driver.invite_member(
            Self::acme(),
            AccountId::new("SamAdmin"),
            EmailAddress::new("alex@example.com"),
            None,
        );

        let invitation = result.unwrap();
        assert_eq!(invitation.tenant, Self::acme());
        assert_eq!(invitation.recipient, EmailAddress::new("alex@example.com"));
        assert_eq!(invitation.role, Role::OrdinaryMember);
    }

    #[scenario]
    pub fn the_acme_tenant_owner_invites_alex_as_an_admin(&mut self) {
        let result = self.driver.invite_member(
            Self::acme(),
            AccountId::new("SamOwner"),
            EmailAddress::new("alex@example.com"),
            Some(Role::Administrator),
        );

        let invitation = result.unwrap();
        assert_eq!(invitation.role, Role::Administrator);
    }

    #[scenario]
    pub fn the_acme_tenant_owner_invites_alex_as_a_member(&mut self) {
        let result = self.driver.invite_member(
            Self::acme(),
            AccountId::new("SamOwner"),
            EmailAddress::new("alex@example.com"),
            Some(Role::OrdinaryMember),
        );

        let invitation = result.unwrap();
        assert_eq!(invitation.role, Role::OrdinaryMember);
    }

    #[scenario]
    pub fn acme_allows_a_linked_method_request_from_an_acme_admin(&mut self) {
        let methods = self
            .driver
            .view_linked_methods(Self::acme(), AccountId::new("SamAdmin"), Self::alex())
            .unwrap();

        assert!(methods.contains(&LinkedMethod::UsernamePassword));
    }

    #[scenario]
    pub fn acme_allows_a_linked_method_request_from_the_acme_tenant_owner(&mut self) {
        let methods = self
            .driver
            .view_linked_methods(Self::acme(), AccountId::new("SamOwner"), Self::alex())
            .unwrap();

        assert!(methods.contains(&LinkedMethod::UsernamePassword));
    }

    #[scenario]
    pub fn acme_denies_an_invitation_request_from_an_acme_member(&mut self) {
        let result = self.driver.invite_member(
            Self::acme(),
            AccountId::new("SamMember"),
            EmailAddress::new("alex@example.com"),
            Some(Role::OrdinaryMember),
        );

        assert_eq!(result, Err(MemberError::NotAuthorized));
        assert!(self.driver.invitations(Self::acme()).is_empty());
    }

    #[scenario]
    pub fn acme_denies_a_linked_method_request_from_an_acme_member(&mut self) {
        let result = self.driver.view_linked_methods(
            Self::acme(),
            AccountId::new("SamMember"),
            Self::alex(),
        );

        assert_eq!(result, Err(MemberError::NotAuthorized));
    }

    #[scenario]
    pub fn acme_denies_an_invitation_request_from_a_former_acme_admin(&mut self) {
        let result = self.driver.invite_member(
            Self::acme(),
            AccountId::new("SamFormer"),
            EmailAddress::new("alex@example.com"),
            Some(Role::OrdinaryMember),
        );

        assert_eq!(result, Err(MemberError::NotAuthorized));
        assert!(self.driver.invitations(Self::acme()).is_empty());
    }

    #[scenario]
    pub fn acme_denies_a_linked_method_request_from_a_former_acme_admin(&mut self) {
        let result = self.driver.view_linked_methods(
            Self::acme(),
            AccountId::new("SamFormer"),
            Self::alex(),
        );

        assert_eq!(result, Err(MemberError::NotAuthorized));
    }

    #[scenario]
    pub fn acme_denies_an_admin_invitation_for_an_admin(&mut self) {
        let result = self.driver.invite_member(
            Self::acme(),
            AccountId::new("SamAdmin"),
            EmailAddress::new("alex@example.com"),
            Some(Role::Administrator),
        );

        assert_eq!(result, Err(MemberError::NotAuthorized));
        assert!(self.driver.invitations(Self::acme()).is_empty());
    }

    #[scenario]
    pub fn acme_denies_an_admin_invitation_for_the_tenant_owner(&mut self) {
        let result = self.driver.invite_member(
            Self::acme(),
            AccountId::new("SamAdmin"),
            EmailAddress::new("alex@example.com"),
            Some(Role::TenantOwner),
        );

        assert_eq!(result, Err(MemberError::NotAuthorized));
        assert!(self.driver.invitations(Self::acme()).is_empty());
    }

    #[scenario]
    pub fn acme_denies_a_tenant_owner_invitation_for_a_second_tenant_owner(&mut self) {
        let result = self.driver.invite_member(
            Self::acme(),
            AccountId::new("SamOwner"),
            EmailAddress::new("alex@example.com"),
            Some(Role::TenantOwner),
        );

        assert_eq!(result, Err(MemberError::NotAuthorized));
        assert!(self.driver.invitations(Self::acme()).is_empty());
    }

    #[scenario]
    pub fn acme_denies_an_invitation_request_from_a_beta_admin(&mut self) {
        let result = self.driver.invite_member(
            Self::acme(),
            AccountId::new("SamBetaAdmin"),
            EmailAddress::new("alex@example.com"),
            Some(Role::OrdinaryMember),
        );

        assert_eq!(result, Err(MemberError::NotAuthorized));
        assert!(self.driver.invitations(Self::acme()).is_empty());
    }

    #[scenario]
    pub fn acme_denies_an_invitation_request_from_the_beta_tenant_owner(&mut self) {
        let result = self.driver.invite_member(
            Self::acme(),
            AccountId::new("SamBetaOwner"),
            EmailAddress::new("alex@example.com"),
            Some(Role::OrdinaryMember),
        );

        assert_eq!(result, Err(MemberError::NotAuthorized));
        assert!(self.driver.invitations(Self::acme()).is_empty());
    }

    #[scenario]
    pub fn acme_denies_a_linked_method_request_from_a_beta_admin(&mut self) {
        let result = self.driver.view_linked_methods(
            Self::acme(),
            AccountId::new("SamBetaAdmin"),
            Self::alex(),
        );

        assert_eq!(result, Err(MemberError::NotAuthorized));
    }

    #[scenario]
    pub fn acme_denies_a_linked_method_request_from_the_beta_tenant_owner(&mut self) {
        let result = self.driver.view_linked_methods(
            Self::acme(),
            AccountId::new("SamBetaOwner"),
            Self::alex(),
        );

        assert_eq!(result, Err(MemberError::NotAuthorized));
    }

    #[scenario]
    pub fn alex_membership_does_not_change_when_sam_reads_the_linked_methods(&mut self) {
        let before = self
            .driver
            .has_membership(Self::acme(), Self::alex(), Role::OrdinaryMember);
        assert!(before, "Alex starts with active Acme membership");

        let methods = self
            .driver
            .view_linked_methods(Self::acme(), AccountId::new("SamAdmin"), Self::alex())
            .unwrap();

        assert!(methods.contains(&LinkedMethod::UsernamePassword));
        assert!(self
            .driver
            .has_membership(Self::acme(), Self::alex(), Role::OrdinaryMember));
    }
}

member_management_spec_tests!(acme, AcmeMemberManagementDriver, AcmeMemberManagementDriver::new());
```
