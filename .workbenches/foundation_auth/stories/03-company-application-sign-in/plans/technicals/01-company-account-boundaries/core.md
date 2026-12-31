# Technical plan: Keep tenant accounts separate

Feature: [01-company-account-boundaries.md](../../../features/01-company-account-boundaries.md).
Story: [STORY.md](../../../STORY.md).
Research: [01-company-account-identity.md](../../../research/01-company-account-identity.md).
Workbench: [WORKBENCH.md](../../../../../WORKBENCH.md).
Feature matrix: [feature-map.md](../../../../../tasks/01-map-the-feature-matrix/feature-map.md).

## Scope

This plan covers Story `03-company-application-sign-in`, Feature `01-company-account-boundaries` inside `backends/foundation_auth`.
The implementation enforces tenant account isolation, rejects automatic linking on matching email addresses, and separates central administration access.
Single-tenant reporting sign-in and report permissions stay in `application_sign_in`.

## Runtime and technical decisions

| Area | Decision | Implementation |
| --- | --- | --- |
| Asynchronous runtime | Use `Valtron` for asynchronous tests (`#[valtron::test]`) and async-first service traits. | `AppAccessService` and `AccountBoundariesSpec` in `story_03_app_signin.rs` |
| Persistence | Query tenant memberships, provider links, and central instance access via `foundation_db::QueryStore`. | `SqlAppAccessService<QS>` in `backends/foundation_auth/src/company_account_boundaries.rs` |
| No email auto-link | Require an existing linked provider subject instead of matching an unlinked method by email address. | `SqlAppAccessService::sign_in` |
| App boundary guard | Restrict `App::Tenant(id)` and `App::CentralAdministration` entries to accounts authorized for that exact target. | `SqlAppAccessService::enter_app` |
| Deployment and outbox guard | Deploy Cloudflare Workers via `ewe_sandbox` (`Sandboxfile`, `Sandboxfile.wrangler`) with `foundation_secrets` vault pointers, `Binding::SendEmail` support, and SuperAdmin-only `/api/demo/outbox` access (Hypertext Transfer Protocol (HTTP) `401` / `403` / `200`). | `cf-multitenant-auth-app/Sandboxfile`, `secrets.toml`, `handle_demo_outbox` |
| Separate application apps | Keep the user sign-in app (`cf-login-app`) separate from the central administration app (`cf-multitenant-auth-app`); independent tenant-app OpenID Connect (OIDC) verification remains open under release acceptance. | `examples/cf-login-app`, `examples/cf-multitenant-auth-app` |
| Error handling | Define typed error variants with `derive_more::{Display, Error}`. | `BoundaryError` |

## Code layout

| Item | Path | Role |
| --- | --- | --- |
| Production module | `backends/foundation_auth/src/company_account_boundaries.rs` | `App`, `BoundarySignInMethod`, `BoundaryOutcome`, `BoundaryError`, `AppAccessService`, `SqlAppAccessService` |
| Protocol driver | `backends/foundation_auth/tests/multitenancy/protocol_drivers.rs` | `SqlAppSignInProtocolDriver` |
| Test stubs | `backends/foundation_auth/tests/multitenancy/stubs.rs` | `IdentityProviderStub` |
| Executable spec | `backends/foundation_auth/tests/multitenancy/story_03_account_boundaries.rs` | `SqlAccountBoundariesFixture`, `AccountBoundariesSpec` |
| Test binary entry | `backends/foundation_auth/tests/multitenancy_specs.rs` | Cargo target `multitenancy_specs` (`required-features = ["server-test"]`) |

## Executable specification

```text
acceptance-source: backends/foundation_auth/tests/multitenancy/story_03_account_boundaries.rs
acceptance-package: foundation_auth
acceptance-target: multitenancy_specs
```

| Scenario | Rust test |
| --- | --- |
| Alex cannot use the Acme sign-in to enter Beta | `sql_account_boundaries::alex_cannot_use_acme_sign_in_to_enter_beta` |
| Alex cannot enter Acme with an unlinked method | `sql_account_boundaries::alex_cannot_enter_acme_with_unlinked_method` |
| Alex cannot use the Acme sign-in to enter the central administration app | `sql_account_boundaries::alex_cannot_use_acme_sign_in_to_enter_central_administration_app` |

## Verification

Run the multi-tenancy executable specification suite with User Acceptance Testing (UAT) profile:

```bash
cargo test -p foundation_auth --profile uat --test multitenancy_specs --features server-test
```

Run Continuous Integration (CI) checks using [feature-map.md](../../../../../tasks/01-map-the-feature-matrix/feature-map.md).
