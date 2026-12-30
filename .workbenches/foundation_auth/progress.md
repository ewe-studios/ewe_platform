# Progress

Updated: 2026-12-30

## Active unit

Wave 3: Multi-tenancy workbench stories (`00-platform-ownership`, `02-company-access`, `03-company-application-sign-in`) with `ewe_specs` executable specifications and `foundation_cedar` authorization.

## Current step

Wave 2 is complete and verified across `foundation_db`, `foundation_email`, and `foundation_auth`.
Wave 3 starts next to add multi-tenancy database migrations and implement stories `00-platform-ownership`, `02-company-access`, and `03-company-application-sign-in`.

## Done

- Moved `specifications/98-foundation-auth-platform/` into `.workbenches/foundation_auth/`.
- Completed `tasks/02-external-auth-and-secrets-research` with owner-approved research note `research/01-external-auth-and-secrets-research.md`.
- Wave 1 (commit `6cfedc587d8a408713b2922802cecfd8cb130c31`, closed Issues `#3065` through `#3069`):
  - Added `passkeys` migration (`029`/`0022`/`0002`), pure-Rust Web Authentication (WebAuthn) verifier, six `remy-id` production controls, four server handler fixes, Cloudflare D1 SQL batch splitter and BLOB decoder, D1 session bookmarks, Durable Object atomic `take`/`insert_if_absent_async`, `foundation_cedar` WebAssembly (Wasm) support, `foundation_email` crate, and live `cf-login-app` passkey/password bidirectional flows (`https://cf-login-app.trinoxf.workers.dev`, Version `d0135213-0ac2-412c-905a-7e5cef7cb9d3`).
- Wave 2:
  - Added `oauth_clients.allowed_audiences` migration (`030`/`0023`/`0003`) in `foundation_db` and persisted it in `foundation_auth/src/server/storage.rs`.
  - Unblocked the full `foundation_auth` OpenID Connect (OIDC) server core on `wasm32-unknown-unknown` (`--no-default-features --features server,wasm,webauthn`), moved `argon2` to shared dependencies, gated native HTTP adapters, and added the Wasm check to `ci/packages.toml`.
  - Replaced `webauthn-rs` and vendored OpenSSL with pure-Rust `crate::shared::webauthn` in `WebAuthnService` across native and Wasm.
  - Added `ProviderCrypto::from_key_bytes`, fixed `ProvisioningService` timestamps and `password_hash`, wired `social_callback` through `ProvisioningService`, and mounted six `/auth/v1/admin/providers` routes behind `Admin { allow_bearer: false }`.
  - Wired `foundation_email::EmailSender` into `IdpHandlerCore`, `IdpServer`, and `IdpConfig` for magic link login (`/auth/v1/magic-link/*`), 6-digit email one-time passcode (OTP) login (`/auth/v1/email-otp/*`), and password reset delivery.
  - Fixed `dead_code` lint on `validate_http_origin` in `foundation_email/src/providers/http.rs` under `--no-default-features`.
- Completed Wave 3 technical planning (`wave3-planner`) across stories `00-platform-ownership`, `02-company-access`, and `03-company-application-sign-in`.

## Next

- Wave 3: Add multi-tenancy migrations (`super_admin` singleton, `tenants`, `tenant_user_links`, `tenant_owner` singleton, `tenant_memberships`, `tenant_invitations`) in `foundation_db`, add `foundation_cedar` + `ewe_specs` to `foundation_auth`, and implement stories `00-platform-ownership`, `02-company-access`, and `03-company-application-sign-in` with `#[scenario]` executable specifications and protocol drivers.
- Wave 4: Build a new end-to-end multi-tenant showcase application and user interface (UI) under `backends/foundation_auth/examples/` with service and UI acceptance tests on Cloudflare Workers and live browser verification.
- Map `backends/foundation_auth` feature flags for GitHub Issue #1549 in `tasks/01-map-the-feature-matrix/task.md`.

## Blockers

- None.

## Last check report

- Check: Wave 2 verification (`verify-wave2`)
- Result: pass
- Evidence:
  - `cargo fmt -p foundation_email -p foundation_auth -p foundation_db -- --check` exits 0.
  - `cargo clippy -p foundation_email --no-default-features -- -D warnings`, `cargo clippy -p foundation_email --all-targets -- -D warnings`, and `cargo clippy -p foundation_auth --all-targets --features server-test -- -D warnings` exit 0.
  - `wasm32-unknown-unknown` checks exit 0 for `foundation_auth` (`server,wasm,webauthn`), `foundation_email` (`wasm,wasm-cf-binding,aws-ses`), and `foundation_db` (`wasm,workers-rs,do-sql`).
  - `foundation_email` 16/16, `foundation_db` migrations 55/55, `webauthn_tests` 12/12, `wave2` 7/7, and `hardening` 11/11 pass; `./target/uat/foundation-ci plan` exits 0.
