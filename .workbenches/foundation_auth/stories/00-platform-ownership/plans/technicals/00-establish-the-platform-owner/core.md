# Technical plan: Establish the platform owner

Feature: [00-establish-the-platform-owner.md](../../../features/00-establish-the-platform-owner.md).
Story: [STORY.md](../../../STORY.md).
Workbench: [WORKBENCH.md](../../../../../WORKBENCH.md).
Feature matrix: [feature-map.md](../../../../../tasks/01-map-the-feature-matrix/feature-map.md).

## Scope

This plan covers Story `00-platform-ownership`, Feature `00-establish-the-platform-owner` inside `backends/foundation_auth`.
The implementation provides first-time platform setup, sole `SuperAdmin` ownership, the mandatory `/setup` web gate, and fail-closed secret handling.
Platform routes, mail delivery, and client adapters connect through explicit ports.
After setup closes, the central platform app admits new members only through invitation or explicit addition.

## Runtime and technical decisions

| Area | Decision | Implementation |
| --- | --- | --- |
| Asynchronous runtime | Use `Valtron` for asynchronous tests (`#[valtron::test]`) and async-first service traits. | `OwnershipService` and `OwnershipSpec` in `story_00_ownership.rs` |
| Persistence | Store sole `SuperAdmin` linkage and setup tokens in Structured Query Language (SQL) tables via `QueryStore`. | `SqlOwnershipService<QS>` in `backends/foundation_auth/src/ownership.rs` |
| Side-effect injection | Read clock and entropy values from `foundation_context::Ctx` and `OwnershipConfig`. | `OwnershipConfig`, `UnavailableQueryStore`, and `EmailStub` |
| Startup secret rule | Validate `PLATFORM_SETUP_SECRET` in memory without writing the secret, its hash, or a used flag to storage. | `SqlOwnershipService::start_setup` and `establish_owner` |
| Fail-closed owner config | Inject `PLATFORM_SETUP_SECRET` and `PLATFORM_OWNER_EMAIL` via `foundation_secrets` vault pointers (`SECRETS_ENVIRONMENT`, `SECRETS_VAULT_NAME`, `SECRETS_SETUP_SECRET_KEY`, `SECRETS_OWNER_EMAIL_KEY`) or encrypted deployment variables. Never place secrets in `wrangler.toml`, hardcoded Rust defaults, or the main database. | `wrangler.toml`, `secrets.toml`, `platform_ownership_start`, `platform_ownership_claim` |
| Owner email verification | Reject missing `PLATFORM_SETUP_SECRET` or `PLATFORM_OWNER_EMAIL` with `Forbidden` or `ServiceUnavailable`, and reject mismatched signed-in emails in both `start_setup` and `establish_owner`. | `backends/foundation_auth/src/server/handlers/multitenancy.rs` |
| Mandatory `/setup` web gate | Redirect `/`, `/login`, `/register`, and `/dashboard` to `/setup` while `super_admin` is absent. Close `/setup` permanently after ownership claim and redirect to `/dashboard` or `/login`. | `fetch` in `cf-multitenant-auth-app/src/lib.rs` and `templates/setup.html` |
| SuperAdmin-only email inbox | Return Hypertext Transfer Protocol (HTTP) `401` unauthenticated, `403` for non-SuperAdmin users, and `200` only for the authenticated `SuperAdmin` on `/api/demo/outbox`. Show zero inbox controls on `/setup`, `/login`, or `/register`. | `handle_demo_outbox` in `cf-multitenant-auth-app/src/lib.rs` |
| Email delivery binding | Send verification emails through `foundation_email::CloudflareBindingEmailSender` over `[[send_email]]` using `Binding::SendEmail` support in `foundation_deployment_cloudflare` and `foundation_sandbox`. | `cloudflare_binding.rs`, `wrangler.toml`, `foundation_deployment_cloudflare` |
| Deployment via `ewe_sandbox` | Deploy Cloudflare Workers through `ewe_sandbox` (`Sandboxfile` and `Sandboxfile.wrangler`), not direct `wrangler deploy`. | `cf-multitenant-auth-app/Sandboxfile`, `Sandboxfile.wrangler` |
| Post-setup central admission | Admit new central platform members after setup closes only through invitation or explicit addition. | `tenant_cedar.rs`, `multitenancy.rs` |
| Error handling | Define typed error variants with `derive_more::{Display, Error}`. | `SetupError` |

## Code layout

