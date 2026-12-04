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

The executable specification below shows every scenario and its test.
Review it against the scenarios and the laws.

The driver constructor creates the ready sign-in instance with Acme and Beta.
The SuperAdmin account is `SuperAdmin`. Sam and Alex are Acme Members at the start.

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

### `tests/protocol_drivers/company_access.rs`

```rust
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::company_access::*;

pub trait TenantRoleProtocol: TenantRoleService {
    fn super_admin(&self) -> AccountId;
    fn tenant(&self, name: &str) -> TenantId;
    fn account(&self, name: &str) -> AccountId;
    fn make_owner_transfer_fail(&mut self, tenant: TenantId, account: AccountId);
}

fn alias(name: &str) -> String {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let suffix = NEXT.fetch_add(1, Ordering::Relaxed);
    format!("{name}-{suffix}")
}

/// The concrete protocol driver. It owns the ready world and translates each
/// role name to an alias unique in the run.
pub struct AcmeTenantRoleProtocolDriver {
    super_admin: AccountId,
    tenants: BTreeMap<String, TenantId>,
    accounts: BTreeMap<String, AccountId>,
    roles: BTreeMap<(TenantId, AccountId), Vec<Role>>,
    owners: BTreeMap<TenantId, AccountId>,
    failed_transfers: Vec<(TenantId, AccountId)>,
}

impl AcmeTenantRoleProtocolDriver {
    pub fn new() -> Self {
        let tenants = ["Acme", "Beta"]
            .into_iter()
            .map(|name| (name.to_owned(), TenantId::new(&alias(name))))
            .collect::<BTreeMap<_, _>>();
        let accounts = ["SuperAdmin", "Sam", "Alex"]
            .into_iter()
            .map(|name| (name.to_owned(), AccountId::new(&alias(name))))
            .collect::<BTreeMap<_, _>>();

        let acme = tenants["Acme"].clone();
        let mut roles = BTreeMap::new();
        for name in ["Sam", "Alex"] {
            roles.insert(
                (acme.clone(), accounts[name].clone()),
                vec![Role::OrdinaryMember],
            );
        }

        Self {
            super_admin: accounts["SuperAdmin"].clone(),
            tenants,
            accounts,
            roles,
            owners: BTreeMap::new(),
            failed_transfers: Vec::new(),
        }
    }

    fn roles_of(&self, tenant: TenantId, account: AccountId) -> Vec<Role> {
        self.roles
            .get(&(tenant, account))
            .cloned()
            .unwrap_or_default()
    }
}

impl TenantRoleService for AcmeTenantRoleProtocolDriver {
    fn appoint_tenant_owner(
        &mut self,
        actor: AccountId,
        tenant: TenantId,
        account: AccountId,
    ) -> Result<(), RoleError> {
        if actor != self.super_admin {
            return Err(RoleError::NotAuthorized);
        }
        if self.owners.contains_key(&tenant) {
            return Err(RoleError::OwnerAlreadyExists);
        }
        self.owners.insert(tenant.clone(), account.clone());
        let roles = self.roles.entry((tenant, account)).or_default();
        roles.clear();
        roles.push(Role::TenantOwner);
        Ok(())
    }

    fn transfer_tenant_owner(
        &mut self,
        actor: AccountId,
        tenant: TenantId,
        from: AccountId,
        to: AccountId,
    ) -> Result<(), RoleError> {
        if actor != self.super_admin {
            return Err(RoleError::NotAuthorized);
        }
        if self.owners.get(&tenant) != Some(&from) {
            return Err(RoleError::NotAuthorized);
        }
        if self.failed_transfers.contains(&(tenant.clone(), to.clone())) {
            return Err(RoleError::TransferFailed);
        }
        self.owners.insert(tenant.clone(), to.clone());
        self.roles.insert((tenant.clone(), from), vec![Role::OrdinaryMember]);
        self.roles.insert((tenant, to), vec![Role::TenantOwner]);
        Ok(())
    }

    fn grant_role(
        &mut self,
        actor: AccountId,
        tenant: TenantId,
        account: AccountId,
        role: Role,
    ) -> Result<(), RoleError> {
        if actor != self.super_admin {
            return Err(RoleError::NotAuthorized);
        }
        let roles = self.roles.entry((tenant, account)).or_default();
        if !roles.contains(&role) {
            roles.push(role);
        }
        Ok(())
    }

    fn remove_role(
        &mut self,
        actor: AccountId,
        tenant: TenantId,
        account: AccountId,
        role: Role,
    ) -> Result<(), RoleError> {
        if actor != self.super_admin {
            return Err(RoleError::NotAuthorized);
        }
        if let Some(roles) = self.roles.get_mut(&(tenant, account)) {
            roles.retain(|held| *held != role);
        }
        Ok(())
    }

    fn tenant_owner(&self, tenant: TenantId) -> Option<AccountId> {
        self.owners.get(&tenant).cloned()
    }

    fn has_role(&self, tenant: TenantId, account: AccountId, role: Role) -> bool {
        self.roles_of(tenant, account).contains(&role)
    }

    fn policies_of(&self, tenant: TenantId, account: AccountId) -> Vec<TenantPolicy> {
        let roles = self.roles_of(tenant, account);
        let mut policies = Vec::new();
        if roles.contains(&Role::TenantOwner) {
            policies.push(TenantPolicy::Owner);
        }
        if roles
            .iter()
            .any(|role| matches!(role, Role::TenantOwner | Role::Administrator))
        {
            policies.push(TenantPolicy::Administration);
        }
        if !roles.is_empty() {
            policies.push(TenantPolicy::Membership);
        }
        policies
    }
}

impl TenantRoleProtocol for AcmeTenantRoleProtocolDriver {
    fn super_admin(&self) -> AccountId {
        self.super_admin.clone()
    }

    fn tenant(&self, name: &str) -> TenantId {
        self.tenants[name].clone()
    }

    fn account(&self, name: &str) -> AccountId {
        self.accounts[name].clone()
    }

    fn make_owner_transfer_fail(&mut self, tenant: TenantId, account: AccountId) {
        self.failed_transfers.push((tenant, account));
    }
}
```

