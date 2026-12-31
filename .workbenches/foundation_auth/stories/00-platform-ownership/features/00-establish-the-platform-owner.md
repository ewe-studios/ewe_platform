# Establish the platform owner

## Context

The platform is one login service instance.
Its sole owner is the SuperAdmin.
The deployer sets up the platform using a supported sign-in method, `PLATFORM_SETUP_SECRET`, and `PLATFORM_OWNER_EMAIL`.
Deployment injects both secrets through `foundation_secrets` vault pointers or encrypted environment variables.
Neither secret lives in `wrangler.toml`, hardcoded Rust defaults, or the main database.
The configured owner address receives the setup token.
The deployer submits the token to prove mailbox control.
The main database holds the sole SuperAdmin record and links it to the generated main user identifier.
While no SuperAdmin exists, web entry routes redirect to `/setup`.
Once ownership closes, `/setup` closes permanently and the central platform app admits new members only through invitation or explicit addition.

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
      Then the platform rejects setup and preserves sole ownership for Lee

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

  Rule: Unclaimed instances gate all web entry routes to setup

    Scenario: Web entry routes redirect to setup before ownership closes
      Given the platform is ready and has no owner
      When a visitor requests /, /login, /register, or /dashboard
      Then the web app redirects every request to /setup
      And the web app renders neither the login page nor the registration page

    Scenario: Setup route redirects authenticated visitors to dashboard after ownership closes
      Given Lee is the owner of the platform
      And Lee holds an active session
      When Lee requests /setup
      Then the web app redirects permanently from /setup to /dashboard

    Scenario: Setup route redirects unauthenticated visitors to login after ownership closes
      Given Lee is the owner of the platform
      When an unauthenticated visitor requests /setup
      Then the web app redirects permanently from /setup to /login

  Rule: Deployment secret and target owner email must exist and match

    Scenario: Missing setup secret fails closed
      Given the platform is ready with no owner and no configured PLATFORM_SETUP_SECRET
      And Lee is signed in with the configured owner email
      When Lee starts setup
      Then the platform rejects setup with forbidden or unavailable status

    Scenario: Missing owner email fails closed
      Given the platform is ready with no owner and no configured PLATFORM_OWNER_EMAIL
      And Lee is signed in
      When Lee calls start_setup or establish_owner
      Then the platform rejects both operations with forbidden status

    Scenario: Mismatched signed-in email fails start and claim
      Given the platform is ready with no owner and PLATFORM_OWNER_EMAIL targets Lee
      And Jo is signed in with a different email address
      When Jo calls start_setup or establish_owner
      Then the platform rejects both operations with forbidden status

  Rule: Captured email inspection stays restricted to the authenticated SuperAdmin

    Scenario: Captured email inbox rejects unauthenticated and non-SuperAdmin callers
      Given Lee is the owner of the platform and Jo is a regular member
      When an unauthenticated caller or Jo requests /api/demo/outbox
      Then /api/demo/outbox returns HTTP 401 unauthenticated and HTTP 403 for Jo

    Scenario: Captured email inbox serves only the authenticated SuperAdmin
      Given Lee is the authenticated SuperAdmin
      When Lee requests /api/demo/outbox
      Then /api/demo/outbox returns HTTP 200 with captured messages
      And /setup, /login, and /register display zero captured email inbox controls

  Rule: Central platform admission after setup requires invitation or explicit addition

    Scenario: Central platform denies self-admission after setup closes
      Given Lee is the owner of the platform
      And Jo holds no central invitation or explicit grant
      When Jo requests central administration access
      Then the central platform denies access
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| `start_setup` | Behaviour | A signed-in user matching `PLATFORM_OWNER_EMAIL` supplies `PLATFORM_SETUP_SECRET`. | Confirm open ownership, secret, and owner email match. Send a verification token to `PLATFORM_OWNER_EMAIL`. |
| `establish_owner` | Behaviour | The signed-in user matching `PLATFORM_OWNER_EMAIL` submits the setup token. | Verify mailbox proof. Write the sole SuperAdmin record and close setup in one transaction. |
| `read_ownership` | Entity observation | A caller checks ownership. | Report the owner, tenant count, and whether first-time setup is open. |
| `gate_web_entry` | Boundary | A browser requests `/`, `/setup`, `/login`, `/register`, or `/dashboard`. | Redirect all unclaimed routes to `/setup`. After claim, redirect `/setup` to `/dashboard` or `/login`. |
| `read_captured_outbox` | Boundary | A caller requests `/api/demo/outbox`. | Return Hypertext Transfer Protocol (HTTP) `401` unauthenticated, `403` for non-SuperAdmin users, and `200` only for the SuperAdmin. |

