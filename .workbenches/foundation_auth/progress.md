# Progress

Updated: 2026-12-30

## Active unit

Wave 2: WebAssembly (Wasm) OpenID Connect (OIDC) issuer unblock, email login flows, and multi-tenancy stories (`00-platform-ownership`, `02-company-access`, `03-company-application-sign-in`).

## Current step

Wave 1 is complete and verified across `foundation_auth`, `foundation_db`, `foundation_cedar`, `foundation_email`, and `cf-login-app`.
Wave 2 starts next to enable the full `foundation_auth` issuer core on Wasm and wire `foundation_email` into magic link, email one-time passcode (OTP), and password reset delivery.

## Done

- Moved `specifications/98-foundation-auth-platform/` into `.workbenches/foundation_auth/`.
- Completed `tasks/02-external-auth-and-secrets-research` with owner-approved research note `research/01-external-auth-and-secrets-research.md`.
- Added missing `passkeys` database migration across `DB_CORE`, `auth_sqlite`, and `auth_postgres` (closed GitHub Issue #3065).
- Built pure-Rust Web Authentication (WebAuthn) verifier at `backends/foundation_auth/src/shared/webauthn/` with 12 tests and Wasm support.
- Implemented all six `remy-id` authorization controls and replaced four server handler stubs (`authorize`, `list_sessions`, password reset, KV-backed `PendingSignInStore` social login) in `foundation_auth` (fixes Issues #3066 and #3067).
- Fixed Cloudflare D1 batch SQL statement splitting and binary blob decoding, added D1 session bookmarks, added atomic Durable Object `take` and `insert_if_absent_async` in `foundation_db`, and enabled Wasm compilation for `foundation_cedar` (fixes Issues #3068 and #3069).
- Created `backends/foundation_email` with `MemoryEmailSender`, Cloudflare Workers `send_email` binding, Cloudflare REST API sender, and Amazon Web Services (AWS) Simple Email Service (SES) v2 sender, wired into `ci/packages.toml`.
- Updated `backends/foundation_auth/examples/cf-login-app/` to remove D1 workarounds, support passkey-first and password-first bidirectional account credential flows on `/dashboard`, enable HTML auto-escaping, pass Miniflare end-to-end tests, and deploy live at `https://cf-login-app.trinoxf.workers.dev` (Version `d0135213-0ac2-412c-905a-7e5cef7cb9d3`).
- Completed earlier domain groundwork: [discovery records](discovery/index.md), [story map](stories/context-map.md), [GOAL.md](GOAL.md), [RELEASE.md](RELEASE.md), and story specifications for `00-platform-ownership`, `02-company-access`, and `03-company-application-sign-in`.

## Next

- Wave 2: Move `argon2` to shared dependencies, gate native HTTP server adapters for Wasm, replace `webauthn-rs` in `WebAuthnService` with `shared::webauthn`, refactor `ProviderCrypto` for injected keys, wire `social_callback` to `ProvisioningService`, mount `provider_admin` behind admin policy, add `oauth_clients.allowed_audiences` migration, and wire `foundation_email` into magic link, email OTP, password reset, and Time-Based One-Time Password (TOTP) routes.
- Wave 3: Implement multi-tenancy stories `00-platform-ownership`, `02-company-access`, and `03-company-application-sign-in` with `#[scenario]` executable specifications and protocol drivers.
- Wave 4: Build a new end-to-end multi-tenant showcase application and user interface (UI) under `backends/foundation_auth/examples/` with service and UI acceptance tests on Cloudflare Workers.
- Map `backends/foundation_auth` feature flags for GitHub Issue #1549 in `tasks/01-map-the-feature-matrix/task.md`.

## Blockers

- None.

## Last check report

- Check: Wave 1 verification (`verify-wave1` + `fix-wave1-polish` + live browser check)
- Result: pass
- Evidence:
  - `cargo fmt -p foundation_email -p foundation_auth -p foundation_db -p foundation_cedar -- --check` exits 0.
  - `foundation_email` 16/16 passed; `foundation_db` 32/32 passed; `foundation_cedar` 25/25 passed; `foundation_auth` `webauthn_tests` 12/12, `auth_manager_tests` 22/22, `auth_primitives_tests` 15/15, `client_auth` 25/25, `credential_store_tests` 5/5, `foundation_auth_tests` 262/262 passed (including all 3 `integration::auth_security::session` tests after raising debug Argon2 timeout to 180000 ms).
  - `cargo clippy -- -D warnings` and `wasm32-unknown-unknown` checks exit 0 across all four crates.
  - `cf-login-app` Miniflare `node test.mjs` exits 0 and live browser checks on `https://cf-login-app.trinoxf.workers.dev` pass with zero console errors.
