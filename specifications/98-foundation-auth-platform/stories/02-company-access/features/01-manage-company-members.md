# Feature: Manage members within one tenant

## Context

A tenant administrator manages member access in a selected tenant.
A linked sign-in method is a method associated with a tenant account. A member list shows these methods to an administrator.

## Scenarios

```gherkin
Feature: Manage members within one tenant

  Background:
    Given a ready sign-in instance with Acme and Beta tenants

  Rule: Member management requires administrator access to the selected tenant

    Scenario: Acme accepts an invitation request from an Acme administrator
      Given Sam is an Acme administrator
      When Sam invites Alex at alex@example.com to Acme
      Then Alex receives an email invitation for ordinary Acme membership

    Scenario: Acme allows a linked method request from an Acme administrator
      Given Sam is an Acme administrator and Alex has a password linked to an Acme account
      When Sam requests Alex’s linked methods in Acme
      Then Acme shows Alex’s username and password method

    Scenario: Acme denies an invitation request from an ordinary Acme member
      Given Sam is an ordinary Acme member
      When Sam invites Alex at alex@example.com to Acme
      Then Acme denies the invitation request

    Scenario: Acme denies a linked method request from an ordinary Acme member
      Given Sam is an ordinary Acme member and Alex has a password linked to an Acme account
      When Sam requests Alex’s linked methods in Acme
      Then Acme denies the linked method request

    Scenario: Acme denies an invitation request from a former Acme administrator
      Given Sam has lost the Acme administrator role
      When Sam invites Alex at alex@example.com to Acme
      Then Acme denies the invitation request

    Scenario: Acme denies a linked method request from a former Acme administrator
      Given Sam has lost the Acme administrator role and Alex has a password linked to an Acme account
      When Sam requests Alex’s linked methods in Acme
      Then Acme denies the linked method request

  Rule: Administrator access to one tenant gives no member management access to another tenant

    Scenario: Acme denies an invitation request from a Beta administrator
      Given Sam is a Beta administrator with no Acme administrator role
      When Sam invites Alex at alex@example.com to Acme
      Then Acme denies the invitation request

    Scenario: Acme denies a linked method request from a Beta administrator
      Given Sam is a Beta administrator with no Acme administrator role and Alex has a password linked to an Acme account
      When Sam requests Alex’s linked methods in Acme
      Then Acme denies the linked method request

  Rule: Reading linked methods changes no membership

    Scenario: Alex’s membership does not change when Sam reads the linked methods
      Given Sam is an Acme administrator
      And Alex is an ordinary Acme member with a password linked to an Acme account
      When Sam requests Alex’s linked methods in Acme
      Then Acme shows Alex’s username and password method
      And Alex is still an ordinary Acme member
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| invite_member | Behaviour | An administrator requests ordinary membership for a recipient | The service sends an email invitation by default. |
| view_linked_methods | Entity | An administrator reads a member’s linked methods | The service returns the methods linked to that tenant account. |

## Scope

**Inside.** Member management owns requests to invite ordinary members and read linked methods. It creates the invitation offer.

**Outside.** The role feature grants or removes roles. Invitation acceptance completes the membership and links the sign-in method.

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Bound | Member management requires administrator access to the selected tenant |
| L2 | Linkage | Administrator access to one tenant gives no member management access to another tenant |

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | An invitation from a tenant administrator offers ordinary membership in the selected tenant. |
| I2 | Reading linked methods changes no membership. |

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
We assessed Lean and Bend. We do not add a formal proof. The laws are tenant access rules. The executable specification checks every decision against the Acme and Beta tenants.

**Agentic checks.** An agent runs the scenarios against the page. It checks the invitation email and the member list.

## Implementation

The implementation must meet these expectations:

1. Every scenario is in this feature's specification. Confirm it.
2. Every scenario passes.
3. Every scenario tests the verbs.

The executable specification below shows every scenario and its test.
Review it against the scenarios and the laws.

The driver constructor creates the ready sign-in instance with Acme and Beta.
The ready world has an Acme administrator, an ordinary Acme member, a Beta administrator, and a former Acme administrator.

```rust
use ewe_specs::{specification, when};

#[derive(Debug, PartialEq, Eq)]
pub enum MemberError {
    NotAuthorized,
}

