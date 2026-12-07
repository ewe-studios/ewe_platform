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
| `OwnershipService`, `UserId`, `Token`, `SetupStarted`, `OwnershipEstablished`, `SetupError`, `SetupState`, `Ownership` | `src/` |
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

The executable specification is not written yet.
It will use protocol drivers that call the system under test.

`OwnershipService` is the production interface. It uses `UserId`, not the test names.
The executable specification will define a protocol seam and a driver for each protocol.
Each driver calls the production service and observes the result.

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


Each driver translates a step and observes the result. It does not implement the service.
