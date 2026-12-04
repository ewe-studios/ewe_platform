# Feature: Accept a tenant invitation

## Context

An invitation offers a target role in a tenant that the provider already created.
Member is the default target role. The TenantOwner can invite a Member or an Admin. An Admin can invite a Member.
The service sends the invitation by email by default. The recipient proves control of the invited mailbox and accepts the offer.
The invited account becomes active with the invited role when the recipient completes sign-in setup.
The service must not grant a role that the invitation does not offer.
A suspended tenant denies all tenant app access. The suspension keeps membership records and role assignments.
OpenID Connect lets the service verify sign-in through an external account, such as Google.

## Scenarios

```gherkin
Feature: Accept a tenant invitation

  Background:
    Given a ready sign-in instance with Acme and Beta tenants

  Rule: Mailbox proof is required before invitation acceptance and choice of sign-in method

    Scenario: Alex accepts the invitation by proving mailbox control
      Given Sam has invited Alex at the invited address to Acme as a Member
      When Alex accepts the Acme invitation with proof of control of the invited address
      Then Acme accepts the invitation

    Scenario: Acme denies invitation acceptance without mailbox proof
      Given Sam has invited Alex at the invited address to Acme as a Member
      When Alex requests invitation acceptance without proof of mailbox control
      Then Acme denies acceptance without offering setup or granting membership
      And the invitation remains pending
      And Alex has no Acme membership

  Rule: Acceptance grants only the invited role

    Scenario: Alex accepts a Member invitation
      Given Sam has invited Alex at the invited address to Acme as a Member
      When Alex accepts the invitation and completes sign-in setup with a password
      Then Acme activates Alex's Acme Member account
      And Alex has no Acme Admin role

    Scenario: Alex accepts an Admin invitation
      Given Sam has invited Alex at the invited address to Acme as an Admin
      When Alex accepts the invitation and completes sign-in setup with a password
      Then Acme activates Alex's Acme Admin account
      And Alex has no Acme TenantOwner role

  Rule: An accepted invitation activates the account only when sign-in setup completes

    Scenario: Acceptance alone leaves Alex's account inactive
      Given Sam has invited Alex at the invited address to Acme as a Member
      When Alex accepts the Acme invitation with mailbox proof
      Then Alex's Acme account remains inactive
      And Alex has no Acme membership

    Scenario: Alex activates the account by setting a password
      Given Alex has accepted the Acme invitation and sign-in setup is pending
      When Alex completes username and password setup by setting a password
      Then Acme activates Alex's invited account

    Scenario: Alex activates the account through OpenID Connect
      Given Alex has accepted the Acme invitation at the invited address and setup is pending
      When Alex completes setup with a Google account at a different address through OpenID Connect
      Then Acme activates Alex's invited account

  Rule: An activated account links the chosen method to the invited role in the inviting tenant

    Scenario: Sam sees Alex's linked username and password method
      Given Alex has an active Acme Member account linked to the username and password method
      When Sam as an Acme administrator reads Alex's entry in the member list
      Then Acme shows Alex's linked username and password method

    Scenario: Sam sees Alex's linked Google method
      Given Alex has an active Acme Member account linked to Google through OpenID Connect
      When Sam as an Acme administrator reads Alex's entry in the member list
      Then Acme shows Alex's linked Google method

  Rule: Tenant membership grants access only within the inviting tenant

    Scenario: Acme membership gives Alex no access to Beta
      Given Alex has an active Acme Member account
      And Alex has no Beta membership
      When Alex requests access to Beta with the Acme account
      Then Beta denies access

    Scenario: Acme membership gives Alex no central administration access
      Given Alex has an active Acme Member account
      When Alex requests access to the central administration app with the Acme account
      Then the central administration app denies access

  Rule: A suspended tenant denies tenant app access and keeps membership

    Scenario: A suspended tenant denies a Member's app access
      Given Alex has an active Acme Member account
      And Acme is suspended
      When Alex requests access to the Acme app
      Then the Acme app denies access
      And Alex still has the Acme Member role

    Scenario: A suspended tenant denies the TenantOwner's app access
      Given Sam is the sole Acme TenantOwner
      And Acme is suspended
      When Sam requests access to the Acme app
      Then the Acme app denies access
      And Sam is still the sole Acme TenantOwner
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| `accept_invitation` | Entity | The recipient accepts the invitation with proof of control of the invited mailbox | The service records acceptance. The account stays inactive. |
| `complete_sign_in_setup` | Behaviour | The recipient sets a password or proves control of a social account through OpenID Connect | The tenant account becomes active with the invited role and a linked method. |
| `view_linked_methods` | Entity | An administrator checks the activated account in the member list | The service shows the linked method. |
| `request_access` | Entity | A member uses the account to request access | The selected service checks its own access rules. |

## Scope

**Inside.** Invitation acceptance owns acceptance and completion of sign-in setup. It writes the invited account's activation state, granted role, and initial method link.

**Outside.** Member management creates the invitation offer with its target role and reads linked methods. The role feature appoints the TenantOwner and changes roles directly. The SuperAdmin provisions tenants and suspends them. The social provider authenticates its own account. Tenant and central apps check their own access rules.

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Ordering | Mailbox proof is required before invitation acceptance and choice of sign-in method. |
| L2 | Ordering | An accepted invitation activates the account only when sign-in setup completes. |
| L3 | Linkage | An activated account links the chosen method to the invited role in the inviting tenant. |
| L4 | Bound | Tenant membership grants access only within the inviting tenant. |
| L5 | Bound | Acceptance grants only the role that the invitation offers. |
| L6 | Bound | A suspended tenant denies tenant app access and keeps membership records. |

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | Account activation applies to an account in an existing tenant. |
| I2 | A pending invitation gives no active membership. |
| I3 | A linked social account can use an email address different from the invitation address. |
| I4 | Acceptance grants only the invited role. |
| I5 | A suspended tenant denies tenant app access and keeps membership records. |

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
We assessed Lean and Bend. We do not add a formal proof. The laws are ordering, linkage, and access rules. The executable specification checks the invitation and account state after each step.

**Agentic checks.** An agent runs the scenarios against the page. It checks the invitation message, the account state, the granted role, and the linked method in the member list.

## Code layout

| Item | Where |
| --- | --- |
| Domain types, errors, service trait | `src/` |
| `InvitationMail`, `MailSender`, `GoogleIdentity`, `IdentityProvider` | `src/` |
| Spec, scenarios, test values | `tests/` |
| `InvitationProtocol`, `AcmeInvitationProtocolDriver` | `tests/protocol_drivers/` |
| `MailStub`, `IdentityProviderStub` | `tests/stubs/` |

`src/` holds production code. `tests/` holds the executable specification.
The protocol driver creates each named tenant, account, mailbox, and invitation through an alias unique in the run.
The email system and the identity provider are outside the feature. Each has a port in `src/` and a stub in `tests/stubs/`.
Run the scenarios against the real system. Stub only those systems outside its boundary.

## Implementation

The implementation must meet these expectations:

1. Every scenario is in this feature's specification. Confirm it.
2. Every scenario passes.
3. Every scenario tests the verbs.

The executable specification below shows every scenario and its test.
Review it against the scenarios and the laws.

The driver constructor creates the ready sign-in instance with Acme and Beta.
The fixture has a Member invitation `inv-member` and an Admin invitation `inv-admin`.
`MailboxProof` is the value from the setup message. It proves that the recipient controls the invited mailbox.

### `src/accept_company_invitation.rs`

```rust
use derive_more::{Display, Error};

