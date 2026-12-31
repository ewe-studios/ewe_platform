# Progress

Updated: 2026-12-31

## Active unit

Waves 1 through 7 are complete and verified.
Wave 8 closes Story 00 specification gaps, updates Story 02 and Story 03 technical plans, and audits release readiness.

## Current step

Story 00 specification updates, Story 02 and Story 03 plan updates, Learning `L11`, and the remaining gaps audit are recorded.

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
- Wave 7 (live Cloudflare Edge checks and `foundation-secrets` CLI smoke verification):
  - Verified `cf-login-app.trinoxf.workers.dev` on `/`, `/login`, and `/register` via live HTTP and browser checks. Recorded zero console or network errors, and confirmed separated passkey and password forms.
  - Verified `cf-multitenant-auth-app.trinoxf.workers.dev` on `/` via live HTTP and browser checks. Recorded `7/7` initial Application Programming Interface (API) requests at HTTP 200, zero console or network errors, `D1 OK (31 migrations)`, hidden `SuperAdmin` badge while signed out, `platform/ownership` at `OPEN`, HTTP 200 on `/api/demo/outbox` and `/api/demo/audit`, and HTTP 401 on unauthenticated `/auth/v1/tenants`.
  - Ran the `foundation-secrets` CLI live smoke test across `vault create`, `import-env --emit-manifest`, `vault copy`, `vault list`, `vault list-secrets`, `vault get`, `export --format wrangler-bulk`, `run` output redaction, and `vault audit`.
  - Fixed `import-env --emit-manifest` for vaults with `environment = "shared"` in both TOML and YAML emitters, and verified `SecretManifest::parse` and `manifest check` pass without errors.
- Wave 8 (Story 00 gap closure, Story 02 and Story 03 plan sync, and Learning `L11`):
  - Updated Story 00 (`STORY.md`, `features/00-establish-the-platform-owner.md`, and `core.md`) with the mandatory `/setup` web gate and fail-closed owner checks.
  - Added `foundation_secrets` vault pointers, SuperAdmin-only `/api/demo/outbox` (`401` / `403` / `200`), `Binding::SendEmail` delivery, `ewe_sandbox` deployment, and central admission rules.
  - Updated Story `02-company-access` and Story `03-company-application-sign-in` technical plans (`core.md`) with `ewe_sandbox`, vault pointers, `Binding::SendEmail`, and outbox rules.
  - Recorded Learning `L11` in `learnings.md` with the Story 00 drift root causes and permanent fail-closed rules.

## Next

- Close the remaining `GOAL.md`, `RELEASE.md`, and `03-scenario-parity` gaps before running `letsagent story verify` and `letsagent story close`.
- Deploy `backends/foundation_secrets/worker/` and `backends/foundation_auth/examples/cf-multitenant-auth-app/` to Cloudflare Edge through `ewe_sandbox`.

## Blockers

- None.

## Last check report

- Check: Wave 7 live Cloudflare Edge checks and `foundation_secrets` shared-manifest fix verification
- Result: pass
- Evidence:
  - Live HTTP and browser checks pass on `cf-login-app.trinoxf.workers.dev` (`/`, `/login`, `/register`) and `cf-multitenant-auth-app.trinoxf.workers.dev` (`/`).
  - Live `foundation-secrets` CLI smoke test passes across vault management, bulk import, manifest emission, export, redaction, and audit.
  - `cargo fmt -p foundation_secrets -- --check`, `cargo test -p foundation_secrets --all-features`, and `cargo clippy -p foundation_secrets --all-targets --all-features -- -D warnings` pass.