## Scope

| Entity or value | Meaning | Writer or source |
| --- | --- | --- |
| SuperAdmin record | The Structured Query Language (SQL) record that identifies the sole owner. | Ownership writes the record. |
| Setup state | The setup status derived from primary storage and the SuperAdmin record. | Ownership derives the state. |
| Setup token | The proof value sent to `PLATFORM_OWNER_EMAIL` for the setup attempt. | Ownership issues and consumes the token. |
| Setup secret and owner email | Startup inputs `PLATFORM_SETUP_SECRET` and `PLATFORM_OWNER_EMAIL`. | Injected via `foundation_secrets` vault pointers or encrypted deployment variables. |
| Web setup gate | Entry routing for `/`, `/setup`, `/login`, `/register`, and `/dashboard`. | Web host enforces the gate before rendering any page. |
| Captured email inbox | Inspection endpoint `/api/demo/outbox` for SuperAdmin email diagnostics. | Web host enforces SuperAdmin session authorization. |
| Deployment manifest | `Sandboxfile`, `Sandboxfile.wrangler`, and `secrets.toml` vault pointers. | Deployed exclusively through `ewe_sandbox`. |

Sign-in owns the main user and session state.
Mail delivery sends proof messages through `foundation_email::EmailSender`.
The administration app uses the established platform authority.
Tenant management owns tenant creation and tenant access.
After setup closes, central membership owns admission by invitation or explicit addition.

```mermaid
stateDiagram-v2
    state "Open setup (/setup gate active)" as Open
    state "Closed setup (/setup redirects away)" as Closed
    state "Unconfirmed ownership (fail closed)" as Unknown
    Open --> Open: Start mailbox verification
    Open --> Closed: Establish the sole owner
    Closed --> Closed: Reject new setup and redirect /setup
    Unknown --> Unknown: Reject setup with 503
```

The state diagram shows how proof establishes sole ownership and when the platform rejects setup.

## Laws

| Law | Kind | Statement | Behaviour |
| --- | --- | --- | --- |
| L1 | Ordering | Sign in and supply the correct secret while setup is open to start proof at `PLATFORM_OWNER_EMAIL`. | B1 |
| L2 | Atomicity and linkage | Valid mailbox proof links the sole SuperAdmin record to the signed-in user and closes setup in one transaction. | B2 |
| L3 | Atomicity | An incorrect secret fails before setup grants authority or changes open ownership state. | B3 |
| L4 | Ordering | Owner authority requires completed mailbox proof. Incomplete proof leaves setup open. | B4 |
| L5 | Freeze | Once the main database holds a SuperAdmin record, first-time setup stays closed for that database. | B5 |
| L6 | Ordering | The platform confirms the main database has no owner before it opens setup. | B6 |
| L7 | Bound | At most one competing claim creates the owner record. | B7 |
| L8 | Bound | The main database stores zero copies of the setup secret, its hash, or a separate used flag. | B8 |
| L9 | Bound | While no SuperAdmin exists, `/`, `/login`, `/register`, and `/dashboard` redirect to `/setup`. | B9 |
| L10 | Freeze | After ownership closes, `/setup` redirects permanently to `/dashboard` when signed in or `/login` when signed out. | B10 |
| L11 | Bound | Missing `PLATFORM_SETUP_SECRET` or `PLATFORM_OWNER_EMAIL` fails closed, and mismatched signed-in emails fail in `start_setup` and `establish_owner`. | B11 |
| L12 | Bound | Neither secret appears in `wrangler.toml`, hardcoded Rust defaults, or the main database. Only vault pointers live in config. | B11, B13 |
| L13 | Bound | `/api/demo/outbox` returns HTTP `401` unauthenticated, `403` for non-SuperAdmin users, and `200` only for the SuperAdmin. | B12 |
| L14 | Bound | Cloudflare Worker deployments use `ewe_sandbox`, and post-setup central admission requires invitation or explicit addition. | B13, B14 |

### Verb order and repeats

