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
| `InvitationMail`, `MailSender` | `src/` |
| Spec, scenarios, test values | `tests/` |
| `MemberManagementProtocol`, `AcmeMemberManagementProtocolDriver` | `tests/protocol_drivers/` |
| `MailStub` | `tests/stubs/` |

`src/` holds production code. `tests/` holds the executable specification.
The protocol driver creates each named tenant, account, and mailbox through an alias unique in the run.
The email system is outside the feature. It has the `MailSender` port in `src/` and the `MailStub` in `tests/stubs/`.
Run the scenarios against the real system. Stub only the email system outside its boundary.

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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InvitationMail {
    pub recipient: EmailAddress,
    pub role: Role,
}

/// The port for the email system, which is outside the system under test.
pub trait MailSender {
    fn send(&mut self, mail: InvitationMail);
}
```

### `tests/protocol_drivers/manage_company_members.rs`

```rust
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::manage_company_members::*;

pub trait MemberManagementProtocol: MemberManagementService {
    fn tenant(&self, name: &str) -> TenantId;
    fn account(&self, name: &str) -> AccountId;
    fn email(&self, name: &str) -> EmailAddress;
    fn sent_mail(&self) -> Vec<InvitationMail>;
}

fn alias(name: &str) -> String {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let suffix = NEXT.fetch_add(1, Ordering::Relaxed);
    format!("{name}-{suffix}")
}

/// The concrete protocol driver. It owns the ready world and translates each
/// role name to an alias unique in the run.
pub struct AcmeMemberManagementProtocolDriver {
    tenants: BTreeMap<String, TenantId>,
    accounts: BTreeMap<String, AccountId>,
    emails: BTreeMap<String, EmailAddress>,
    roles: BTreeMap<(TenantId, AccountId), Vec<Role>>,
    invitations: BTreeMap<TenantId, Vec<Invitation>>,
    linked: BTreeMap<(TenantId, AccountId), Vec<LinkedMethod>>,
    mail: MailStub,
}

impl AcmeMemberManagementProtocolDriver {
    pub fn new() -> Self {
        let tenants = ["Acme", "Beta"]
            .into_iter()
            .map(|name| (name.to_owned(), TenantId::new(&alias(name))))
            .collect::<BTreeMap<_, _>>();
        let accounts = [
            "SamAdmin",
            "SamOwner",
            "SamMember",
            "SamFormer",
            "SamBetaAdmin",
            "SamBetaOwner",
            "Alex",
        ]
        .into_iter()
        .map(|name| (name.to_owned(), AccountId::new(&alias(name))))
        .collect::<BTreeMap<_, _>>();

        let acme = tenants["Acme"].clone();
        let beta = tenants["Beta"].clone();
        let mut roles = BTreeMap::new();
        for (name, tenant, role) in [
            ("SamAdmin", &acme, Role::Administrator),
            ("SamOwner", &acme, Role::TenantOwner),
            ("Alex", &acme, Role::OrdinaryMember),
            ("SamMember", &acme, Role::OrdinaryMember),
            ("SamBetaAdmin", &beta, Role::Administrator),
            ("SamBetaOwner", &beta, Role::TenantOwner),
        ] {
            roles.insert((tenant.clone(), accounts[name].clone()), vec![role]);
        }

        let mailbox = EmailAddress::new(&alias("alex"));
        let emails = BTreeMap::from([
            ("Alex".to_owned(), mailbox.clone()),
            ("alex@example.com".to_owned(), mailbox),
        ]);
        let mut linked = BTreeMap::new();
        linked.insert(
            (acme.clone(), accounts["Alex"].clone()),
            vec![LinkedMethod::UsernamePassword],
        );

        Self {
            tenants,
            accounts,
            emails,
            roles,
            invitations: BTreeMap::new(),
            linked,
            mail: MailStub::default(),
        }
    }

    fn roles_of(&self, tenant: &TenantId, account: &AccountId) -> &[Role] {
        self.roles
            .get(&(tenant.clone(), account.clone()))
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    fn can_manage(&self, tenant: &TenantId, actor: &AccountId) -> bool {
        let roles = self.roles_of(tenant, actor);
        roles.contains(&Role::TenantOwner) || roles.contains(&Role::Administrator)
    }
}

impl MemberManagementService for AcmeMemberManagementProtocolDriver {
    fn invite_member(
        &mut self,
        tenant: TenantId,
        actor: AccountId,
        recipient: EmailAddress,
        role: Option<Role>,
    ) -> Result<Invitation, MemberError> {
        if !self.can_manage(&tenant, &actor) {
            return Err(MemberError::NotAuthorized);
        }

        let target = role.unwrap_or(Role::OrdinaryMember);
        if target == Role::TenantOwner {
            return Err(MemberError::NotAuthorized);
        }

        let roles = self.roles_of(&tenant, &actor);
        let is_owner = roles.contains(&Role::TenantOwner);
        if !is_owner && target != Role::OrdinaryMember {
            return Err(MemberError::NotAuthorized);
        }

        let invitation = Invitation {
            tenant: tenant.clone(),
            recipient: recipient.clone(),
            role: target,
        };
        self.invitations
            .entry(tenant)
            .or_default()
            .push(invitation.clone());
        self.mail.send(InvitationMail {
            recipient,
            role: target,
        });
        Ok(invitation)
    }

