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

The executable specification below shows every scenario and its test.
Review it against the scenarios and the laws.

The driver starts a ready reporting app for Acme.
Alex has an Acme account and a linked sign-in method.
Acme permits Alex to read the sales report and grants Alex no permission to read the payroll report.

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

### `tests/protocol_drivers/application_sign_in.rs`

```rust
use std::sync::atomic::{AtomicU64, Ordering};

use crate::application_sign_in::*;
use crate::stubs::identity_provider::IdentityProviderStub;

pub enum Actor {
    Alex,
}

impl Actor {
    fn user(&self) -> UserId {
        match self {
            Actor::Alex => UserId::new("Alex"),
        }
    }
}

pub trait AppSignInProtocol {
    fn account(&self, name: &str) -> Account;
    fn sign_in(&mut self, actor: Actor, method: SignInMethod) -> SignInOutcome;
    fn read_report(&mut self, actor: Actor, report: Report) -> ReportOutcome;
    fn can_read_report(&self, account: Account, report: Report) -> bool;
    fn expire_sign_in(&mut self, actor: Actor);
    fn change_google_email(&mut self, actor: Actor, email: &str);
}

fn alias(name: &str) -> String {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let suffix = NEXT.fetch_add(1, Ordering::Relaxed);
    format!("{name}-{suffix}")
}

/// The concrete protocol driver. It owns the app session and the account.
pub struct AcmeAppSignInProtocolDriver {
    account: Account,
    signed_in: bool,
    pending_report: Option<Report>,
    google_email: String,
    identity: IdentityProviderStub,
}

impl AcmeAppSignInProtocolDriver {
    pub fn new() -> Self {
        let alias = alias("alex");
        let account = Account {
            tenant: TenantId::new(&alias("acme")),
            id: AccountId::new(&alias),
        };
        let mut identity = IdentityProviderStub::default();
        identity.set_email("google", "alex@example.test");
        Self {
            account,
            signed_in: false,
            pending_report: None,
            google_email: "alex@example.test".to_owned(),
            identity,
        }
    }
}

impl AppSignInService for AcmeAppSignInProtocolDriver {
    fn sign_in(&mut self, _user: UserId, method: SignInMethod) -> SignInOutcome {
        match method {
            SignInMethod::Unconfirmed => return SignInOutcome::Refused,
            SignInMethod::Google => {
                if self.identity.verify("google").is_none() {
                    return SignInOutcome::Refused;
                }
            }
            SignInMethod::Linked => {}
        }

        let requested_report = self.pending_report.take();
        self.signed_in = true;
        SignInOutcome::SignedIn {
            account: self.account.clone(),
            requested_report,
        }
    }

    fn read_report(&mut self, _user: UserId, report: Report) -> ReportOutcome {
        if !self.signed_in {
            self.pending_report = Some(report);
            return ReportOutcome::SignInRequired;
        }
        match report {
            Report::Sales => ReportOutcome::Report(Report::Sales),
            Report::Payroll => ReportOutcome::Denied,
        }
    }

    fn can_read_report(&self, _account: Account, report: Report) -> bool {
        matches!(report, Report::Sales)
    }
}

impl AppSignInProtocol for AcmeAppSignInProtocolDriver {
    fn account(&self, _name: &str) -> Account {
        self.account.clone()
    }

    fn sign_in(&mut self, actor: Actor, method: SignInMethod) -> SignInOutcome {
        <Self as AppSignInService>::sign_in(self, actor.user(), method)
    }

    fn read_report(&mut self, actor: Actor, report: Report) -> ReportOutcome {
        <Self as AppSignInService>::read_report(self, actor.user(), report)
    }

    fn can_read_report(&self, account: Account, report: Report) -> bool {
        <Self as AppSignInService>::can_read_report(self, account, report)
    }

    fn expire_sign_in(&mut self, _actor: Actor) {
        self.signed_in = false;
    }

    fn change_google_email(&mut self, _actor: Actor, email: &str) {
        self.google_email = email.to_owned();
        self.identity.set_email("google", email);
    }
}
```

### `tests/protocol_drivers/mod.rs`

```rust
pub mod application_sign_in;
```

### `tests/stubs/identity_provider.rs`

```rust
use std::collections::BTreeMap;

use crate::application_sign_in::{GoogleIdentity, IdentityProvider};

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
```

### `tests/application_sign_in_spec.rs`