| Verb | Order and repeat |
| --- | --- |
| `start_setup` | A valid start sends mailbox proof. A start after ownership closes fails. Missing or mismatched config fails closed. |
| `establish_owner` | Valid mailbox proof and matching owner email enable the claim. Competing claims elect one winner. |
| `read_ownership` | A read changes zero rows. A read reports open setup before claim and closed setup after claim. |
| `gate_web_entry` | Every web entry redirects to `/setup` before claim and redirects `/setup` away after claim. |
| `read_captured_outbox` | Every call checks session and SuperAdmin status before reading captured messages. |

First-time setup has no operation that undoes ownership.

## Invariants

| Invariant | Statement | Laws |
| --- | --- | --- |
| I1 | A platform has at most one SuperAdmin. | L2, L5, L7 |
| I2 | The owner record links the SuperAdmin to the main user that completed setup. | L2, L7 |
| I3 | An available main database without an owner record allows first-time setup. An owner record closes setup. | L2, L3, L4, L5 |
| I4 | Missing ownership confirmation cannot open setup or grant owner authority. | L6 |
| I5 | The database holds neither the startup secret, its hash, nor a separate used flag. | L8 |
| I6 | Unclaimed web instances serve only `/setup` and hide login and registration pages. | L9, L10 |
| I7 | Missing `PLATFORM_SETUP_SECRET` or `PLATFORM_OWNER_EMAIL` fails closed, and mismatched emails fail start and claim. | L11 |
| I8 | Secrets arrive only through `foundation_secrets` vault pointers or encrypted deployment variables, never `wrangler.toml` or defaults. | L12 |
| I9 | `/api/demo/outbox` serves only the authenticated SuperAdmin and never renders on `/setup`, `/login`, or `/register`. | L13 |
| I10 | Deployments run via `ewe_sandbox`, and post-setup central admission requires invitation or explicit addition. | L14 |

## Verification

**Deterministic checks.**

Run these commands locally before pushing changes:

```bash
cargo check -p foundation_auth --profile uat
cargo clippy -p foundation_auth --profile uat --no-deps -- -D warnings
cargo test -p foundation_auth --profile uat --test multitenancy_specs --features server-test
cargo hack check -p foundation_auth --profile uat --feature-powerset
```

Run the crate Continuous Integration (CI) command:

```bash
make ci-package PACKAGE=foundation_auth
```

Run the executable specification tests and web gate checks listed in the [technical plan](../plans/technicals/00-establish-the-platform-owner/core.md).
We assessed Lean and Bend and add zero formal proofs.
The executable specification and HTTP gate checks test every state transition.

**Agentic checks.**
An agent runs the web gate, verification email, SuperAdmin administration, and `/api/demo/outbox` authorization checks against the live page.

## Code layout

| Item | Where |
| --- | --- |
| `OwnershipService`, `SqlOwnershipService`, `SetupError`, `SetupState`, `Ownership` | `backends/foundation_auth/src/ownership.rs` |
| HTTP ownership handlers (`platform_ownership_start`, `platform_ownership_claim`) | `backends/foundation_auth/src/server/handlers/multitenancy.rs` |
| `SqlOwnershipProtocolDriver` | `backends/foundation_auth/tests/multitenancy/protocol_drivers.rs` |
| `OwnershipSpec`, `#[scenario]` methods, Domain-Specific Language (DSL) | `backends/foundation_auth/tests/multitenancy/story_00_ownership.rs` |
| HTTP fail-closed route tests | `backends/foundation_auth/tests/multitenancy/http_routes.rs` |
| `EmailStub`, `UnavailableQueryStore` | `backends/foundation_auth/tests/multitenancy/stubs.rs` |
| Welcome `/setup` web gate and SuperAdmin-only `/api/demo/outbox` | `backends/foundation_auth/examples/cf-multitenant-auth-app/src/lib.rs` |
| Sandbox deployment and secret-free vault manifest | `backends/foundation_auth/examples/cf-multitenant-auth-app/Sandboxfile`, `Sandboxfile.wrangler`, `secrets.toml` |

`src/` holds production code with zero `#[scenario]` attributes, zero protocol drivers, and zero test actor names.
`tests/` holds the executable specification and maps test actors to production `UserId` values.
Run all scenarios against the real SQL-backed service.
Stub only external boundaries such as mail delivery.

## Implementation

See the [technical plan](../plans/technicals/00-establish-the-platform-owner/core.md) for the full production module map, executable specification table, and verification commands.
The implementation meets three expectations:

1. Map every Gherkin scenario to an executable test.
2. Pass every scenario against the real production service and HTTP routes.
3. Verify every verb, error boundary, web redirect, and deployment rule.