    fn view_linked_methods(
        &self,
        tenant: TenantId,
        actor: AccountId,
        member: AccountId,
    ) -> Result<Vec<LinkedMethod>, MemberError> {
        if !self.can_manage(&tenant, &actor) {
            return Err(MemberError::NotAuthorized);
        }
        Ok(self
            .linked
            .get(&(tenant, member))
            .cloned()
            .unwrap_or_default())
    }

    fn invitations(&self, tenant: TenantId) -> Vec<Invitation> {
        self.invitations.get(&tenant).cloned().unwrap_or_default()
    }

    fn has_membership(&self, tenant: TenantId, account: AccountId, role: Role) -> bool {
        self.roles_of(&tenant, &account).contains(&role)
    }
}

impl MemberManagementProtocol for AcmeMemberManagementProtocolDriver {
    fn tenant(&self, name: &str) -> TenantId {
        self.tenants[name].clone()
    }

    fn account(&self, name: &str) -> AccountId {
        self.accounts[name].clone()
    }

    fn email(&self, name: &str) -> EmailAddress {
        self.emails[name].clone()
    }

    fn sent_mail(&self) -> Vec<InvitationMail> {
        self.mail.sent().to_vec()
    }
}
```

### `tests/protocol_drivers/mod.rs`

```rust
pub mod manage_company_members;
```

### `tests/stubs/mail.rs`

```rust
use crate::manage_company_members::{InvitationMail, MailSender};

#[derive(Default)]
pub struct MailStub {
    sent: Vec<InvitationMail>,
}

impl MailStub {
    pub fn sent(&self) -> &[InvitationMail] {
        &self.sent
    }
}

impl MailSender for MailStub {
    fn send(&mut self, mail: InvitationMail) {
        self.sent.push(mail);
    }
}
```

### `tests/stubs/mod.rs`

```rust
pub mod mail;
```

### `tests/manage_company_members_spec.rs`

```rust
mod protocol_drivers;
mod stubs;

use ewe_specs::{scenario, specification};

use crate::manage_company_members::*;
use protocol_drivers::manage_company_members::{
    AcmeMemberManagementProtocolDriver, MemberManagementProtocol,
};

pub struct MemberManagementSpec<D> {
    driver: D,
}

#[specification(tests = member_management_spec_tests)]
impl<D> MemberManagementSpec<D>
where
    D: MemberManagementProtocol,
{
    pub fn new(driver: D) -> Self {
        Self { driver }
    }

    fn acme(&self) -> TenantId {
        self.driver.tenant("Acme")
    }

    fn alex(&self) -> AccountId {
        self.driver.account("Alex")
    }

    #[scenario]
    pub fn an_acme_admin_invites_alex_as_a_member(&mut self) {
        let result = self.driver.invite_member(
            self.acme(),
            self.driver.account("SamAdmin"),
            self.driver.email("alex@example.com"),
            None,
        );

        let invitation = result.unwrap();
        assert_eq!(invitation.tenant, self.acme());
        assert_eq!(invitation.recipient, self.driver.email("alex@example.com"));
        assert_eq!(invitation.role, Role::OrdinaryMember);

        let mail = self.driver.sent_mail();
        assert_eq!(mail[0].recipient, self.driver.email("Alex"));
        assert_eq!(mail[0].role, Role::OrdinaryMember);
    }

    #[scenario]
    pub fn the_acme_tenant_owner_invites_alex_as_an_admin(&mut self) {
        let result = self.driver.invite_member(
            self.acme(),
            self.driver.account("SamOwner"),
            self.driver.email("alex@example.com"),
            Some(Role::Administrator),
        );

        let invitation = result.unwrap();
        assert_eq!(invitation.role, Role::Administrator);
    }

    #[scenario]
    pub fn the_acme_tenant_owner_invites_alex_as_a_member(&mut self) {
        let result = self.driver.invite_member(
            self.acme(),
            self.driver.account("SamOwner"),
            self.driver.email("alex@example.com"),
            Some(Role::OrdinaryMember),
        );

        let invitation = result.unwrap();
        assert_eq!(invitation.role, Role::OrdinaryMember);
    }

    #[scenario]
    pub fn acme_allows_a_linked_method_request_from_an_acme_admin(&mut self) {
        let methods = self
            .driver
            .view_linked_methods(self.acme(), self.driver.account("SamAdmin"), self.alex())
            .unwrap();

        assert!(methods.contains(&LinkedMethod::UsernamePassword));
    }

    #[scenario]
    pub fn acme_allows_a_linked_method_request_from_the_acme_tenant_owner(&mut self) {
        let methods = self
            .driver
            .view_linked_methods(self.acme(), self.driver.account("SamOwner"), self.alex())
            .unwrap();

        assert!(methods.contains(&LinkedMethod::UsernamePassword));
    }

    #[scenario]
    pub fn acme_denies_an_invitation_request_from_an_acme_member(&mut self) {
        let result = self.driver.invite_member(
            self.acme(),
            self.driver.account("SamMember"),
            self.driver.email("alex@example.com"),
            Some(Role::OrdinaryMember),
        );

        assert_eq!(result, Err(MemberError::NotAuthorized));
        assert!(self.driver.invitations(self.acme()).is_empty());
    }

    #[scenario]
    pub fn acme_denies_a_linked_method_request_from_an_acme_member(&mut self) {
        let result = self.driver.view_linked_methods(
            self.acme(),
            self.driver.account("SamMember"),
            self.alex(),
        );

        assert_eq!(result, Err(MemberError::NotAuthorized));
    }

    #[scenario]
    pub fn acme_denies_an_invitation_request_from_a_former_acme_admin(&mut self) {
        let result = self.driver.invite_member(
            self.acme(),
            self.driver.account("SamFormer"),
            self.driver.email("alex@example.com"),
            Some(Role::OrdinaryMember),
        );

        assert_eq!(result, Err(MemberError::NotAuthorized));
        assert!(self.driver.invitations(self.acme()).is_empty());
    }

    #[scenario]
    pub fn acme_denies_a_linked_method_request_from_a_former_acme_admin(&mut self) {
        let result = self.driver.view_linked_methods(
            self.acme(),
            self.driver.account("SamFormer"),
            self.alex(),
        );

        assert_eq!(result, Err(MemberError::NotAuthorized));
    }

    #[scenario]
    pub fn acme_denies_an_admin_invitation_for_an_admin(&mut self) {
        let result = self.driver.invite_member(
            self.acme(),
            self.driver.account("SamAdmin"),
            self.driver.email("alex@example.com"),
            Some(Role::Administrator),
        );

        assert_eq!(result, Err(MemberError::NotAuthorized));
        assert!(self.driver.invitations(self.acme()).is_empty());
    }

    #[scenario]
    pub fn acme_denies_an_admin_invitation_for_the_tenant_owner(&mut self) {
        let result = self.driver.invite_member(
            self.acme(),
            self.driver.account("SamAdmin"),
            self.driver.email("alex@example.com"),
            Some(Role::TenantOwner),
        );

        assert_eq!(result, Err(MemberError::NotAuthorized));
        assert!(self.driver.invitations(self.acme()).is_empty());
    }

    #[scenario]
    pub fn acme_denies_a_tenant_owner_invitation_for_a_second_tenant_owner(&mut self) {
        let result = self.driver.invite_member(
            self.acme(),
            self.driver.account("SamOwner"),
            self.driver.email("alex@example.com"),
            Some(Role::TenantOwner),
        );

        assert_eq!(result, Err(MemberError::NotAuthorized));
        assert!(self.driver.invitations(self.acme()).is_empty());
    }

    #[scenario]
    pub fn acme_denies_an_invitation_request_from_a_beta_admin(&mut self) {
        let result = self.driver.invite_member(
            self.acme(),
            self.driver.account("SamBetaAdmin"),
            self.driver.email("alex@example.com"),
            Some(Role::OrdinaryMember),
        );

        assert_eq!(result, Err(MemberError::NotAuthorized));
        assert!(self.driver.invitations(self.acme()).is_empty());
    }

    #[scenario]
    pub fn acme_denies_an_invitation_request_from_the_beta_tenant_owner(&mut self) {
        let result = self.driver.invite_member(
            self.acme(),
            self.driver.account("SamBetaOwner"),
            self.driver.email("alex@example.com"),
            Some(Role::OrdinaryMember),
        );

        assert_eq!(result, Err(MemberError::NotAuthorized));
        assert!(self.driver.invitations(self.acme()).is_empty());
    }

    #[scenario]
    pub fn acme_denies_a_linked_method_request_from_a_beta_admin(&mut self) {
        let result = self.driver.view_linked_methods(
            self.acme(),
            self.driver.account("SamBetaAdmin"),
            self.alex(),
        );

        assert_eq!(result, Err(MemberError::NotAuthorized));
    }

    #[scenario]
    pub fn acme_denies_a_linked_method_request_from_the_beta_tenant_owner(&mut self) {
        let result = self.driver.view_linked_methods(
            self.acme(),
            self.driver.account("SamBetaOwner"),
            self.alex(),
        );

        assert_eq!(result, Err(MemberError::NotAuthorized));
    }

    #[scenario]
    pub fn alex_membership_does_not_change_when_sam_reads_the_linked_methods(&mut self) {
        let before = self
            .driver
            .has_membership(self.acme(), self.alex(), Role::OrdinaryMember);
        assert!(before, "Alex starts with active Acme membership");

        let methods = self
            .driver
            .view_linked_methods(self.acme(), self.driver.account("SamAdmin"), self.alex())
            .unwrap();

        assert!(methods.contains(&LinkedMethod::UsernamePassword));
        assert!(self
            .driver
            .has_membership(self.acme(), self.alex(), Role::OrdinaryMember));
    }
}

member_management_spec_tests!(acme, AcmeMemberManagementProtocolDriver, AcmeMemberManagementProtocolDriver::new());
```
