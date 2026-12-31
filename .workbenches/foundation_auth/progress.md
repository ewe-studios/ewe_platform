# Progress

Updated: 2026-12-31

## Active unit

Waves 1 through 6 are complete and verified locally.
Wave 7 live Cloudflare Edge deployment and operator verification remain next.

## Current step

Documentation sync and Wave 5–6 verification wrap-up are in progress ahead of Wave 7 live Cloudflare Edge checks.

## Done

- Moved `specifications/98-foundation-auth-platform/` into `.workbenches/foundation_auth/`.
- Completed `tasks/02-external-auth-and-secrets-research` with owner-approved research note `research/01-external-auth-and-secrets-research.md`.
- Wave 1 (commit `6cfedc587d8a408713b2922802cecfd8cb130c31`, closed Issues `#3065` through `#3069`):
  - Added `passkeys` migration (`029`/`0022`/`0002`), pure-Rust Web Authentication (WebAuthn) verifier, six `remy-id` production controls, four server handler fixes, Cloudflare D1 Structured Query Language (SQL) batch splitter and BLOB decoder, D1 session bookmarks, Durable Object (DO) atomic `take`/`insert_if_absent_async`, `foundation_cedar` WebAssembly (Wasm) support, `foundation_email` crate, and live `cf-login-app` passkey/password bidirectional flows (`https://cf-login-app.trinoxf.workers.dev`, Version `d0135213-0ac2-412c-905a-7e5cef7cb9d3`).
- Wave 2 (commit `9adbfaf5a4548186034184d91e747355791573a1`):
  - Added `oauth_clients.allowed_audiences` migration (`030`/`0023`/`0003`) and storage persistence.
  - Unblocked the full `foundation_auth` OpenID Connect (OIDC) server core on `wasm32-unknown-unknown`, replaced `webauthn-rs` and OpenSSL with `crate::shared::webauthn`, fixed `ProviderCrypto` and `ProvisioningService`, mounted six `/auth/v1/admin/providers` routes, and wired `foundation_email::EmailSender` into magic link, email one-time passcode (OTP), and password reset delivery.
- Wave 3 (commit `7552894d5d3773317d8addc3cf4860cd133ee2cc`):
  - Added multi-tenancy and `cedar_policies` migration (`031`/`0024`/`0004`) in `foundation_db`.
  - Implemented all six multi-tenancy modules (`ownership`, `company_access`, `manage_company_members`, `accept_company_invitation`, `application_sign_in`, `company_account_boundaries`), `tenant_cedar`, 13 mounted Hypertext Transfer Protocol (HTTP) routes, and 62 passing `ewe_specs` `#[scenario]` executable specifications across Stories `00-platform-ownership`, `02-company-access`, and `03-company-application-sign-in`.
- Wave 4 (commit `86fd516fa9`):
  - Created `backends/foundation_auth/examples/cf-multitenant-auth-app/` running `IdpHandlerCore` directly on Cloudflare Workers + D1 (`D1WasmStorage`, `D1KvStore`, `D1CapturedEmailSender`, `SqlAuditSink`, 31 `DB_CORE` migrations, `foundation_cedar`, `foundation_email`).
  - Built an interactive User Interface (UI) (`templates/index.html`) exercising password auth, passkeys, magic link, email OTP, Time-Based One-Time Password (TOTP) Multi-Factor Authentication (MFA), password reset, OIDC discovery/JWKS, platform ownership claim, multi-tenant lifecycle, sole `TenantOwner` transfer, invitations, Cedar authorization tester, Captured Email Inbox, and Live Audit Log.
  - Verified `test_service.mjs` (`10/10`), `test_ui.mjs` (`5/5`), and live Cloudflare deployment (`https://cf-multitenant-auth-app.trinoxf.workers.dev`, Version `6eeb6078-7fb9-479d-af5c-5dfdf2631e40`).
