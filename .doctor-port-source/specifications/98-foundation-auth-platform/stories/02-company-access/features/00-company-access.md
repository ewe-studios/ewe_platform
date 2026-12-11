# Feature: Manage tenant roles and ownership

## Context

The provider creates tenants after setting up the sign-in instance.
Each tenant has exactly one TenantOwner. The SuperAdmin appoints the first TenantOwner and transfers the role to another account.
The SuperAdmin is the only person who can appoint or transfer a TenantOwner. The SuperAdmin is also the only person who changes another tenant role directly.
The roles are TenantOwner, Admin, and Member. A role defines what a person can do in that tenant.
A transfer replaces all of the former owner's tenant policies. The former owner becomes a Member.

## Scenarios

```gherkin
Feature: Manage tenant roles and ownership

  Background:
    Given a ready sign-in instance with Acme and Beta tenants

  Rule: Only the SuperAdmin appoints or transfers the sole TenantOwner

    Scenario: The SuperAdmin appoints Sam as the Acme TenantOwner
      Given Sam is an Acme Member
      And Acme has no TenantOwner
      When the SuperAdmin appoints Sam as the Acme TenantOwner
      Then Sam is the sole Acme TenantOwner
      And Sam has the Acme owner policy

    Scenario: Acme denies a TenantOwner's request to transfer ownership
      Given Sam is the sole Acme TenantOwner
      And Alex is an Acme Member
      When Sam transfers Acme ownership to Alex
      Then Acme denies the transfer
      And Sam is still the sole Acme TenantOwner
      And Alex is still an Acme Member

    Scenario: Acme denies an Admin's request to appoint a TenantOwner
      Given Sam is an Acme Admin
      And Acme has no TenantOwner
      When Sam appoints Alex as the Acme TenantOwner
      Then Acme denies the appointment
      And Acme still has no TenantOwner

  Rule: A tenant has at most one TenantOwner

    Scenario: The SuperAdmin cannot appoint a second TenantOwner
      Given Sam is the sole Acme TenantOwner
      And Alex is an Acme Member
      When the SuperAdmin appoints Alex as the Acme TenantOwner
      Then Acme rejects the appointment
      And Sam is still the sole Acme TenantOwner

  Rule: A transfer replaces the former owner's policies in one transaction

    Scenario: The SuperAdmin transfers Acme ownership from Sam to Alex
      Given Sam is the sole Acme TenantOwner
      And Alex is an Acme Member
      When the SuperAdmin transfers Acme ownership from Sam to Alex
      Then Alex is the sole Acme TenantOwner
      And Alex has the Acme owner policy
      And Sam is an Acme Member
      And Sam has only the Acme membership policy

    Scenario: A failed transfer leaves the current owner in place
      Given Sam is the sole Acme TenantOwner
      And Alex cannot receive the Acme TenantOwner role
      When the SuperAdmin transfers Acme ownership from Sam to Alex
      Then the transfer fails
      And Sam keeps every Acme owner policy
      And Alex gains no Acme owner policy

  Rule: Only the SuperAdmin changes another tenant role directly

    Scenario: The SuperAdmin appoints Sam as an Acme Admin
      Given Sam is an Acme Member
      When the SuperAdmin grants Sam the Acme Admin role
      Then Sam gains Acme Admin access

    Scenario: The SuperAdmin removes Sam's Acme Admin role
      Given Sam is an Acme Admin
      When the SuperAdmin removes Sam's Acme Admin role
      Then Sam loses Acme Admin access

    Scenario: Acme denies an Admin's request to grant a role
      Given Sam is an Acme Admin
      And Alex is an Acme Member
      When Sam tries to grant Alex the Acme Admin role
      Then Acme denies the role change
      And Alex remains an Acme Member

    Scenario: Acme denies an Admin's request to remove a role
      Given Sam and Alex are Acme Admins
      When Sam tries to remove Alex's Acme Admin role
      Then Acme denies the role change
      And Alex remains an Acme Admin

  Rule: A tenant role applies only in its tenant

    Scenario: Acme denies a Beta TenantOwner's request to change an Acme role
      Given Sam is the sole Beta TenantOwner
      And Alex is an Acme Member
      When Sam tries to grant Alex the Acme Admin role
      Then Acme denies the role change
      And Alex remains an Acme Member
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| `appoint_tenant_owner` | Entity | The SuperAdmin selects a tenant and an account, and the tenant has no owner | The account becomes the sole TenantOwner. |
| `transfer_tenant_owner` | Behaviour | The SuperAdmin selects a tenant, its current owner, and a new owner | The new account becomes the sole TenantOwner. The former owner loses every owner and administration policy and becomes a Member. |
| `grant_role` | Entity | The SuperAdmin selects a tenant, account, and role | The account gains the role in that tenant. |
| `remove_role` | Entity | The SuperAdmin selects a tenant, account, and assigned role | The account loses the role in that tenant. |

## Scope

**Inside.** The tenant role assignment for an account in a tenant. The tenant Owner and policy set. The role feature is the only writer.

**Outside.** The SuperAdmin provisions tenants. The member management feature sends invitations with a target role. The invitation acceptance feature activates the invited account and grants the invited role.

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Bound | Only the SuperAdmin appoints or transfers the sole TenantOwner. |
| L2 | Bound | A tenant has at most one TenantOwner. |
| L3 | Atomicity and linkage | A transfer replaces every policy of the former owner and grants the new owner's policies in one transaction. |
| L4 | Bound | Only the SuperAdmin changes another tenant role directly. |
| L5 | Linkage | A tenant role applies only in the tenant that owns the account. |

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | A tenant has at most one TenantOwner. |
| I2 | After a transfer, the former owner has no owner policy and the new owner has the full owner policy set. |
| I3 | A denied role change leaves every role assignment intact. |
| I4 | A tenant role applies only in its own tenant. |

## Verification

**Deterministic checks.**

We run these commands locally before we push:

```bash
cargo check -p <crate> --profile uat
cargo clippy -p <crate> --profile uat --no-deps -- -D warnings
cargo test -p <crate> --profile uat
cargo hack check -p <crate> --profile uat --feature-powerset
cargo hack test -p <crate> --profile uat --feature-powerset
```

`cargo hack` runs every feature combination. A combination can expose a bug that one build hides.

We run the crate's CI command:

```bash
make ci-package PACKAGE=<crate>
```

CI runs `cargo hack` through `foundation_ci`. CI must not catch a bug we can catch locally.

We run the executable specification tests in the Implementation section with each driver.
We assessed Lean and Bend. We do not add a formal proof. The laws are ownership and atomicity rules. The executable specification checks every role decision against the Acme and Beta tenants.

**Agentic checks.** An agent runs the scenarios against the administration page. It checks the role shown in the Acme member list and the owner policy after a transfer.

## Code layout

| Item | Where |
| --- | --- |
| `Role`, `TenantPolicy`, `RoleError`, `TenantRoleService` | `src/` |
| `TenantRoleSpec`, `#[scenario]` methods, test accounts | `tests/` |
| `TenantRoleProtocol`, `AcmeTenantRoleProtocolDriver` | `tests/protocol_drivers/` |

