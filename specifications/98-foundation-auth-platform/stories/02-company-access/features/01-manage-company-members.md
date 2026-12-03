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

**Deterministic checks.** Run one named test per scenario against a ready system.
Compare each action result with the expected observation below.
Formal proof is not applicable. The executable specification checks the access decisions and account states.

**Agentic checks.** Review each test against its scenario and confirm that the driver translates the request and result.

## Implementation

The test descriptions below define expected results. Each test starts with a fresh ready system.

| Law and behaviour | Verb | Named test | Expected result |
| --- | --- | --- | --- |
| L1, B2 | `invite_member` | Acme accepts an invitation request from an Acme administrator | Alex receives an email invitation for ordinary Acme membership. |
| L1, B2 | `view_linked_methods` | Acme allows a linked method request from an Acme administrator | Acme shows Alex’s username and password method. |
| L1, B2 | `invite_member` | Acme denies an invitation request from an ordinary Acme member | Acme denies the invitation request. |
| L1, B2 | `view_linked_methods` | Acme denies a linked method request from an ordinary Acme member | Acme denies the linked method request. |
| L2, B2 | `invite_member` | Acme denies an invitation request from a Beta administrator | Acme denies the invitation request. |
| L2, B2 | `view_linked_methods` | Acme denies a linked method request from a Beta administrator | Acme denies the linked method request. |
| L1, B2 | `invite_member` | Acme denies an invitation request from a former Acme administrator | Acme denies the invitation request. |
| L1, B2 | `view_linked_methods` | Acme denies a linked method request from a former Acme administrator | Acme denies the linked method request. |

```text
for each named test:
    system = ready_sign_in_instance("Acme", "Beta")
    driver = translate_requests_for(system)
    driver.arrange(test.given)
    result = driver.perform(test.when)
    assert observe(result) == test.expected_result
```
