---
status: completed
completed: 2027-01-02
---

# Give people access to their tenant

## Context

A provider sets up an instance of the sign-in service and becomes its sole SuperAdmin.
The SuperAdmin has authority over the instance and creates tenants.
The SuperAdmin can grant the DelegatedAdmin role to an active user account for one tenant, several tenants, or all tenants.
A tenant has its own users and access rules. Acme is a company that the provider sets up as a tenant in this example.
A tenant has exactly one TenantOwner. The SuperAdmin appoints the TenantOwner.
The TenantOwner can invite a Member or an Admin. An Admin can invite a Member.
Inside an assigned active tenant, a DelegatedAdmin views members, invites or removes a Member or an Admin, manages Member and Admin roles, and manages tenant apps.
A DelegatedAdmin never appoints, transfers, invites, removes, suspends, demotes, or self-grants a TenantOwner.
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
As the SuperAdmin, I want to delegate Member, Admin, and tenant app administration across selected tenants or all tenants to a DelegatedAdmin.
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
| B2 | The SuperAdmin grants or removes another tenant role directly across all tenants. | [Manage tenant roles and ownership](features/00-company-access.md) |
| B3 | The TenantOwner invites a Member or an Admin. | [Manage tenant members](features/01-manage-company-members.md) |
| B4 | An Admin invites a Member. | [Manage tenant members](features/01-manage-company-members.md) |
| B5 | A TenantOwner or an Admin reads linked sign-in methods in that tenant. | [Manage tenant members](features/01-manage-company-members.md) |
| B6 | An invited person proves control of the invited mailbox to accept the invitation. | [Accept a tenant invitation](features/02-accept-a-company-invitation.md) |
| B7 | The recipient completes sign-in setup and the account becomes active with the invited role. | [Accept a tenant invitation](features/02-accept-a-company-invitation.md) |
| B8 | Tenant membership grants access only in the tenant that offered it. | [Accept a tenant invitation](features/02-accept-a-company-invitation.md) |
| B9 | A suspended tenant denies all tenant app access and keeps membership records. | [Accept a tenant invitation](features/02-accept-a-company-invitation.md) |
| B10 | A transfer replaces every tenant policy of the former TenantOwner. | [Manage tenant roles and ownership](features/00-company-access.md) |
| B11 | The SuperAdmin grants, updates, lists, or revokes a DelegatedAdmin assignment for selected tenants or all tenants. | [Delegate multi-tenant administration](features/03-delegated-multi-tenant-admin.md) |
| B12 | A DelegatedAdmin manages Member and Admin memberships, roles, and tenant apps inside assigned active tenants, never TenantOwner. | [Delegate multi-tenant administration](features/03-delegated-multi-tenant-admin.md) |

## Examples

Each example starts with the story in the owner's words. Under it are the narratives, then the activities.

### Example: Appoint the tenant owner

The SuperAdmin creates Acme and appoints Sam as the sole Acme TenantOwner. Sam can invite Members or Admins.

#### Narratives

1. The SuperAdmin creates Acme.
2. The SuperAdmin appoints Sam as the sole Acme TenantOwner.
3. Sam can invite Members or Admins to Acme.

#### Activities

- Create the tenant: the SuperAdmin creates Acme.
- Appoint the owner: the SuperAdmin appoints Sam.
- Delegate invitations: Sam can invite Members or Admins.

### Example: Transfer the tenant owner

Sam is the sole Acme TenantOwner and Alex is an Acme Member. The SuperAdmin transfers Acme ownership from Sam to Alex. Alex becomes the sole Acme TenantOwner. Sam becomes an Acme Member and keeps only the membership policy.

#### Narratives

1. Sam is the sole Acme TenantOwner.
2. Alex is an Acme Member.
3. The SuperAdmin transfers Acme ownership from Sam to Alex.
4. Alex becomes the sole Acme TenantOwner.
5. Sam becomes an Acme Member and keeps only the membership policy.

#### Activities

- Transfer ownership: the SuperAdmin transfers, Alex becomes the owner.
- Replace the former owner's policies: Sam becomes a Member with only the membership policy.

### Example: Invite and activate a Member

Sam is the Acme TenantOwner and invites Alex to Acme as a Member. The service sends the invitation by email. Alex proves control of the invited mailbox, accepts, and sets a password. The Acme account becomes a Member. Sam sees Alex and the linked method.

#### Narratives

