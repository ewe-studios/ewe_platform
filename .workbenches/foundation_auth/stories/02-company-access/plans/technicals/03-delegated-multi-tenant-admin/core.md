# Technical plan: Delegate multi-tenant administration

Feature: [03-delegated-multi-tenant-admin.md](../../../features/03-delegated-multi-tenant-admin.md).
Story: [STORY.md](../../../STORY.md).
Workbench: [WORKBENCH.md](../../../../../WORKBENCH.md).
Feature matrix: [feature-map.md](../../../../../tasks/01-map-the-feature-matrix/feature-map.md).

## Scope

This plan covers Story `02-company-access`, Feature `03-delegated-multi-tenant-admin` inside `backends/foundation_auth` and `backends/foundation_db`.
The implementation manages `DelegatedAdmin` scope grants, scope updates, listings, immediate revocations, automatic revocation on last explicit tenant deletion, local tenant Cedar rules, and tenant application lifecycle actions.
Platform setup, signing keys, secrets vault access, global identity providers, tenant creation, tenant deletion, tenant suspension, tenant reactivation, and `TenantOwner` ownership changes stay restricted to the `SuperAdmin`.

## Runtime and technical decisions

| Area | Decision | Implementation |
| --- | --- | --- |
| Asynchronous runtime | Use `Valtron` for asynchronous tests (`#[valtron::test]`) and async-first service traits. | `DelegatedAdminService` in `backends/foundation_auth/src/delegated_admin.rs` |
| Persistence | Persist `delegated_admins`, `delegated_admin_tenants`, and `tenant_apps` in Structured Query Language (SQL) via migration `032` (`0025` SQLite, `0005` PostgreSQL). | `backends/foundation_db/src/stores/auth/sqlite/migrations/auth_sqlite/0025_create_delegated_admins_tables.sql` |
| Immutable tenant scopes | Bind explicit scopes to immutable `TenantId` foreign keys so tenant renames preserve scope and deleting the last explicit tenant revokes the assignment atomically. | `SqlTenantRoleService::rename_tenant`, `SqlTenantRoleService::delete_tenant` |
| Dynamic `AllTenants` scope | Evaluate `scope_kind = 'all_tenants'` live against SQL on every request so newly created tenants are covered immediately and revocation or narrowing takes effect immediately. | `SqlDelegatedAdminService::authorize_tenant_operation` |
| Local Cedar access rules | Store tenant local rules in `cedar_policies` under `tenant_local_rules:<tenant>` and evaluate with Cedar forbid-overrides-permit semantics. Only `SuperAdmin` and `TenantOwner` edit local rules. | `is_delegated_admin_action_allowed`, `save_tenant_local_rules` in `tenant_cedar.rs` |
| Protected targets | Block `DelegatedAdmin` from removing, suspending, or demoting a `TenantOwner`, a `SuperAdmin`, or a peer `DelegatedAdmin`. | `SqlDelegatedAdminService::check_target_not_protected` |
| Instance admin exclusion | Exclude `INSTANCE_ADMIN_APP_ID` and `is_instance_admin = 1` rows from every `DelegatedAdmin` application operation. | `SqlDelegatedAdminService` app methods and `authorize_platform_action` |
| Error handling | Define typed error variants with `derive_more::{Display, Error}`. | `DelegatedAdminError` |

## Code layout

