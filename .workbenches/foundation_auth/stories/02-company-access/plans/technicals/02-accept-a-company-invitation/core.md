# Technical plan: Accept a tenant invitation

Feature: [02-accept-a-company-invitation.md](../../../features/02-accept-a-company-invitation.md).
Story: [STORY.md](../../../STORY.md).
Research: [00-company-access.md](../../../research/00-company-access.md).
Workbench: [WORKBENCH.md](../../../../../WORKBENCH.md).
Feature matrix: [feature-map.md](../../../../../tasks/01-map-the-feature-matrix/feature-map.md).

## Scope

This plan covers Story `02-company-access`, Feature `02-accept-a-company-invitation` inside `backends/foundation_auth`.
The implementation handles mailbox proof verification, invitation acceptance, sign-in setup completion, tenant-scoped access checks, and tenant suspension rules.
Invitation creation and role changes stay in `manage_company_members` and `company_access`.

## Runtime and technical decisions

| Area | Decision | Implementation |
| --- | --- | --- |
| Asynchronous runtime | Use `Valtron` for asynchronous tests (`#[valtron::test]`) and async-first service traits. | `InvitationService` and `InvitationAcceptanceSpec` in `story_02_company_access.rs` |
| Persistence | Store invitation state, account activation state, and linked sign-in methods via `foundation_db::QueryStore`. | `SqlInvitationService<QS>` in `backends/foundation_auth/src/accept_company_invitation.rs` |
| Identity provider port | Verify OpenID Connect (OIDC) authorization codes through `IdentityProvider` (`IdentityProviderStub` in tests; live Google, Facebook, and X adapters stay open under release acceptance). | `IdentityProvider`, `NoopIdentityProvider`, `GoogleIdentity` |
| Mail delivery and outbox guard | Deliver invitation proofs via `foundation_email::CloudflareBindingEmailSender` (`[[send_email]]` with `Binding::SendEmail` in `foundation_sandbox`). Restrict `/api/demo/outbox` to the authenticated `SuperAdmin` (Hypertext Transfer Protocol (HTTP) `401` / `403` / `200`). | `cloudflare_binding.rs`, `handle_demo_outbox` |
| Deployment and secrets | Deploy Cloudflare Workers via `ewe_sandbox` (`Sandboxfile`, `Sandboxfile.wrangler`) with `foundation_secrets` vault pointers and zero secrets in `wrangler.toml`. | `cf-multitenant-auth-app/Sandboxfile`, `secrets.toml`, `wrangler.toml` |
| Two-step activation | Require `MailboxProof` before `accept_invitation` and keep `AccountState::Inactive` until `complete_sign_in_setup` finishes. | `request_acceptance`, `accept_invitation`, `complete_sign_in_setup` |
| Suspension and boundaries | Deny tenant application access when suspended or cross-tenant while keeping membership and `TenantOwner` records intact. | `request_access` and `suspend_tenant` |

## Code layout

| Item | Path | Role |
| --- | --- | --- |
| Production module | `backends/foundation_auth/src/accept_company_invitation.rs` | `InvitationId`, `ServiceId`, `MailboxProof`, `Password`, `InvitationState`, `AccountState`, `SignInMethod`, `AccessDecision`, `GoogleIdentity`, `IdentityProvider`, `InvitationError`, `InvitationService`, `SqlInvitationService` |
| Protocol driver | `backends/foundation_auth/tests/multitenancy/protocol_drivers.rs` | `SqlCompanyAccessProtocolDriver` |
| Test stubs | `backends/foundation_auth/tests/multitenancy/stubs.rs` | `EmailStub`, `IdentityProviderStub` |
| Executable spec | `backends/foundation_auth/tests/multitenancy/story_02_accept_invitation.rs` | `SqlInvitationAcceptanceFixture`, `InvitationAcceptanceSpec` |
| Test binary entry | `backends/foundation_auth/tests/multitenancy_specs.rs` | Cargo target `multitenancy_specs` (`required-features = ["server-test"]`) |

## Executable specification

```text
acceptance-source: backends/foundation_auth/tests/multitenancy/story_02_accept_invitation.rs
acceptance-package: foundation_auth
acceptance-target: multitenancy_specs
```

| Scenario | Rust test |
| --- | --- |
| Alex accepts the invitation by proving mailbox control | `sql_invitation_acceptance::alex_accepts_invitation_by_proving_mailbox_control` |
| Acme denies invitation acceptance without mailbox proof | `sql_invitation_acceptance::acme_denies_invitation_acceptance_without_mailbox_proof` |
| Alex accepts a Member invitation | `sql_invitation_acceptance::alex_accepts_member_invitation` |
| Alex accepts an Admin invitation | `sql_invitation_acceptance::alex_accepts_admin_invitation` |
| Acceptance alone leaves Alex's account inactive | `sql_invitation_acceptance::acceptance_alone_leaves_alex_account_inactive` |
| Alex activates the account by setting a password | `sql_invitation_acceptance::alex_activates_account_by_setting_password` |
| Alex activates the account through OpenID Connect | `sql_invitation_acceptance::alex_activates_account_through_open_id_connect` |
| Sam sees Alex's linked username and password method | `sql_invitation_acceptance::sam_sees_alex_linked_username_and_password_method` |
| Sam sees Alex's linked Google method | `sql_invitation_acceptance::sam_sees_alex_linked_google_method` |
| Acme membership gives Alex no access to Beta | `sql_invitation_acceptance::acme_membership_gives_alex_no_access_to_beta` |
| Acme membership gives Alex no central administration access | `sql_invitation_acceptance::acme_membership_gives_alex_no_central_administration_access` |
| A suspended tenant denies a Member's app access | `sql_invitation_acceptance::suspended_tenant_denies_member_app_access` |
| A suspended tenant denies the TenantOwner's app access | `sql_invitation_acceptance::suspended_tenant_denies_tenant_owner_app_access` |

## Verification

Run the multi-tenancy executable specification suite with User Acceptance Testing (UAT) profile:

```bash
cargo test -p foundation_auth --profile uat --test multitenancy_specs --features server-test
```

Run Continuous Integration (CI) checks using [feature-map.md](../../../../../tasks/01-map-the-feature-matrix/feature-map.md).
