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

  Rule: L1 The correct secret starts setup for the configured mailbox
    Scenario: Correct secret starts mailbox verification
      Given the platform is ready and has no owner
      And Lee is signed in and the configured owner address is "owner@example.com"
      When Lee starts setup with "test-setup-secret"
      Then Lee's setup enters mailbox verification at "owner@example.com"

  Rule: L2 Mailbox proof establishes and links sole ownership in one operation
    Scenario: Verified deployer becomes owner before any tenant exists
      Given the platform is ready with no owner or tenant
      And signed-in Lee holds the token for Lee's eligible setup
      When Lee claims ownership with that token
      Then setup grants Lee sole platform administration authority and closes while the platform has zero tenants

  Rule: L3 An incorrect secret cannot start setup
    Scenario: Incorrect secret leaves setup open
      Given the platform is ready and has no owner
      And Lee is signed in
      When Lee starts setup with "wrong-setup-secret"
      Then the platform rejects setup and preserves the open ownership state

  Rule: L4 Incomplete mailbox verification grants no owner authority
    Scenario: Incomplete verification leaves setup open
      Given the platform is ready and signed-in Lee holds the token for Lee's eligible setup
      When Lee checks ownership before completing verification
      Then the platform still has open setup and no owner

  Rule: L5 Establishing an owner permanently closes first-time setup for that instance
    Scenario: Existing owner blocks first-time setup
      Given the platform is ready and Lee is its owner
      And Jo is signed in
      When Jo starts setup with "test-setup-secret"
      Then the platform rejects setup and preserves Lee's sole ownership

  Rule: L6 An unknown ownership state cannot open setup
    Scenario: Unconfirmed ownership blocks first-time setup
      Given the platform is ready to receive requests and Jo is signed in
      And the platform cannot confirm whether the instance already has an owner
      When Jo starts setup with "test-setup-secret"
      Then the platform rejects setup without granting Jo owner authority

  Rule: L7 Concurrent claims compete for one owner record
    Scenario: Concurrent claims establish one owner
      Given the platform is ready and has no owner
      And signed-in Lee and Jo each hold the token for their eligible setup
      When Lee and Jo claim ownership together
      Then one claim succeeds and the other fails with setup closed under the sole winner

  Rule: L8 First-time setup uses a startup-only secret
    Scenario: Setup stores no deployer secret or used flag
      Given the platform is ready and signed-in Lee holds the token for Lee's eligible setup
      When Lee completes first-time setup
      Then stored ownership contains neither the setup secret, its hash, nor a separate used flag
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

We run the executable specification tests in the Implementation section with each driver.
We assessed Lean and Bend. We do not add a formal proof. The laws are ownership state rules. The executable specification checks every state transition.

**Agentic checks.** An agent runs the scenarios against the page. It checks the verification message, the administration access, and the rejection when setup is closed.

## Implementation

The implementation must meet these expectations:

1. Every scenario is in this feature's specification. Confirm it.
2. Every scenario passes.
3. Every scenario tests the verbs.

The executable specification below shows every scenario and its test.
Review it against the scenarios and the laws.

The driver starts a fresh platform with no owner and no tenants.
The fixture sets the mailbox to `owner@example.com` and the setup secret to `test-setup-secret`.
Lee and Jo are signed in with supported methods.

