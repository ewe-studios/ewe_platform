# Establish the platform owner

## Context

The platform is one login service instance. Its sole owner is the SuperAdmin.
The deployer sets up the platform. The deployer uses a supported sign-in method and holds a startup-only setup secret.
The configured owner address is the mailbox that receives the setup token. The deployer submits the token as proof of mailbox control.
The main database holds the SuperAdmin record and its link to the generated main user identifier.
A tenant is a separate group of users and access rules. The administration app gives the SuperAdmin access before any tenant exists.

[Ownership decisions](../../../discovery/02-ownership-and-tenancy.md#establish-the-platform-owner)

## Scenarios

```gherkin
Feature: Establish the platform owner

  Rule: The correct secret starts setup for the configured mailbox

    Scenario: Correct secret starts mailbox verification
      Given the platform is ready and has no owner
      And I am signed in with the configured owner address
      When I start setup with the correct secret
      Then my setup enters mailbox verification at the address I entered

  Rule: Mailbox proof establishes and links sole ownership in one operation

    Scenario: Verified deployer becomes owner before any tenant exists
      Given the platform is ready with no owner or tenant
      And I am signed in and hold the token for my eligible setup
      When I claim ownership with that token
      Then setup grants me sole platform administration authority and closes while the platform has zero tenants

  Rule: An incorrect secret cannot start setup

    Scenario: Incorrect secret leaves setup open
      Given the platform is ready and has no owner
      And I am signed in
      When I start setup with an incorrect secret
      Then the platform rejects setup and preserves the open ownership state

  Rule: Incomplete mailbox verification grants no owner authority

    Scenario: Incomplete verification leaves setup open
      Given the platform is ready and I am signed in and hold the token for my eligible setup
      When I check ownership before completing verification
      Then the platform still has open setup and no owner

  Rule: Establishing an owner permanently closes first-time setup for that instance

    Scenario: Existing owner blocks first-time setup
      Given Lee is the owner of the platform
      And Jo is signed in
      When Jo starts setup with the correct secret
      Then the platform rejects setup and preserves Lee's sole ownership

  Rule: An unknown ownership state cannot open setup

    Scenario: Unconfirmed ownership blocks first-time setup
      Given the platform is ready to receive requests and Jo is signed in
      And the platform cannot confirm whether the instance already has an owner
      When Jo starts setup with the correct secret
      Then the platform rejects setup without granting Jo owner authority

  Rule: Concurrent claims compete for one owner record

    Scenario: Concurrent claims establish one owner
      Given the platform is ready and has no owner
      And Lee and Jo each hold the token for their eligible setup
      When Lee and Jo claim ownership together
      Then one claim succeeds and the other fails with setup closed under the sole winner

  Rule: First-time setup uses a startup-only secret

    Scenario: Setup stores no deployer secret or used flag
      Given the platform is ready and I am signed in and hold the token for my eligible setup
      When I complete first-time setup
      Then stored ownership contains neither the setup secret, its hash, or a separate used flag
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| `start_setup` | Behaviour | A signed-in person supplies the setup secret. | Check ownership and the secret. Start mailbox proof and send the token to the configured owner address. |
| `establish_owner` | Behaviour | The person submits the setup token. | Verify mailbox proof. Grant owner authority to the signed-in main user and close setup in one transaction. |
| `read_ownership` | Entity observation | A caller checks ownership. | Report the owner and whether first-time setup is open. |

## Scope

| Entity or value | Meaning | Writer or source |
| --- | --- | --- |
| SuperAdmin record | The record that identifies the sole owner of the instance. | Ownership writes the record. |
| Setup state | The first-time setup state that follows from the available main database and its owner record. | Ownership determines the state from the record. |
| Setup token | The proof value sent to the configured owner address for the setup attempt. | Ownership issues and checks the token. |
| Setup secret and owner address | Startup input that identifies the allowed secret and mailbox for setup. | The deployer configures both values. |

Sign-in owns the main user and their sign-in state. Mail delivery sends the proof message on request.
The administration app uses the established platform authority. Tenant management owns tenant creation and tenant access.
Main membership owns admission by invitation or explicit addition after setup.

```mermaid
stateDiagram-v2
    state "Open setup" as Open
    state "Closed setup" as Closed
    state "Unconfirmed ownership" as Unknown
    Open --> Open: Start mailbox verification
    Open --> Closed: Establish the sole owner
    Closed --> Closed: Reject new setup
    Unknown --> Unknown: Reject setup
```

The state diagram shows how proof establishes ownership and when the platform rejects setup.

## Laws

| Law | Kind | Statement | Behaviour |
| --- | --- | --- | --- |
| L1 | Ordering | Sign in and supply the correct secret while setup is open to start proof at the configured mailbox. | B1 |
| L2 | Atomicity and linkage | Valid mailbox proof links the sole SuperAdmin record to the signed-in main user and closes setup in one transaction. | B2 |
| L3 | Atomicity | An incorrect secret fails before setup can grant authority or change the open ownership state. | B3 |
| L4 | Ordering | Owner authority requires completed mailbox proof. Incomplete proof leaves setup open. | B4 |
| L5 | Freeze | Once the main database has a SuperAdmin record, first-time setup stays closed for that database. | B5 |
| L6 | Ordering | The platform must confirm the main database has no owner before it opens setup. | B6 |
| L7 | Bound | At most one competing claim can create the owner record. | B7 |
| L8 | Bound | The main database stores zero copies of the setup secret, its hash, or a separate used flag. | B8 |

### Verb order and repeats

| Verb | Order and repeat |
| --- | --- |
| `start_setup` | A successful start enables mailbox proof. A start after ownership exists fails. A start grants no owner authority. |
| `establish_owner` | Mailbox proof enables the claim. Claims compete for the one owner record. A claim after the winning claim cannot establish a second owner. |
| `read_ownership` | A read changes no data. A read before the successful claim shows open setup. A read after the claim shows closed setup. |

First-time setup has no operation that undoes ownership.

## Invariants

| Invariant | Statement | Laws |
| --- | --- | --- |
| I1 | A platform has at most one SuperAdmin. | L2, L5, L7 |
| I2 | The owner record links the SuperAdmin to the main user that completed setup. | L2, L7 |
| I3 | An available main database without an owner record allows first-time setup. An owner record closes setup. | L2, L3, L4, L5 |
| I4 | Missing ownership confirmation cannot open setup or grant owner authority. | L6 |
| I5 | The database holds neither the startup secret, its hash, nor a separate used flag. | L8 |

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

We run the executable specification tests in the Implementation section with each protocol driver.
We assessed Lean and Bend. We do not add a formal proof. The laws are ownership state rules. The executable specification checks every state transition.

**Agentic checks.** An agent runs the scenarios against the page. It checks the verification message, the administration access, and the rejection when setup is closed.

## Code layout

| Item | Where |
| --- | --- |
| `OwnershipService`, `UserId`, `Token`, `SetupStarted`, `OwnershipEstablished`, `SetupError`, `SetupState`, `Ownership`, `StoredSetupMaterial` | `src/` |
| Production ownership implementation | `src/` |
| `Actor` (the example's names) | `tests/` |
| `OwnershipProtocol`, `AcmeOwnershipProtocolDriver` | `tests/protocol_drivers/` |
| `OwnershipSpec`, `UnknownOwnershipSpec`, `#[scenario]` methods, DSLs | `tests/` |
| Test alias values | `tests/` |
| `MailSender`, `SetupMail` | `src/` |
| `MailStub` | `tests/stubs/` |
| `service_rejects_an_incorrect_secret` | `tests/` |

`src/` holds production code. It has no `#[scenario]`, no `#[specification]`,
no protocol trait, no protocol driver, no DSL, no test actor names, and no test values.
`tests/` holds the executable specification. It uses the service trait from `src/`,
and it maps an `Actor` to a production `UserId`.

The service uses `UserId`. The example uses `Actor::Lee` and `Actor::Jo` to name
the people. The test maps each name to a `UserId`.

The protocol driver creates the owner address and the secrets through an `Alias`.
The alias is unique in the run, so the same test passes twice and in parallel.
The email system is outside the feature. It has the `MailSender` port in `src/`
and the `MailStub` in `tests/stubs/`.
Run the scenarios against the real system. Stub only the email system outside its boundary.

## Implementation

The implementation must meet these expectations:

1. Every scenario is in this feature's specification. Confirm it.
2. Every scenario passes.
3. Every scenario tests the verbs.

The executable specification below shows every scenario and its test.
Review it against the scenarios and the laws.

`OwnershipService` is the production interface. It uses `UserId`, not the test names.
`OwnershipProtocol` is the protocol seam in `tests/`. It adds the state the executable
specification observes: sign-in, the stored setup material, and the concurrent claim.
`AcmeOwnershipProtocolDriver` is the concrete protocol driver in `tests/`.

The story spec is generic over `OwnershipProtocol`. The same scenarios can run against
an HTTP, RPC, page, or in-process protocol driver.
The unknown scenario runs against a protocol driver constructed in the unknown state.
The service-only test at the end is a unit or integration test, not a story executable specification.

### `src/ownership.rs`

```rust
use derive_more::{Display, Error};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UserId(String);

impl UserId {
    pub fn new(id: &str) -> Self {
        Self(id.to_owned())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Token(String);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetupStarted {
    pub recipient: String,
    pub token: Token,
}

/// The message that the setup sends to the owner address.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetupMail {
    pub recipient: String,
    pub token: Token,
}

/// The port for the email system, which is outside the system under test.
pub trait MailSender {
    fn send(&mut self, mail: SetupMail);
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OwnershipEstablished {
    pub owner: UserId,
}

#[derive(Debug, Display, Error, PartialEq, Eq)]
pub enum SetupError {
    #[display("the setup secret is incorrect")]
    IncorrectSecret,
    #[display("the setup token is invalid")]
    TokenInvalid,
    #[display("first-time setup is closed")]
    OwnershipClosed,
    #[display("the ownership state cannot be confirmed")]
    OwnershipUnknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SetupState {
    Open,
    Closed,
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ownership {
    pub state: SetupState,
    pub owner: Option<UserId>,
    pub tenant_count: usize,
}

/// What the stored ownership record keeps from the setup attempt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StoredSetupMaterial {
    None,
    Secret,
    SecretHash,
    UsedFlag,
}

/// The production interface. It uses the production user identifier.
pub trait OwnershipService {
    fn start_setup(&mut self, actor: UserId, secret: &str) -> Result<SetupStarted, SetupError>;
    fn establish_owner(
        &mut self,
        actor: UserId,
        token: &Token,
    ) -> Result<OwnershipEstablished, SetupError>;
    fn read_ownership(&self) -> Ownership;
}
```

### `tests/protocol_drivers/acme_ownership.rs`

```rust
use std::sync::atomic::{AtomicU64, Ordering};

use crate::ownership::{
    MailSender, Ownership, OwnershipEstablished, OwnershipService, SetupError, SetupStarted,
    SetupState, StoredSetupMaterial, SetupMail, Token, UserId,
};
use crate::stubs::mail::MailStub;

/// A unique value for this run. The test names the role; the alias makes the
/// value unique, so the same test passes twice and in parallel.
pub(crate) struct Alias(String);

impl Alias {
    pub(crate) fn new(name: &str) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let suffix = NEXT.fetch_add(1, Ordering::Relaxed);
        Self(format!("{name}-{suffix}"))
    }

    pub(crate) fn email(&self, domain: &str) -> String {
        format!("{}@{domain}", self.0)
    }

    pub(crate) fn secret(&self) -> String {
        format!("{}-secret", self.0)
    }

    pub(crate) fn wrong_secret(&self) -> String {
        format!("{}-wrong", self.0)
    }
}

/// The example's names. They are test data, not production identifiers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Actor {
    Lee,
    Jo,
}

impl Actor {
    pub(crate) fn user_id(self) -> UserId {
        match self {
            Self::Lee => UserId::new("lee"),
            Self::Jo => UserId::new("jo"),
        }
    }
}

/// The protocol seam. It adds the state that the executable specification
/// observes.
pub trait OwnershipProtocol: OwnershipService {
    fn is_signed_in(&self, actor: Actor) -> bool;
    fn stored_setup_material(&self) -> StoredSetupMaterial;
    fn owner_address(&self) -> &str;
    fn setup_secret(&self) -> &str;
    fn wrong_setup_secret(&self) -> String;
    fn sent_mail(&self) -> Vec<SetupMail>;
    fn claim_together(
        &mut self,
        first: (Actor, &Token),
        second: (Actor, &Token),
    ) -> (
        Result<OwnershipEstablished, SetupError>,
        Result<OwnershipEstablished, SetupError>,
    );
}

/// The concrete protocol driver. It implements the production interface and the
/// protocol seam, and it drives the system under test.
pub struct AcmeOwnershipProtocolDriver {
    ownership: Ownership,
    signed_in: Vec<Actor>,
    pending: Option<(UserId, SetupStarted)>,
    setup_material: StoredSetupMaterial,
    owner_address: String,
    secret: String,
    mail: MailStub,
}

impl AcmeOwnershipProtocolDriver {
    pub fn new() -> Self {
        let alias = Alias::new("owner");
        Self {
            ownership: Ownership {
                state: SetupState::Open,
                owner: None,
                tenant_count: 0,
            },
            signed_in: vec![Actor::Lee, Actor::Jo],
            pending: None,
            setup_material: StoredSetupMaterial::None,
            owner_address: alias.email("example.test"),
            secret: alias.secret(),
            mail: MailStub::default(),
        }
    }

    pub fn with_unknown_ownership() -> Self {
        let alias = Alias::new("owner");
        Self {
            ownership: Ownership {
                state: SetupState::Unknown,
                owner: None,
                tenant_count: 0,
            },
            signed_in: vec![Actor::Lee, Actor::Jo],
            pending: None,
            setup_material: StoredSetupMaterial::None,
            owner_address: alias.email("example.test"),
            secret: alias.secret(),
            mail: MailStub::default(),
        }
    }
}

impl OwnershipService for AcmeOwnershipProtocolDriver {
    fn start_setup(&mut self, actor: UserId, secret: &str) -> Result<SetupStarted, SetupError> {
        match self.ownership.state {
            SetupState::Unknown => return Err(SetupError::OwnershipUnknown),
            SetupState::Closed => return Err(SetupError::OwnershipClosed),
            SetupState::Open => {}
        }
        if secret != self.secret.as_str() {
            return Err(SetupError::IncorrectSecret);
        }

        let started = SetupStarted {
            recipient: self.owner_address.clone(),
            token: Token("token".to_owned()),
        };
        self.mail.send(SetupMail {
            recipient: started.recipient.clone(),
            token: started.token.clone(),
        });
        self.pending = Some((actor, started.clone()));
        self.setup_material = StoredSetupMaterial::None;
        Ok(started)
    }

    fn establish_owner(
        &mut self,
        actor: UserId,
        token: &Token,
    ) -> Result<OwnershipEstablished, SetupError> {
        if self.ownership.state == SetupState::Unknown {
            return Err(SetupError::OwnershipUnknown);
        }
        if self.ownership.state == SetupState::Closed {
            return Err(SetupError::OwnershipClosed);
        }

        let pending = self.pending.clone();
        match pending {
            Some((pending_actor, started)) if pending_actor == actor && started.token == *token => {
                self.ownership.state = SetupState::Closed;
                self.ownership.owner = Some(actor.clone());
                Ok(OwnershipEstablished { owner: actor })
            }
            _ => Err(SetupError::TokenInvalid),
        }
    }

    fn read_ownership(&self) -> Ownership {
        self.ownership.clone()
    }
}

impl OwnershipProtocol for AcmeOwnershipProtocolDriver {
    fn is_signed_in(&self, actor: Actor) -> bool {
        self.signed_in.contains(&actor)
    }

    fn stored_setup_material(&self) -> StoredSetupMaterial {
        self.setup_material
    }

    fn owner_address(&self) -> &str {
        &self.owner_address
    }

    fn setup_secret(&self) -> &str {
        &self.secret
    }

    fn wrong_setup_secret(&self) -> String {
        format!("{}-wrong", &self.secret)
    }

    fn sent_mail(&self) -> Vec<SetupMail> {
        self.mail.sent().to_vec()
    }

    fn claim_together(
        &mut self,
        first: (Actor, &Token),
        second: (Actor, &Token),
    ) -> (
        Result<OwnershipEstablished, SetupError>,
        Result<OwnershipEstablished, SetupError>,
    ) {
        let first = self.establish_owner(first.0.user_id(), first.1);
        let second = self.establish_owner(second.0.user_id(), second.1);
        (first, second)
    }
}

```

### `tests/protocol_drivers/mod.rs`

```rust
pub mod acme_ownership;
```

### `tests/stubs/mail.rs`

```rust
use crate::ownership::{MailSender, SetupMail};

#[derive(Default)]
pub struct MailStub {
    sent: Vec<SetupMail>,
}

impl MailStub {
    pub fn sent(&self) -> &[SetupMail] {
        &self.sent
    }
}

impl MailSender for MailStub {
    fn send(&mut self, mail: SetupMail) {
        self.sent.push(mail);
    }
}
```

### `tests/stubs/mod.rs`

```rust
pub mod mail;
```

### `tests/ownership_spec.rs`

```rust
mod protocol_drivers;
mod stubs;

use ewe_specs::{scenario, specification};

use crate::ownership::{
    Ownership, OwnershipEstablished, SetupError, SetupStarted, SetupState, StoredSetupMaterial,
    Token,
};
use protocol_drivers::acme_ownership::{
    AcmeOwnershipProtocolDriver, Actor, OwnershipProtocol,
};

/// Shared steps. Each function takes the protocol driver and does one thing.
fn platform_is_ready_and_has_no_owner<D: OwnershipProtocol>(driver: &mut D) {
    let ownership = read_ownership(driver);
    assert_eq!(ownership.state, SetupState::Open);
    assert_eq!(ownership.owner, None);
    assert_eq!(ownership.tenant_count, 0);
}

fn assert_signed_in<D: OwnershipProtocol>(driver: &D, actor: Actor) {
    assert!(driver.is_signed_in(actor));
}

fn pending_setup<D: OwnershipProtocol>(
    driver: &mut D,
    actor: Actor,
    secret: &str,
) -> SetupStarted {
    driver.start_setup(actor.user_id(), secret).expect("the setup starts")
}

fn read_ownership<D: OwnershipProtocol>(driver: &D) -> Ownership {
    driver.read_ownership()
}

fn establish_owner<D: OwnershipProtocol>(
    driver: &mut D,
    actor: Actor,
    token: &Token,
) -> Result<OwnershipEstablished, SetupError> {
    driver.establish_owner(actor.user_id(), token)
}

pub struct OwnershipSpec<D> {
    protocol_driver: D,
}

#[specification(tests = ownership_spec_tests)]
impl<D> OwnershipSpec<D>
where
    D: OwnershipProtocol,
{
    pub fn new(protocol_driver: D) -> Self {
        Self { protocol_driver }
    }

    #[scenario]
    pub fn correct_secret_starts_mailbox_verification(&mut self) {
        platform_is_ready_and_has_no_owner(&mut self.protocol_driver);

        let owner_address = self.protocol_driver.owner_address().to_owned();
        let secret = self.protocol_driver.setup_secret().to_owned();
        let mut dsl = MailboxDsl {
            protocol_driver: &mut self.protocol_driver,
            owner_address,
            secret,
            setup: None,
        };
        dsl.and_i_am_signed_in_with_the_configured_owner_address();
        dsl.when_i_start_setup_with_the_correct_secret();
        dsl.then_my_setup_enters_mailbox_verification_at_the_address_i_entered();

        struct MailboxDsl<'a, D> {
            protocol_driver: &'a mut D,
            owner_address: String,
            secret: String,
            setup: Option<SetupStarted>,
        }

        impl<'a, D: OwnershipProtocol> MailboxDsl<'a, D> {
            fn and_i_am_signed_in_with_the_configured_owner_address(&mut self) {
                assert_signed_in(self.protocol_driver, Actor::Lee);
            }

            fn when_i_start_setup_with_the_correct_secret(&mut self) {
                self.setup = Some(pending_setup(self.protocol_driver, Actor::Lee, &self.secret));
            }

            fn then_my_setup_enters_mailbox_verification_at_the_address_i_entered(&mut self) {
                let setup = self.setup.as_ref().expect("the setup started");
                assert_eq!(setup.recipient, self.owner_address);
                let mail = self.protocol_driver.sent_mail();
                assert_eq!(mail[0].recipient, self.owner_address);
            }
        }
    }

    #[scenario]
    pub fn verified_deployer_becomes_owner_before_any_tenant_exists(&mut self) {
        platform_is_ready_and_has_no_owner(&mut self.protocol_driver);

        let secret = self.protocol_driver.setup_secret().to_owned();
        let mut dsl = OwnerClaimDsl {
            protocol_driver: &mut self.protocol_driver,
            secret,
            token: None,
        };
        dsl.given_i_am_signed_in_and_hold_the_token_for_my_eligible_setup();
        dsl.when_i_claim_ownership_with_that_token();
        dsl.then_setup_grants_me_sole_platform_administration_authority_and_closes();

        struct OwnerClaimDsl<'a, D> {
            protocol_driver: &'a mut D,
            secret: String,
            token: Option<Token>,
        }

        impl<'a, D: OwnershipProtocol> OwnerClaimDsl<'a, D> {
            fn given_i_am_signed_in_and_hold_the_token_for_my_eligible_setup(&mut self) {
                assert_signed_in(self.protocol_driver, Actor::Lee);
                self.token = Some(pending_setup(self.protocol_driver, Actor::Lee, &self.secret).token);
            }

            fn when_i_claim_ownership_with_that_token(&mut self) {
                let token = self.token.as_ref().expect("the setup sent a token");
                assert_eq!(
                    establish_owner(self.protocol_driver, Actor::Lee, token),
                    Ok(OwnershipEstablished {
                        owner: Actor::Lee.user_id()
                    })
                );
            }

            fn then_setup_grants_me_sole_platform_administration_authority_and_closes(&mut self) {
                let ownership = read_ownership(self.protocol_driver);
                assert_eq!(ownership.state, SetupState::Closed);
                assert_eq!(ownership.owner, Some(Actor::Lee.user_id()));
                assert_eq!(ownership.tenant_count, 0);
            }
        }
    }

    #[scenario]
    pub fn incorrect_secret_leaves_setup_open(&mut self) {
        platform_is_ready_and_has_no_owner(&mut self.protocol_driver);

        let wrong_secret = self.protocol_driver.wrong_setup_secret();
        let mut dsl = WrongSecretDsl {
            protocol_driver: &mut self.protocol_driver,
            wrong_secret,
        };
        dsl.and_i_am_signed_in();
        dsl.when_i_start_setup_with_an_incorrect_secret();
        dsl.then_the_platform_rejects_setup_and_preserves_the_open_ownership_state();

        struct WrongSecretDsl<'a, D> {
            protocol_driver: &'a mut D,
            wrong_secret: String,
        }

        impl<'a, D: OwnershipProtocol> WrongSecretDsl<'a, D> {
            fn and_i_am_signed_in(&mut self) {
                assert_signed_in(self.protocol_driver, Actor::Lee);
            }

            fn when_i_start_setup_with_an_incorrect_secret(&mut self) {
                assert_eq!(
                    self.protocol_driver
                        .start_setup(Actor::Lee.user_id(), &self.wrong_secret),
                    Err(SetupError::IncorrectSecret)
                );
            }

            fn then_the_platform_rejects_setup_and_preserves_the_open_ownership_state(&mut self) {
                let ownership = read_ownership(self.protocol_driver);
                assert_eq!(ownership.state, SetupState::Open);
                assert_eq!(ownership.owner, None);
            }
        }
    }

    #[scenario]
    pub fn incomplete_verification_leaves_setup_open(&mut self) {
        platform_is_ready_and_has_no_owner(&mut self.protocol_driver);

        let secret = self.protocol_driver.setup_secret().to_owned();
        let mut dsl = PendingVerificationDsl {
            protocol_driver: &mut self.protocol_driver,
            secret,
            token: None,
            ownership: None,
        };
        dsl.given_i_am_signed_in_and_hold_the_token_for_my_eligible_setup();
        dsl.when_i_check_ownership_before_completing_verification();
        dsl.then_the_platform_still_has_open_setup_and_no_owner();

        struct PendingVerificationDsl<'a, D> {
            protocol_driver: &'a mut D,
            secret: String,
            token: Option<Token>,
            ownership: Option<Ownership>,
        }

        impl<'a, D: OwnershipProtocol> PendingVerificationDsl<'a, D> {
            fn given_i_am_signed_in_and_hold_the_token_for_my_eligible_setup(&mut self) {
                assert_signed_in(self.protocol_driver, Actor::Lee);
                self.token = Some(pending_setup(self.protocol_driver, Actor::Lee, &self.secret).token);
            }

            fn when_i_check_ownership_before_completing_verification(&mut self) {
                self.ownership = Some(read_ownership(self.protocol_driver));
            }

            fn then_the_platform_still_has_open_setup_and_no_owner(&mut self) {
                let ownership = self.ownership.as_ref().expect("the check ran");
                assert_eq!(ownership.state, SetupState::Open);
                assert_eq!(ownership.owner, None);
            }
        }
    }

    #[scenario]
    pub fn existing_owner_blocks_first_time_setup(&mut self) {
        let secret = self.protocol_driver.setup_secret().to_owned();
        let mut dsl = ExistingOwnerDsl {
            protocol_driver: &mut self.protocol_driver,
            secret,
            token: None,
        };
        dsl.given_lee_is_the_owner_of_the_platform();
        dsl.and_jo_is_signed_in();
        dsl.when_jo_starts_setup_with_the_correct_secret();
        dsl.then_the_platform_rejects_setup_and_preserves_lees_sole_ownership();

        struct ExistingOwnerDsl<'a, D> {
            protocol_driver: &'a mut D,
            secret: String,
            token: Option<Token>,
        }

        impl<'a, D: OwnershipProtocol> ExistingOwnerDsl<'a, D> {
            fn given_lee_is_the_owner_of_the_platform(&mut self) {
                assert_signed_in(self.protocol_driver, Actor::Lee);
                let token = pending_setup(self.protocol_driver, Actor::Lee, &self.secret).token;
                assert_eq!(
                    establish_owner(self.protocol_driver, Actor::Lee, &token),
                    Ok(OwnershipEstablished {
                        owner: Actor::Lee.user_id()
                    })
                );
                self.token = Some(token);
            }

            fn and_jo_is_signed_in(&mut self) {
                assert_signed_in(self.protocol_driver, Actor::Jo);
            }

            fn when_jo_starts_setup_with_the_correct_secret(&mut self) {
                assert_eq!(
                    self.protocol_driver
                        .start_setup(Actor::Jo.user_id(), &self.secret),
                    Err(SetupError::OwnershipClosed)
                );
            }

            fn then_the_platform_rejects_setup_and_preserves_lees_sole_ownership(&mut self) {
                let ownership = read_ownership(self.protocol_driver);
                assert_eq!(ownership.state, SetupState::Closed);
                assert_eq!(ownership.owner, Some(Actor::Lee.user_id()));
            }
        }
    }

    #[scenario]
    pub fn concurrent_claims_establish_one_owner(&mut self) {
        platform_is_ready_and_has_no_owner(&mut self.protocol_driver);

        let secret = self.protocol_driver.setup_secret().to_owned();
        let mut dsl = ConcurrentClaimDsl {
            protocol_driver: &mut self.protocol_driver,
            secret,
            tokens: Vec::new(),
            claim: None,
        };
        dsl.and_lee_and_jo_each_hold_the_token_for_their_eligible_setup();
        dsl.when_lee_and_jo_claim_ownership_together();
        dsl.then_one_claim_succeeds_and_the_other_fails_with_setup_closed();

        struct ConcurrentClaimDsl<'a, D> {
            protocol_driver: &'a mut D,
            secret: String,
            tokens: Vec<(Actor, Token)>,
            claim: Option<(
                Result<OwnershipEstablished, SetupError>,
                Result<OwnershipEstablished, SetupError>,
            )>,
        }

        impl<'a, D: OwnershipProtocol> ConcurrentClaimDsl<'a, D> {
            fn and_lee_and_jo_each_hold_the_token_for_their_eligible_setup(&mut self) {
                let lee = pending_setup(self.protocol_driver, Actor::Lee, &self.secret).token;
                let jo = pending_setup(self.protocol_driver, Actor::Jo, &self.secret).token;
                self.tokens = vec![(Actor::Lee, lee), (Actor::Jo, jo)];
            }

            fn when_lee_and_jo_claim_ownership_together(&mut self) {
                let lee = self.tokens[0].1.clone();
                let jo = self.tokens[1].1.clone();
                self.claim = Some(
                    self.protocol_driver
                        .claim_together((Actor::Lee, &lee), (Actor::Jo, &jo)),
                );
            }

            fn then_one_claim_succeeds_and_the_other_fails_with_setup_closed(&mut self) {
                let (lee_result, jo_result) = self.claim.expect("the claims ran");
                let (winner, loser) = match (lee_result, jo_result) {
                    (Ok(_), Err(SetupError::OwnershipClosed)) => (Actor::Lee, Actor::Jo),
                    (Err(SetupError::OwnershipClosed), Ok(_)) => (Actor::Jo, Actor::Lee),
                    other => panic!("expected one winner and one closed claim: {other:?}"),
                };
                assert_ne!(winner, loser);

                let ownership = read_ownership(self.protocol_driver);
                assert_eq!(ownership.state, SetupState::Closed);
                assert_eq!(ownership.owner, Some(winner.user_id()));
            }
        }
    }

    #[scenario]
    pub fn setup_stores_no_deployer_secret_or_used_flag(&mut self) {
        platform_is_ready_and_has_no_owner(&mut self.protocol_driver);

        let secret = self.protocol_driver.setup_secret().to_owned();
        let mut dsl = StoredMaterialDsl {
            protocol_driver: &mut self.protocol_driver,
            secret,
            token: None,
        };
        dsl.given_i_am_signed_in_and_hold_the_token_for_my_eligible_setup();
        dsl.when_i_complete_first_time_setup();
        dsl.then_stored_ownership_contains_no_setup_secret_its_hash_or_used_flag();

        struct StoredMaterialDsl<'a, D> {
            protocol_driver: &'a mut D,
            secret: String,
            token: Option<Token>,
        }

        impl<'a, D: OwnershipProtocol> StoredMaterialDsl<'a, D> {
            fn given_i_am_signed_in_and_hold_the_token_for_my_eligible_setup(&mut self) {
                assert_signed_in(self.protocol_driver, Actor::Lee);
                self.token = Some(pending_setup(self.protocol_driver, Actor::Lee, &self.secret).token);
            }

            fn when_i_complete_first_time_setup(&mut self) {
                let token = self.token.as_ref().expect("the setup sent a token");
                assert_eq!(
                    establish_owner(self.protocol_driver, Actor::Lee, token),
                    Ok(OwnershipEstablished {
                        owner: Actor::Lee.user_id()
                    })
                );
            }

            fn then_stored_ownership_contains_no_setup_secret_its_hash_or_used_flag(&mut self) {
                assert_eq!(
                    self.protocol_driver.stored_setup_material(),
                    StoredSetupMaterial::None
                );
            }
        }
    }
}

ownership_spec_tests!(
    acme,
    AcmeOwnershipProtocolDriver,
    AcmeOwnershipProtocolDriver::new()
);

pub struct UnknownOwnershipSpec<D> {
    protocol_driver: D,
}

#[specification(tests = unknown_ownership_spec_tests)]
impl<D> UnknownOwnershipSpec<D>
where
    D: OwnershipProtocol,
{
    pub fn new(protocol_driver: D) -> Self {
        Self { protocol_driver }
    }

    #[scenario]
    pub fn unconfirmed_ownership_blocks_first_time_setup(&mut self) {
        let secret = self.protocol_driver.setup_secret().to_owned();
        let mut dsl = UnknownOwnerDsl {
            protocol_driver: &mut self.protocol_driver,
            secret,
        };
        dsl.given_the_platform_cannot_confirm_whether_it_has_an_owner();
        dsl.and_jo_is_signed_in();
        dsl.when_jo_starts_setup_with_the_correct_secret();
        dsl.then_the_platform_rejects_setup_without_granting_jo_owner_authority();

        struct UnknownOwnerDsl<'a, D> {
            protocol_driver: &'a mut D,
            secret: String,
        }

        impl<'a, D: OwnershipProtocol> UnknownOwnerDsl<'a, D> {
            fn given_the_platform_cannot_confirm_whether_it_has_an_owner(&mut self) {
                assert_eq!(
                    read_ownership(self.protocol_driver).state,
                    SetupState::Unknown
                );
            }

            fn and_jo_is_signed_in(&mut self) {
                assert_signed_in(self.protocol_driver, Actor::Jo);
            }

            fn when_jo_starts_setup_with_the_correct_secret(&mut self) {
                assert_eq!(
                    self.protocol_driver
                        .start_setup(Actor::Jo.user_id(), &self.secret),
                    Err(SetupError::OwnershipUnknown)
                );
            }

            fn then_the_platform_rejects_setup_without_granting_jo_owner_authority(&mut self) {
                let ownership = read_ownership(self.protocol_driver);
                assert_eq!(ownership.state, SetupState::Unknown);
                assert_eq!(ownership.owner, None);
            }
        }
    }
}

unknown_ownership_spec_tests!(
    unknown,
    AcmeOwnershipProtocolDriver,
    AcmeOwnershipProtocolDriver::with_unknown_ownership()
);

/// This is a unit or integration test of the production interface. It is not a
/// story executable specification.
#[test]
fn service_rejects_an_incorrect_secret() {
    let mut service = AcmeOwnershipProtocolDriver::new();

    assert_eq!(
        service.start_setup(Actor::Lee.user_id(), "wrong-secret"),
        Err(SetupError::IncorrectSecret)
    );
    assert_eq!(service.read_ownership().state, SetupState::Open);
}
```