| Item | Path | Role |
| --- | --- | --- |
| SQLite migration | `backends/foundation_db/src/stores/auth/sqlite/migrations/auth_sqlite/0025_create_delegated_admins_tables.sql` | Create `delegated_admins`, `delegated_admin_tenants`, and `tenant_apps` tables |
| PostgreSQL migration | `backends/foundation_db/src/stores/auth/postgres/migrations/auth_postgres/0005_create_delegated_admins_tables.sql` | Create `delegated_admins`, `delegated_admin_tenants`, and `tenant_apps` tables |
| Migration registry | `backends/foundation_db/src/core/schema/migrations.rs` | Register `032_create_delegated_admins_tables` in `DB_CORE` |
| Production module | `backends/foundation_auth/src/delegated_admin.rs` | `DelegatedScope`, `DelegatedAdminRecord`, `TenantMemberSummary`, `TenantAppId`, `TenantApp`, `PlatformAction`, `DelegatedAdminError`, `DelegatedAdminService`, `SqlDelegatedAdminService` |
| Tenant lifecycle | `backends/foundation_auth/src/company_access.rs` | `reactivate_tenant`, `rename_tenant`, `delete_tenant` with atomic auto-revocation |
| Cedar policy helpers | `backends/foundation_auth/src/server/services/tenant_cedar.rs` | Delegated admin Cedar actions, `tenant_local_rules:<tenant>` persistence, forbid-overrides-permit evaluation |
| HTTP routes and handlers | `backends/foundation_auth/src/server/handlers/{routes,multitenancy,core}.rs`, `src/server/idp_server.rs` | `/auth/v1/admin/delegated-admins*`, `/auth/v1/tenants/{id}/{apps,local-rules,reactivate}` |
| Executable spec (Stage 2) | `backends/foundation_auth/tests/multitenancy/story_02_delegated_admin.rs` | All 70 executable scenarios for Feature `03-delegated-multi-tenant-admin` |
| Test binary entry | `backends/foundation_auth/tests/multitenancy_specs.rs` | Cargo target `multitenancy_specs` (`required-features = ["server-test"]`) |

## Executable specification

```text
acceptance-source: backends/foundation_auth/tests/multitenancy/story_02_delegated_admin.rs
acceptance-package: foundation_auth
acceptance-target: multitenancy_specs
```

