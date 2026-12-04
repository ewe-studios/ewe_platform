# Feature: Accept a tenant invitation

## Context

An invitation offers ordinary membership in a tenant that the provider already created.
The service sends the invitation by email by default. The recipient proves control of the invited mailbox and accepts the offer.
The invited account becomes active when the recipient completes sign-in setup.
OpenID Connect lets the service verify sign-in through an external account, such as Google.

## Scenarios

```gherkin
Feature: Accept a tenant invitation

  Background:
    Given a ready sign-in instance with Acme and Beta tenants

  Rule: Mailbox proof is required before invitation acceptance and choice of sign-in method

    Scenario: Alex accepts the invitation by proving mailbox control
      Given Sam has invited alex@example.com to Acme as an ordinary member
      When Alex accepts the Acme invitation with proof of control of alex@example.com
      Then Acme accepts the invitation

    Scenario: Acme denies invitation acceptance without mailbox proof
      Given Sam has invited alex@example.com to Acme as an ordinary member
      When Alex requests invitation acceptance without proof of mailbox control
      Then Acme denies acceptance without offering setup or granting membership

  Rule: An accepted invitation activates the account only when sign-in setup completes

    Scenario: Acceptance alone leaves Alex’s account inactive
      Given Sam has invited alex@example.com to Acme as an ordinary member
      When Alex accepts the Acme invitation with mailbox proof
      Then Alex’s Acme account remains inactive

    Scenario: Alex activates the account by setting a password
      Given Alex has accepted the Acme invitation and sign-in setup is pending
      When Alex completes username and password setup by setting a password
      Then Acme activates Alex’s ordinary member account

    Scenario: Alex activates the account through OpenID Connect
      Given Alex has accepted the Acme invitation at alex@example.com and setup is pending
      When Alex completes setup with the Google account alex@social.example through OpenID Connect
      Then Acme activates Alex’s ordinary member account

  Rule: An activated account links the chosen method to ordinary membership in the inviting tenant

    Scenario: Sam sees Alex’s linked username and password method
      Given Alex has an active ordinary Acme account linked to the username and password method
      When Sam as an Acme administrator reads Alex’s entry in the member list
      Then Acme shows Alex’s linked username and password method

    Scenario: Sam sees Alex’s linked Google method
      Given Alex has an active ordinary Acme account linked to Google through OpenID Connect
      When Sam as an Acme administrator reads Alex’s entry in the member list
      Then Acme shows Alex’s linked Google method

  Rule: Ordinary membership grants access only within the inviting tenant

    Scenario: Acme membership gives Alex no access to Beta
      Given Alex has only ordinary Acme membership
      When Alex requests access to Beta with the Acme account
      Then Beta denies access

    Scenario: Acme membership gives Alex no central administration access
      Given Alex has only ordinary Acme membership
      When Alex requests access to the central administration app with the Acme account
      Then the central administration app denies access
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| accept_invitation | Entity | The recipient accepts the invitation with proof of control of the invited mailbox | The service records acceptance. |
| complete_sign_in_setup | Behaviour | The recipient sets a password or proves control of a social account through OpenID Connect | The tenant account becomes active with ordinary membership and a linked method. |
| view_linked_methods | Entity | An administrator checks the activated account in the member list | The service shows the linked method. |
| request_access | Entity | A member uses the account to request access | The selected service checks its own access rules. |

## Scope

**Inside.** Invitation acceptance owns acceptance and completion of sign-in setup. It writes the invited account’s activation state and initial method link.

**Outside.** Member management creates the invitation offer and reads linked methods. The SuperAdmin provisions tenants. The social provider authenticates its own account. Tenant and central apps check their own access rules.

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Ordering | Mailbox proof is required before invitation acceptance and choice of sign-in method |
| L2 | Ordering | An accepted invitation activates the account only when sign-in setup completes |
| L3 | Linkage | An activated account links the chosen method to ordinary membership in the inviting tenant |
| L4 | Bound | Ordinary membership grants access only within the inviting tenant |

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | Account activation applies to an account in an existing tenant. |
| I2 | A pending invitation gives no active membership. |
| I3 | A linked social account can use an email address different from the invitation address. |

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
We assessed Lean and Bend. We do not add a formal proof. The laws are ordering and linkage rules. The executable specification checks the invitation and account state after each step.

**Agentic checks.** An agent runs the scenarios against the page. It checks the invitation message, the account state, and the linked method in the member list.

## Implementation

The implementation must meet these expectations:

1. Every scenario is in this feature's specification. Confirm it.
2. Every scenario passes.
3. Every scenario tests the verbs.

The executable specification below shows every scenario and its test.
Review it against the scenarios and the laws.

The driver constructor creates the ready sign-in instance with Acme and Beta.
`MailboxProof` is the value from the setup message. It proves that the recipient controls the invited mailbox.

```rust
use ewe_specs::{specification, when};

/// Proof that the recipient controls the invited mailbox.
/// The setup message carries this value.
pub struct MailboxProof(String);

impl MailboxProof {
    pub fn new(code: &str) -> Self {
        Self(code.to_owned())
    }
}

pub enum InvitationState {
    Pending,
    Accepted,
}

pub enum AccountState {
    Inactive,
    Active,
}

#[derive(Debug, PartialEq, Eq)]
pub enum InvitationError {
    MailboxProofRequired,
    NotAuthorized,
}

pub struct Password(String);