1. Sam invites Alex to Acme as a Member.
2. The service sends the invitation by email.
3. Alex proves control of the invited mailbox and accepts.
4. Alex sets a password for the Acme account.
5. The Acme account becomes an active Member.
6. Sam sees Alex and the linked method.

#### Activities

- Invite: Sam invites, the service sends the email.
- Accept: Alex proves mailbox control.
- Activate: Alex sets a password, the account becomes a Member.
- Observe: Sam sees the linked method.

Alex can instead complete setup with a preferred social account through OpenID Connect, which lets the service verify an external sign-in.
For example, Alex can use a Google account with an email address different from the invitation address.

### Example: Invite and activate an Admin

Sam, the TenantOwner, invites Alex as an Admin. Alex accepts and completes setup. The account becomes an Admin. Alex can invite Members and read linked methods.

#### Narratives

1. Sam invites Alex as an Admin.
2. Alex proves mailbox control, accepts, and completes setup.
3. The account becomes an Admin.
4. Alex can invite Members and read linked methods.

#### Activities

- Invite an Admin: Sam invites Alex.
- Activate: Alex accepts and completes setup, the account becomes an Admin.
- Use Admin authority: Alex invites Members and reads linked methods.

An Admin can invite a Member. An Admin cannot invite an Admin.

### Example: Reject a recipient without mailbox proof

Alex tries to accept the invitation without proving mailbox control. The service denies acceptance. The invitation grants no membership.

#### Narratives

1. Alex tries to accept without proof.
2. The service denies acceptance.
3. The invitation grants no membership.

#### Activities

- Reject acceptance: the service denies, the invitation stays pending.

### Example: Suspend a tenant

Alex has an active Acme Member account. The SuperAdmin suspends Acme. The Acme app denies Alex access. Alex's membership stays.

#### Narratives

1. Alex has an active Acme Member account.
2. The SuperAdmin suspends Acme.
3. The Acme app denies Alex access.
4. Alex's membership stays active.

#### Activities

- Suspend the tenant: the SuperAdmin suspends Acme.
- Deny access: the app denies Alex, the membership stays.

A suspended tenant denies the TenantOwner and every Admin in the same way.

### Example: Read a member's linked methods

Sam reads Alex's linked sign-in method in the Acme member list. Alex is still an Acme Member with the same role.

#### Narratives

1. Sam reads Alex's linked method.
2. Alex is still a Member with the same role.

#### Activities

- Read the linked method: Sam reads, Alex's role stays.

## Entities and aggregates

| Entity | Meaning |
| --- | --- |
| Tenant role | The permissions that a person has within one tenant. The roles are TenantOwner, Admin, and Member. |
| TenantOwner | The single owner of one tenant. The SuperAdmin appoints or transfers it. |
| DelegatedAdmin | A delegated role granted by the SuperAdmin to manage Member and Admin access and tenant apps inside assigned active tenants, never TenantOwner. |
| DelegatedAdmin scope | The immutable tenant identifier (ID) list or all-tenants selector that bounds a DelegatedAdmin assignment. |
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
- The SuperAdmin grants or removes another tenant role directly across all tenants.
- Only the SuperAdmin grants, updates, lists, or revokes a DelegatedAdmin assignment.
- A DelegatedAdmin grants, changes, or removes Member and Admin roles and manages tenant apps inside assigned active tenants only, never TenantOwner.
- A DelegatedAdmin never edits local tenant access rules, never accesses the instance administration app, and never removes or demotes a TenantOwner, a SuperAdmin, or a peer DelegatedAdmin.
- Only the SuperAdmin and the TenantOwner edit local tenant access rules.
- A TenantOwner can invite a Member or an Admin and read linked sign-in methods within Acme.
- An Admin can invite a Member and read linked sign-in methods within Acme.
- A transfer replaces every tenant policy of the former TenantOwner. The former owner becomes a Member.
- Only the SuperAdmin suspends or reactivates a tenant. A suspended tenant denies all tenant app access and all DelegatedAdmin actions while keeping membership records.
- Alex's Acme membership grants no access to another tenant or to the central administration app.

[Company administration decisions](../../discovery/08-company-administration.md) ·
[Sign-in and membership decisions](../../discovery/03-login-and-membership.md#sign-in-and-accept-membership) ·
[Ownership and tenancy decisions](../../discovery/02-ownership-and-tenancy.md#establish-company-boundaries) ·
[Company access research](research/00-company-access.md)
