# Progress

Updated: 2026-12-30

## Active unit

Wave 4: End-to-end Cloudflare Workers multi-tenant showcase application and user interface (UI) under `backends/foundation_auth/examples/` with service and UI acceptance tests.

## Current step

Wave 3 is complete and verified across `foundation_db` and `foundation_auth`.
Wave 4 starts next to build, test, deploy, and visually verify the new end-to-end multi-tenant showcase application on Cloudflare Workers using the real `foundation_auth`, `foundation_cedar`, `foundation_email`, and `foundation_db` stack on WebAssembly (Wasm).

## Done

- Moved `specifications/98-foundation-auth-platform/` into `.workbenches/foundation_auth/`.
- Completed `tasks/02-external-auth-and-secrets-research` with owner-approved research note `research/01-external-auth-and-secrets-research.md`.
- Wave 1 (commit `6cfedc587d8a408713b2922802cecfd8cb130c31`, closed Issues `#3065` through `#3069`):
  - Added `passkeys` migration (`029`/`0022`/`0002`), pure-Rust Web Authentication (WebAuthn) verifier, six `remy-id` production controls, four server handler fixes, Cloudflare D1 SQL batch splitter and BLOB decoder, D1 session bookmarks, Durable Object atomic `take`/`insert_if_absent_async`, `foundation_cedar` Wasm support, `foundation_email` crate, and live `cf-login-app` passkey/password bidirectional flows (`https://cf-login-app.trinoxf.workers.dev`, Version `d0135213-0ac2-412c-905a-7e5cef7cb9d3`).
- Wave 2 (commit `9adbfaf5a4548186034184d91e747355791573a1`):
  - Added `oauth_clients.allowed_audiences` migration (`030`/`0023`/`0003`) and storage persistence.
  - Unblocked the full `foundation_auth` OpenID Connect (OIDC) server core on `wasm32-unknown-unknown`, replaced `webauthn-rs`/OpenSSL with `crate::shared::webauthn`, fixed `ProviderCrypto` and `ProvisioningService`, mounted six `/auth/v1/admin/providers` routes, and wired `foundation_email::EmailSender` into magic link, email one-time passcode (OTP), and password reset delivery.
- Wave 3:
  - Added multi-tenancy and `cedar_policies` migration (`031`/`0024`/`0004`) in `foundation_db` (`super_admin` singleton, `tenants`, `tenant_user_links`, `tenant_owner` singleton, `tenant_memberships`, `tenant_invitations`, `cedar_policies`).
  - Added `foundation_cedar` (`db` feature, Wasm-safe) and `ewe_specs` dev-dependency to `foundation_auth`.
  - Implemented all six multi-tenancy modules (`ownership`, `company_access`, `manage_company_members`, `accept_company_invitation`, `application_sign_in`, `company_account_boundaries`) and `tenant_cedar` backed by real Structured Query Language (SQL), `foundation_cedar`, and `foundation_email`.
  - Mounted thirteen `/auth/v1/platform/ownership*` and `/auth/v1/tenants*` Hypertext Transfer Protocol (HTTP) routes behind explicit default-deny policies and audit logging.
  - Implemented 62 `ewe_specs` `#[scenario]` executable specifications and HTTP route tests covering Stories `00-platform-ownership`, `02-company-access`, and `03-company-application-sign-in`.

## Next

- Wave 4: Build a new end-to-end multi-tenant showcase application (`backends/foundation_auth/examples/cf-multitenant-auth-app/`) on Cloudflare Workers + D1 running the real `foundation_auth` server core on Wasm with a clean interactive UI exercising password, passkey, Time-Based One-Time Password (TOTP), email OTP, magic link, OIDC, platform ownership claim, tenant creation/suspension, sole `TenantOwner` transfer, member invitation/activation, and Cedar report authorization — verified by automated service acceptance tests, automated UI acceptance tests, and live browser verification.
- Map `backends/foundation_auth` feature flags for GitHub Issue #1549 in `tasks/01-map-the-feature-matrix/task.md`.

## Blockers

- None.

## Last check report

- Check: Wave 3 verification (`verify-wave3`)
- Result: pass
- Evidence:
  - `cargo fmt -p foundation_db -p foundation_auth -- --check`, `cargo clippy -p foundation_auth --all-targets --features server-test -- -D warnings`, and `wasm32-unknown-unknown` checks for `foundation_auth` and `foundation_db` exit 0.
  - `foundation_db` 62/62, `multitenancy_specs` 62/62, `webauthn_tests` 12/12, `hardening` 11/11, `wave2` 7/7, `routing` 3/3, and `idp_server` 22/22 pass.
  - `checks/05-placement/check.py backends/foundation_auth` exits 0 (0 problems); zero hygiene violations and full `tracing` instrumentation across all 8 new modules.