| Item | Path | Role |
| --- | --- | --- |
| Production module | `backends/foundation_auth/src/ownership.rs` | `UserId`, `Token`, `SetupStarted`, `SetupMail`, `OwnershipEstablished`, `SetupError`, `SetupState`, `Ownership`, `OwnershipConfig`, `OwnershipService`, `SqlOwnershipService` |
| HTTP ownership handlers | `backends/foundation_auth/src/server/handlers/multitenancy.rs` | `platform_ownership_status`, `platform_ownership_start`, `platform_ownership_claim` (fail-closed checks) |
| Protocol driver | `backends/foundation_auth/tests/multitenancy/protocol_drivers.rs` | `SqlOwnershipProtocolDriver` |
| Test stubs | `backends/foundation_auth/tests/multitenancy/stubs.rs` | `EmailStub`, `UnavailableQueryStore` |
| Executable spec | `backends/foundation_auth/tests/multitenancy/story_00_ownership.rs` | `OwnershipDsl`, `SqlOwnershipFixture`, `OwnershipSpec` |
| HTTP route tests | `backends/foundation_auth/tests/multitenancy/http_routes.rs` | `ownership_routes_fail_closed_when_owner_email_is_missing_or_mismatched` |
| Test binary entry | `backends/foundation_auth/tests/multitenancy_specs.rs` | Cargo target `multitenancy_specs` (`required-features = ["server-test"]`) |
| Showcase Worker web gate | `backends/foundation_auth/examples/cf-multitenant-auth-app/src/lib.rs` | Mandatory `/setup` gate, vault pointer bootstrap, `SEND_EMAIL` binding, SuperAdmin-only `/api/demo/outbox` |
| Sandbox deployment config | `backends/foundation_auth/examples/cf-multitenant-auth-app/Sandboxfile` | `ewe_sandbox` Worker deployment specification alongside `Sandboxfile.wrangler` and `secrets.toml` |

## Executable specification

```text
acceptance-source: backends/foundation_auth/tests/multitenancy/story_00_ownership.rs
acceptance-package: foundation_auth
acceptance-target: multitenancy_specs
```

| Scenario | Rust test |
| --- | --- |
| Correct secret starts mailbox verification | `sql_ownership::correct_secret_starts_mailbox_verification` |
| Verified deployer becomes owner before any tenant exists | `sql_ownership::verified_deployer_becomes_owner_before_any_tenant_exists` |
| Incorrect secret leaves setup open | `sql_ownership::incorrect_secret_leaves_setup_open` |
| Incomplete verification leaves setup open | `sql_ownership::incomplete_verification_leaves_setup_open` |
| Existing owner blocks first-time setup | `sql_ownership::existing_owner_blocks_first_time_setup` |
| Unconfirmed ownership blocks first-time setup | `sql_ownership::unconfirmed_ownership_blocks_first_time_setup` |
| Concurrent claims establish one owner | `sql_ownership::concurrent_claims_establish_one_owner` |
| Setup stores no deployer secret or used flag | `sql_ownership::setup_stores_no_deployer_secret_or_used_flag` |
| Web entry routes redirect to setup before ownership closes | `sql_ownership::web_entry_routes_redirect_to_setup_before_ownership_closes` |
| Setup route redirects authenticated visitors to dashboard after ownership closes | `sql_ownership::setup_route_redirects_authenticated_visitors_to_dashboard_after_ownership_closes` |
| Setup route redirects unauthenticated visitors to login after ownership closes | `sql_ownership::setup_route_redirects_unauthenticated_visitors_to_login_after_ownership_closes` |
| Missing setup secret fails closed | `sql_ownership::missing_setup_secret_fails_closed` |
| Missing owner email fails closed | `sql_ownership::missing_owner_email_fails_closed` |
| Mismatched signed-in email fails start and claim | `sql_ownership::mismatched_signed_in_email_fails_start_and_claim` |
| Captured email inbox rejects unauthenticated and non-SuperAdmin callers | `sql_ownership::captured_email_inbox_rejects_unauthenticated_and_non_super_admin_callers` |
| Captured email inbox serves only the authenticated SuperAdmin | `sql_ownership::captured_email_inbox_serves_only_authenticated_super_admin` |
| Central platform denies self-admission after setup closes | `sql_ownership::central_platform_denies_self_admission_after_setup_closes` |

## Verification

Run the multi-tenancy executable specification suite with User Acceptance Testing (UAT) profile:

```bash
cargo test -p foundation_auth --profile uat --test multitenancy_specs --features server-test
```

Run the Cloudflare Worker service and User Interface (UI) gate tests inside `backends/foundation_auth/examples/cf-multitenant-auth-app/`:

```bash
node test_service.mjs
node test_ui.mjs
```

Run Continuous Integration (CI) checks using [feature-map.md](../../../../../tasks/01-map-the-feature-matrix/feature-map.md).
