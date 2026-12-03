# Feature: Keep tenant accounts separate

## Context

A tenant groups users and access rules. A tenant can represent a product, a company, or a marketplace.
Acme and Beta are separate tenants within one instance of the login service.
Each tenant app recognises the member through their account in that tenant.
The central administration app uses access to the instance.
A linked sign-in method proves control of an existing tenant account. Two methods can report the same email address.

## Scenarios

```gherkin
Feature: Keep tenant accounts separate

  Background:
    Given the apps are ready for use
    And Alex has an Acme account

  Rule: Access to a tenant app requires membership and proof for an account in that tenant

    Scenario: Alex cannot use the Acme sign-in to enter Beta
      Given Alex is signed in to Acme and has no membership in Beta
      When Alex asks to enter the Beta app with the Acme sign-in
      Then the Beta app denies access

  Rule: A matching email address cannot prove control of an existing account

    Scenario: Alex cannot enter Acme with an unlinked method
      Given an unlinked sign-in method reports Alex's Acme email address
      When Alex tries to sign in to Acme with that method
      Then the app refuses access to the existing Acme account

  Rule: Access to the central administration app requires access to the instance

    Scenario: Alex cannot use the Acme sign-in to enter the central administration app
      Given Alex is signed in to Acme and has no access to the instance
      When Alex asks to enter the central administration app with the Acme sign-in
      Then the central administration app denies access
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
|---|---|---|---|
| Sign in | Behaviour | A person uses a sign-in method for a tenant app. | The app recognises the confirmed account in its tenant or refuses sign-in. |
| Enter app | Behaviour | A signed-in person asks to enter another app. | The requested app allows or denies access under its own rules. |

## Scope

| Entity | Meaning | Sole writer |
|---|---|---|
| Tenant membership | A person's membership in one tenant. | The tenant membership service. |
| Sign-in link | The relation between a sign-in method and a tenant account. | The tenant account service. |
| Instance access | A person's right to use the central administration app. | The instance's access management. |
| App session | The signed-in access for the app. | The app that establishes the session. |

The feature covers which account and access rules the requested app uses.
It reads membership, sign-in links, and instance access from their owners.
It leaves membership grants to the [membership story](../../02-company-access/STORY.md).

## Laws

| Law | Kind | Statement |
|---|---|---|
| L1 | Bound | Signed-in access to a tenant app requires membership and a linked sign-in method for that tenant. |
| L2 | Linkage | Matching email addresses cannot establish a link or give access to an existing tenant account. |
| L3 | Bound | Access to the central administration app requires access to the instance. |

**Must have.** Each tenant app needs the account identity in its tenant.

**Must do.** Each app must decide access in its own scope.

**Must not.** A sign-in attempt must never link a method based on a matching email address.

## Invariants

| Invariant | Statement |
|---|---|
| I1 | An Acme sign-in gives Alex no membership in Beta. |
| I2 | A matching email address alone adds no sign-in link to an existing account. |
| I3 | An Acme sign-in grants no access to the instance. |

## Verification

### Deterministic checks

- Run each named scenario from a fresh ready system with the membership and access stated in the scenario.
- Run the same specification against the in-process behaviour and an independent app that checks the signed identity statement.
- Check the separate tenant account and provider link against the [identity research](../research/01-company-account-identity.md).
- Formal proof is not applicable. The examples check the observable result of each access request.

### Agentic checks

- Run each denied request through its app. Compare the displayed result with the scenario.
- Review each driver to confirm that the app or access service makes the decision.

The [OpenID Connect source review](../research/00-openid-login-system.md#what-counts-as-proof) records the evidence still needed from an independent app.

## Implementation

The executable specification takes a driver for the ready apps and runs the named tests with each applicable driver.
Each test prepares the account state, makes one access request, and asserts the returned denial.
The driver passes the supplied sign-in proof to the system and translates its response. It applies no permission or account matching rules.

| Story behaviour and law | Named test | Arrange | Act | Assert |
|---|---|---|---|---|
| B8, L1, I1 | `alex_cannot_use_the_acme_sign_in_to_enter_beta` | Alex is signed in to Acme and has no membership in Beta. | Ask for entry to the Beta app with the Acme sign-in. | The Beta app denies access. |
| B9, L2, I2 | `alex_cannot_enter_acme_with_an_unlinked_method` | The unlinked method reports the Acme account's email address. | Sign in to Acme with the unlinked method. | The Acme app refuses access to the existing account. |
| B10, L3, I3 | `alex_cannot_use_the_acme_sign_in_to_enter_the_central_administration_app` | Alex is signed in to Acme and has no instance access. | Ask for entry to the central administration app with the Acme sign-in. | The central administration app denies access. |

For I1, I2, and I3, compare the relevant membership, sign-in link, or instance access before and after the denied request.
A change to that record fails the invariant check.
