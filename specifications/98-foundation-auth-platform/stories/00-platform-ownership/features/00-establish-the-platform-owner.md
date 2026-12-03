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

### Deterministic checks

- **Formal proof.** Not applicable. The specification checks the ownership rules with concrete examples.
- **Driver checks.** Run each named scenario against each applicable driver. Start every case with a fresh, ready platform.
- **Storage check.** Inspect the final stored ownership data for the agreed exclusions. Use a storage probe when an interface cannot expose that evidence.
- **Stack tools.** Run the crate checks and the registered acceptance tests after the implementation exists.
- **Syntax tree check.** Not applicable to this specification revision. There is no implementation change to inspect.

### Agentic behaviour checks

Run the setup scenarios through the supported user-facing interface when it exists.
Observe the verification message, access to the administration app, and rejection when setup is closed.

### Agentic code checks

After deterministic checks pass, review the changes against the ownership laws and repository rules.
Check that only Ownership writes the owner record and that all drivers use the same scenario assertions.

**Evidence status.** These are planned checks. No implementation results are recorded.

## Implementation

### Executable specification

The driver issues operations and returns observations. It must expose both claim responses when claims run together.
The fixture starts a fresh platform with no owner and no tenants. It sets the mailbox to `owner@example.com`.
The fixture sets the startup secret to `test-setup-secret` and signs in Lee and Jo with supported methods.
Set up the owner for a closed case by completing setup through the driver.
For the unavailable case, make the database unavailable after the platform can receive requests.

| Behaviour | Law and invariant | Verb or entity | Named test | Expected outcome |
| --- | --- | --- | --- | --- |
| B1 | L1, I3 | `start_setup`, setup token | `correct_secret_starts_mailbox_verification` | The start succeeds and sends the proof to the configured mailbox while setup stays open. |
| B2 | L2, I1, I2, I3 | `establish_owner`, SuperAdmin record | `verified_deployer_becomes_owner_before_any_tenant_exists` | The claim grants Lee sole authority and closes setup with zero tenants. |
| B3 | L3, I3 | `start_setup` | `incorrect_secret_leaves_setup_open` | The start fails and ownership stays open. |
| B4 | L4, I3 | `read_ownership`, setup token | `incomplete_verification_leaves_setup_open` | A pending mailbox proof leaves setup open and has no owner. |
| B5 | L5, I1, I3 | `start_setup`, SuperAdmin record | `existing_owner_blocks_first_time_setup` | The new start fails and Lee keeps sole ownership. |
| B6 | L6, I4 | `start_setup` | `unconfirmed_ownership_blocks_first_time_setup` | The start fails and Jo gets no owner authority. |
| B7 | L7, I1, I2, I3 | `establish_owner`, SuperAdmin record | `concurrent_claims_establish_one_owner` | One claim succeeds, the other fails, and the winner holds sole authority. |
| B8 | L8, I5 | Setup secret, SuperAdmin record | `setup_stores_no_deployer_secret_or_used_flag` | Stored ownership has zero prohibited values. |

### Scenario logic and registration

The names and values below belong to the test contract. The driver maps the supported interface to this vocabulary.
`ownership()` observes the setup state, stored owner identifiers, administration access for Lee and Jo, and tenant count.
`start_setup()` and `establish_owner()` return true on acceptance and false on rejection.
`mail_for()` observes delivery for a setup attempt and returns its recipient and token.
`claim_together()` starts both claims before it waits for either response. It returns each claim result in request order.
`stored_setup_values()` observes which of the three excluded values the database contains.
Each case asserts one named outcome. A tuple records the observations that define that outcome.

```python
import pytest

SECRET = "test-setup-secret"
OWNER_ADDRESS = "owner@example.com"


def pending_token(driver, actor):
    assert driver.start_setup(actor, SECRET)
    return driver.mail_for(actor).token


def open_setup():
    return ("open", (), (False, False), 0)


def closed_setup(owner, lee, jo):
    return ("closed", (owner,), (owner == lee, owner == jo), 0)


class OwnershipSpec:
    def correct_secret_starts_mailbox_verification(self, driver):
        accepted = driver.start_setup(driver.lee, SECRET)
        messages = driver.mail_recipients_for(driver.lee)
        assert (accepted, messages, driver.ownership()) == (
            True, (OWNER_ADDRESS,), open_setup()
        )

    def verified_deployer_becomes_owner_before_any_tenant_exists(self, driver):
        token = pending_token(driver, driver.lee)
        accepted = driver.establish_owner(driver.lee, token)
        assert (accepted, driver.ownership()) == (
            True, closed_setup(driver.lee, driver.lee, driver.jo)
        )

    def incorrect_secret_leaves_setup_open(self, driver):
        accepted = driver.start_setup(driver.lee, "wrong-setup-secret")
        assert (accepted, driver.ownership()) == (False, open_setup())

    def incomplete_verification_leaves_setup_open(self, driver):
        pending_token(driver, driver.lee)
        assert driver.ownership() == open_setup()

    def existing_owner_blocks_first_time_setup(self, driver):
        token = pending_token(driver, driver.lee)
        assert driver.establish_owner(driver.lee, token)
        accepted = driver.start_setup(driver.jo, SECRET)
        assert (accepted, driver.ownership()) == (
            False, closed_setup(driver.lee, driver.lee, driver.jo)
        )

    def unconfirmed_ownership_blocks_first_time_setup(self, driver):
        driver.make_main_database_unavailable()
        accepted = driver.start_setup(driver.jo, SECRET)
        assert (accepted, driver.can_administer_platform(driver.jo)) == (
            False, False
        )

    def concurrent_claims_establish_one_owner(self, driver):
        lee_token = pending_token(driver, driver.lee)
        jo_token = pending_token(driver, driver.jo)
        results = driver.claim_together(
            (driver.lee, lee_token), (driver.jo, jo_token)
        )
        assert (results, driver.ownership()) in (
            ((True, False), closed_setup(driver.lee, driver.lee, driver.jo)),
            ((False, True), closed_setup(driver.jo, driver.lee, driver.jo)),
        )

    def setup_stores_no_deployer_secret_or_used_flag(self, driver):
        token = pending_token(driver, driver.lee)
        assert driver.establish_owner(driver.lee, token)
        assert driver.stored_setup_values() == ()


SPEC = OwnershipSpec()
SCENARIOS = (
    SPEC.correct_secret_starts_mailbox_verification,
    SPEC.verified_deployer_becomes_owner_before_any_tenant_exists,
    SPEC.incorrect_secret_leaves_setup_open,
    SPEC.incomplete_verification_leaves_setup_open,
    SPEC.existing_owner_blocks_first_time_setup,
    SPEC.unconfirmed_ownership_blocks_first_time_setup,
    SPEC.concurrent_claims_establish_one_owner,
    SPEC.setup_stores_no_deployer_secret_or_used_flag,
)


@pytest.mark.parametrize("scenario", SCENARIOS, ids=lambda scenario: scenario.__name__)
def test_ownership(ready_ownership_driver, scenario):
    scenario(ready_ownership_driver)
```

Register `ready_ownership_driver` once for each supported driver.
Each scenario runs as a separate test case with its scenario name.
