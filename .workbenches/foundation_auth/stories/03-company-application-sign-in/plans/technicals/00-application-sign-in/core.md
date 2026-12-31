# Technical plan: Sign in to a tenant app

Feature: [00-application-sign-in.md](../../../features/00-application-sign-in.md).
Story: [STORY.md](../../../STORY.md).
Research: [00-openid-login-system.md](../../../research/00-openid-login-system.md).
Workbench: [WORKBENCH.md](../../../../../WORKBENCH.md).
Feature matrix: [feature-map.md](../../../../../tasks/01-map-the-feature-matrix/feature-map.md).

## Scope

This plan covers Story `03-company-application-sign-in`, Feature `00-application-sign-in` inside `backends/foundation_auth`.
The implementation manages tenant application sign-in, session expiry, pending report continuation, and Cedar-backed report authorization.
Cross-tenant and central administration access boundaries stay in `company_account_boundaries`.

## Runtime and technical decisions

| Area | Decision | Implementation |
| --- | --- | --- |
| Asynchronous runtime | Use `Valtron` for asynchronous tests (`#[valtron::test]`) and async-first service traits. | `AppSignInService` and `AppSignInSpec` in `story_03_app_signin.rs` |
| Persistence and policy | Store tenant sessions and report permissions in Structured Query Language (SQL) via `foundation_db::QueryStore` and `foundation_cedar`. | `SqlAppSignInService<QS>` in `backends/foundation_auth/src/application_sign_in.rs` |
| Simulated clock | Read session expiry timestamps from `foundation_context::Ctx` (`SimulatedClock` in tests) and `AppSessionConfig`. | `AppSessionConfig` and `SqlAppSignInProtocolDriver` |
| Subject linkage | Match linked Google accounts by stable provider subject identifier so email changes keep the same tenant account. | `IdentityProviderStub` and `AppSignInMethod::Google` |
| Deployment and secrets | Deploy Cloudflare Workers through `ewe_sandbox` (`Sandboxfile`, `Sandboxfile.wrangler`) using `foundation_secrets` vault pointers, `Binding::SendEmail` mail delivery, and SuperAdmin-only `/api/demo/outbox` inspection. | `cf-multitenant-auth-app/Sandboxfile`, `secrets.toml`, `cloudflare_binding.rs` |
| Release gate tracking | Track independent tenant-app OpenID Connect (OIDC) verification, Durable Object (DO) restart persistence, authorization code replay rejection, and live social providers under [05-runtime-acceptance.md](../../../../../discovery/05-runtime-acceptance.md). | Release gate `UNVERIFIED` until live checks pass |
| Error handling | Define typed error variants with `derive_more::{Display, Error}`. | `AppSignInError` |

## Code layout

| Item | Path | Role |
| --- | --- | --- |
| Production module | `backends/foundation_auth/src/application_sign_in.rs` | `AppSignInMethod`, `Report`, `Account`, `SignInOutcome`, `ReportOutcome`, `AppSessionConfig`, `AppSignInError`, `AppSignInService`, `SqlAppSignInService` |
| Protocol driver | `backends/foundation_auth/tests/multitenancy/protocol_drivers.rs` | `SqlAppSignInProtocolDriver` |
| Test stubs | `backends/foundation_auth/tests/multitenancy/stubs.rs` | `IdentityProviderStub` |
| Executable spec | `backends/foundation_auth/tests/multitenancy/story_03_app_signin.rs` | `SqlAppSignInFixture`, `AppSignInSpec` |
| Test binary entry | `backends/foundation_auth/tests/multitenancy_specs.rs` | Cargo target `multitenancy_specs` (`required-features = ["server-test"]`) |

## Executable specification

```text
acceptance-source: backends/foundation_auth/tests/multitenancy/story_03_app_signin.rs
acceptance-package: foundation_auth
acceptance-target: multitenancy_specs
```

| Scenario | Rust test |
| --- | --- |
| Alex signs in to the Acme reporting app | `sql_app_sign_in::alex_signs_in_to_acme_reporting_app` |
| Alex stays signed out when account confirmation fails | `sql_app_sign_in::alex_stays_signed_out_when_account_confirmation_fails` |
| Alex returns after the Google email address changes | `sql_app_sign_in::alex_returns_after_google_email_address_changes` |
| Alex needs to sign in again after expiry | `sql_app_sign_in::alex_needs_to_sign_in_again_after_expiry` |
| Alex returns to the Acme account after expiry | `sql_app_sign_in::alex_returns_to_acme_account_after_expiry` |
| Alex continues to the requested report after signing in again | `sql_app_sign_in::alex_continues_to_requested_report_after_signing_in_again` |
| Alex reads a report with permission | `sql_app_sign_in::alex_reads_report_with_permission` |
| Alex cannot read a report without permission | `sql_app_sign_in::alex_cannot_read_report_without_permission` |
| Alex's report permissions do not change after sign-in and a report read | `sql_app_sign_in::alex_report_permissions_do_not_change_after_sign_in_and_read` |

## Verification

Run the multi-tenancy executable specification suite with User Acceptance Testing (UAT) profile:

```bash
cargo test -p foundation_auth --profile uat --test multitenancy_specs --features server-test
```

Run Continuous Integration (CI) checks using [feature-map.md](../../../../../tasks/01-map-the-feature-matrix/feature-map.md).
