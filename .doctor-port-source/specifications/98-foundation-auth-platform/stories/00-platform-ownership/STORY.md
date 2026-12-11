# Become the sole platform owner

## Context

The platform is one instance of the login service. The deployer is the person who sets up that instance.
The SuperAdmin is its sole owner. The administration app lets the SuperAdmin manage the instance.
A tenant groups users and access rules within an instance. The deployer can establish ownership before any tenant exists.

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
| B1 | I start first-time setup with the correct secret and receive a verification message at the configured owner address. |
| B2 | I finish verification and gain sole owner authority before any tenant exists. |
| B3 | The platform rejects my incorrect setup secret. |
| B4 | An incomplete email check leaves first-time setup open. |
| B5 | The platform refuses to start first-time setup again after it establishes its owner. |
| B6 | The platform refuses to open first-time setup when it cannot confirm ownership. |
| B7 | The platform grants ownership to one person when two eligible people claim it together. |
| B8 | First-time setup uses the startup secret without storing it in the main database. |

## Examples

The examples we extracted from the owner during the conversation.
Each example starts with the story in the owner's words. Under it are the narratives, then the activities.

### Example: Start first-time setup

I sign in with a supported method. I supply the configured setup secret. I receive a verification message at the configured owner address.

#### Narratives

1. I sign in with a supported method.
2. I supply the configured setup secret.
3. I receive a verification message at the configured owner address.

#### Activities

- Prove control of the owner address: I sign in, I supply the setup secret, I receive the message.

### Example: Become the owner

I submit the token from the verification message. I become the only SuperAdmin. I use the platform administration app before any tenant exists.

#### Narratives

1. I submit the token from the verification message.
2. I become the only SuperAdmin.
3. I use the platform administration app before any tenant exists.

#### Activities

- Become the owner: I submit the token, I become the only SuperAdmin, I use the administration app.

### Example: Fail to start first-time setup with the wrong secret

I sign in and supply an incorrect setup secret. The platform rejects the attempt. Setup stays open and I gain no owner authority.

#### Narratives

1. I sign in with a supported method.
2. I supply an incorrect setup secret.
3. The platform rejects the attempt.
4. Setup stays open and I gain no owner authority.

#### Activities

- Fail to start setup: I sign in, I supply an incorrect secret, the platform rejects the attempt.
- Keep setup open: setup stays open, I gain no authority.

## Entities and aggregates

| Term | Meaning |
| --- | --- |
| Main user | The signed-in platform user, identified by a user identifier that the platform generates. |
| Configured owner address | The mailbox where the platform sends the setup verification message. |
| Setup secret | A startup-only value that proves the deployer can start first-time setup. |
| Setup token | A value in the message that the deployer submits to prove control of the configured mailbox. |
| SuperAdmin record | The main database record that grants sole owner authority to one main user and closes first-time setup. |
| Ownership | The group of operations that starts setup, checks the proof, and establishes sole ownership. |

## End

The platform grants ownership and closes first-time setup in one operation.
I can manage the platform without a tenant account. The platform still has no tenants.

## Authority and boundaries

Owner authority requires a valid platform sign-in, the correct setup secret, and proof of the configured mailbox.
The SuperAdmin record links that authority to the signed-in main user.
First-time setup cannot establish a replacement owner.
After setup, the main sign-in app admits new members through invitation or explicit addition.

## Features

- [Establish the platform owner](features/00-establish-the-platform-owner.md)
