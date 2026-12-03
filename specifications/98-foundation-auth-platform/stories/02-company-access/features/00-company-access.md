# Feature: Grant and remove tenant roles

## Context

The provider creates tenants after setting up the sign-in instance.
The SuperAdmin is the only person who can change a tenant role. A tenant role defines what a person can do in that tenant.

## Scenarios

```gherkin
Feature: Grant and remove tenant roles

  Background:
    Given a ready sign-in instance with Acme and Beta tenants

  Rule: An administrator role grants member management permission in the selected tenant

    Scenario: The SuperAdmin appoints Sam as an Acme administrator
      Given Sam has an ordinary Acme account
      When the SuperAdmin grants Sam the Acme administrator role
      Then Sam gains Acme administrator access

    Scenario: The SuperAdmin removes Sam’s Acme administrator role
      Given Sam is an Acme administrator
      When the SuperAdmin removes Sam’s Acme administrator role
      Then Sam loses Acme administrator access

  Rule: Only the SuperAdmin can change tenant roles

    Scenario: Acme denies an administrator’s request to grant a role
      Given Sam is an Acme administrator and Alex is an ordinary Acme member
      When Sam tries to grant Alex the Acme administrator role
      Then Acme denies the role change and Alex remains an ordinary member

    Scenario: Acme denies an administrator’s request to remove a role
      Given Sam and Alex are Acme administrators
      When Sam tries to remove Alex’s Acme administrator role
      Then Acme denies the role change and Alex remains an administrator
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| grant_role | Entity | The SuperAdmin selects a tenant, account and role | The account gains the role in that tenant. |
| remove_role | Entity | The SuperAdmin selects a tenant, account and assigned role | The account loses the role in that tenant. |

## Scope

**Inside.** The role assignment for the selected tenant account. The tenant role feature is its only writer.

**Outside.** The SuperAdmin provisions tenants. The member management feature checks permissions for invitations and linked methods.

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Bound | Only the SuperAdmin can change tenant roles |
| L2 | Linkage | An administrator role grants member management permission in the selected tenant |

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | A tenant role applies to the tenant that owns the account. |
| I2 | A denied role change leaves the role assignment intact. |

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
We assessed Lean and Bend. We do not add a formal proof. The laws are access rules. The executable specification checks every role decision against the Acme and Beta tenants.

**Agentic checks.** An agent runs the scenarios against the page. It checks the role shown in the Acme member list.

## Implementation

The implementation must meet these expectations:

1. Every scenario is in this feature's specification. Confirm it.
2. Every scenario passes.
3. Every scenario tests the verbs.

The executable specification below shows every scenario and its test.
Review it against the scenarios and the laws.

The driver constructor creates the ready sign-in instance with Acme and Beta.

```rust
use ewe_specs::{specification, when};

#[derive(Debug, PartialEq, Eq)]
pub enum RoleError {
    NotAuthorized,
}

pub trait TenantRoleService {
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

    fn has_role(&self, tenant: TenantId, account: AccountId, role: Role) -> bool;
}

pub struct TenantRoleSpec<D> {
    driver: D,
}

#[specification(tests = tenant_role_spec_tests)]
impl<D> TenantRoleSpec<D>
where
    D: TenantRoleService,
{
    pub fn new(driver: D) -> Self {
        Self { driver }
    }

    #[when]
    pub fn super_admin_appoints_sam_as_acme_administrator(&mut self) {
        let acme = TenantId::new("Acme");
        let sam = AccountId::new("Sam");

        self.driver
            .grant_role(
                AccountId::new("SuperAdmin"),
                acme.clone(),
                sam.clone(),
                Role::Administrator,
            )
            .unwrap();

        assert!(self.driver.has_role(acme, sam, Role::Administrator));
    }

    #[when]
    pub fn acme_denies_an_administrator_grant_request(&mut self) {
        let acme = TenantId::new("Acme");
        let sam = AccountId::new("Sam");
        let alex = AccountId::new("Alex");

        // Arrange: Sam is an Acme administrator.
        self.driver
            .grant_role(
                AccountId::new("SuperAdmin"),
                acme.clone(),
                sam.clone(),
                Role::Administrator,
            )
            .unwrap();

        let result = self.driver.grant_role(
            sam,
            acme.clone(),
            alex.clone(),
            Role::Administrator,
        );

        assert_eq!(result, Err(RoleError::NotAuthorized));
        assert!(self.driver.has_role(acme, alex, Role::OrdinaryMember));
    }

    #[when]
    pub fn super_admin_removes_sam_as_acme_administrator(&mut self) {
        let acme = TenantId::new("Acme");
        let sam = AccountId::new("Sam");

        self.driver
            .grant_role(
                AccountId::new("SuperAdmin"),
                acme.clone(),
                sam.clone(),
                Role::Administrator,
            )
            .unwrap();

        self.driver
            .remove_role(
                AccountId::new("SuperAdmin"),
                acme.clone(),
                sam.clone(),
                Role::Administrator,
            )
            .unwrap();

        assert!(!self.driver.has_role(acme, sam, Role::Administrator));
    }

    #[when]
    pub fn acme_denies_an_administrator_remove_request(&mut self) {
        let acme = TenantId::new("Acme");
        let sam = AccountId::new("Sam");
        let alex = AccountId::new("Alex");

        // Arrange: Sam and Alex are Acme administrators.
        self.driver
            .grant_role(
                AccountId::new("SuperAdmin"),
                acme.clone(),
                sam.clone(),
                Role::Administrator,
            )
            .unwrap();
        self.driver
            .grant_role(
                AccountId::new("SuperAdmin"),
                acme.clone(),
                alex.clone(),
                Role::Administrator,
            )
            .unwrap();

        let result = self.driver.remove_role(
            sam,
            acme.clone(),
            alex.clone(),
            Role::Administrator,
        );

        assert_eq!(result, Err(RoleError::NotAuthorized));
        assert!(self.driver.has_role(acme, alex, Role::Administrator));
    }
}

tenant_role_spec_tests!(acme, AcmeTenantRoleDriver, AcmeTenantRoleDriver::new());
```
