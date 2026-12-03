# Become the sole platform owner

## Context

The provider sets up an instance of the login service. An instance has one owner, the SuperAdmin.
A tenant groups users and access rules within that instance. The provider can establish ownership before any tenant exists.
The administration app lets the owner manage the instance.

## Owner's outcome

As the provider who sets up the instance, I want to become its sole owner.
I can then manage the instance before any tenant exists. The platform calls this owner the SuperAdmin.

## Start

The new platform is available. It has no owner and no tenants.
I have the setup secret and control the email address configured for the owner.

## What happens

1. I sign in to the platform.
2. I supply the setup secret.
3. I receive a verification message at the configured owner's email address.
4. I use the message to prove I control that address.
5. I become the sole owner and can use the platform administration app.

## Requests and results

| Actor | Request | What the request needs | Result and meaning |
| --- | --- | --- | --- |
| Person setting up the platform | Start ownership setup | The platform can confirm that it has no owner. The person signs in and supplies the setup secret. | The platform sends proof instructions to the designated owner's email address. Ownership remains open. |
| Person setting up the platform | Claim ownership | The person completes the email check for that setup. | The person becomes the sole owner, gains platform administration access, and first-time setup closes. |

## End

The platform establishes my ownership and closes first-time setup together.
I can manage the platform without a tenant account.
The platform still has no tenants.

## Authority and boundaries

Signing in alone gives me no owner authority.
I must prove that I have the setup secret and that I control the configured owner's email address.
Once the platform has an owner, first-time setup cannot establish another owner.

## Product wants and scenarios

- [First-time setup](../../GOAL.md#first-time-setup)
- [Separate sign-in and administration apps](../../GOAL.md#separate-apps)
- [Establish the platform owner](features/00-establish-the-platform-owner.feature)