- Wave 5A (`foundation_secrets` crate extraction):
  - Extracted generic sealing, Key Encryption Key (KEK), Key Management Service (KMS), `WebCryptoSealer`, and `KeyStore` modules from `foundation_auth` into `backends/foundation_secrets`. Wired `foundation_auth` to depend on `foundation_secrets`.
  - Added `VaultMigration`, Durable Stream audit, `Selected` empty-allowlist revocation, YAML Ain't Markup Language (YAML) manifest injection, `StreamingRedactor`, and `SecretsServiceHandler` (`16/16` `foundation_secrets` tests, `79/79` `foundation_auth` tests).
- Wave 5B (Tom's Obvious, Minimal Language (TOML) manifests and private Worker example):
  - Added TOML manifest support, `wrangler secret bulk` / `iter_secret_pairs` deploy export helpers, Service-Binding request/response helpers, and `examples/cf-private-secrets-worker` (`19/19` `foundation_secrets` tests, `9/9` `test_service_binding.mjs`).
- Wave 5C (isolated named vaults per environment):
  - Added `secret_vault_<safe_name>` SQL tables, per-vault KEKs, `environment` locks, vault-scoped tokens, mandatory `vault` bindings in TOML/YAML manifests, and `/internal/vaults/:vault/*` routes (`20/20` `foundation_secrets` tests, `10/10` `test_service_binding.mjs`).
- Wave 5D (`foundation_secrets::worker`, `clap` 4.6 Command-Line Interface (CLI), and Rule 20 guide):
  - Added reusable `VaultRegistryDo`, `SecretsVaultDo`, and `SecretsEdgeRouter` in `backends/foundation_secrets/src/worker/mod.rs` under the `worker` feature (matching `foundation_promise::worker`).
  - Added thin `backends/foundation_secrets/worker/` crate (`Sandboxfile`, `Sandboxfile.wrangler`, `wrangler.toml` with `workers_dev = false`, zero D1 bindings, and SQLite `DO` migrations) with `test_do_vault.mjs` (`9/9` Miniflare SQLite `DO` tests pass).
  - Built `clap` 4.6 `foundation-secrets` CLI binary (`manifest check`, `import-env`, `run`, `export`, and `vault` subcommands). Supports remote `--url` Hypertext Transfer Protocol Secure (HTTPS), `--owner-token-env`, `--token-env`, `--cf-access-client-id`, `--cf-access-client-secret`, and `--cf-access-jwt`, passing `29/29` `foundation_secrets` tests.
  - Added production docs (`README.md`, `thinking-and-deployment-guide.md`, `production-guide.md`) and Rule 20 sandbox guide (`backends/foundation_sandbox/docs/guides/how-to-deploy-secrets-vault-cloudflare.md`).
- Wave 6 (`task-01` feature matrix and story technical plans):
  - Completed `tasks/01-map-the-feature-matrix/feature-map.md` and `check.py` (passes for 20 features and 3 `wasm-runs`). Updated `WORKBENCH.md` runtime to `Valtron`, and created 6 story technical plans under `stories/{00,02,03}/plans/technicals/` mapping all 61 `#[scenario]` tests.

## Next

- Wave 7 live checks: deploy `backends/foundation_secrets/worker/` to Cloudflare Edge with `ewe_sandbox`, and test live `foundation-secrets import-env`. Obtain owner review on live demos and PR #3064, and run `letsagent story close` checks.

## Blockers

- None.

## Last check report

- Check: Wave 5D and Wave 6 local verification (`foundation_secrets` CLI suite, Miniflare SQLite `DO` suite, `task-01` feature map)
- Result: pass (Wave 7 live Cloudflare Edge deployment pending)
- Evidence:
  - `cargo test -p foundation_secrets --features cli` passes `29/29` tests.
  - `backends/foundation_secrets/worker/test_do_vault.mjs` passes `9/9` Miniflare SQLite `DO` acceptance tests.
  - `python3 .workbenches/foundation_auth/tasks/01-map-the-feature-matrix/check.py` exits 0 (`20` features and `3` `wasm-runs` verified).
