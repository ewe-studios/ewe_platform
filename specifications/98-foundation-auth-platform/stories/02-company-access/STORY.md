# Give people access to their tenant

## Context

A provider sets up an instance of the sign-in service and becomes its sole SuperAdmin.
The SuperAdmin has authority over the instance and creates tenants.
A tenant has its own users and access rules. Acme is a company that the provider sets up as a tenant in this example.
A tenant has exactly one TenantOwner. The SuperAdmin appoints the TenantOwner.
The TenantOwner can invite a Member or an Admin. An Admin can invite a Member.
An invitation offers a role in one tenant. Member is the default role.
Account activation makes the invited account active after the recipient completes sign-in setup.
Tenant provisioning creates the tenant before anyone in this story receives an invitation.

## Product goals

- [Manage tenants and roles](../../GOAL.md#tenant-and-role-management)
- [Invite members](../../GOAL.md#company-invitations)
- [Choose a sign-in method](../../GOAL.md#sign-in-methods)
- [Use permitted tenant apps](../../GOAL.md#tenant-member-access)

## Owner's outcome

As the SuperAdmin, I want to appoint or transfer the sole TenantOwner of each tenant.
As a TenantOwner, I want to invite Members or Admins to my tenant.
As an Admin, I want to invite Members to my tenant.
As an invited person, I want to accept the invitation and activate my account with the invited role and a sign-in method I choose.

## Start

The provider has set up the instance and created Acme. Sam has an Acme account.
The SuperAdmin can appoint Sam as the Acme TenantOwner.

## Behaviours

| ID | Behaviour | Feature |
| --- | --- | --- |
| B1 | The SuperAdmin appoints or transfers the sole TenantOwner of a tenant. | [Manage tenant roles and ownership](features/00-company-access.md) |
| B2 | The SuperAdmin grants or removes another tenant role directly. | [Manage tenant roles and ownership](features/00-company-access.md) |
| B3 | The TenantOwner invites a Member or an Admin. | [Manage tenant members](features/01-manage-company-members.md) |
| B4 | An Admin invites a Member. | [Manage tenant members](features/01-manage-company-members.md) |
| B5 | A TenantOwner or an Admin reads linked sign-in methods in that tenant. | [Manage tenant members](features/01-manage-company-members.md) |
| B6 | An invited person proves control of the invited mailbox to accept the invitation. | [Accept a tenant invitation](features/02-accept-a-company-invitation.md) |
| B7 | The recipient completes sign-in setup and the account becomes active with the invited role. | [Accept a tenant invitation](features/02-accept-a-company-invitation.md) |
| B8 | Tenant membership grants access only in the tenant that offered it. | [Accept a tenant invitation](features/02-accept-a-company-invitation.md) |
| B9 | A suspended tenant denies all tenant app access and keeps membership records. | [Accept a tenant invitation](features/02-accept-a-company-invitation.md) |
| B10 | A transfer replaces every tenant policy of the former TenantOwner. | [Manage tenant roles and ownership](features/00-company-access.md) |

## Examples

### Appoint the tenant owner

1. The SuperAdmin creates Acme.
2. The SuperAdmin appoints Sam as the sole Acme TenantOwner.
3. Sam can invite Members or Admins to Acme.

### Transfer the tenant owner

1. Sam is the sole Acme TenantOwner and Alex is an Acme Member.
2. The SuperAdmin transfers Acme ownership from Sam to Alex.
3. Alex becomes the sole Acme TenantOwner.
4. Sam becomes an Acme Member. Sam keeps only the Acme membership policy.

### Invite and activate a Member

1. Sam is the Acme TenantOwner. Sam invites Alex to Acme as a Member. The service sends the invitation by email by default.
2. Alex proves control of the invited mailbox and accepts the invitation.
3. Alex completes username and password setup by setting a password for the Acme account.
4. The Acme account becomes active with the Member role.
5. Sam sees Alex and the linked sign-in method in the Acme member list.

Alex can instead complete setup with a preferred social account through OpenID Connect, which lets the service verify an external sign-in.
For example, Alex can use a Google account with an email address different from the invitation address.

### Invite and activate an Admin

1. Sam is the Acme TenantOwner. Sam invites Alex to Acme as an Admin.
2. Alex proves control of the invited mailbox, accepts the invitation, and completes sign-in setup.
3. The Acme account becomes active with the Admin role.
4. Alex can invite Acme Members and read their linked sign-in methods.

An Acme Admin can invite a Member. An Acme Admin cannot invite an Admin.

### Reject a recipient without mailbox proof

1. Alex tries to accept the invitation without proving control of the invited mailbox.
2. The service denies acceptance. The invitation grants no membership.

### Suspend a tenant

1. Alex has an active Acme Member account.
2. The SuperAdmin suspends Acme.
3. The Acme app denies Alex access.
4. Alex's Acme membership stays active. The suspension keeps the membership record.

A suspended tenant denies the TenantOwner and every Admin in the same way.

### Read a member's linked methods

1. Sam reads Alex's linked sign-in method in the Acme member list.
2. Alex is still an Acme Member with the same role.

## Entities and aggregates

| Entity | Meaning |
| --- | --- |
| Tenant role | The permissions that a person has within one tenant. The roles are TenantOwner, Admin, and Member. |
| TenantOwner | The single owner of one tenant. The SuperAdmin appoints or transfers it. |
| Invitation | An offer of a target role for a recipient in one tenant. Member is the default target role. |
| Tenant account | The local account that uses the tenant's access rules. |
| Membership | The record of access that the tenant grants to a person, including the granted role. |
| Linked sign-in method | The method associated with the tenant account for future sign-in. |

Invitation acceptance coordinates the invitation, membership and local account setup. The tenant exists before this activity starts.
Tenant ownership coordinates the sole TenantOwner and the tenant policies.

## End

Alex has an active Acme account with the invited role and a linked sign-in method.
Sam can see Alex and the linked method in the Acme member list.
Alex can sign in to use an app that Acme permits. [Sign in to a company application](../03-company-application-sign-in/STORY.md)

## Authority and boundaries

- Only the SuperAdmin appoints or transfers the sole TenantOwner.
- Only the SuperAdmin grants or removes another tenant role directly.
- A TenantOwner can invite a Member or an Admin and read linked sign-in methods within Acme.
- An Admin can invite a Member and read linked sign-in methods within Acme.
- A transfer replaces every tenant policy of the former TenantOwner. The former owner becomes a Member.
- A suspended tenant denies all tenant app access and keeps membership records.
- Alex's Acme membership grants no access to another tenant or to the central administration app.

[Company administration decisions](../../discovery/08-company-administration.md) ·
[Sign-in and membership decisions](../../discovery/03-login-and-membership.md#sign-in-and-accept-membership) ·
[Ownership and tenancy decisions](../../discovery/02-ownership-and-tenancy.md#establish-company-boundaries) ·
[Company access research](research/00-company-access.md)
