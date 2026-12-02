# Become the sole platform owner

As the person who sets up a new platform, I want to become its sole owner.
I can then manage the platform before I create a company.
The platform calls this owner the SuperAdmin.

## Question under discussion

What does “platform” mean in this story? The answer determines what the SuperAdmin owns.

## Start

The new platform is available. It has no owner and no companies.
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
I can manage the platform with no company account.
The platform still has no companies.

## Authority and boundaries

Signing in alone gives me no owner authority.
I must prove that I have the setup secret and that I control the configured owner's email address.
Once the platform has an owner, first-time setup cannot establish another owner.

## Product wants and scenarios

- [First-time setup](../../GOAL.md#first-time-setup)
- [Separate sign-in and administration apps](../../GOAL.md#separate-apps)
- [Establish the platform owner](features/00-establish-the-platform-owner.feature)
