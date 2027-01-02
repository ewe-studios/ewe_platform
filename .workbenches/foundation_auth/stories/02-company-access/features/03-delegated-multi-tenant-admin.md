# Feature: Delegate multi-tenant administration

## Context

The SuperAdmin manages the whole sign-in instance.
The SuperAdmin can grant the DelegatedAdmin role to an active user account to help manage selected tenants.
A DelegatedAdmin assignment covers one tenant, several tenants, or all tenants.
The service binds an explicit scope to immutable tenant identifiers (IDs).
Renaming a tenant does not change or break an existing scope.
The SuperAdmin can update, list, or revoke a DelegatedAdmin assignment at any time.
Revocation and scope narrowing take effect immediately on active sessions.
Earlier pending invitations sent by the DelegatedAdmin stay valid until cancelled or expired.

DelegatedAdmin authority stays separate from local tenant memberships.
Revoking DelegatedAdmin keeps every existing local tenant membership intact.
Unassigned-tenant denial applies only to DelegatedAdmin actions, not to a user's own local membership.

Inside an assigned active tenant, a DelegatedAdmin views members, invites or removes a Member or an Admin, manages Member and Admin roles, and reads, creates, updates, or deletes tenant apps.
A DelegatedAdmin cannot access the instance administration app.
A DelegatedAdmin cannot appoint, transfer, invite, remove, suspend, demote, or self-grant a TenantOwner.
A DelegatedAdmin cannot remove or demote a SuperAdmin or a peer DelegatedAdmin inside an assigned tenant.
Each tenant's local access rules govern what a DelegatedAdmin can do inside that tenant.
Only the SuperAdmin and the TenantOwner edit local tenant access rules.
Only the SuperAdmin suspends or reactivates a tenant, and a suspended tenant denies every DelegatedAdmin action.
Platform setup, signing keys, the secrets vault, global identity providers, tenant creation, tenant deletion, TenantOwner transfers, and DelegatedAdmin lifecycle actions stay restricted to the SuperAdmin.

## Scenarios