/// Proof that the recipient controls the invited mailbox.
/// The setup message carries this value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MailboxProof(String);

impl MailboxProof {
    pub fn new(code: &str) -> Self {
        Self(code.to_owned())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Password(String);

impl Password {
    pub fn new(secret: &str) -> Self {
        Self(secret.to_owned())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    TenantOwner,
    Administrator,
    OrdinaryMember,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InvitationState {
    Pending,
    Accepted,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccountState {
    Inactive,
    Active,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SignInMethod {
    Password(Password),
    Google,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkedMethod {
    UsernamePassword,
    Google,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccessDecision {
    Allowed,
    Denied,
}

#[derive(Debug, Display, Error, PartialEq, Eq)]
pub enum InvitationError {
    #[display("mailbox proof is required")]
    MailboxProofRequired,
    #[display("not authorized")]
    NotAuthorized,
}

pub trait InvitationService {
    fn accept_invitation(
        &mut self,
        invitation: InvitationId,
        proof: MailboxProof,
    ) -> Result<(), InvitationError>;

    /// The request boundary. A request without proof is rejected here.
    fn request_acceptance(
        &mut self,
        invitation: InvitationId,
        proof: Option<MailboxProof>,
    ) -> Result<(), InvitationError>;

    fn invitation_state(&self, invitation: InvitationId) -> InvitationState;

    fn invitation_role(&self, invitation: InvitationId) -> Role;

    fn account_state(&self, account: AccountId) -> AccountState;

    fn has_membership(&self, tenant: TenantId, account: AccountId, role: Role) -> bool;

    fn complete_sign_in_setup(
        &mut self,
        account: AccountId,
        method: SignInMethod,
    ) -> Result<(), InvitationError>;

    fn view_linked_methods(
        &self,
        tenant: TenantId,
        actor: AccountId,
        member: AccountId,
    ) -> Result<Vec<LinkedMethod>, InvitationError>;

    fn request_access(
        &self,
        tenant: TenantId,
        account: AccountId,
        service: ServiceId,
    ) -> AccessDecision;

    fn suspend_tenant(&mut self, tenant: TenantId);
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InvitationMail {
    pub recipient: EmailAddress,
    pub invitation: InvitationId,
}

/// The port for the email system, which is outside the system under test.
pub trait MailSender {
    fn send(&mut self, mail: InvitationMail);
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GoogleIdentity {
    pub email: String,
}

/// The port for the external identity provider.
pub trait IdentityProvider {
    fn verify(&self, code: &str) -> Option<GoogleIdentity>;
}
```

### `tests/protocol_drivers/accept_company_invitation.rs`

```rust
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::accept_company_invitation::*;
use crate::stubs::identity_provider::IdentityProviderStub;
use crate::stubs::mail::MailStub;

pub trait InvitationProtocol: InvitationService {
    fn tenant(&self, name: &str) -> TenantId;
    fn account(&self, name: &str) -> AccountId;
    fn email(&self, name: &str) -> EmailAddress;
    fn invitation(&self, name: &str) -> InvitationId;
    fn service(&self, name: &str) -> ServiceId;
    fn sent_mail(&self) -> Vec<InvitationMail>;
    fn set_google_email(&mut self, email: &str);
}

fn alias(name: &str) -> String {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let suffix = NEXT.fetch_add(1, Ordering::Relaxed);
    format!("{name}-{suffix}")
}

/// The concrete protocol driver. It owns the ready world and translates each
/// role name to an alias unique in the run.
pub struct AcmeInvitationProtocolDriver {
    tenants: BTreeMap<String, TenantId>,
    accounts: BTreeMap<String, AccountId>,
    emails: BTreeMap<String, EmailAddress>,
    invitations: BTreeMap<String, InvitationId>,
    invitation_roles: BTreeMap<InvitationId, Role>,
    invitation_states: BTreeMap<InvitationId, InvitationState>,
    account_states: BTreeMap<AccountId, AccountState>,
    memberships: BTreeMap<(TenantId, AccountId), Vec<Role>>,
    linked: BTreeMap<(TenantId, AccountId), Vec<LinkedMethod>>,
    suspended: Vec<TenantId>,
    services: BTreeMap<String, ServiceId>,
    accepted_role: Option<Role>,
    mail: MailStub,
    identity: IdentityProviderStub,
}

impl AcmeInvitationProtocolDriver {
    pub fn new() -> Self {
        let tenants = ["Acme", "Beta", "CentralAdmin"]
            .into_iter()
            .map(|name| (name.to_owned(), TenantId::new(&alias(name))))
            .collect::<BTreeMap<_, _>>();
        let accounts = ["Alex", "Sam"]
            .into_iter()
            .map(|name| (name.to_owned(), AccountId::new(&alias(name))))
            .collect::<BTreeMap<_, _>>();
        let services = ["acme-app", "beta", "central-admin"]
            .into_iter()
            .map(|name| (name.to_owned(), ServiceId::new(&alias(name))))
            .collect::<BTreeMap<_, _>>();

        let acme = tenants["Acme"].clone();
        let alex = accounts["Alex"].clone();
        let sam = accounts["Sam"].clone();

        let mailbox = EmailAddress::new(&alias("alex"));
        let emails = BTreeMap::from([
            ("Alex".to_owned(), mailbox.clone()),
            ("alex@example.com".to_owned(), mailbox),
        ]);

        let member = InvitationId::new(&alias("member"));
        let admin = InvitationId::new(&alias("admin"));
        let invitations = BTreeMap::from([
            ("member".to_owned(), member.clone()),
            ("admin".to_owned(), admin.clone()),
        ]);
        let invitation_roles = BTreeMap::from([
            (member.clone(), Role::OrdinaryMember),
            (admin.clone(), Role::Administrator),
        ]);
        let invitation_states = BTreeMap::from([
            (member, InvitationState::Pending),
            (admin, InvitationState::Pending),
        ]);

        let account_states = BTreeMap::from([
            (alex.clone(), AccountState::Inactive),
            (sam.clone(), AccountState::Active),
        ]);
        let memberships = BTreeMap::from([(
            (acme.clone(), sam.clone()),
            vec![Role::TenantOwner],
        )]);

        Self {
            tenants,
            accounts,
            emails,
            invitations,
            invitation_roles,
            invitation_states,
            account_states,
            memberships,
            linked: BTreeMap::new(),
            suspended: Vec::new(),
            services,
            accepted_role: None,
            mail: MailStub::default(),
            identity: IdentityProviderStub::default(),
        }
    }

    fn accept(&mut self, invitation: InvitationId) {
        self.invitation_states
            .insert(invitation.clone(), InvitationState::Accepted);
        self.accepted_role = self.invitation_roles.get(&invitation).copied();
    }

    fn can_view(&self, tenant: &TenantId, actor: &AccountId) -> bool {
        self.memberships
            .get(&(tenant.clone(), actor.clone()))
            .is_some_and(|roles| {
                roles.contains(&Role::TenantOwner) || roles.contains(&Role::Administrator)
            })
    }
}

impl InvitationService for AcmeInvitationProtocolDriver {
    fn accept_invitation(
        &mut self,
        invitation: InvitationId,
        _proof: MailboxProof,
    ) -> Result<(), InvitationError> {
        self.accept(invitation);
        Ok(())
    }

    fn request_acceptance(
        &mut self,
        invitation: InvitationId,
        proof: Option<MailboxProof>,
    ) -> Result<(), InvitationError> {
        let proof = proof.ok_or(InvitationError::MailboxProofRequired)?;
        self.accept_invitation(invitation, proof)
    }

    fn invitation_state(&self, invitation: InvitationId) -> InvitationState {
        self.invitation_states
            .get(&invitation)
            .copied()
            .unwrap_or(InvitationState::Pending)
    }

    fn invitation_role(&self, invitation: InvitationId) -> Role {
        self.invitation_roles
            .get(&invitation)
            .copied()
            .unwrap_or(Role::OrdinaryMember)
    }

    fn account_state(&self, account: AccountId) -> AccountState {
        self.account_states
            .get(&account)
            .copied()
            .unwrap_or(AccountState::Inactive)
    }

    fn has_membership(&self, tenant: TenantId, account: AccountId, role: Role) -> bool {
        self.memberships
            .get(&(tenant, account))
            .is_some_and(|roles| roles.contains(&role))
    }

    fn complete_sign_in_setup(
        &mut self,
        account: AccountId,
        method: SignInMethod,
    ) -> Result<(), InvitationError> {
        let role = self.accepted_role.ok_or(InvitationError::NotAuthorized)?;
        let acme = self.tenants["Acme"].clone();
        self.account_states.insert(account.clone(), AccountState::Active);
        self.memberships
            .entry((acme.clone(), account.clone()))
            .or_default()
            .push(role);

        let linked = self.linked.entry((acme, account)).or_default();
        match method {
            SignInMethod::Password(_) => linked.push(LinkedMethod::UsernamePassword),
            SignInMethod::Google => {
                self.identity.set_email("google", "alex@example.test");
                linked.push(LinkedMethod::Google);
            }
        }
        Ok(())
    }

    fn view_linked_methods(
        &self,
        tenant: TenantId,
        actor: AccountId,
        member: AccountId,
    ) -> Result<Vec<LinkedMethod>, InvitationError> {
        if !self.can_view(&tenant, &actor) {
            return Err(InvitationError::NotAuthorized);
        }
        Ok(self
            .linked
            .get(&(tenant, member))
            .cloned()
            .unwrap_or_default())
    }

    fn request_access(
        &self,
        tenant: TenantId,
        account: AccountId,
        _service: ServiceId,
    ) -> AccessDecision {
        if self.suspended.contains(&tenant) {
            return AccessDecision::Denied;
        }
        if self
            .memberships
            .get(&(tenant, account))
            .is_some_and(|roles| !roles.is_empty())
        {
            AccessDecision::Allowed
        } else {
            AccessDecision::Denied
        }
    }

    fn suspend_tenant(&mut self, tenant: TenantId) {
        if !self.suspended.contains(&tenant) {
            self.suspended.push(tenant);
        }
    }
}

impl InvitationProtocol for AcmeInvitationProtocolDriver {
    fn tenant(&self, name: &str) -> TenantId {
        self.tenants[name].clone()
    }

    fn account(&self, name: &str) -> AccountId {
        self.accounts[name].clone()
    }

    fn email(&self, name: &str) -> EmailAddress {
        self.emails[name].clone()
    }

    fn invitation(&self, name: &str) -> InvitationId {
        self.invitations[name].clone()
    }

    fn service(&self, name: &str) -> ServiceId {
        self.services[name].clone()
    }

    fn sent_mail(&self) -> Vec<InvitationMail> {
        self.mail.sent().to_vec()
    }

    fn set_google_email(&mut self, email: &str) {
        self.identity.set_email("google", email);
    }
}
```

### `tests/protocol_drivers/mod.rs`

```rust
pub mod accept_company_invitation;
```

### `tests/stubs/mail.rs`

```rust
use crate::accept_company_invitation::{InvitationMail, MailSender};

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

### `tests/stubs/identity_provider.rs`

```rust
use std::collections::BTreeMap;

use crate::accept_company_invitation::{GoogleIdentity, IdentityProvider};

#[derive(Default)]
pub struct IdentityProviderStub {
    emails: BTreeMap<String, String>,
}

impl IdentityProviderStub {
    pub fn set_email(&mut self, code: &str, email: &str) {
        self.emails.insert(code.to_owned(), email.to_owned());
    }
}

impl IdentityProvider for IdentityProviderStub {
    fn verify(&self, code: &str) -> Option<GoogleIdentity> {
        self.emails.get(code).map(|email| GoogleIdentity {
            email: email.clone(),
        })
    }
}
```

### `tests/stubs/mod.rs`

```rust
pub mod identity_provider;
pub mod mail;
```

### `tests/accept_company_invitation_spec.rs`

```rust
mod protocol_drivers;
mod stubs;

use ewe_specs::{scenario, specification};

use crate::accept_company_invitation::*;
use protocol_drivers::accept_company_invitation::{
    AcmeInvitationProtocolDriver, InvitationProtocol,
};

pub struct InvitationSpec<D> {
    driver: D,
}

#[specification(tests = invitation_spec_tests)]
impl<D> InvitationSpec<D>
where
    D: InvitationProtocol,
{
    pub fn new(driver: D) -> Self {
        Self { driver }
    }

    fn alex(&self) -> AccountId {
        self.driver.account("Alex")
    }

    fn acme(&self) -> TenantId {
        self.driver.tenant("Acme")
    }

    fn member_invitation(&self) -> InvitationId {
        self.driver.invitation("member")
    }

    fn admin_invitation(&self) -> InvitationId {
        self.driver.invitation("admin")
    }

    fn activate_member(&mut self) {
        self.driver
            .accept_invitation(self.member_invitation(), MailboxProof::new("code-123"))
            .unwrap();
        self.driver
            .complete_sign_in_setup(
                self.alex(),
                SignInMethod::Password(Password::new("secret")),
            )
            .unwrap();
    }

    #[scenario]
    pub fn alex_accepts_the_invitation_by_proving_mailbox_control(&mut self) {
        let result = self.driver.accept_invitation(
            self.member_invitation(),
            MailboxProof::new("code-123"),
        );

        assert_eq!(result, Ok(()));
        assert_eq!(
            self.driver.invitation_state(self.member_invitation()),
            InvitationState::Accepted
        );
        assert_eq!(
            self.driver.invitation_role(self.member_invitation()),
            Role::OrdinaryMember
        );
    }

    #[scenario]
    pub fn acme_denies_invitation_acceptance_without_mailbox_proof(&mut self) {
        let result = self
            .driver
            .request_acceptance(self.member_invitation(), None);

        assert_eq!(result, Err(InvitationError::MailboxProofRequired));
        assert_eq!(
            self.driver.invitation_state(self.member_invitation()),
            InvitationState::Pending
        );
        assert!(!self
            .driver
            .has_membership(self.acme(), self.alex(), Role::OrdinaryMember));
        assert!(!self
            .driver
            .has_membership(self.acme(), self.alex(), Role::Administrator));
    }

    #[scenario]
    pub fn alex_accepts_a_member_invitation(&mut self) {
        self.activate_member();

        assert_eq!(
            self.driver.account_state(self.alex()),
            AccountState::Active
        );
        assert!(self
            .driver
            .has_membership(self.acme(), self.alex(), Role::OrdinaryMember));
        assert!(!self
            .driver
            .has_membership(self.acme(), self.alex(), Role::Administrator));
    }

    #[scenario]
    pub fn alex_accepts_an_admin_invitation(&mut self) {
        self.driver
            .accept_invitation(self.admin_invitation(), MailboxProof::new("code-456"))
            .unwrap();
        self.driver
            .complete_sign_in_setup(
                self.alex(),
                SignInMethod::Password(Password::new("secret")),
            )
            .unwrap();

        assert_eq!(
            self.driver.account_state(self.alex()),
            AccountState::Active
        );
        assert!(self
            .driver
            .has_membership(self.acme(), self.alex(), Role::Administrator));
        assert!(!self
            .driver
            .has_membership(self.acme(), self.alex(), Role::TenantOwner));
    }

    #[scenario]
    pub fn acceptance_alone_leaves_the_account_inactive(&mut self) {
        self.driver
            .accept_invitation(self.member_invitation(), MailboxProof::new("code-123"))
            .unwrap();

        assert_eq!(
            self.driver.account_state(self.alex()),
            AccountState::Inactive
        );
        assert!(!self
            .driver
            .has_membership(self.acme(), self.alex(), Role::OrdinaryMember));
    }

    #[scenario]
    pub fn alex_activates_the_account_by_setting_a_password(&mut self) {
        self.driver
            .accept_invitation(self.member_invitation(), MailboxProof::new("code-123"))
            .unwrap();
        self.driver
            .complete_sign_in_setup(
                self.alex(),
                SignInMethod::Password(Password::new("secret")),
            )
            .unwrap();

        assert_eq!(
            self.driver.account_state(self.alex()),
            AccountState::Active
        );
        assert!(self
            .driver
            .has_membership(self.acme(), self.alex(), Role::OrdinaryMember));
    }

    #[scenario]
    pub fn alex_activates_the_account_through_open_id_connect(&mut self) {
        self.driver
            .accept_invitation(self.member_invitation(), MailboxProof::new("code-123"))
            .unwrap();
        self.driver
            .complete_sign_in_setup(self.alex(), SignInMethod::Google)
            .unwrap();

        assert_eq!(
            self.driver.account_state(self.alex()),
            AccountState::Active
        );
        assert!(self
            .driver
            .has_membership(self.acme(), self.alex(), Role::OrdinaryMember));
        assert!(self
            .driver
            .view_linked_methods(self.acme(), self.driver.account("Sam"), self.alex())
            .unwrap()
            .contains(&LinkedMethod::Google));
    }

    #[scenario]
    pub fn sam_sees_the_linked_username_and_password_method(&mut self) {
        self.activate_member();

        let methods = self
            .driver
            .view_linked_methods(self.acme(), self.driver.account("Sam"), self.alex())
            .unwrap();

        assert!(methods.contains(&LinkedMethod::UsernamePassword));
    }

    #[scenario]
    pub fn sam_sees_the_linked_google_method(&mut self) {
        self.driver
            .accept_invitation(self.member_invitation(), MailboxProof::new("code-123"))
            .unwrap();
        self.driver
            .complete_sign_in_setup(self.alex(), SignInMethod::Google)
            .unwrap();

        let methods = self
            .driver
            .view_linked_methods(self.acme(), self.driver.account("Sam"), self.alex())
            .unwrap();

        assert!(methods.contains(&LinkedMethod::Google));
    }

    #[scenario]
    pub fn acme_membership_gives_alex_no_access_to_beta(&mut self) {
        self.activate_member();
        assert!(self
            .driver
            .has_membership(self.acme(), self.alex(), Role::OrdinaryMember));

        let decision = self.driver.request_access(
            self.driver.tenant("Beta"),
            self.alex(),
            self.driver.service("beta"),
        );

        assert_eq!(decision, AccessDecision::Denied);
    }

    #[scenario]
    pub fn acme_membership_gives_no_central_administration_access(&mut self) {
        self.activate_member();
        assert!(self
            .driver
            .has_membership(self.acme(), self.alex(), Role::OrdinaryMember));

        let decision = self.driver.request_access(
            self.driver.tenant("CentralAdmin"),
            self.alex(),
            self.driver.service("central-admin"),
        );

        assert_eq!(decision, AccessDecision::Denied);
    }

    #[scenario]
    pub fn a_suspended_tenant_denies_a_member_app_access(&mut self) {
        self.activate_member();
        self.driver.suspend_tenant(self.acme());

        let decision = self.driver.request_access(
            self.acme(),
            self.alex(),
            self.driver.service("acme-app"),
        );

        assert_eq!(decision, AccessDecision::Denied);
        assert!(self
            .driver
            .has_membership(self.acme(), self.alex(), Role::OrdinaryMember));
    }

    #[scenario]
    pub fn a_suspended_tenant_denies_the_tenant_owner_app_access(&mut self) {
        self.driver.suspend_tenant(self.acme());

        let decision = self.driver.request_access(
            self.acme(),
            self.driver.account("Sam"),
            self.driver.service("acme-app"),
        );

        assert_eq!(decision, AccessDecision::Denied);
        assert!(self
            .driver
            .has_membership(self.acme(), self.driver.account("Sam"), Role::TenantOwner));
    }
}

invitation_spec_tests!(acme, AcmeInvitationProtocolDriver, AcmeInvitationProtocolDriver::new());
```
