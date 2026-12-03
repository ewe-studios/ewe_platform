# Feature: Sign in to a tenant app

## Context

A tenant can represent a product, a company, or a marketplace. Acme is the tenant in these examples.
Acme's reporting app recognises a signed-in person through their Acme account.
A linked sign-in method proves control of that account. An app session records the signed-in access.
Acme grants report permission to an account for a specific report.

## Scenarios

```gherkin
Feature: Sign in to a tenant app

  Background:
    Given Acme's reporting app is ready for use
    And Alex has an Acme account

  Rule: The app signs Alex in only when it confirms the Acme account

    Scenario: Alex signs in to the Acme reporting app
      Given Alex is signed out and has a linked sign-in method
      When Alex signs in with the linked method
      Then the app recognises Alex as signed in to the Acme account

    Scenario: Alex stays signed out when account confirmation fails
      Given Alex is signed out and the sign-in proof cannot confirm the Acme account
      When Alex tries to sign in
      Then the app refuses sign-in

  Rule: A linked Google account identifies the same Acme account after an email change

    Scenario: Alex returns after the Google email address changes
      Given Alex's linked Google account now has a different email address
      When Alex signs in with that Google account
      Then the app recognises Alex as signed in to the existing Acme account

  Rule: An expired sign-in requires new proof before the app grants access

    Scenario: Alex needs to sign in again after expiry
      Given Alex's Acme sign-in has expired
      And Acme permits Alex to read the sales report
      When Alex asks to read the sales report
      Then the app asks Alex to sign in again

    Scenario: Alex returns to the Acme account after expiry
      Given the app has asked Alex to sign in again for the sales report
      And Alex has a linked sign-in method
      When Alex signs in again with the linked method
      Then the app recognises Alex as signed in to the existing Acme account

    Scenario: Alex continues to the requested report after signing in again
      Given the sales report is Alex's pending request after expiry
      And Acme permits Alex to read the sales report
      And Alex has a linked sign-in method
      When Alex signs in again with the linked method
      Then the app opens the requested sales report

  Rule: A signed-in member receives a report only when Acme permits the account to read it

    Scenario: Alex reads a report with permission
      Given Alex is signed in to the Acme account
      And Acme permits Alex to read the sales report
      When Alex asks to read the sales report
      Then the app shows the sales report

    Scenario: Alex cannot read a report without permission
      Given Alex is signed in to the Acme account
      And Acme grants Alex no permission to read the payroll report
      When Alex asks to read the payroll report
      Then the app denies the payroll report request
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
|---|---|---|---|
| Sign in | Behaviour | A member uses a sign-in method in the app. | The app recognises the confirmed Acme account or refuses sign-in. |
| Read report | Behaviour | A member asks to read a report. | The app shows the report, requires sign-in, or denies the request. |

## Scope

| Entity | Meaning | Sole writer |
|---|---|---|
| App session | Signed-in access to the reporting app as a confirmed account. | The reporting app. |
| Tenant account and sign-in link | The member's Acme account and its relation to a sign-in method. | The tenant account service. |
| Report permission | The account's right to read a report. | Acme's access management. |

The feature covers the reporting app's sign-in and report access decisions.
It uses the tenant account, the sign-in link, and the report permission from their owners.
The app can use the sign-in link again after expiry. Reading a report cannot change access rights.
The separate [account boundaries feature](01-company-account-boundaries.md) covers other tenants and the central app.

## Laws

| Law | Kind | Statement |
|---|---|---|
| L1 | Ordering | The app creates signed-in access only after it confirms the tenant account. |
| L2 | Linkage | A linked Google account identifies the same tenant account when its email address changes. |
| L3 | Ordering | After sign-in expires, the app requires new proof before it can grant access to the requested report. |
| L4 | Bound | The app shows a report only when a signed-in account has permission to read it. |

**Must have.** The app needs the account identity within Acme and the permission for the requested report.

**Must do.** The app must confirm the account before sign-in. It must check report permission when it grants access.

**Must not.** The app must never disclose a report when the sign-in expires or the account lacks permission.

## Invariants

| Invariant | Statement |
|---|---|
| I1 | An app session identifies an account within its own tenant. |
| I2 | An unconfirmed account has no new signed-in access. |
| I3 | A Google email address change preserves the link to the existing Acme account. |
| I4 | An expired sign-in gives no report access. |
| I5 | App sign-in and report reads change no report permissions. |

## Verification

### Deterministic checks

- Run each named scenario from a fresh ready app with the stated account, session, and report permission.
- Run the same specification against the in-process behaviour and an independent relying app, which checks the signed identity statement.
- Check the relying app against the [OpenID Connect evidence](../research/00-openid-login-system.md#what-counts-as-proof).
- Review the [account identity evidence](../research/01-company-account-identity.md) for the email change and expiry cases.
- Formal proof is not applicable. The examples check observable account and report access outcomes.

### Agentic checks

- Run the sign-in and report request examples through the reporting app. Check the displayed outcome against each scenario.
- Review the drivers for policy decisions. They must pass requests to the system and translate its observable results.

The source review supplies evidence about existing code. The full independent app journey still needs a passing result.

## Implementation

The executable specification takes a driver for a ready reporting app and runs every scenario with each applicable driver.
Each test sets the named fixture state, calls one business action, and checks the returned outcome.
A driver prepares the fixture and translates requests and responses. The system decides account identity, sign-in validity, and permission.

| Story behaviour and law | Named test | Arrange | Act | Assert |
|---|---|---|---|---|
| B1, L1, I1 | `alex_signs_in_to_the_acme_reporting_app` | Alex is signed out and has a linked Acme method. | Sign in with the method. | The outcome identifies Alex's signed-in Acme account. |
| B6, L1, I2 | `alex_stays_signed_out_when_account_confirmation_fails` | Alex is signed out and has proof that cannot confirm the account. | Try to sign in. | The outcome is a sign-in refusal. |
| B3, L2, I3 | `alex_returns_after_the_google_email_address_changes` | The existing linked Google account has a new email address. | Sign in with that Google account. | The outcome identifies the original Acme account. |
| B4, L3, I4 | `alex_needs_to_sign_in_again_after_expiry` | Alex has an expired sign-in and permission for the sales report. | Request the sales report. | The outcome requires a new sign-in. |
| B5, L3, I1 | `alex_returns_to_the_acme_account_after_expiry` | Alex needs to sign in again for the sales report and has a linked method. | Sign in again with the linked method. | The outcome identifies the existing Acme account. |
| B11, L3, L4 | `alex_continues_to_the_requested_report_after_signing_in_again` | Alex has a pending sales report request after expiry, report permission, and a linked method. | Sign in again with the linked method. | The app opens the pending sales report. |
| B2, L4 | `alex_reads_a_report_with_permission` | Alex has signed in and has permission for the sales report. | Request the sales report. | The outcome supplies the sales report. |
| B7, L4 | `alex_cannot_read_a_report_without_permission` | Alex has signed in and has no permission for the payroll report. | Request the payroll report. | The outcome denies the report request. |

For I5, compare the account's report permissions before and after sign-in and report reads.
A permission write during either action fails that invariant check.
