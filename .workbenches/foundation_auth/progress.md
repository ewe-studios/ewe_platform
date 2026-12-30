# Progress

Updated: 2026-12-30

## Active unit

All four planned implementation waves (hardening + email crate, WebAssembly (Wasm) server unblock + email login flows, multi-tenancy stories + Cedar + executable specifications, and live Cloudflare Workers multi-tenant showcase application + service and user interface (UI) acceptance tests) are complete and verified.

## Current step

Wave 4 is complete, verified on Miniflare and in the live browser at `https://cf-multitenant-auth-app.trinoxf.workers.dev` (Version `6eeb6078-7fb9-479d-af5c-5dfdf2631e40`), and ready for commit and owner review.

## Done

- Moved `specifications/98-foundation-auth-platform/` into `.workbenches/foundation_auth/`.
- Completed `tasks/02-external-auth-and-secrets-research` with owner-approved research note `research/01-external-auth-and-secrets-research.md`.
- Wave 1 (commit `6cfedc587d8a408713b2922802cecfd8cb130c31`, closed Issues `#3065` through `#3069`):
  - Added `passkeys` migration (`029`/`0022`/`0002`), pure-Rust Web Authentication (WebAuthn) verifier, six `remy-id` production controls, four server handler fixes, Cloudflare D1 Structured Query Language (SQL) batch splitter and BLOB decoder, D1 session bookmarks, Durable Object atomic `take`/`insert_if_absent_async`, `foundation_cedar` Wasm support, `foundation_email` crate, and live `cf-login-app` passkey/password bidirectional flows (`https://cf-login-app.trinoxf.workers.dev`, Version `d0135213-0ac2-412c-905a-7e5cef7cb9d3`).
- Wave 2 (commit `9adbfaf5a4548186034184d91e747355791573a1`):
  - Added `oauth_clients.allowed_audiences` migration (`030`/`0023`/`0003`) and storage persistence.
  - Unblocked the full `foundation_auth` OpenID Connect (OIDC) server core on `wasm32-unknown-unknown`, replaced `webauthn-rs`/OpenSSL with `crate::shared::webauthn`, fixed `ProviderCrypto` and `ProvisioningService`, mounted six `/auth/v1/admin/providers` routes, and wired `foundation_email::EmailSender` into magic link, email one-time passcode (OTP), and password reset delivery.
- Wave 3 (commit `7552894d5d3773317d8addc3cf4860cd133ee2cc`):
  - Added multi-tenancy and `cedar_policies` migration (`031`/`0024`/`0004`) in `foundation_db`.
  - Implemented all six multi-tenancy modules (`ownership`, `company_access`, `manage_company_members`, `accept_company_invitation`, `application_sign_in`, `company_account_boundaries`), `tenant_cedar`, 13 mounted Hypertext Transfer Protocol (HTTP) routes, and 62 passing `ewe_specs` `#[scenario]` executable specifications across Stories `00-platform-ownership`, `02-company-access`, and `03-company-application-sign-in`.
- Wave 4:
  - Created `backends/foundation_auth/examples/cf-multitenant-auth-app/` running `IdpHandlerCore` directly on Cloudflare Workers + D1 (`D1WasmStorage`, `D1KvStore`, `D1CapturedEmailSender`, `SqlAuditSink`, 31 `DB_CORE` migrations, `foundation_cedar`, `foundation_email`).
  - Built an offline-safe interactive UI (`templates/index.html`) exercising password auth, passkeys, magic link, email OTP, Time-Based One-Time Password (TOTP) Multi-Factor Authentication (MFA), password reset, OIDC discovery/JWKS, platform ownership claim, multi-tenant lifecycle, sole `TenantOwner` transfer, invitations, Cedar authorization tester, Captured Email Inbox, and Live Audit Log.
  - Added automated service acceptance suite (`test_service.mjs`, 10/10 pass) and UI acceptance suite (`test_ui.mjs`, 5/5 pass) on Miniflare.
  - Provisioned dedicated Cloudflare D1 database `cf-multitenant-auth-db`, deployed live to `https://cf-multitenant-auth-app.trinoxf.workers.dev` (Version `6eeb6078-7fb9-479d-af5c-5dfdf2631e40`, 4 ms startup), and verified all flows and fixed header visually in the live browser with zero console errors and zero 4xx/5xx load errors.

## Next

- Owner testing and review on live `cf-multitenant-auth-app` (`https://cf-multitenant-auth-app.trinoxf.workers.dev`) and `cf-login-app` (`https://cf-login-app.trinoxf.workers.dev`), plus PR #3064 review.
- Remaining follow-on tasks when ready: `tasks/01-map-the-feature-matrix/task.md` (Issue #1549), `foundation_secrets` crate extraction (per `research/01-external-auth-and-secrets-research.md`), and formal `letsagent story close` checks once story docs link `plans/technicals/`.

## Blockers

- None.

## Last check report

- Check: Wave 4 Miniflare acceptance (`npm test`), Continuous Integration (CI) plan (`foundation-ci plan`), and live browser verification
- Result: pass
- Evidence:
  - `worker-build --release` exits 0 (`build/index_bg.wasm`, 4 ms Worker startup).
  - `npm test` exits 0 (`test_service.mjs` 10/10 groups pass; `test_ui.mjs` 5/5 groups pass).
  - `./target/uat/foundation-ci plan` exits 0 (`165 package(s) selected`).
  - Live browser verification on `https://cf-multitenant-auth-app.trinoxf.workers.dev` (Version `6eeb6078-7fb9-479d-af5c-5dfdf2631e40`) confirms all 7 initial load requests return HTTP 200, zero console errors, `SuperAdmin` pill hidden while signed out, and all tabs, Captured Email Inbox, and Live Audit Log render and operate cleanly.
