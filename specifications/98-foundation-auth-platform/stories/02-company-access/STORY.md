# Give people access to their tenant

## Context

A provider sets up an instance of the sign-in service and becomes its sole SuperAdmin.
The SuperAdmin has authority over the instance and creates tenants.
A tenant has its own users and access rules. Acme is a company that the provider sets up as a tenant in this example.
An invitation offers ordinary membership in one tenant. Account activation makes the invited account active after the recipient completes sign-in setup.
Tenant provisioning creates the tenant before anyone in this story receives an invitation.

## Product goals

- [Manage tenants and roles](../../GOAL.md#tenant-and-role-management)
- [Invite members](../../GOAL.md#company-invitations)
- [Choose a sign-in method](../../GOAL.md#sign-in-methods)
- [Use permitted tenant apps](../../GOAL.md#tenant-member-access)

## Owner's outcome

As a tenant administrator, I want to invite people to my tenant and see who has joined.
As an invited person, I want to accept the invitation and activate my account with a sign-in method I choose.

## Start

The provider has set up the instance and created Acme. Sam has an Acme account.
The SuperAdmin can grant Sam the Acme administrator role.

## Behaviours

| ID | Behaviour | Feature |
| --- | --- | --- |
| B1 | The SuperAdmin grants or removes a role in the selected tenant. | [Grant and remove tenant roles](features/00-company-access.md) |
| B2 | A tenant administrator invites ordinary members and reads their linked methods within that tenant. | [Manage tenant members](features/01-manage-company-members.md) |
| B3 | An invited person proves control of the invited mailbox to accept the invitation. | [Accept a tenant invitation](features/02-accept-a-company-invitation.md) |
| B4 | The recipient completes sign-in setup and the tenant account becomes active. | [Accept a tenant invitation](features/02-accept-a-company-invitation.md) |
| B5 | Ordinary membership grants access only in the tenant that offered it. | [Accept a tenant invitation](features/02-accept-a-company-invitation.md) |

## Examples

### Delegate tenant administration

1. The SuperAdmin grants Sam the Acme administrator role.
2. Sam can invite ordinary Acme members and view their linked sign-in methods.

### Invite and activate a member

1. Sam invites Alex to Acme. The service sends the invitation by email by default.
2. Alex proves control of the invited mailbox and accepts the invitation.
3. Alex completes username and password setup by setting a password for the Acme account.
4. The Acme account becomes active with ordinary membership.
5. Sam sees Alex and the linked sign-in method in the Acme member list.

Alex can instead complete setup with a preferred social account through OpenID Connect, which lets the service verify an external sign-in.
For example, Alex can use a Google account with an email address different from the invitation address.

### Reject a recipient without mailbox proof

1. Alex tries to accept the invitation without proving control of the invited mailbox.
2. The service denies acceptance. The invitation grants no membership.

### Read a member's linked methods

1. Sam reads Alex's linked sign-in method in the Acme member list.
2. Alex is still an ordinary Acme member.

## Entities and aggregates

| Entity | Meaning |
| --- | --- |
| Tenant role | The permissions that a person has within one tenant. |
| Invitation | An offer of ordinary membership for a recipient in one tenant. |
| Tenant account | The local account that uses the tenant's access rules. |
| Membership | The record of access that the tenant grants to a person. |
| Linked sign-in method | The method associated with the tenant account for future sign-in. |

Invitation acceptance coordinates the invitation, membership and local account setup. The tenant exists before this activity starts.

## End

Alex has an active Acme account with ordinary membership and a linked sign-in method.
Sam can see Alex and the linked method in the Acme member list.
Alex can sign in to use an app that Acme permits. [Sign in to a company application](../03-company-application-sign-in/STORY.md)

## Authority and boundaries

- Only the SuperAdmin grants or removes tenant roles.
- Sam can invite ordinary members and view linked sign-in methods within Acme.
- Alex's Acme membership grants no access to another tenant or to the central administration app.

[Company administration decisions](../../discovery/08-company-administration.md) ·
[Sign-in and membership decisions](../../discovery/03-login-and-membership.md#sign-in-and-accept-membership) ·
[Company access research](research/00-company-access.md)
