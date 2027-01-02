# Technical plan: Manage members within one tenant

Feature: [01-manage-company-members.md](../../../features/01-manage-company-members.md).
Story: [STORY.md](../../../STORY.md).
Research: [00-company-access.md](../../../research/00-company-access.md).
Workbench: [WORKBENCH.md](../../../../../WORKBENCH.md).
Feature matrix: [feature-map.md](../../../../../tasks/01-map-the-feature-matrix/feature-map.md).

## Scope

This plan covers Story `02-company-access`, Feature `01-manage-company-members` inside `backends/foundation_auth`.
The implementation handles tenant-scoped member invitations and read-only views of linked sign-in methods.
Invitation acceptance and account activation stay in `accept_company_invitation`.

## Runtime and technical decisions

| Area | Decision | Implementation |
| --- | --- | --- |
| Asynchronous runtime | Use `Valtron` for asynchronous tests (`#[valtron::test]`) and async-first service traits. | `MemberManagementService` and `MemberManagementSpec` in `story_02_company_access.rs` |
| Persistence | Persist invitations and read linked methods via `foundation_db::QueryStore`. | `SqlMemberManagementService<QS>` in `backends/foundation_auth/src/manage_company_members.rs` |
| Mail delivery boundary | Send invitation messages through `foundation_email::EmailSender` (`EmailStub` in tests, `CloudflareBindingEmailSender` with `Binding::SendEmail` support in `foundation_deployment_cloudflare` and `foundation_sandbox`). | `InvitationMail`, `InvitationConfig`, `CloudflareBindingEmailSender`, `EmailStub` |
| SuperAdmin-only email inbox | Restrict `/api/demo/outbox` to the authenticated `SuperAdmin` (Hypertext Transfer Protocol (HTTP) `401` unauthenticated, `403` non-SuperAdmin, `200` `SuperAdmin`) and hide it on public pages. | `handle_demo_outbox` in `cf-multitenant-auth-app/src/lib.rs` |
| Deployment and secrets | Deploy Cloudflare Workers through `ewe_sandbox` (`Sandboxfile`, `Sandboxfile.wrangler`) using `foundation_secrets` vault pointers (`SECRETS_ENVIRONMENT`, `SECRETS_VAULT_NAME`, `SECRETS_SETUP_SECRET_KEY`, `SECRETS_OWNER_EMAIL_KEY`). | `cf-multitenant-auth-app/Sandboxfile`, `secrets.toml`, `wrangler.toml` |
| Authorization rules | Allow `TenantOwner` to invite `Member` or `Admin`, allow `Admin` to invite `Member`, and isolate tenants. | `SqlMemberManagementService::invite_member` and `view_linked_methods` |
| Error handling | Define typed error variants with `derive_more::{Display, Error}`. | `MemberError` |

## Code layout

| Item | Path | Role |
| --- | --- | --- |
| Production module | `backends/foundation_auth/src/manage_company_members.rs` | `EmailAddress`, `LinkedMethod`, `Invitation`, `InvitationMail`, `InvitationConfig`, `MemberError`, `MemberManagementService`, `SqlMemberManagementService` |
| Protocol driver | `backends/foundation_auth/tests/multitenancy/protocol_drivers.rs` | `SqlCompanyAccessProtocolDriver` |
| Test stubs | `backends/foundation_auth/tests/multitenancy/stubs.rs` | `EmailStub` |
| Executable spec | `backends/foundation_auth/tests/multitenancy/story_02_manage_members.rs` | `SqlMemberManagementFixture`, `MemberManagementSpec` |
| Test binary entry | `backends/foundation_auth/tests/multitenancy_specs.rs` | Cargo target `multitenancy_specs` (`required-features = ["server-test"]`) |

## Executable specification

```text
acceptance-source: backends/foundation_auth/tests/multitenancy/story_02_manage_members.rs
acceptance-package: foundation_auth
acceptance-target: multitenancy_specs
```

| Scenario | Rust test |
| --- | --- |
| An Acme Admin invites Alex as a Member | `sql_member_management::acme_admin_invites_alex_as_member` |
| The Acme TenantOwner invites Alex as an Admin | `sql_member_management::acme_tenant_owner_invites_alex_as_admin` |
| The Acme TenantOwner invites Alex as a Member | `sql_member_management::acme_tenant_owner_invites_alex_as_member` |
| Acme allows a linked method request from an Acme Admin | `sql_member_management::acme_allows_linked_method_request_from_acme_admin` |
| Acme allows a linked method request from the Acme TenantOwner | `sql_member_management::acme_allows_linked_method_request_from_acme_tenant_owner` |
| Acme denies an invitation request from an Acme Member | `sql_member_management::acme_denies_invitation_request_from_acme_member` |
| Acme denies a linked method request from an Acme Member | `sql_member_management::acme_denies_linked_method_request_from_acme_member` |
| Acme denies an invitation request from a former Acme Admin | `sql_member_management::acme_denies_invitation_request_from_former_acme_admin` |
| Acme denies a linked method request from a former Acme Admin | `sql_member_management::acme_denies_linked_method_request_from_former_acme_admin` |
| Acme denies an Admin's invitation for an Admin | `sql_member_management::acme_denies_admin_invitation_for_admin` |
| Acme denies an Admin's invitation for the TenantOwner | `sql_member_management::acme_denies_admin_invitation_for_tenant_owner` |
| Acme denies a TenantOwner's invitation for a second TenantOwner | `sql_member_management::acme_denies_tenant_owner_invitation_for_second_tenant_owner` |
| Acme denies an invitation request from a Beta Admin | `sql_member_management::acme_denies_invitation_request_from_beta_admin` |
| Acme denies an invitation request from the Beta TenantOwner | `sql_member_management::acme_denies_invitation_request_from_beta_tenant_owner` |
| Acme denies a linked method request from a Beta Admin | `sql_member_management::acme_denies_linked_method_request_from_beta_admin` |
| Acme denies a linked method request from the Beta TenantOwner | `sql_member_management::acme_denies_linked_method_request_from_beta_tenant_owner` |
| Alex's membership does not change when Sam reads the linked methods | `sql_member_management::alex_membership_does_not_change_when_sam_reads_linked_methods` |

## Verification

Run the multi-tenancy executable specification suite with User Acceptance Testing (UAT) profile:

```bash
cargo test -p foundation_auth --profile uat --test multitenancy_specs --features server-test
```

Run Continuous Integration (CI) checks using [feature-map.md](../../../../../tasks/01-map-the-feature-matrix/feature-map.md).
