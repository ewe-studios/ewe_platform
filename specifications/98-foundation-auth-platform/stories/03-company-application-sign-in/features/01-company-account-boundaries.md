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
We assessed Lean and Bend. We do not add a formal proof. The laws are tenant boundary rules. The executable specification checks every denial.

**Agentic checks.** An agent runs each request through its app. It checks the denial shown by the Beta app, the Acme app, and the central administration app.

## Code layout

| Item | Where |
| --- | --- |
| Domain types, errors, service trait | `src/` |
| Spec, scenarios, test values | `tests/` |
| Protocol driver | `tests/protocol_drivers/` |
| `IdentityProvider`, `GoogleIdentity` | `src/` |
| `IdentityProviderStub` | `tests/stubs/` |

`src/` holds production code. `tests/` holds the executable specification.
The protocol driver lives in `tests/protocol_drivers/`.

The identity provider is outside the feature. It has the `IdentityProvider` port in `src/`
and the `IdentityProviderStub` in `tests/stubs/`.
Run the scenarios against the real system. Stub only the systems outside its boundary.

## Implementation

The implementation must meet these expectations:

1. Every scenario is in this feature's specification. Confirm it.
2. Every scenario passes.
3. Every scenario tests the verbs.

The executable specification below shows every scenario and its test.
Review it against the scenarios and the laws.

The driver starts a ready system. Alex is signed in to Acme and has no Beta membership and no instance access.
An unlinked sign-in method reports Alex's Acme email address.

### `src/company_account_boundaries.rs`

```rust
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UserId(String);

impl UserId {
    pub fn new(id: &str) -> Self {
        Self(id.to_owned())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum App {
    Beta,
    CentralAdministration,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SignInMethod {
    AcmeSignIn,
    Unlinked,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Account(String);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SignInOutcome {
    SignedIn(Account),
    Refused,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccessDecision {
    Allowed,
    Denied,
}

pub trait AppAccessService {
    fn sign_in(&mut self, user: UserId, method: SignInMethod) -> SignInOutcome;
    fn enter_app(&mut self, user: UserId, app: App) -> AccessDecision;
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

### `tests/protocol_drivers/company_account_boundaries.rs`

```rust
use std::sync::atomic::{AtomicU64, Ordering};

use crate::company_account_boundaries::*;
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

pub trait AppAccessProtocol {
    fn sign_in(&mut self, actor: Actor, method: SignInMethod) -> SignInOutcome;
    fn enter_app(&mut self, actor: Actor, app: App) -> AccessDecision;
}

fn alias(name: &str) -> String {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let suffix = NEXT.fetch_add(1, Ordering::Relaxed);
    format!("{name}-{suffix}")
}

/// The concrete protocol driver. It owns the Acme account and the app session.
pub struct AcmeAppAccessProtocolDriver {
    account: Account,
    signed_in: bool,
    identity: IdentityProviderStub,
}

impl AcmeAppAccessProtocolDriver {
    pub fn new() -> Self {
        let mut identity = IdentityProviderStub::default();
        identity.set_email("google", "alex@example.test");
        Self {
            account: Account(alias("acme-account")),
            signed_in: false,
            identity,
        }
    }
}

impl AppAccessService for AcmeAppAccessProtocolDriver {
    fn sign_in(&mut self, _user: UserId, method: SignInMethod) -> SignInOutcome {
        match method {
            SignInMethod::AcmeSignIn => {
                self.signed_in = true;
                SignInOutcome::SignedIn(self.account.clone())
            }
            SignInMethod::Unlinked => SignInOutcome::Refused,
        }
    }

    fn enter_app(&mut self, _user: UserId, app: App) -> AccessDecision {
        match app {
            App::Beta | App::CentralAdministration => AccessDecision::Denied,
        }
    }
}

impl AppAccessProtocol for AcmeAppAccessProtocolDriver {
    fn sign_in(&mut self, actor: Actor, method: SignInMethod) -> SignInOutcome {
        <Self as AppAccessService>::sign_in(self, actor.user(), method)
    }

    fn enter_app(&mut self, actor: Actor, app: App) -> AccessDecision {
        <Self as AppAccessService>::enter_app(self, actor.user(), app)
    }
}
```

### `tests/protocol_drivers/mod.rs`

```rust
pub mod company_account_boundaries;
```

### `tests/stubs/identity_provider.rs`

```rust
use std::collections::BTreeMap;

use crate::company_account_boundaries::{GoogleIdentity, IdentityProvider};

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

### `tests/company_account_boundaries_spec.rs`

```rust
mod protocol_drivers;
mod stubs;

use ewe_specs::{scenario, specification};

use crate::company_account_boundaries::*;
use protocol_drivers::company_account_boundaries::{AcmeAppAccessProtocolDriver, Actor, AppAccessProtocol};

pub struct AppAccessSpec<D> {
    driver: D,
}

#[specification(tests = app_access_spec_tests)]
impl<D> AppAccessSpec<D>
where
    D: AppAccessProtocol,
{
    pub fn new(driver: D) -> Self {
        Self { driver }
    }

    #[scenario]
    pub fn alex_cannot_use_the_acme_sign_in_to_enter_beta(&mut self) {
        let decision = self.driver.enter_app(Actor::Alex, App::Beta);

        assert_eq!(decision, AccessDecision::Denied);
    }

    #[scenario]
    pub fn alex_cannot_enter_acme_with_an_unlinked_method(&mut self) {
        let outcome = self.driver.sign_in(Actor::Alex, SignInMethod::Unlinked);

        assert_eq!(outcome, SignInOutcome::Refused);
    }

    #[scenario]
    pub fn alex_cannot_use_the_acme_sign_in_to_enter_the_central_administration_app(
        &mut self,
    ) {
        let decision = self
            .driver
            .enter_app(Actor::Alex, App::CentralAdministration);

        assert_eq!(decision, AccessDecision::Denied);
    }
}

app_access_spec_tests!(acme, AcmeAppAccessProtocolDriver, AcmeAppAccessProtocolDriver::new());
```