| Scenario | Rust test |
| --- | --- |
| The SuperAdmin grants a DelegatedAdmin scope for one tenant | `sql_delegated_admin::super_admin_grants_delegated_admin_scope_for_one_tenant` |
| The SuperAdmin grants a DelegatedAdmin scope for several tenants | `sql_delegated_admin::super_admin_grants_delegated_admin_scope_for_several_tenants` |
| The SuperAdmin grants a DelegatedAdmin scope for all tenants | `sql_delegated_admin::super_admin_grants_delegated_admin_scope_for_all_tenants` |
| A DelegatedAdmin with all tenants scope manages a member in a newly created tenant | `sql_delegated_admin::delegated_admin_with_all_tenants_scope_manages_member_in_newly_created_tenant` |
| The SuperAdmin expands a DelegatedAdmin scope | `sql_delegated_admin::super_admin_expands_delegated_admin_scope` |
| The SuperAdmin narrows an explicit DelegatedAdmin scope with immediate denial | `sql_delegated_admin::super_admin_narrows_explicit_scope_with_immediate_denial` |
| The SuperAdmin narrows an all tenants scope to one explicit tenant | `sql_delegated_admin::super_admin_narrows_all_tenants_scope_to_one_explicit_tenant` |
| The SuperAdmin revokes a single-tenant DelegatedAdmin assignment | `sql_delegated_admin::super_admin_revokes_single_tenant_delegated_admin` |
| The SuperAdmin revokes a multi-tenant DelegatedAdmin assignment | `sql_delegated_admin::super_admin_revokes_multi_tenant_delegated_admin` |
| The SuperAdmin revokes an all tenants DelegatedAdmin assignment | `sql_delegated_admin::super_admin_revokes_all_tenants_delegated_admin` |
| Earlier pending invitations stay valid after revocation | `sql_delegated_admin::earlier_pending_invitations_stay_valid_after_revocation` |
| The SuperAdmin lists all DelegatedAdmin assignments | `sql_delegated_admin::super_admin_lists_all_delegated_admin_assignments` |
| The service rejects a DelegatedAdmin grant to an inactive account | `sql_delegated_admin::rejects_delegated_admin_grant_to_inactive_account` |
| The service rejects a DelegatedAdmin grant to a missing account | `sql_delegated_admin::rejects_delegated_admin_grant_to_missing_account` |
| The service denies actions from a suspended DelegatedAdmin account | `sql_delegated_admin::denies_actions_from_suspended_delegated_admin_account` |
| The service rejects a DelegatedAdmin grant with an empty tenant list | `sql_delegated_admin::rejects_delegated_admin_grant_with_empty_tenant_list` |
| The service rejects a DelegatedAdmin grant with duplicate tenants | `sql_delegated_admin::rejects_delegated_admin_grant_with_duplicate_tenants` |
| The service rejects a DelegatedAdmin grant with an unknown tenant | `sql_delegated_admin::rejects_delegated_admin_grant_with_unknown_tenant` |
| The service rejects a DelegatedAdmin grant with a deleted tenant | `sql_delegated_admin::rejects_delegated_admin_grant_with_deleted_tenant` |
| A tenant rename preserves an existing DelegatedAdmin scope | `sql_delegated_admin::tenant_rename_preserves_existing_delegated_admin_scope` |
| Deleting the last explicit tenant automatically revokes the DelegatedAdmin assignment | `sql_delegated_admin::deleting_last_explicit_tenant_auto_revokes_delegated_admin` |
| The service rejects a duplicate DelegatedAdmin grant | `sql_delegated_admin::rejects_duplicate_delegated_admin_grant` |
| The service rejects a scope update without an existing DelegatedAdmin assignment | `sql_delegated_admin::rejects_scope_update_without_existing_delegated_admin_assignment` |
| The service rejects revoking a user without a DelegatedAdmin assignment | `sql_delegated_admin::rejects_revoking_user_without_delegated_admin_assignment` |
| The service rejects SuperAdmin self-assignment as DelegatedAdmin | `sql_delegated_admin::rejects_super_admin_self_assignment` |
| The service denies a TenantOwner granting DelegatedAdmin | `sql_delegated_admin::denies_tenant_owner_granting_delegated_admin` |
| The service denies a TenantOwner updating DelegatedAdmin scope | `sql_delegated_admin::denies_tenant_owner_updating_delegated_admin_scope` |
| The service denies a TenantOwner revoking DelegatedAdmin | `sql_delegated_admin::denies_tenant_owner_revoking_delegated_admin` |
| The service denies an Admin granting DelegatedAdmin | `sql_delegated_admin::service_denies_admin_granting_delegated_admin` |
| The service denies a Member granting DelegatedAdmin | `sql_delegated_admin::denies_member_granting_delegated_admin` |
| The service denies a DelegatedAdmin granting DelegatedAdmin | `sql_delegated_admin::denies_delegated_admin_granting_delegated_admin` |
| The service denies a DelegatedAdmin revoking another DelegatedAdmin | `sql_delegated_admin::denies_delegated_admin_revoking_another_delegated_admin` |
| The service denies a DelegatedAdmin self-escalating tenant scope | `sql_delegated_admin::denies_delegated_admin_self_escalating_scope` |
| The service denies a DelegatedAdmin claiming SuperAdmin | `sql_delegated_admin::denies_delegated_admin_claiming_super_admin` |
| The service denies a TenantOwner listing DelegatedAdmin assignments | `sql_delegated_admin::denies_tenant_owner_listing_delegated_admins` |
| The service denies a DelegatedAdmin listing DelegatedAdmin assignments | `sql_delegated_admin::denies_delegated_admin_listing_delegated_admin_assignments` |
| A DelegatedAdmin views members in an assigned tenant | `sql_delegated_admin::delegated_admin_views_members_in_assigned_tenant` |
| A DelegatedAdmin invites an Admin in an assigned tenant | `sql_delegated_admin::delegated_admin_invites_admin_in_assigned_tenant` |
| A DelegatedAdmin removes an Admin in an assigned tenant | `sql_delegated_admin::delegated_admin_removes_admin_in_assigned_tenant` |
| A DelegatedAdmin changes a Member role to Admin in an assigned tenant | `sql_delegated_admin::delegated_admin_changes_member_role_to_admin` |
| A DelegatedAdmin reads, creates, updates, and deletes a tenant app | `sql_delegated_admin::delegated_admin_reads_creates_updates_and_deletes_tenant_app` |
| Local tenant access rules govern DelegatedAdmin actions | `sql_delegated_admin::local_tenant_access_rules_govern_delegated_admin_actions` |
| A DelegatedAdmin cannot edit local tenant access rules | `sql_delegated_admin::delegated_admin_cannot_edit_local_tenant_access_rules` |
| A DelegatedAdmin cannot act inside a suspended tenant | `sql_delegated_admin::delegated_admin_cannot_act_inside_suspended_tenant` |
| Revoking DelegatedAdmin preserves existing local tenant memberships | `sql_delegated_admin::revoking_delegated_admin_preserves_local_memberships` |
| A DelegatedAdmin keeps local membership access in an unassigned tenant | `sql_delegated_admin::delegated_admin_keeps_local_membership_in_unassigned_tenant` |
| A DelegatedAdmin cannot view members in an unassigned tenant | `sql_delegated_admin::delegated_admin_cannot_view_members_in_unassigned_tenant` |
| A DelegatedAdmin cannot invite a member in an unassigned tenant | `sql_delegated_admin::delegated_admin_cannot_invite_in_unassigned_tenant` |
| A DelegatedAdmin cannot change a role in an unassigned tenant | `sql_delegated_admin::delegated_admin_cannot_change_role_in_unassigned_tenant` |
| A DelegatedAdmin cannot update a tenant app in an unassigned tenant | `sql_delegated_admin::delegated_admin_cannot_update_app_in_unassigned_tenant` |
| A DelegatedAdmin cannot appoint a TenantOwner | `sql_delegated_admin::delegated_admin_cannot_appoint_tenant_owner` |
| A DelegatedAdmin cannot transfer a TenantOwner | `sql_delegated_admin::delegated_admin_cannot_transfer_tenant_owner` |
| A DelegatedAdmin cannot invite a TenantOwner | `sql_delegated_admin::delegated_admin_cannot_invite_tenant_owner` |
| A DelegatedAdmin cannot remove a TenantOwner | `sql_delegated_admin::delegated_admin_cannot_remove_tenant_owner` |
| A DelegatedAdmin cannot suspend a TenantOwner | `sql_delegated_admin::delegated_admin_cannot_suspend_tenant_owner` |
| A DelegatedAdmin cannot demote a TenantOwner | `sql_delegated_admin::delegated_admin_cannot_demote_tenant_owner` |
| A DelegatedAdmin cannot self-grant the TenantOwner role | `sql_delegated_admin::delegated_admin_cannot_self_grant_tenant_owner` |
| A DelegatedAdmin cannot remove a SuperAdmin from an assigned tenant | `sql_delegated_admin::delegated_admin_cannot_remove_super_admin` |
| A DelegatedAdmin cannot demote a SuperAdmin inside an assigned tenant | `sql_delegated_admin::delegated_admin_cannot_demote_super_admin_inside_assigned_tenant` |
| A DelegatedAdmin cannot remove a peer DelegatedAdmin from an assigned tenant | `sql_delegated_admin::delegated_admin_cannot_remove_peer_delegated_admin` |
| A DelegatedAdmin cannot demote a peer DelegatedAdmin inside an assigned tenant | `sql_delegated_admin::delegated_admin_cannot_demote_peer_delegated_admin_inside_assigned_tenant` |
| A DelegatedAdmin cannot access the instance administration app | `sql_delegated_admin::delegated_admin_cannot_access_instance_admin_app` |
| A DelegatedAdmin cannot change platform setup | `sql_delegated_admin::delegated_admin_cannot_change_platform_setup` |
| A DelegatedAdmin cannot manage signing keys | `sql_delegated_admin::delegated_admin_cannot_manage_signing_keys` |
| A DelegatedAdmin cannot access the secrets vault | `sql_delegated_admin::delegated_admin_cannot_access_secrets_vault` |
| A DelegatedAdmin cannot manage global identity providers | `sql_delegated_admin::delegated_admin_cannot_manage_global_providers` |
| A DelegatedAdmin cannot create a tenant | `sql_delegated_admin::delegated_admin_cannot_create_tenant` |
| A DelegatedAdmin cannot delete a tenant | `sql_delegated_admin::delegated_admin_cannot_delete_tenant` |
| A DelegatedAdmin cannot suspend a tenant | `sql_delegated_admin::delegated_admin_cannot_suspend_tenant` |
| A DelegatedAdmin cannot reactivate a suspended tenant | `sql_delegated_admin::delegated_admin_cannot_reactivate_tenant` |

## Verification

Run the database migration tests and the multi-tenancy executable specification suite:

```bash
cargo test -p foundation_db --test schema_migrations --test migration_tests --test migrations
cargo test -p foundation_auth --test multitenancy_specs --features server-test
cargo clippy -p foundation_auth --features server-test --all-targets -- -D warnings
cargo check -p foundation_auth --target wasm32-unknown-unknown --no-default-features --features "server,wasm,webauthn"
```

Run Continuous Integration (CI) checks using [feature-map.md](../../../../../tasks/01-map-the-feature-matrix/feature-map.md).