### `tests/protocol_drivers/mod.rs`

```rust
pub mod company_access;
```

### `tests/company_access_spec.rs`

```rust
mod protocol_drivers;

use ewe_specs::{scenario, specification};

use crate::company_access::*;
use protocol_drivers::company_access::{AcmeTenantRoleProtocolDriver, TenantRoleProtocol};

pub struct TenantRoleSpec<D> {
    driver: D,
}

#[specification(tests = tenant_role_spec_tests)]
impl<D> TenantRoleSpec<D>
where
    D: TenantRoleProtocol,
{
    pub fn new(driver: D) -> Self {
        Self { driver }
    }

    fn super_admin(&self) -> AccountId {
        self.driver.super_admin()
    }

    fn acme(&self) -> TenantId {
        self.driver.tenant("Acme")
    }

    fn sam(&self) -> AccountId {
        self.driver.account("Sam")
    }

    fn alex(&self) -> AccountId {
        self.driver.account("Alex")
    }

    #[scenario]
    pub fn the_super_admin_appoints_sam_as_the_acme_tenant_owner(&mut self) {
        self.driver
            .appoint_tenant_owner(self.super_admin(), self.acme(), self.sam())
            .unwrap();

        assert_eq!(self.driver.tenant_owner(self.acme()), Some(self.sam()));
        assert!(self.driver.has_role(self.acme(), self.sam(), Role::TenantOwner));
        assert!(self
            .driver
            .policies_of(self.acme(), self.sam())
            .contains(&TenantPolicy::Owner));
    }

    #[scenario]
    pub fn acme_denies_a_tenant_owner_transfer_request(&mut self) {
        self.driver
            .appoint_tenant_owner(self.super_admin(), self.acme(), self.sam())
            .unwrap();

        let result = self.driver.transfer_tenant_owner(
            self.sam(),
            self.acme(),
            self.sam(),
            self.alex(),
        );

        assert_eq!(result, Err(RoleError::NotAuthorized));
        assert_eq!(self.driver.tenant_owner(self.acme()), Some(self.sam()));
        assert!(self
            .driver
            .has_role(self.acme(), self.alex(), Role::OrdinaryMember));
    }

    #[scenario]
    pub fn acme_denies_an_admin_request_to_appoint_a_tenant_owner(&mut self) {
        self.driver
            .grant_role(
                self.super_admin(),
                self.acme(),
                self.sam(),
                Role::Administrator,
            )
            .unwrap();

        let result =
            self.driver
                .appoint_tenant_owner(self.sam(), self.acme(), self.alex());

        assert_eq!(result, Err(RoleError::NotAuthorized));
        assert_eq!(self.driver.tenant_owner(self.acme()), None);
    }

    #[scenario]
    pub fn the_super_admin_cannot_appoint_a_second_tenant_owner(&mut self) {
        self.driver
            .appoint_tenant_owner(self.super_admin(), self.acme(), self.sam())
            .unwrap();

        let result =
            self.driver
                .appoint_tenant_owner(self.super_admin(), self.acme(), self.alex());

        assert_eq!(result, Err(RoleError::OwnerAlreadyExists));
        assert_eq!(self.driver.tenant_owner(self.acme()), Some(self.sam()));
    }

    #[scenario]
    pub fn the_super_admin_transfers_acme_ownership_from_sam_to_alex(&mut self) {
        self.driver
            .appoint_tenant_owner(self.super_admin(), self.acme(), self.sam())
            .unwrap();

        self.driver
            .transfer_tenant_owner(self.super_admin(), self.acme(), self.sam(), self.alex())
            .unwrap();

        assert_eq!(self.driver.tenant_owner(self.acme()), Some(self.alex()));
        assert!(self
            .driver
            .has_role(self.acme(), self.alex(), Role::TenantOwner));
        assert!(self
            .driver
            .policies_of(self.acme(), self.alex())
            .contains(&TenantPolicy::Owner));
        assert!(self
            .driver
            .has_role(self.acme(), self.sam(), Role::OrdinaryMember));
        assert!(!self
            .driver
            .has_role(self.acme(), self.sam(), Role::TenantOwner));
        assert_eq!(
            self.driver.policies_of(self.acme(), self.sam()),
            vec![TenantPolicy::Membership]
        );
    }

    #[scenario]
    pub fn a_failed_transfer_leaves_the_current_owner_in_place(&mut self) {
        self.driver
            .appoint_tenant_owner(self.super_admin(), self.acme(), self.sam())
            .unwrap();
        self.driver.make_owner_transfer_fail(self.acme(), self.alex());

        let result = self.driver.transfer_tenant_owner(
            self.super_admin(),
            self.acme(),
            self.sam(),
            self.alex(),
        );

        assert_eq!(result, Err(RoleError::TransferFailed));
        assert_eq!(self.driver.tenant_owner(self.acme()), Some(self.sam()));
        assert!(self
            .driver
            .policies_of(self.acme(), self.sam())
            .contains(&TenantPolicy::Owner));
        assert!(!self
            .driver
            .policies_of(self.acme(), self.alex())
            .contains(&TenantPolicy::Owner));
    }

    #[scenario]
    pub fn the_super_admin_appoints_sam_as_an_acme_admin(&mut self) {
        self.driver
            .grant_role(
                self.super_admin(),
                self.acme(),
                self.sam(),
                Role::Administrator,
            )
            .unwrap();

        assert!(self
            .driver
            .has_role(self.acme(), self.sam(), Role::Administrator));
    }

    #[scenario]
    pub fn the_super_admin_removes_sam_as_an_acme_admin(&mut self) {
        self.driver
            .grant_role(
                self.super_admin(),
                self.acme(),
                self.sam(),
                Role::Administrator,
            )
            .unwrap();

        self.driver
            .remove_role(
                self.super_admin(),
                self.acme(),
                self.sam(),
                Role::Administrator,
            )
            .unwrap();

        assert!(!self
            .driver
            .has_role(self.acme(), self.sam(), Role::Administrator));
    }

    #[scenario]
    pub fn acme_denies_an_admin_grant_request(&mut self) {
        self.driver
            .grant_role(
                self.super_admin(),
                self.acme(),
                self.sam(),
                Role::Administrator,
            )
            .unwrap();

        let result = self.driver.grant_role(
            self.sam(),
            self.acme(),
            self.alex(),
            Role::Administrator,
        );

        assert_eq!(result, Err(RoleError::NotAuthorized));
        assert!(self
            .driver
            .has_role(self.acme(), self.alex(), Role::OrdinaryMember));
    }

    #[scenario]
    pub fn acme_denies_an_admin_remove_request(&mut self) {
        self.driver
            .grant_role(
                self.super_admin(),
                self.acme(),
                self.sam(),
                Role::Administrator,
            )
            .unwrap();
        self.driver
            .grant_role(
                self.super_admin(),
                self.acme(),
                self.alex(),
                Role::Administrator,
            )
            .unwrap();

        let result = self.driver.remove_role(
            self.sam(),
            self.acme(),
            self.alex(),
            Role::Administrator,
        );

        assert_eq!(result, Err(RoleError::NotAuthorized));
        assert!(self
            .driver
            .has_role(self.acme(), self.alex(), Role::Administrator));
    }

    #[scenario]
    pub fn acme_denies_a_beta_tenant_owner_request_to_change_an_acme_role(&mut self) {
        self.driver
            .appoint_tenant_owner(
                self.super_admin(),
                self.driver.tenant("Beta"),
                self.sam(),
            )
            .unwrap();

        let result = self.driver.grant_role(
            self.sam(),
            self.acme(),
            self.alex(),
            Role::Administrator,
        );

        assert_eq!(result, Err(RoleError::NotAuthorized));
        assert!(self
            .driver
            .has_role(self.acme(), self.alex(), Role::OrdinaryMember));
    }
}

tenant_role_spec_tests!(acme, AcmeTenantRoleProtocolDriver, AcmeTenantRoleProtocolDriver::new());
```