```gherkin
Feature: Delegate multi-tenant administration

  Rule: Only the SuperAdmin grants, updates, lists, or revokes a DelegatedAdmin assignment

    Scenario: The SuperAdmin grants a DelegatedAdmin scope for one tenant
      Given Sam holds an active user account and Acme exists
      When the SuperAdmin grants Sam the DelegatedAdmin role for Acme
      Then Sam holds DelegatedAdmin scope for Acme
      And Sam holds no DelegatedAdmin scope for Beta

    Scenario: The SuperAdmin grants a DelegatedAdmin scope for several tenants
      Given Sam holds an active user account and Acme, Beta, and Gamma exist
      When the SuperAdmin grants Sam the DelegatedAdmin role for Acme and Beta
      Then Sam holds DelegatedAdmin scope for Acme and Beta
      And Sam holds no DelegatedAdmin scope for Gamma

    Scenario: The SuperAdmin grants a DelegatedAdmin scope for all tenants
      Given Sam holds an active user account and Acme and Beta exist
      When the SuperAdmin grants Sam the DelegatedAdmin role for all tenants
      Then Sam holds DelegatedAdmin scope for Acme and Beta
      And Sam holds DelegatedAdmin scope for all tenants

    Scenario: A DelegatedAdmin with all tenants scope manages a member in a newly created tenant
      Given the SuperAdmin grants Sam the DelegatedAdmin role for all tenants
      And the SuperAdmin then creates Delta
      When Sam invites Alex as a Delta Member
      Then Delta sends Alex a Member invitation

    Scenario: The SuperAdmin expands a DelegatedAdmin scope
      Given Sam holds DelegatedAdmin scope for Acme
      When the SuperAdmin updates Sam's DelegatedAdmin scope to Acme and Beta
      Then Sam holds DelegatedAdmin scope for Acme and Beta

    Scenario: The SuperAdmin narrows an explicit DelegatedAdmin scope with immediate denial
      Given Sam holds DelegatedAdmin scope for Acme and Beta with an active session
      When the SuperAdmin updates Sam's DelegatedAdmin scope to Acme
      Then Sam holds DelegatedAdmin scope for Acme only
      And Beta immediately denies Sam's DelegatedAdmin actions in the active session

    Scenario: The SuperAdmin narrows an all tenants scope to one explicit tenant
      Given Sam holds DelegatedAdmin scope for all tenants with an active session
      When the SuperAdmin updates Sam's DelegatedAdmin scope to Acme
      Then Sam holds DelegatedAdmin scope for Acme only
      And Beta immediately denies Sam's DelegatedAdmin actions in the active session

    Scenario: The SuperAdmin revokes a single-tenant DelegatedAdmin assignment
      Given Sam holds DelegatedAdmin scope for Acme with an active session
      When the SuperAdmin revokes Sam's DelegatedAdmin role
      Then Sam holds no DelegatedAdmin scope for Acme
      And Acme immediately denies Sam's DelegatedAdmin actions in the active session

    Scenario: The SuperAdmin revokes a multi-tenant DelegatedAdmin assignment
      Given Sam holds DelegatedAdmin scope for Acme and Beta with an active session
      When the SuperAdmin revokes Sam's DelegatedAdmin role
      Then Sam holds no DelegatedAdmin scope for Acme and Beta
      And Acme and Beta immediately deny Sam's DelegatedAdmin actions in the active session

    Scenario: The SuperAdmin revokes an all tenants DelegatedAdmin assignment
      Given Sam holds DelegatedAdmin scope for all tenants with an active session
      When the SuperAdmin revokes Sam's DelegatedAdmin role
      Then Sam holds no DelegatedAdmin scope
      And Acme and Beta immediately deny Sam's DelegatedAdmin actions in the active session

    Scenario: Earlier pending invitations stay valid after revocation
      Given Sam holds DelegatedAdmin scope for Acme
      And Sam invites Alex as an Acme Member leaving a pending invitation
      When the SuperAdmin revokes Sam's DelegatedAdmin role
      Then Alex's pending Acme invitation stays valid until cancelled or expired

    Scenario: The SuperAdmin lists all DelegatedAdmin assignments
      Given Sam holds DelegatedAdmin scope for Acme
      And Alex holds DelegatedAdmin scope for all tenants
      When the SuperAdmin lists all DelegatedAdmin assignments
      Then the service shows Sam with Acme scope and Alex with all tenants scope

  Rule: DelegatedAdmin lifecycle requires active accounts, valid immutable scopes, and explicit transitions

    Scenario: The service rejects a DelegatedAdmin grant to an inactive account
      Given Sam holds a suspended user account and Acme exists
      When the SuperAdmin tries to grant Sam the DelegatedAdmin role for Acme
      Then the service rejects the DelegatedAdmin grant
      And Sam holds no DelegatedAdmin scope

    Scenario: The service rejects a DelegatedAdmin grant to a missing account
      Given no user account exists for Sam and Acme exists
      When the SuperAdmin tries to grant Sam the DelegatedAdmin role for Acme
      Then the service rejects the DelegatedAdmin grant
      And no DelegatedAdmin assignment exists for Sam

    Scenario: The service denies actions from a suspended DelegatedAdmin account
      Given Sam holds DelegatedAdmin scope for Acme
      And the SuperAdmin suspends Sam's user account
      When Sam tries to invite Alex as an Acme Member
      Then Acme denies Sam's request
      And Acme sends no invitation

    Scenario: The service rejects a DelegatedAdmin grant with an empty tenant list
      Given Sam holds an active user account
      When the SuperAdmin tries to grant Sam the DelegatedAdmin role with an empty tenant list
      Then the service rejects the DelegatedAdmin grant
      And Sam holds no DelegatedAdmin scope

    Scenario: The service rejects a DelegatedAdmin grant with duplicate tenants
      Given Sam holds an active user account and Acme exists
      When the SuperAdmin tries to grant Sam the DelegatedAdmin role for Acme and Acme
      Then the service rejects the DelegatedAdmin grant
      And Sam holds no DelegatedAdmin scope

    Scenario: The service rejects a DelegatedAdmin grant with an unknown tenant
      Given Sam holds an active user account and Acme exists
      When the SuperAdmin tries to grant Sam the DelegatedAdmin role for Acme and an unknown tenant
      Then the service rejects the DelegatedAdmin grant atomically
      And Sam holds no DelegatedAdmin scope for Acme

    Scenario: The service rejects a DelegatedAdmin grant with a deleted tenant
      Given Sam holds an active user account and Acme exists
      And the SuperAdmin has deleted Beta
      When the SuperAdmin tries to grant Sam the DelegatedAdmin role for Acme and Beta
      Then the service rejects the DelegatedAdmin grant atomically
      And Sam holds no DelegatedAdmin scope for Acme

    Scenario: A tenant rename preserves an existing DelegatedAdmin scope
      Given Sam holds DelegatedAdmin scope for Acme bound to Acme's immutable tenant ID
      When the SuperAdmin renames Acme to Acme Corp
      Then Sam still holds DelegatedAdmin scope for Acme Corp

    Scenario: Deleting the last explicit tenant automatically revokes the DelegatedAdmin assignment
      Given Sam holds DelegatedAdmin scope for Acme only
      When the SuperAdmin deletes Acme
      Then the service automatically revokes Sam's DelegatedAdmin assignment
      And Sam holds no DelegatedAdmin scope

    Scenario: The service rejects a duplicate DelegatedAdmin grant
      Given Sam holds DelegatedAdmin scope for Acme
      When the SuperAdmin tries to grant Sam the DelegatedAdmin role for Beta
      Then the service rejects the duplicate DelegatedAdmin grant
      And Sam still holds DelegatedAdmin scope for Acme only

    Scenario: The service rejects a scope update without an existing DelegatedAdmin assignment
      Given Sam holds an active user account with no DelegatedAdmin scope
      When the SuperAdmin tries to update Sam's DelegatedAdmin scope to Acme
      Then the service rejects the scope update
      And Sam still holds no DelegatedAdmin scope

    Scenario: The service rejects revoking a user without a DelegatedAdmin assignment
      Given Sam holds an active user account with no DelegatedAdmin scope
      When the SuperAdmin tries to revoke Sam's DelegatedAdmin role
      Then the service rejects the revocation
      And Sam still holds no DelegatedAdmin scope

    Scenario: The service rejects SuperAdmin self-assignment as DelegatedAdmin
      Given the SuperAdmin holds the sole SuperAdmin role and Acme exists
      When the SuperAdmin tries to grant the DelegatedAdmin role to the SuperAdmin for Acme
      Then the service rejects the self-assignment
      And the SuperAdmin holds no DelegatedAdmin assignment

  Rule: Non-SuperAdmin users cannot grant, update, list, or revoke DelegatedAdmin

    Scenario: The service denies a TenantOwner granting DelegatedAdmin
      Given Sam is the sole Acme TenantOwner and Alex is an Acme Member
      When Sam tries to grant Alex the DelegatedAdmin role for Acme
      Then the service denies the DelegatedAdmin grant
      And Alex holds no DelegatedAdmin scope

    Scenario: The service denies a TenantOwner updating DelegatedAdmin scope
      Given Sam is the sole Acme TenantOwner and Alex holds DelegatedAdmin scope for Acme
      When Sam tries to update Alex's DelegatedAdmin scope to Acme and Beta
      Then the service denies the scope update
      And Alex still holds DelegatedAdmin scope for Acme only

    Scenario: The service denies a TenantOwner revoking DelegatedAdmin
      Given Sam is the sole Acme TenantOwner and Alex holds DelegatedAdmin scope for Acme
      When Sam tries to revoke Alex's DelegatedAdmin role
      Then the service denies the DelegatedAdmin revocation
      And Alex still holds DelegatedAdmin scope for Acme

    Scenario: The service denies an Admin granting DelegatedAdmin
      Given Sam is an Acme Admin and Alex is an Acme Member
      When Sam tries to grant Alex the DelegatedAdmin role for Acme
      Then the service denies the DelegatedAdmin grant
      And Alex holds no DelegatedAdmin scope

    Scenario: The service denies a Member granting DelegatedAdmin
      Given Sam is an Acme Member and Alex is an Acme Member
      When Sam tries to grant Alex the DelegatedAdmin role for Acme
      Then the service denies the DelegatedAdmin grant
      And Alex holds no DelegatedAdmin scope

    Scenario: The service denies a DelegatedAdmin granting DelegatedAdmin
      Given Sam holds DelegatedAdmin scope for Acme and Alex is an Acme Member
      When Sam tries to grant Alex the DelegatedAdmin role for Acme
      Then the service denies the DelegatedAdmin grant
      And Alex holds no DelegatedAdmin scope

    Scenario: The service denies a DelegatedAdmin revoking another DelegatedAdmin
      Given Sam and Alex hold DelegatedAdmin scope for Acme
      When Sam tries to revoke Alex's DelegatedAdmin role
      Then the service denies the DelegatedAdmin revocation
      And Alex still holds DelegatedAdmin scope for Acme

    Scenario: The service denies a DelegatedAdmin self-escalating tenant scope
      Given Sam holds DelegatedAdmin scope for Acme
      When Sam tries to update Sam's DelegatedAdmin scope to Acme and Beta
      Then the service denies the scope update
      And Sam still holds DelegatedAdmin scope for Acme only

    Scenario: The service denies a DelegatedAdmin claiming SuperAdmin
      Given Sam holds DelegatedAdmin scope for all tenants
      When Sam tries to claim the SuperAdmin role
      Then the service denies the role escalation
      And Sam still holds no SuperAdmin authority

    Scenario: The service denies a TenantOwner listing DelegatedAdmin assignments
      Given Sam is the sole Acme TenantOwner
      And Alex holds DelegatedAdmin scope for Acme
      When Sam tries to list all DelegatedAdmin assignments
      Then the service denies the listing request

    Scenario: The service denies a DelegatedAdmin listing DelegatedAdmin assignments
      Given Sam holds DelegatedAdmin scope for Acme
      And Alex holds DelegatedAdmin scope for Beta
      When Sam tries to list all DelegatedAdmin assignments
      Then the service denies the listing request

  Rule: A DelegatedAdmin manages members, roles, and apps inside assigned active tenants

    Scenario: A DelegatedAdmin views members in an assigned tenant
      Given Sam holds DelegatedAdmin scope for Acme and Alex is an Acme Member
      When Sam requests the Acme member list
      Then Acme shows Alex in the member list

    Scenario: A DelegatedAdmin invites an Admin in an assigned tenant
      Given Sam holds DelegatedAdmin scope for Acme
      When Sam invites Alex as an Acme Admin
      Then Acme sends Alex an Admin invitation

    Scenario: A DelegatedAdmin removes an Admin in an assigned tenant
      Given Sam holds DelegatedAdmin scope for Acme and Lee is an Acme Admin
      When Sam removes Lee from Acme
      Then Acme removes Lee from Acme

    Scenario: A DelegatedAdmin changes a Member role to Admin in an assigned tenant
      Given Sam holds DelegatedAdmin scope for Acme and Alex is an Acme Member
      When Sam grants Alex the Acme Admin role
      Then Acme records Alex as an Acme Admin

    Scenario: A DelegatedAdmin reads, creates, updates, and deletes a tenant app
      Given Sam holds DelegatedAdmin scope for Acme
      When Sam creates, reads, updates, and deletes an Acme tenant app
      Then Acme completes the tenant app lifecycle actions

    Scenario: Local tenant access rules govern DelegatedAdmin actions
      Given Sam holds DelegatedAdmin scope for all tenants
      And Acme's local access rules block app updates
      When Sam tries to update an Acme app
      Then Acme denies the app update under its local rule
      And the Acme app stays unchanged

    Scenario: A DelegatedAdmin cannot edit local tenant access rules
      Given Sam holds DelegatedAdmin scope for all tenants
      And Acme's local access rules block app updates
      When Sam tries to edit Acme's local access rules
      Then Acme denies the access rule change
      And Acme's local access rules stay unchanged

    Scenario: A DelegatedAdmin cannot act inside a suspended tenant
      Given Sam holds DelegatedAdmin scope for all tenants
      And the SuperAdmin has suspended Acme
      When Sam tries to invite Alex as an Acme Member
      Then Acme denies the invitation request
      And Acme sends no invitation

  Rule: DelegatedAdmin authority stays separate from local memberships and unassigned tenants

    Scenario: Revoking DelegatedAdmin preserves existing local tenant memberships
      Given Sam is an Acme Member and holds DelegatedAdmin scope for Acme
      When the SuperAdmin revokes Sam's DelegatedAdmin role
      Then Sam stays an active Acme Member
      And Acme denies Sam's DelegatedAdmin actions

    Scenario: A DelegatedAdmin keeps local membership access in an unassigned tenant
      Given Sam holds DelegatedAdmin scope for Acme only
      And Sam is an active Beta Member
      When Sam tries to invite Alex as a Beta Member
      Then Beta denies Sam's DelegatedAdmin action
      And Sam keeps active Beta Member access

    Scenario: A DelegatedAdmin cannot view members in an unassigned tenant
      Given Sam holds DelegatedAdmin scope for Acme and Beta
      And Alex is a Gamma Member
      When Sam tries to view Gamma members
      Then Gamma denies Sam's request

    Scenario: A DelegatedAdmin cannot invite a member in an unassigned tenant
      Given Sam holds DelegatedAdmin scope for Acme and Beta
      When Sam tries to invite Alex as a Gamma Member
      Then Gamma denies Sam's request
      And Gamma sends no invitation

    Scenario: A DelegatedAdmin cannot change a role in an unassigned tenant
      Given Sam holds DelegatedAdmin scope for Acme
      And Alex is a Gamma Member
      When Sam tries to grant Alex the Gamma Admin role
      Then Gamma denies Sam's request
      And Alex remains a Gamma Member

    Scenario: A DelegatedAdmin cannot update a tenant app in an unassigned tenant
      Given Sam holds DelegatedAdmin scope for Acme
      And Gamma has an active tenant app
      When Sam tries to update the Gamma tenant app
      Then Gamma denies Sam's request
      And the Gamma tenant app stays unchanged

  Rule: A DelegatedAdmin cannot harm a TenantOwner, a SuperAdmin, or a peer DelegatedAdmin

    Scenario: A DelegatedAdmin cannot appoint a TenantOwner
      Given Sam holds DelegatedAdmin scope for Acme
      And Acme has no TenantOwner and Alex is an Acme Member
      When Sam tries to appoint Alex as the Acme TenantOwner
      Then Acme denies the TenantOwner appointment
      And Acme still has no TenantOwner

    Scenario: A DelegatedAdmin cannot transfer a TenantOwner
      Given Sam holds DelegatedAdmin scope for Acme
      And Lee is the sole Acme TenantOwner and Alex is an Acme Member
      When Sam tries to transfer the Acme TenantOwner role from Lee to Alex
      Then Acme denies the TenantOwner transfer
      And Lee remains the sole Acme TenantOwner

    Scenario: A DelegatedAdmin cannot invite a TenantOwner
      Given Sam holds DelegatedAdmin scope for Acme
      When Sam tries to invite Alex as an Acme TenantOwner
      Then Acme denies the invitation request
      And Acme sends no invitation

    Scenario: A DelegatedAdmin cannot remove a TenantOwner
      Given Sam holds DelegatedAdmin scope for Acme
      And Lee is the sole Acme TenantOwner
      When Sam tries to remove Lee from Acme
      Then Acme denies the removal request
      And Lee remains the sole Acme TenantOwner

    Scenario: A DelegatedAdmin cannot suspend a TenantOwner
      Given Sam holds DelegatedAdmin scope for Acme
      And Lee is the sole Acme TenantOwner
      When Sam tries to suspend Lee in Acme
      Then Acme denies the suspension request
      And Lee remains an active Acme TenantOwner

    Scenario: A DelegatedAdmin cannot demote a TenantOwner
      Given Sam holds DelegatedAdmin scope for Acme
      And Lee is the sole Acme TenantOwner
      When Sam tries to demote Lee to Acme Member
      Then Acme denies the role change
      And Lee remains the sole Acme TenantOwner

    Scenario: A DelegatedAdmin cannot self-grant the TenantOwner role
      Given Sam holds DelegatedAdmin scope for Acme
      And Lee is the sole Acme TenantOwner
      When Sam tries to grant Sam the Acme TenantOwner role
      Then Acme denies the role change
      And Lee remains the sole Acme TenantOwner

    Scenario: A DelegatedAdmin cannot remove a SuperAdmin from an assigned tenant
      Given Sam holds DelegatedAdmin scope for Acme
      And the SuperAdmin holds an active Acme membership
      When Sam tries to remove the SuperAdmin from Acme
      Then Acme denies the removal request
      And the SuperAdmin keeps the Acme membership

    Scenario: A DelegatedAdmin cannot demote a SuperAdmin inside an assigned tenant
      Given Sam holds DelegatedAdmin scope for Acme
      And the SuperAdmin holds an Acme Admin role
      When Sam tries to demote the SuperAdmin to Acme Member
      Then Acme denies the role change
      And the SuperAdmin keeps the Acme Admin role

    Scenario: A DelegatedAdmin cannot remove a peer DelegatedAdmin from an assigned tenant
      Given Sam and Alex hold DelegatedAdmin scope for Acme
      And Alex is an Acme Admin
      When Sam tries to remove Alex from Acme
      Then Acme denies the removal request
      And Alex remains an Acme Admin

    Scenario: A DelegatedAdmin cannot demote a peer DelegatedAdmin inside an assigned tenant
      Given Sam and Alex hold DelegatedAdmin scope for Acme
      And Alex is an Acme Admin
      When Sam tries to demote Alex to Acme Member
      Then Acme denies the role change
      And Alex remains an Acme Admin

  Rule: A DelegatedAdmin cannot perform SuperAdmin-only platform or tenant lifecycle actions

    Scenario: A DelegatedAdmin cannot access the instance administration app
      Given Sam holds DelegatedAdmin scope for all tenants
      When Sam tries to access the instance administration app
      Then the service denies access to the instance administration app

    Scenario: A DelegatedAdmin cannot change platform setup
      Given Sam holds DelegatedAdmin scope for all tenants
      When Sam tries to change platform setup
      Then the service denies the platform setup change
      And platform setup stays unchanged

    Scenario: A DelegatedAdmin cannot manage signing keys
      Given Sam holds DelegatedAdmin scope for all tenants
      When Sam tries to rotate signing keys
      Then the service denies the signing key change
      And signing keys stay unchanged

    Scenario: A DelegatedAdmin cannot access the secrets vault
      Given Sam holds DelegatedAdmin scope for all tenants
      When Sam tries to read a secret from the secrets vault
      Then the service denies secrets vault access

    Scenario: A DelegatedAdmin cannot manage global identity providers
      Given Sam holds DelegatedAdmin scope for all tenants
      When Sam tries to update a global identity provider
      Then the service denies the global provider change
      And global identity providers stay unchanged

    Scenario: A DelegatedAdmin cannot create a tenant
      Given Sam holds DelegatedAdmin scope for all tenants
      When Sam tries to create a new tenant
      Then the service denies tenant creation
      And no new tenant exists

    Scenario: A DelegatedAdmin cannot delete a tenant
      Given Sam holds DelegatedAdmin scope for all tenants
      When Sam tries to delete Acme
      Then the service denies tenant deletion
      And Acme stays active

    Scenario: A DelegatedAdmin cannot suspend a tenant
      Given Sam holds DelegatedAdmin scope for all tenants
      When Sam tries to suspend Acme
      Then the service denies tenant suspension
      And Acme stays active

    Scenario: A DelegatedAdmin cannot reactivate a suspended tenant
      Given Sam holds DelegatedAdmin scope for all tenants
      And the SuperAdmin has suspended Acme
      When Sam tries to reactivate Acme
      Then the service denies tenant reactivation
      And Acme stays suspended
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| `grant_delegated_admin` | Behaviour | The SuperAdmin assigns an active user account to one tenant, several tenants, or all tenants | The account receives DelegatedAdmin authority within that immutable scope. Duplicate, empty, unknown, deleted, inactive, or SuperAdmin self-grants fail atomically. |
| `update_delegated_admin_scope` | Behaviour | The SuperAdmin changes the tenant scope of an existing DelegatedAdmin | The service replaces the previous scope atomically and denies removed tenants immediately on active sessions. |
| `revoke_delegated_admin` | Behaviour | The SuperAdmin revokes an existing DelegatedAdmin assignment | The account loses all DelegatedAdmin authority immediately across every tenant while keeping local tenant memberships and earlier pending invitations. |
| `list_delegated_admins` | Query | The SuperAdmin requests the list of DelegatedAdmin assignments | The service returns every DelegatedAdmin account and its current tenant scope. Non-SuperAdmin callers are denied. |
| `view_tenant_members` | Query | A DelegatedAdmin requests the member list of an active assigned tenant | The tenant returns its members when local access rules permit. |
| `invite_tenant_member` | Behaviour | A DelegatedAdmin invites a Member or an Admin to an active assigned tenant | The tenant sends an invitation for Member or Admin when local access rules permit. TenantOwner invitations fail. |
| `remove_tenant_member` | Behaviour | A DelegatedAdmin removes a Member or an Admin from an active assigned tenant | The tenant removes that membership when local access rules permit. Removing a TenantOwner, SuperAdmin, or peer DelegatedAdmin fails. |
| `manage_tenant_member_role` | Behaviour | A DelegatedAdmin grants or changes a Member or Admin role inside an active assigned tenant | The tenant updates the Member or Admin role when local access rules permit. Changing a TenantOwner, SuperAdmin, or peer DelegatedAdmin fails. |
| `manage_tenant_app` | Behaviour | A DelegatedAdmin reads, creates, updates, or deletes a tenant app inside an active assigned tenant | The tenant completes the app action when local access rules permit. The instance administration app is always excluded. |

## Scope

**Inside.** DelegatedAdmin scope assignment, scope updates, scope listing, scope revocation, immutable tenant ID scope binding, automatic revocation when the last explicit tenant is deleted, separation from local memberships, and tenant-scoped authorization boundaries for members, Member and Admin roles, and tenant apps.

**Outside.** Platform setup, signing keys, the secrets vault, global identity providers, the instance administration app, tenant creation, tenant deletion, tenant suspension and reactivation, local tenant access rule edits, and TenantOwner appointment, transfer, invitation, removal, suspension, demotion, or self-grant.

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Bound | Only the SuperAdmin grants, updates, lists, or revokes a DelegatedAdmin assignment. |
| L2 | Bound | A DelegatedAdmin assignment requires an active non-SuperAdmin account and covers one tenant, several tenants, or all tenants. |
| L3 | Bound | Explicit scopes bind to immutable tenant IDs and reject empty, duplicate, unknown, or deleted tenant lists atomically. |
| L4 | Lifecycle | Explicit state transitions require grant for new assignments, update for existing assignments, and revoke for existing assignments; deleting the last explicit tenant revokes the assignment automatically. |
| L5 | Bound | A DelegatedAdmin acts only inside active assigned tenants and never accesses unassigned tenants, suspended tenants, or the instance administration app. |
| L6 | Separation | DelegatedAdmin authority stays separate from local tenant memberships; revocation and scope narrowing take effect immediately on active sessions while preserving local memberships and earlier pending invitations. |
| L7 | Linkage | Each tenant's local access rules govern DelegatedAdmin actions inside that tenant, and only the SuperAdmin and the TenantOwner edit those rules. |
| L8 | Bound | A DelegatedAdmin never removes, suspends, demotes, invites, appoints, transfers, or self-grants a TenantOwner, and never removes or demotes a SuperAdmin or a peer DelegatedAdmin. |
| L9 | Bound | A DelegatedAdmin never self-escalates or performs SuperAdmin-only platform or tenant lifecycle actions. |

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | A non-SuperAdmin user never grants, updates, lists, or revokes a DelegatedAdmin assignment. |
| I2 | Denied or rejected scope changes and denied tenant actions leave all role assignments, local access rules, memberships, and tenant state unchanged. |
| I3 | Revoking a DelegatedAdmin assignment or narrowing its scope removes DelegatedAdmin access immediately across every removed tenant on active sessions, while preserving local memberships and earlier pending invitations. |
| I4 | All tenants scope covers tenants created after the grant and never grants SuperAdmin authority over platform setup, keys, secrets, global providers, the instance administration app, tenant lifecycle, local access rules, or TenantOwner actions. |
| I5 | A suspended or inactive DelegatedAdmin account and a suspended tenant never permit DelegatedAdmin actions. |

## Adversarial review summary

The owner approved all 20 findings from the adversarial review: 5 Critical, 7 High, 5 Medium, and 3 Low.

| ID | Severity | Finding | Owner-approved resolution |
| --- | --- | --- | --- |
| C1 | Critical | `TenantOwner` protection gaps | Denied removing, suspending, demoting, inviting, appointing, transferring, and self-granting `TenantOwner`. |
| C2 | Critical | Local tenant access rule edits | Restricted local tenant access rule edits to `SuperAdmin` and `TenantOwner`, and denied `DelegatedAdmin` edits. |
| C3 | Critical | `STORY.md` authority drift | Aligned `stories/02-company-access/STORY.md` Context, Behaviours, Entities, and Authority and boundaries with `DelegatedAdmin`. |
| C4 | Critical | Suspended tenant lifecycle and access | Made tenant suspension and reactivation `SuperAdmin`-only, and denied `DelegatedAdmin` actions inside suspended tenants. |
| C5 | Critical | Inactive or missing account grants and actions | Required an active user account for every grant and action; rejected inactive or missing grants and denied suspended `DelegatedAdmin` actions. |
| H1 | High | Immediate revocation, narrowing, and pending invitations | Added explicit and all-tenants narrowing scenarios with immediate active-session denial and preserved earlier pending invitations until cancelled or expired. |
| H2 | High | Separation from local tenant memberships | Kept local memberships intact on revocation and limited unassigned-tenant denial to `DelegatedAdmin` actions only. |
| H3 | High | Immutable scope binding and atomic list validation | Bound explicit scopes to immutable tenant IDs and rejected empty, duplicate, and unknown tenant lists atomically. |
| H4 | High | Deleted tenant handling | Rejected deleted tenants in grants and updates, and auto-revoked the assignment when the last explicit tenant is deleted. |
| H5 | High | Explicit state transitions | Rejected duplicate grants, updates without an assignment, revokes without an assignment, and `SuperAdmin` self-assignment. |
| H6 | High | Peer `DelegatedAdmin` and `SuperAdmin` protection | Denied removing or demoting a `SuperAdmin` or a peer `DelegatedAdmin` inside an assigned tenant. |
| H7 | High | Dynamic all-tenants coverage | Added an executable scenario where the `SuperAdmin` grants all tenants, creates `Delta`, and the `DelegatedAdmin` invites a member in `Delta`. |
| M1 | Medium | Non-`SuperAdmin` denial matrix gaps | Added `TenantOwner` update and revoke denials plus `Admin` and `Member` grant denials. |
| M2 | Medium | Tenant app scope and administration app boundary | Defined read, create, update, and delete tenant app actions and excluded the instance administration app. |
| M3 | Medium | Missing assignment inspection verb | Added `list_delegated_admins` as a `SuperAdmin`-only query and denied non-`SuperAdmin` callers. |
| M4 | Medium | Catch-all verb ambiguity | Split `manage_assigned_tenant` into explicit member, role, and app verbs. |
| M5 | Medium | Compound `or` steps and missing unchanged-state assertions | Split compound steps into atomic scenarios and added state-unchanged assertions on denials. |
| L1 | Low | Identifier prose and revocation scope coverage | Replaced snake-case scope text with `all tenants` in prose and Gherkin, and tested single-tenant, multi-tenant, and all-tenants revocations. |
| L2 | Low | Crate placeholder in verification commands | Replaced the crate placeholder with `foundation_auth`. |
| L3 | Low | Missing story feature link | Linked `features/03-delegated-multi-tenant-admin.md` from `stories/02-company-access/STORY.md`. |

## Verification

**Deterministic checks.**

We run these commands locally before we push:

```bash
cargo check -p foundation_auth --profile uat
cargo clippy -p foundation_auth --profile uat --no-deps -- -D warnings
cargo test -p foundation_auth --profile uat
cargo hack check -p foundation_auth --profile uat --feature-powerset
cargo hack test -p foundation_auth --profile uat --feature-powerset
```

`cargo hack` runs every feature combination. A combination can expose a bug that one build hides.

We run the crate's Continuous Integration (CI) command:

```bash
make ci-package PACKAGE=foundation_auth
```

CI runs `cargo hack` through `foundation_ci`. CI must not catch a bug we can catch locally.

We run the executable specification tests with each driver.
We assessed Lean and Bend. We do not add a formal proof. The laws are scope and authority rules. The executable specification checks every decision across assigned, unassigned, and global tenants.

**Agentic checks.** An agent runs the scenarios against the administration page. It checks scope grants, scope narrowing, revocations, member management, app updates, unassigned tenant denials, and SuperAdmin-only denials.

## Code layout

| Item | Where |
| --- | --- |
| DelegatedAdmin scope types, errors, service trait | `src/` |
| Spec, scenarios, test accounts | `tests/` |
| DelegatedAdmin protocol and driver | `tests/protocol_drivers/` |

`src/` holds production code. `tests/` holds the executable specification.
The protocol driver lives in `tests/protocol_drivers/`.
The protocol driver creates the SuperAdmin, the tenants, and the accounts through aliases unique in the run.
Run the scenarios against the real system.

## Implementation

The technical plan for this feature defines the production module map, executable specification table, and verification commands.
The implementation meets three expectations:

1. Map every Gherkin scenario to an executable test.
2. Pass every scenario against the real production service.
3. Verify every verb and authorization boundary.
