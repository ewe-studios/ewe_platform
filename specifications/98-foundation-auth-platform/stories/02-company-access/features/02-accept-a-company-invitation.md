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

**Deterministic checks.** Run one named test per scenario against a ready system.
Compare each action result with the expected observation below.
Formal proof is not applicable. The executable specification checks the access decisions and account states.

**Agentic checks.** Review each test against its scenario and confirm that the driver translates the request and result.

## Implementation

The test descriptions below define expected results. Each test starts with a fresh ready system.

| Law and behaviour | Verb | Named test | Expected result |
| --- | --- | --- | --- |
| L1, B3 | `accept_invitation` | Alex accepts the invitation by proving mailbox control | Acme accepts the invitation. |
| L1, B3 | `accept_invitation` | Acme denies invitation acceptance without mailbox proof | Acme denies acceptance without offering setup or granting membership. |
| L2, B4 | `accept_invitation` | Acceptance alone leaves Alex’s account inactive | Alex’s Acme account remains inactive. |
| L2, B4 | `complete_sign_in_setup` | Alex activates the account by setting a password | Acme activates Alex’s ordinary member account. |
| L2, B4 | `complete_sign_in_setup` | Alex activates the account through OpenID Connect | Acme activates Alex’s ordinary member account. |
| L3, B4 | `view_linked_methods` | Sam sees Alex’s linked username and password method | Acme shows Alex’s linked username and password method. |
| L3, B4 | `view_linked_methods` | Sam sees Alex’s linked Google method | Acme shows Alex’s linked Google method. |
| L4, B5 | `request_access` | Acme membership gives Alex no access to Beta | Beta denies access. |
| L4, B5 | `request_access` | Acme membership gives Alex no central administration access | the central administration app denies access. |

```text
for each named test:
    system = ready_sign_in_instance("Acme", "Beta")
    driver = translate_requests_for(system)
    driver.arrange(test.given)
    result = driver.perform(test.when)
    assert observe(result) == test.expected_result
```