impl Password {
    pub fn new(secret: &str) -> Self {
        Self(secret.to_owned())
    }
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
}

pub struct InvitationSpec<D> {
    driver: D,
}

#[specification(tests = invitation_spec_tests)]
impl<D> InvitationSpec<D>
where
    D: InvitationService,
{
    pub fn new(driver: D) -> Self {
        Self { driver }
    }

    #[when]
    pub fn alex_accepts_the_invitation_by_proving_mailbox_control(&mut self) {
        let invitation = InvitationId::new("inv-1");

        let result = self.driver.accept_invitation(
            invitation.clone(),
            MailboxProof::new("code-123"),
        );

        assert_eq!(result, Ok(()));
        assert_eq!(
            self.driver.invitation_state(invitation),
            InvitationState::Accepted
        );
    }

    #[when]
    pub fn acme_membership_gives_alex_no_access_to_beta(&mut self) {
        let decision = self.driver.request_access(
            TenantId::new("Beta"),
            AccountId::new("Alex"),
            ServiceId::new("beta"),
        );

        assert_eq!(decision, AccessDecision::Denied);
    }

    #[when]
    pub fn acme_denies_invitation_acceptance_without_mailbox_proof(&mut self) {
        let invitation = InvitationId::new("inv-1");

        let result = self.driver.request_acceptance(invitation.clone(), None);

        assert_eq!(result, Err(InvitationError::MailboxProofRequired));
        assert_eq!(
            self.driver.invitation_state(invitation),
            InvitationState::Pending
        );
    }

    #[when]
    pub fn acceptance_alone_leaves_the_account_inactive(&mut self) {
        let alex = AccountId::new("Alex");
        let acme = TenantId::new("Acme");

        self.driver
            .accept_invitation(
                InvitationId::new("inv-1"),
                MailboxProof::new("code-123"),
            )
            .unwrap();

        assert_eq!(
            self.driver.account_state(alex.clone()),
            AccountState::Inactive
        );
        assert!(!self
            .driver
            .has_membership(acme, alex, Role::OrdinaryMember));
    }

    #[when]
    pub fn alex_activates_the_account_by_setting_a_password(&mut self) {
        let alex = AccountId::new("Alex");
        let acme = TenantId::new("Acme");

        self.driver
            .accept_invitation(
                InvitationId::new("inv-1"),
                MailboxProof::new("code-123"),
            )
            .unwrap();
        self.driver
            .complete_sign_in_setup(
                alex.clone(),
                SignInMethod::Password(Password::new("secret")),
            )
            .unwrap();

        assert_eq!(
            self.driver.account_state(alex.clone()),
            AccountState::Active
        );
        assert!(self
            .driver
            .has_membership(acme, alex, Role::OrdinaryMember));
    }

    #[when]
    pub fn alex_activates_the_account_through_open_id_connect(&mut self) {
        let alex = AccountId::new("Alex");
        let acme = TenantId::new("Acme");

        self.driver
            .accept_invitation(
                InvitationId::new("inv-1"),
                MailboxProof::new("code-123"),
            )
            .unwrap();
        self.driver
            .complete_sign_in_setup(
                alex.clone(),
                SignInMethod::OpenIdConnect("alex@social.example"),
            )
            .unwrap();

        assert_eq!(
            self.driver.account_state(alex.clone()),
            AccountState::Active
        );
        assert!(self
            .driver
            .has_membership(acme.clone(), alex.clone(), Role::OrdinaryMember));
        assert!(self
            .driver
            .view_linked_methods(acme, AccountId::new("Sam"), alex)
            .unwrap()
            .contains(&LinkedMethod::Google));
    }

    #[when]
    pub fn sam_sees_the_linked_username_and_password_method(&mut self) {
        let alex = AccountId::new("Alex");

        self.driver
            .accept_invitation(
                InvitationId::new("inv-1"),
                MailboxProof::new("code-123"),
            )
            .unwrap();
        self.driver
            .complete_sign_in_setup(
                alex.clone(),
                SignInMethod::Password(Password::new("secret")),
            )
            .unwrap();

        let methods = self
            .driver
            .view_linked_methods(TenantId::new("Acme"), AccountId::new("Sam"), alex)
            .unwrap();

        assert!(methods.contains(&LinkedMethod::UsernamePassword));
    }

    #[when]
    pub fn sam_sees_the_linked_google_method(&mut self) {
        let alex = AccountId::new("Alex");

        self.driver
            .accept_invitation(
                InvitationId::new("inv-1"),
                MailboxProof::new("code-123"),
            )
            .unwrap();
        self.driver
            .complete_sign_in_setup(
                alex.clone(),
                SignInMethod::OpenIdConnect(EmailAddress::new("alex@social.example")),
            )
            .unwrap();

        let methods = self
            .driver
            .view_linked_methods(TenantId::new("Acme"), AccountId::new("Sam"), alex)
            .unwrap();

        assert!(methods.contains(&LinkedMethod::Google));
    }

    #[when]
    pub fn acme_membership_gives_no_central_administration_access(&mut self) {
        let decision = self.driver.request_access(
            TenantId::new("CentralAdmin"),
            AccountId::new("Alex"),
            ServiceId::new("central-admin"),
        );

        assert_eq!(decision, AccessDecision::Denied);
    }
}

invitation_spec_tests!(acme, AcmeInvitationDriver, AcmeInvitationDriver::new());
```
