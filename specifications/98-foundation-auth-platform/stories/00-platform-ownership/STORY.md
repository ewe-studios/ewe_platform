# Become the sole platform owner

## Context

The platform is one instance of the login service. The deployer is the person who sets up that instance.
The SuperAdmin is its sole owner. The administration app lets the SuperAdmin manage the instance.
A tenant groups users and access rules within an instance. The deployer can establish ownership before any tenant exists.
The deployer configures the owner address and the startup secret at deployment.
The deployer supplies the startup secret to initialize the platform.
The platform may send an email to the configured owner address. The email never contains the startup secret.

## Product goals

- [First-time setup](../../GOAL.md#first-time-setup)
- [Separate sign-in and administration apps](../../GOAL.md#separate-apps)

## Owner's outcome

As the person who sets up the service, I want to become its sole owner.
I can then manage the instance before any tenant exists.

## Start

The new platform is available. It has no owner and no tenants.
I have the startup-only setup secret and control the email address configured for the owner.

## Behaviours

| Behaviour | What the platform or deployer does |
| --- | --- |
| B1 | I supply the startup secret to initialize the platform. |
| B2 | The platform creates my SuperAdmin account for the configured owner address, signs me in, and gives me sole owner authority before any tenant exists. |
| B3 | The platform rejects an incorrect startup secret and creates no account. |
| B4 | The platform sends no email that contains the startup secret. |
| B5 | The platform refuses to start first-time setup again after it establishes its owner. |
| B6 | The platform refuses to open first-time setup when it cannot confirm ownership. |
| B7 | The platform grants ownership to one person when two eligible people supply the secret together. The other claim creates no account. |
| B8 | First-time setup uses the startup secret without storing it, its hash, or a used flag in the main database. |

## Examples

The examples we extracted from the owner during the conversation.
Each example starts with the story in the owner's words. Under it are the narratives, then the activities.

### Example: Open first-time setup

I open first-time setup on the new platform. The platform confirms that setup is open.
The platform asks for the startup secret.

#### Narratives

1. I open first-time setup.
2. The platform confirms that setup is open.
3. The platform asks for the startup secret.

#### Activities

- Open setup: I open setup, the platform confirms it is open.

### Example: Become the owner

I supply the correct startup secret. The platform creates my SuperAdmin account for the configured owner address.
The platform signs me in. I become the only SuperAdmin.
I use the platform administration app before any tenant exists.

#### Narratives

1. I supply the correct startup secret.
2. The platform creates my SuperAdmin account for the configured owner address.
3. The platform signs me in.
4. I become the only SuperAdmin.
5. I use the platform administration app before any tenant exists.

#### Activities

- Initialize the owner: I supply the secret, the platform creates the account and signs me in.
- Use owner authority: I become the only SuperAdmin, I use the administration app.

### Example: Fail to become the owner with the wrong secret

I supply an incorrect startup secret. The platform rejects the attempt.
It creates no account. Setup stays open.

#### Narratives

1. I supply an incorrect startup secret.
2. The platform rejects the attempt.
3. The platform creates no account.
4. Setup stays open.

#### Activities

- Fail the secret check: I supply an incorrect secret, the platform rejects the attempt.
- Keep setup open: the platform creates no account, setup stays open.

## Entities and aggregates

| Term | Meaning |
| --- | --- |
| Main user | The signed-in platform user, identified by a user identifier that the platform generates. |
| Configured owner address | The mailbox that the deployer configures for the owner. The platform creates the owner account with this address. |
| Setup secret | A startup-only value that proves the deployer can initialize the platform. |
| SuperAdmin record | The main database record that grants sole owner authority to one main user and closes first-time setup. |
| Audit event | The record of each setup attempt: who, when, what, the result, and a token identifier. It holds no setup secret. |
| Ownership | The group of operations that initializes setup, checks the secret, and establishes sole ownership. |

## End

The platform grants ownership and closes first-time setup in one operation.
The operation creates the SuperAdmin account only when the startup secret is correct.
I can manage the platform without a tenant account. The platform still has no tenants.

## Authority and boundaries

Owner authority requires the correct startup secret and the configured owner address.
The SuperAdmin record links that authority to the main account.
First-time setup cannot establish a replacement owner.
After setup, the main sign-in app admits new members through invitation or explicit addition.
A failed attempt creates no account and records an audit event with a token identifier.
The startup secret never appears in an email.

## Features

- [Establish the platform owner](features/00-establish-the-platform-owner.md)
