# Create a company

As the platform owner, I want to create a company with its own people, information, and access rules.
I want my own account in that company so I can act there.

## Start

I am the sole platform owner and I sign in to the platform administration app.
The company I want to create does not exist.

## What happens

1. I request a new company in the platform administration app.
2. The platform prepares the company's separate space for its people and information.
3. The platform creates my company account and links it to my platform account.
4. The platform makes the company available when its space and my company account are ready.
5. I select the company and enter it through my own company account.

## Requests and results

| Actor | Request | What the request needs | Result and meaning |
| --- | --- | --- | --- |
| Platform owner | Create Acme | The owner has platform access and asks for a new company. | Acme becomes available with its own members, rules, and an Acme account for the owner. |
| Platform owner | Enter Acme | Acme is available and the owner's Acme account exists. | The owner enters as the Acme account holder. Acme's rules govern actions there. |

## End

The company is available with its own boundary and my linked company account.
When I act inside the company, its access rules apply to my company account.

## Authority and boundaries

Only the platform owner can create a company.
The new company and the owner's company account must both be ready before the company becomes available.
A company administrator's authority applies within that company. It gives no authority to create companies on the platform.

## Product wants and scenarios

- [Create and manage tenants](../../GOAL.md#tenant-and-role-management)
- [Act through an account in a company](../../GOAL.md#tenant-administrator-access)
- [Establish the platform owner](../00-platform-ownership/STORY.md)
- [Create a company and enter it as its owner](features/00-create-and-enter-a-company.feature)