`src/` holds production code. `tests/` holds the executable specification.
The protocol driver lives in `tests/protocol_drivers/`.

The protocol driver creates the SuperAdmin, the tenants, and the accounts through aliases.
The aliases are unique in the run, so the same test passes twice and in parallel.
Run the scenarios against the real system.

## Implementation

The implementation must meet these expectations:

1. Every scenario is in this feature's specification. Confirm it.
2. Every scenario passes.
3. Every scenario tests the verbs.

The executable specification is not written yet.
It will use protocol drivers that call the system under test.

### `src/company_access.rs`

```rust
use derive_more::{Display, Error};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    TenantOwner,
    Administrator,
    OrdinaryMember,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TenantPolicy {
    Owner,
    Administration,
    Membership,
}

#[derive(Debug, Display, Error, PartialEq, Eq)]
pub enum RoleError {
    #[display("not authorized")]
    NotAuthorized,
    #[display("the tenant already has an owner")]
    OwnerAlreadyExists,
    #[display("the transfer failed")]
    TransferFailed,
}

pub trait TenantRoleService {
    fn appoint_tenant_owner(
        &mut self,
        actor: AccountId,
        tenant: TenantId,
        account: AccountId,
    ) -> Result<(), RoleError>;

    fn transfer_tenant_owner(
        &mut self,
        actor: AccountId,
        tenant: TenantId,
        from: AccountId,
        to: AccountId,
    ) -> Result<(), RoleError>;

    fn grant_role(
        &mut self,
        actor: AccountId,
        tenant: TenantId,
        account: AccountId,
        role: Role,
    ) -> Result<(), RoleError>;

    fn remove_role(
        &mut self,
        actor: AccountId,
        tenant: TenantId,
        account: AccountId,
        role: Role,
    ) -> Result<(), RoleError>;

    fn tenant_owner(&self, tenant: TenantId) -> Option<AccountId>;

    fn has_role(&self, tenant: TenantId, account: AccountId, role: Role) -> bool;

    fn policies_of(&self, tenant: TenantId, account: AccountId) -> Vec<TenantPolicy>;

}
```


Each driver translates a step and observes the result. It does not implement the service.