pub trait MemberManagementService {
    fn invite_member(
        &mut self,
        tenant: TenantId,
        actor: AccountId,
        recipient: EmailAddress,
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

    #[when]
    pub fn acme_accepts_an_invitation_request_from_an_acme_administrator(&mut self) {
        let result = self.driver.invite_member(
            TenantId::new("Acme"),
            AccountId::new("SamAdmin"),
            EmailAddress::new("alex@example.com"),
        );

        let invitation = result.unwrap();
        assert_eq!(invitation.tenant, TenantId::new("Acme"));
        assert_eq!(
            invitation.recipient,
            EmailAddress::new("alex@example.com")
        );
        assert_eq!(invitation.role, Role::OrdinaryMember);
    }

    #[when]
    pub fn acme_denies_a_linked_method_request_from_a_beta_administrator(&mut self) {
        let result = self.driver.view_linked_methods(
            TenantId::new("Acme"),
            AccountId::new("SamBeta"),
            AccountId::new("Alex"),
        );

        assert_eq!(result, Err(MemberError::NotAuthorized));
    }

    #[when]
    pub fn acme_allows_a_linked_method_request_from_an_acme_administrator(&mut self) {
        let methods = self
            .driver
            .view_linked_methods(
                TenantId::new("Acme"),
                AccountId::new("SamAdmin"),
                AccountId::new("Alex"),
            )
            .unwrap();

        assert!(methods.contains(&LinkedMethod::UsernamePassword));
    }

    #[when]
    pub fn acme_denies_an_invitation_request_from_an_ordinary_acme_member(&mut self) {
        let result = self.driver.invite_member(
            TenantId::new("Acme"),
            AccountId::new("SamMember"),
            EmailAddress::new("alex@example.com"),
        );

        assert_eq!(result, Err(MemberError::NotAuthorized));
        assert!(self.driver.invitations(TenantId::new("Acme")).is_empty());
    }

    #[when]
    pub fn acme_denies_a_linked_method_request_from_an_ordinary_acme_member(&mut self) {
        let result = self.driver.view_linked_methods(
            TenantId::new("Acme"),
            AccountId::new("SamMember"),
            AccountId::new("Alex"),
        );

        assert_eq!(result, Err(MemberError::NotAuthorized));
    }

    #[when]
    pub fn acme_denies_an_invitation_request_from_a_beta_administrator(&mut self) {
        let result = self.driver.invite_member(
            TenantId::new("Acme"),
            AccountId::new("SamBeta"),
            EmailAddress::new("alex@example.com"),
        );

        assert_eq!(result, Err(MemberError::NotAuthorized));
        assert!(self.driver.invitations(TenantId::new("Acme")).is_empty());
    }

    #[when]
    pub fn acme_denies_an_invitation_request_from_a_former_acme_administrator(&mut self) {
        let result = self.driver.invite_member(
            TenantId::new("Acme"),
            AccountId::new("SamFormer"),
            EmailAddress::new("alex@example.com"),
        );

        assert_eq!(result, Err(MemberError::NotAuthorized));
        assert!(self.driver.invitations(TenantId::new("Acme")).is_empty());
    }

    #[when]
    pub fn acme_denies_a_linked_method_request_from_a_former_acme_administrator(&mut self) {
        let result = self.driver.view_linked_methods(
            TenantId::new("Acme"),
            AccountId::new("SamFormer"),
            AccountId::new("Alex"),
        );

        assert_eq!(result, Err(MemberError::NotAuthorized));
    }

    #[when]
    pub fn alex_membership_does_not_change_when_sam_reads_the_linked_methods(&mut self) {
        let acme = TenantId::new("Acme");
        let alex = AccountId::new("Alex");
        let before = self
            .driver
            .has_membership(acme.clone(), alex.clone(), Role::OrdinaryMember);

        let methods = self
            .driver
            .view_linked_methods(acme.clone(), AccountId::new("SamAdmin"), alex.clone())
            .unwrap();

        assert!(methods.contains(&LinkedMethod::UsernamePassword));
        assert_eq!(
            self.driver.has_membership(acme, alex, Role::OrdinaryMember),
            before
        );
    }
}

member_management_spec_tests!(
    acme,
    AcmeMemberManagementDriver,
    AcmeMemberManagementDriver::new()
);
```
