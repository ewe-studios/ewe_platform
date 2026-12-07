# Feature: Sign in to a tenant app

## Context

A tenant can represent a product, a company, or a marketplace. Acme is the tenant in these examples.
Acme's reporting app recognises a signed-in person through their Acme account.
A linked sign-in method proves control of that account. An app session records the signed-in access for one account in one tenant.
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
      Then the app recognises Alex's Acme account as signed in

    Scenario: Alex stays signed out when account confirmation fails
      Given Alex is signed out and the sign-in proof cannot confirm the Acme account
      When Alex tries to sign in
      Then the app refuses sign-in

  Rule: A linked Google account identifies the same Acme account after an email change

    Scenario: Alex returns after the Google email address changes
      Given Alex's linked Google account now has a different email address
      When Alex signs in with that Google account
      Then the app recognises Alex's existing Acme account as signed in

  Rule: An expired sign-in requires new proof before the app grants access

    Scenario: Alex needs to sign in again after expiry
      Given Alex's Acme sign-in has expired
      And Acme permits Alex to read the sales report
      When Alex asks to read the sales report
      Then the app asks Alex to sign in again

    Scenario: Alex returns to the Acme account after expiry
      Given Alex's Acme sign-in has expired
      And Alex has no pending report request
      And Alex has a linked sign-in method
      When Alex signs in again with the linked method
      Then the app recognises Alex's existing Acme account as signed in
      And the app opens no report

    Scenario: Alex continues to the requested report after signing in again
      Given the sales report is Alex's pending request after expiry
      And Acme permits Alex to read the sales report
      And Alex has a linked sign-in method
      When Alex signs in again with the linked method
      Then the app recognises Alex's existing Acme account as signed in
      And the app opens the requested sales report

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

  Rule: Sign-in and report reads change no report permissions

    Scenario: Alex's report permissions do not change after sign-in and a report read
      Given Alex is signed in to the Acme account
      And Acme permits Alex to read the sales report
      And Acme grants Alex no permission to read the payroll report
      When Alex reads the sales report
      Then the app shows the sales report
      And Acme still permits Alex to read the sales report
      And Acme still grants Alex no permission to read the payroll report
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
|---|---|---|---|
| Sign in | Behaviour | A member uses a sign-in method in the app. | The app recognises the confirmed Acme account or refuses sign-in. |
| Read report | Behaviour | A member asks to read a report. | The app shows the report, requires sign-in, or denies the request. |

## Scope

| Entity | Meaning | Sole writer |
|---|---|---|
| App session | Signed-in access to the reporting app for one confirmed account in one tenant. | The reporting app. |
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
| I1 | An app session identifies one account within its own tenant. |
| I2 | An unconfirmed account has no new signed-in access. |
| I3 | A Google email address change preserves the link to the existing Acme account. |
| I4 | An expired sign-in gives no report access. |
| I5 | App sign-in and report reads change no report permissions. |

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
We assessed Lean and Bend. We do not add a formal proof. The laws are sign-in and report access rules. The executable specification checks every outcome.

**Agentic checks.** An agent runs the scenarios through the reporting app. It checks the sign-in result, the account shown, the report shown, and the sign-in request after expiry.

## Code layout

| Item | Where |
| --- | --- |
| Domain types, errors, service trait | `src/` |
| Spec, scenarios, test values | `tests/` |
| Protocol driver, protocol trait | `tests/protocol_drivers/` |
| `IdentityProvider`, `GoogleIdentity` | `src/` |
| `IdentityProviderStub` | `tests/stubs/` |

`src/` holds production code. `tests/` holds the executable specification.
The protocol driver lives in `tests/protocol_drivers/`.

The protocol driver creates each account through an alias unique in the run.
The identity provider is outside the feature. It has the `IdentityProvider` port in `src/`
and the `IdentityProviderStub` in `tests/stubs/`.
Run the scenarios against the real system. Stub only the identity provider outside its boundary.

## Implementation

The implementation must meet these expectations:

1. Every scenario is in this feature's specification. Confirm it.
2. Every scenario passes.
3. Every scenario tests the verbs.

The executable specification is not written yet.
It will use protocol drivers that call the system under test.

### `src/application_sign_in.rs`

```rust
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UserId(String);

impl UserId {
    pub fn new(id: &str) -> Self {
        Self(id.to_owned())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SignInMethod {
    Linked,
    Google,
    Unconfirmed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Report {
    Sales,
    Payroll,
}

/// One account in one tenant. The account identifier is unique within the tenant.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Account {
    pub tenant: TenantId,
    pub id: AccountId,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SignInOutcome {
    SignedIn {
        account: Account,
        requested_report: Option<Report>,
    },
    Refused,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReportOutcome {
    Report(Report),
    SignInRequired,
    Denied,
}

pub trait AppSignInService {
    fn sign_in(&mut self, user: UserId, method: SignInMethod) -> SignInOutcome;
    fn read_report(&mut self, user: UserId, report: Report) -> ReportOutcome;
    fn can_read_report(&self, account: Account, report: Report) -> bool;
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


Each driver translates a step and observes the result. It does not implement the service.
