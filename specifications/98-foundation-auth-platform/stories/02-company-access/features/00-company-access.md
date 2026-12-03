# Feature: Grant and remove tenant roles

## Context

The provider creates tenants after setting up the sign-in instance.
The SuperAdmin is the only person who can change a tenant role. A tenant role defines what a person can do in that tenant.

## Scenarios

```gherkin
Feature: Grant and remove tenant roles

  Background:
    Given a ready sign-in instance with Acme and Beta tenants

  Rule: An administrator role grants member management permission in the selected tenant

    Scenario: The SuperAdmin appoints Sam as an Acme administrator
      Given Sam has an ordinary Acme account
      When the SuperAdmin grants Sam the Acme administrator role
      Then Sam gains Acme administrator access

    Scenario: The SuperAdmin removes Sam’s Acme administrator role
      Given Sam is an Acme administrator
      When the SuperAdmin removes Sam’s Acme administrator role
      Then Sam loses Acme administrator access

  Rule: Only the SuperAdmin can change tenant roles

    Scenario: Acme denies an administrator’s request to grant a role
      Given Sam is an Acme administrator and Alex is an ordinary Acme member
      When Sam tries to grant Alex the Acme administrator role
      Then Acme denies the role change and Alex remains an ordinary member

    Scenario: Acme denies an administrator’s request to remove a role
      Given Sam and Alex are Acme administrators
      When Sam tries to remove Alex’s Acme administrator role
      Then Acme denies the role change and Alex remains an administrator
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| grant_role | Entity | The SuperAdmin selects a tenant, account and role | The account gains the role in that tenant. |
| remove_role | Entity | The SuperAdmin selects a tenant, account and assigned role | The account loses the role in that tenant. |

## Scope

**Inside.** The role assignment for the selected tenant account. The tenant role feature is its only writer.

**Outside.** The SuperAdmin provisions tenants. The member management feature checks permissions for invitations and linked methods.

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Bound | Only the SuperAdmin can change tenant roles |
| L2 | Linkage | An administrator role grants member management permission in the selected tenant |

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | A tenant role applies to the tenant that owns the account. |
| I2 | A denied role change leaves the role assignment intact. |

## Verification

**Deterministic checks.** Run one named test per scenario against a ready system.
Compare each action result with the expected observation below.
Formal proof is not applicable. The executable specification checks the access decisions and account states.

**Agentic checks.** Review each test against its scenario and confirm that the driver translates the request and result.

## Implementation

The test descriptions below define expected results. Each test starts with a fresh ready system.

| Law and behaviour | Verb | Named test | Expected result |
| --- | --- | --- | --- |
| L2, B1 | `grant_role` | The SuperAdmin appoints Sam as an Acme administrator | Sam gains Acme administrator access. |
| L2, B1 | `remove_role` | The SuperAdmin removes Sam’s Acme administrator role | Sam loses Acme administrator access. |
| L1, B1 | `grant_role` | Acme denies an administrator’s request to grant a role | Acme denies the role change and Alex remains an ordinary member. |
| L1, B1 | `remove_role` | Acme denies an administrator’s request to remove a role | Acme denies the role change and Alex remains an administrator. |

```text
for each named test:
    system = ready_sign_in_instance("Acme", "Beta")
    driver = translate_requests_for(system)
    driver.arrange(test.given)
    result = driver.perform(test.when)
    assert observe(result) == test.expected_result
```