```rust
use ewe_specs::{specification, when};

const SETUP_SECRET: &str = "test-setup-secret";
const OWNER_ADDRESS: &str = "owner@example.com";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Actor {
    Lee,
    Jo,
}

pub struct Token(String);

pub struct Mail {
    pub recipient: String,
    pub token: Token,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SetupState {
    Open,
    Closed,
}

pub struct Ownership {
    pub state: SetupState,
    pub owner: Option<Actor>,
    pub tenant_count: usize,
}

pub enum StoredSetupValue {
    Secret,
    SecretHash,
    UsedFlag,
}

pub trait OwnershipService {
    fn start_setup(&mut self, actor: Actor, secret: &str) -> bool;
    fn establish_owner(&mut self, actor: Actor, token: &Token) -> bool;
    fn read_ownership(&self) -> Ownership;
    fn mail_for(&self, actor: Actor) -> Option<Mail>;
    fn stored_setup_values(&self) -> Vec<StoredSetupValue>;
    fn can_administer_platform(&self, actor: Actor) -> bool;
    fn make_main_database_unavailable(&mut self);
    fn claim_together(
        &mut self,
        first: (Actor, &Token),
        second: (Actor, &Token),
    ) -> (bool, bool);
}

pub struct OwnershipSpec<D> {
    driver: D,
}

#[specification(tests = ownership_spec_tests)]
impl<D> OwnershipSpec<D>
where
    D: OwnershipService,
{
    pub fn new(driver: D) -> Self {
        Self { driver }
    }

    fn pending_token(&mut self, actor: Actor) -> Token {
        assert!(self.driver.start_setup(actor, SETUP_SECRET));
        self.driver.mail_for(actor).unwrap().token
    }

    #[when]
    pub fn correct_secret_starts_mailbox_verification(&mut self) {
        assert!(self.driver.start_setup(Actor::Lee, SETUP_SECRET));

        let mail = self.driver.mail_for(Actor::Lee).unwrap();
        assert_eq!(mail.recipient, OWNER_ADDRESS);

        let ownership = self.driver.read_ownership();
        assert_eq!(ownership.state, SetupState::Open);
        assert_eq!(ownership.owner, None);
        assert_eq!(ownership.tenant_count, 0);
    }

    #[when]
    pub fn verified_deployer_becomes_owner_before_any_tenant_exists(&mut self) {
        let token = self.pending_token(Actor::Lee);
        assert!(self.driver.establish_owner(Actor::Lee, &token));

        let ownership = self.driver.read_ownership();
        assert_eq!(ownership.state, SetupState::Closed);
        assert_eq!(ownership.owner, Some(Actor::Lee));
        assert_eq!(ownership.tenant_count, 0);
        assert!(self.driver.can_administer_platform(Actor::Lee));
    }

    #[when]
    pub fn incorrect_secret_leaves_setup_open(&mut self) {
        assert!(!self.driver.start_setup(Actor::Lee, "wrong-setup-secret"));

        let ownership = self.driver.read_ownership();
        assert_eq!(ownership.state, SetupState::Open);
        assert_eq!(ownership.owner, None);
    }

    #[when]
    pub fn incomplete_verification_leaves_setup_open(&mut self) {
        self.pending_token(Actor::Lee);

        let ownership = self.driver.read_ownership();
        assert_eq!(ownership.state, SetupState::Open);
        assert_eq!(ownership.owner, None);
    }

    #[when]
    pub fn existing_owner_blocks_first_time_setup(&mut self) {
        let token = self.pending_token(Actor::Lee);
        assert!(self.driver.establish_owner(Actor::Lee, &token));
        assert!(!self.driver.start_setup(Actor::Jo, SETUP_SECRET));

        let ownership = self.driver.read_ownership();
        assert_eq!(ownership.state, SetupState::Closed);
        assert_eq!(ownership.owner, Some(Actor::Lee));
    }

    #[when]
    pub fn unconfirmed_ownership_blocks_first_time_setup(&mut self) {
        self.driver.make_main_database_unavailable();
        assert!(!self.driver.start_setup(Actor::Jo, SETUP_SECRET));
        assert!(!self.driver.can_administer_platform(Actor::Jo));
    }

    #[when]
    pub fn concurrent_claims_establish_one_owner(&mut self) {
        let lee_token = self.pending_token(Actor::Lee);
        let jo_token = self.pending_token(Actor::Jo);

        let (lee_won, jo_won) = self.driver.claim_together(
            (Actor::Lee, &lee_token),
            (Actor::Jo, &jo_token),
        );

        assert_ne!(lee_won, jo_won);

        let ownership = self.driver.read_ownership();
        assert_eq!(ownership.state, SetupState::Closed);
        assert_eq!(
            ownership.owner,
            Some(if lee_won { Actor::Lee } else { Actor::Jo })
        );
    }

    #[when]
    pub fn setup_stores_no_deployer_secret_or_used_flag(&mut self) {
        let token = self.pending_token(Actor::Lee);
        assert!(self.driver.establish_owner(Actor::Lee, &token));
        assert!(self.driver.stored_setup_values().is_empty());
    }
}

ownership_spec_tests!(acme, AcmeOwnershipDriver, AcmeOwnershipDriver::new());
```
