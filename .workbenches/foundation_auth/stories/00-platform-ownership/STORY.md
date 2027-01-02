---
status: completed
completed: 2027-01-02
---

# Become the sole platform owner

## Context

The platform is one instance of the login service.
The deployer is the person who sets up that instance.
The SuperAdmin is its sole owner.
The administration app lets the SuperAdmin manage the instance.
A tenant groups users and access rules within an instance.
The deployer establishes ownership before any tenant exists.

## Product goals

- [First-time setup](../../GOAL.md#first-time-setup)
- [Separate sign-in and administration apps](../../GOAL.md#separate-apps)

## Owner outcome

As the person who sets up the service, I want to become its sole owner.
I can then manage the instance before any tenant exists.

## Start

The new platform is available.
It has no owner and no tenants.
Deployment injects `PLATFORM_SETUP_SECRET` and `PLATFORM_OWNER_EMAIL` via `foundation_secrets` vault pointers or encrypted environment variables.
I hold the startup setup secret and control the configured owner mailbox.

## Behaviours

| Behaviour | What the platform or deployer does |
| --- | --- |
| B1 | I start first-time setup with the correct secret and receive a verification message at the configured owner address. |
| B2 | I finish verification and gain sole owner authority before any tenant exists. |
| B3 | The platform rejects my incorrect setup secret. |
| B4 | An incomplete email check leaves first-time setup open. |
| B5 | The platform refuses to start first-time setup again after it establishes its owner. |
| B6 | The platform refuses to open first-time setup when it cannot confirm ownership. |
| B7 | The platform grants ownership to one person when two eligible people claim it together. |
| B8 | First-time setup uses the startup secret without storing it in the main database. |
| B9 | Before a SuperAdmin exists, web routes `/`, `/login`, `/register`, and `/dashboard` redirect to `/setup`. |
| B10 | After ownership closes, `/setup` closes permanently and redirects to `/dashboard` or `/login`. |
| B11 | Missing `PLATFORM_SETUP_SECRET` or missing `PLATFORM_OWNER_EMAIL` fails closed, and mismatched emails fail in start and claim. |
| B12 | Captured email inbox `/api/demo/outbox` serves only an authenticated SuperAdmin and never appears on `/setup`, `/login`, or `/register`. |
| B13 | Cloudflare Worker deployments run through `ewe_sandbox` with non-secret vault pointers instead of direct `wrangler deploy`. |
| B14 | After setup closes, the central platform app admits new members only through invitation or explicit addition. |

## Examples

The examples below come from the owner during workbench discovery.
Each example starts with the story in the owner words.
Under each story are the narratives and then the activities.

### Example: Start first-time setup

I visit the unclaimed instance and land on `/setup`.
I sign in with the configured owner email and supply `PLATFORM_SETUP_SECRET`.
I receive a verification message at `PLATFORM_OWNER_EMAIL`.

#### Narratives

1. I visit the unclaimed instance and land on `/setup`.
2. I sign in with the configured owner email.
3. I supply the configured setup secret.
4. I receive a verification message at the configured owner address.

#### Activities

- Gate unclaimed web entry: every web entry route redirects to `/setup`.
- Prove control of the owner address: I sign in, supply the setup secret, and receive the message.

### Example: Become the owner

I submit the token from the verification message.
I become the only SuperAdmin and `/setup` closes permanently.
I use the platform administration app before any tenant exists.

#### Narratives

1. I submit the token from the verification message.
2. I become the only SuperAdmin.
3. The `/setup` route closes permanently and redirects to `/dashboard` or `/login`.
4. I use the platform administration app before any tenant exists.

#### Activities

- Become the owner: I submit the token and become the sole SuperAdmin.
- Close setup permanently: `/setup` redirects to `/dashboard` when signed in or `/login` when signed out.

### Example: Fail to start first-time setup with the wrong secret

I sign in and supply an incorrect setup secret.
The platform rejects the attempt.
Setup stays open and I gain no owner authority.

#### Narratives

1. I sign in with a supported method.
2. I supply an incorrect setup secret.
3. The platform rejects the attempt.
4. Setup stays open and I gain no owner authority.

#### Activities

- Fail to start setup: I sign in, supply an incorrect secret, and receive a rejection.
- Keep setup open: setup stays open and grants no authority.

### Example: Fail closed on missing or mismatched owner configuration

The deployment lacks `PLATFORM_OWNER_EMAIL`, or another user signs in with a different email.
The platform rejects both setup start and ownership claim.
No one gains owner authority.

#### Narratives

1. A caller signs in while `PLATFORM_OWNER_EMAIL` is missing or different from the caller email.
2. The caller invokes setup start or ownership claim.
3. The platform rejects the request with forbidden status.
4. Setup stays open and grants no authority.

#### Activities

- Enforce target owner email: reject missing `PLATFORM_OWNER_EMAIL` or missing `PLATFORM_SETUP_SECRET`.
- Reject mismatched callers: deny any signed-in account whose email differs from `PLATFORM_OWNER_EMAIL`.

### Example: Restrict captured email inspection to SuperAdmin

An unauthenticated visitor or a regular member requests `/api/demo/outbox`.
The service rejects the request and hides inbox controls on public auth pages.
Only the authenticated SuperAdmin reads captured messages.

#### Narratives

1. An unauthenticated visitor requests `/api/demo/outbox` and receives Hypertext Transfer Protocol (HTTP) `401`.
2. A non-SuperAdmin member requests `/api/demo/outbox` and receives HTTP `403`.
3. The authenticated SuperAdmin requests `/api/demo/outbox` and receives HTTP `200`.

#### Activities

- Guard email inspection: require an authenticated SuperAdmin on `/api/demo/outbox`.
- Hide public outbox controls: show zero inbox views on `/setup`, `/login`, or `/register`.

## Entities and aggregates

| Term | Meaning |
| --- | --- |
| Main user | The signed-in platform user, identified by a generated user identifier. |
| Configured owner address | The `PLATFORM_OWNER_EMAIL` mailbox that receives the setup verification message. |
| Setup secret | The startup-only `PLATFORM_SETUP_SECRET` value that proves deployer authority. |
| Setup token | The proof value sent to the configured owner mailbox. |
| SuperAdmin record | The main database record that grants sole owner authority and closes setup. |
| Welcome SuperAdmin gate | The `/setup` web gate that redirects unclaimed routes until ownership closes. |
| Vault pointers | Non-secret configuration keys (`SECRETS_ENVIRONMENT`, `SECRETS_VAULT_NAME`, `SECRETS_SETUP_SECRET_KEY`, `SECRETS_OWNER_EMAIL_KEY`) that locate deployment secrets. |
| Captured email inbox | The inspection endpoint (`/api/demo/outbox`) restricted strictly to the authenticated SuperAdmin. |
| Ownership | The aggregate that starts setup, checks mailbox proof, and establishes sole ownership. |

## End

The platform grants sole ownership and closes first-time setup in one operation.
The `/setup` route closes permanently and redirects to `/dashboard` or `/login`.
I manage the platform without a tenant account while zero tenants exist.

## Authority and boundaries

- Owner authority requires a valid sign-in matching `PLATFORM_OWNER_EMAIL`, the correct `PLATFORM_SETUP_SECRET`, and mailbox proof.
- Missing `PLATFORM_SETUP_SECRET` or missing `PLATFORM_OWNER_EMAIL` fails closed.
- Neither secret ever lives in `wrangler.toml`, hardcoded Rust defaults, or the main database.
- Deployment injects secrets via `foundation_secrets` vault pointers or encrypted environment variables.
- Cloudflare Worker deployments use `ewe_sandbox` (`Sandboxfile` and `Sandboxfile.wrangler`), not direct `wrangler deploy`.
- While no SuperAdmin exists, `/`, `/login`, `/register`, and `/dashboard` redirect to `/setup`.
- After setup closes, `/setup` redirects permanently to `/dashboard` or `/login`.
- Any inspection outbox (`/api/demo/outbox`) returns HTTP `401` unauthenticated, `403` for non-SuperAdmin users, and `200` only for the SuperAdmin.
- Public pages (`/setup`, `/login`, `/register`) never display captured email inbox controls.
- First-time setup cannot establish a replacement owner.
- After setup closes, the central platform app admits new members only through invitation or explicit addition.

## Features

- [Establish the platform owner](features/00-establish-the-platform-owner.md)
