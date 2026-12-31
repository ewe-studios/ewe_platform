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

See the [technical plan](../plans/technicals/02-accept-a-company-invitation/core.md) for the production module map, executable specification table, and verification commands.
The implementation meets three expectations:

1. Map every Gherkin scenario to an executable test.
2. Pass every scenario against the real production service.
3. Verify every verb and authorization boundary.
