# Technical plan: Manage tenant roles and ownership

Feature: [00-company-access.md](../../../features/00-company-access.md).
Story: [STORY.md](../../../STORY.md).
Research: [00-company-access.md](../../../research/00-company-access.md).
Workbench: [WORKBENCH.md](../../../../../WORKBENCH.md).
Feature matrix: [feature-map.md](../../../../../tasks/01-map-the-feature-matrix/feature-map.md).

## Scope

This plan covers Story `02-company-access`, Feature `00-company-access` inside `backends/foundation_auth`.
The implementation manages tenant creation, sole `TenantOwner` appointment, atomic ownership transfer, and direct role grants.
Invitation workflows stay in `manage_company_members` and `accept_company_invitation`.

## Runtime and technical decisions

| Area | Decision | Implementation |
| --- | --- | --- |
| Asynchronous runtime | Use `Valtron` for asynchronous tests (`#[valtron::test]`) and async-first service traits. | `TenantRoleService` and `TenantRoleSpec` in `story_02_company_access.rs` |
| Persistence and policy | Persist tenant roles in Structured Query Language (SQL) via `foundation_db::QueryStore` and enforce policies with `foundation_cedar`. | `SqlTenantRoleService<QS>` in `backends/foundation_auth/src/company_access.rs` |
| Atomic transfer | Replace every owner and administration policy of the former `TenantOwner` in one atomic operation. | `SqlTenantRoleService::transfer_tenant_owner` |
| Tenant isolation | Scope every role and policy check to the target `TenantId`. | `TenantId`, `AccountId`, `Role`, `TenantPolicy` |
| Deployment and secrets | Deploy Cloudflare Workers through `ewe_sandbox` (`Sandboxfile`, `Sandboxfile.wrangler`) using `foundation_secrets` vault pointers (`secrets.toml`). Never store secrets in `wrangler.toml`. | `cf-multitenant-auth-app/Sandboxfile`, `secrets.toml`, `wrangler.toml` |
| Email inspection guard | Restrict `/api/demo/outbox` to an authenticated `SuperAdmin` with Hypertext Transfer Protocol (HTTP) `401` unauthenticated, `403` non-SuperAdmin, and `200` `SuperAdmin`. | `handle_demo_outbox` in `cf-multitenant-auth-app/src/lib.rs` |
| Error handling | Define typed error variants with `derive_more::{Display, Error}`. | `RoleError` |

## Code layout

| Item | Path | Role |
| --- | --- | --- |
| Production module | `backends/foundation_auth/src/company_access.rs` | `TenantId`, `AccountId`, `Role`, `TenantPolicy`, `TenantStatus`, `TenantRecord`, `RoleError`, `TenantRoleService`, `SqlTenantRoleService` |
| Protocol driver | `backends/foundation_auth/tests/multitenancy/protocol_drivers.rs` | `SqlCompanyAccessProtocolDriver` |
| Executable spec | `backends/foundation_auth/tests/multitenancy/story_02_company_access.rs` | `SqlCompanyAccessFixture`, `TenantRoleSpec` |
| Test binary entry | `backends/foundation_auth/tests/multitenancy_specs.rs` | Cargo target `multitenancy_specs` (`required-features = ["server-test"]`) |

## Executable specification

```text
acceptance-source: backends/foundation_auth/tests/multitenancy/story_02_company_access.rs
acceptance-package: foundation_auth
acceptance-target: multitenancy_specs
```

| Scenario | Rust test |
| --- | --- |
| The SuperAdmin appoints Sam as the Acme TenantOwner | `sql_tenant_roles::super_admin_appoints_sam_as_acme_tenant_owner` |
| Acme denies a TenantOwner's request to transfer ownership | `sql_tenant_roles::acme_denies_tenant_owner_request_to_transfer_ownership` |
| Acme denies an Admin's request to appoint a TenantOwner | `sql_tenant_roles::acme_denies_admin_request_to_appoint_tenant_owner` |
| The SuperAdmin cannot appoint a second TenantOwner | `sql_tenant_roles::super_admin_cannot_appoint_second_tenant_owner` |
| The SuperAdmin transfers Acme ownership from Sam to Alex | `sql_tenant_roles::super_admin_transfers_acme_ownership_from_sam_to_alex` |
| A failed transfer leaves the current owner in place | `sql_tenant_roles::failed_transfer_leaves_current_owner_in_place` |
| The SuperAdmin appoints Sam as an Acme Admin | `sql_tenant_roles::super_admin_appoints_sam_as_acme_admin` |
| The SuperAdmin removes Sam's Acme Admin role | `sql_tenant_roles::super_admin_removes_sam_acme_admin_role` |
| Acme denies an Admin's request to grant a role | `sql_tenant_roles::acme_denies_admin_request_to_grant_role` |
| Acme denies an Admin's request to remove a role | `sql_tenant_roles::acme_denies_admin_request_to_remove_role` |
| Acme denies a Beta TenantOwner's request to change an Acme role | `sql_tenant_roles::acme_denies_beta_tenant_owner_request_to_change_acme_role` |

## Verification

Run the multi-tenancy executable specification suite with User Acceptance Testing (UAT) profile:

```bash
cargo test -p foundation_auth --profile uat --test multitenancy_specs --features server-test
```

Run Continuous Integration (CI) checks using [feature-map.md](../../../../../tasks/01-map-the-feature-matrix/feature-map.md).