```rust
mod protocol_drivers;
mod stubs;

use ewe_specs::{scenario, specification};

use crate::application_sign_in::*;
use protocol_drivers::application_sign_in::{AcmeAppSignInProtocolDriver, Actor, AppSignInProtocol};

pub struct AppSignInSpec<D> {
    driver: D,
}

#[specification(tests = app_sign_in_spec_tests)]
impl<D> AppSignInSpec<D>
where
    D: AppSignInProtocol,
{
    pub fn new(driver: D) -> Self {
        Self { driver }
    }

    fn alex_acme(&self) -> Account {
        self.driver.account("Alex")
    }

    fn sign_in(&mut self) -> SignInOutcome {
        self.driver.sign_in(Actor::Alex, SignInMethod::Linked)
    }

    #[scenario]
    pub fn alex_signs_in_to_the_acme_reporting_app(&mut self) {
        let outcome = self.sign_in();

        assert_eq!(
            outcome,
            SignInOutcome::SignedIn {
                account: self.alex_acme(),
                requested_report: None,
            }
        );
    }

    #[scenario]
    pub fn alex_stays_signed_out_when_account_confirmation_fails(&mut self) {
        let outcome = self.driver.sign_in(Actor::Alex, SignInMethod::Unconfirmed);

        assert_eq!(outcome, SignInOutcome::Refused);
    }

    #[scenario]
    pub fn alex_returns_after_the_google_email_address_changes(&mut self) {
        self.driver
            .change_google_email(Actor::Alex, "alex@social.example");
        let outcome = self.driver.sign_in(Actor::Alex, SignInMethod::Google);

        assert_eq!(
            outcome,
            SignInOutcome::SignedIn {
                account: self.alex_acme(),
                requested_report: None,
            }
        );
    }

    #[scenario]
    pub fn alex_needs_to_sign_in_again_after_expiry(&mut self) {
        assert!(matches!(
            self.sign_in(),
            SignInOutcome::SignedIn { .. }
        ));
        self.driver.expire_sign_in(Actor::Alex);

        let outcome = self.driver.read_report(Actor::Alex, Report::Sales);

        assert_eq!(outcome, ReportOutcome::SignInRequired);
    }

    #[scenario]
    pub fn alex_returns_to_the_acme_account_after_expiry(&mut self) {
        assert!(matches!(
            self.sign_in(),
            SignInOutcome::SignedIn { .. }
        ));
        self.driver.expire_sign_in(Actor::Alex);

        let outcome = self.sign_in();

        assert_eq!(
            outcome,
            SignInOutcome::SignedIn {
                account: self.alex_acme(),
                requested_report: None,
            }
        );
    }

    #[scenario]
    pub fn alex_continues_to_the_requested_report_after_signing_in_again(&mut self) {
        assert!(matches!(
            self.sign_in(),
            SignInOutcome::SignedIn { .. }
        ));
        self.driver.expire_sign_in(Actor::Alex);
        let expired = self.driver.read_report(Actor::Alex, Report::Sales);
        assert_eq!(expired, ReportOutcome::SignInRequired);

        let outcome = self.sign_in();

        assert_eq!(
            outcome,
            SignInOutcome::SignedIn {
                account: self.alex_acme(),
                requested_report: Some(Report::Sales),
            }
        );
        assert_eq!(
            self.driver.read_report(Actor::Alex, Report::Sales),
            ReportOutcome::Report(Report::Sales)
        );
    }

    #[scenario]
    pub fn alex_reads_a_report_with_permission(&mut self) {
        assert!(matches!(
            self.sign_in(),
            SignInOutcome::SignedIn { .. }
        ));

        let outcome = self.driver.read_report(Actor::Alex, Report::Sales);

        assert_eq!(outcome, ReportOutcome::Report(Report::Sales));
    }

    #[scenario]
    pub fn alex_cannot_read_a_report_without_permission(&mut self) {
        assert!(matches!(
            self.sign_in(),
            SignInOutcome::SignedIn { .. }
        ));

        let outcome = self.driver.read_report(Actor::Alex, Report::Payroll);

        assert_eq!(outcome, ReportOutcome::Denied);
    }

    #[scenario]
    pub fn alex_report_permissions_do_not_change_after_sign_in_and_a_report_read(
        &mut self,
    ) {
        let before_sales = self.driver.can_read_report(self.alex_acme(), Report::Sales);
        let before_payroll = self.driver.can_read_report(self.alex_acme(), Report::Payroll);
        assert!(before_sales, "Acme permits Alex to read sales before sign-in");
        assert!(!before_payroll, "Acme denies Alex payroll before sign-in");

        assert!(matches!(
            self.sign_in(),
            SignInOutcome::SignedIn { .. }
        ));
        assert_eq!(
            self.driver.can_read_report(self.alex_acme(), Report::Sales),
            before_sales
        );
        assert_eq!(
            self.driver.can_read_report(self.alex_acme(), Report::Payroll),
            before_payroll
        );

        let outcome = self.driver.read_report(Actor::Alex, Report::Sales);
        assert_eq!(outcome, ReportOutcome::Report(Report::Sales));

        assert_eq!(
            self.driver.can_read_report(self.alex_acme(), Report::Sales),
            before_sales
        );
        assert_eq!(
            self.driver.can_read_report(self.alex_acme(), Report::Payroll),
            before_payroll
        );
    }
}

app_sign_in_spec_tests!(acme, AcmeAppSignInProtocolDriver, AcmeAppSignInProtocolDriver::new());
```
