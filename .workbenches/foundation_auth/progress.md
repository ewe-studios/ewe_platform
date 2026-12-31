# Progress

Updated: 2026-12-31

## Active unit

This workbench jointly owns `foundation_auth` and `foundation_secrets` for a seamless handover to a new conversation.
Waves 1 through 4 are merged into `master` via Pull Request (PR) `#3064`.
Waves 5 through 9 are verified, pushed to `origin/foundation_auth`, and open in PR `#3090`.

## Current step

Branch `foundation_auth` merges cleanly with `origin/master` (`7ca01a34a0`) and Pull Request (PR) `#3090` is conflict-free and ready for merge.
A new conversation owns Waves 10 and 11 across both `foundation_auth` and `foundation_secrets`.

## What we were working on

- Merging `foundation_secrets` and `foundation_auth` Waves 5 through 9 cleanly into `master` via PR `#3090`.
- Closing the remaining `GOAL.md` and `RELEASE.md` Release 01 gaps across `foundation_auth`, `foundation_secrets`, `foundation_email`, and `ewe_sandbox`.
- Designing the runtime secret boundary (`SecretBag` and automatic `ewe_sandbox` manifest discovery) so every service uses its local co-deployed `foundation_secrets` vault.

## Locked decisions (ready for implementation)

- **Gap A — Three-Worker hybrid runtime (approved)**:
  1. **Auth Core API Worker with SQLite Durable Objects (DOs)**: Headless `foundation_auth` OpenID Connect (OIDC) and authentication Application Programming Interface (API) plus `AuthStateDo` and per-project `SecretsVaultDo`. Sole owner of Cloudflare D1 and `SEND_EMAIL`.
  2. **Thin Zero-Database Web User Interface (UI) Worker**: Serves `/setup`, `/login`, `/register`, and `/dashboard` with zero database bindings and calls Worker 1 over Hypertext Transfer Protocol (HTTP) or Service Binding.
  3. **Independent Tenant Product App Worker (`acme-app`)**: Separate Worker with zero platform bindings proving cross-origin OIDC Authorization Code with Proof Key for Code Exchange (PKCE), JSON Web Key Set (JWKS) token verification, authorization-code replay rejection, pending sign-in survival across `AuthStateDo` restart, and tenant/admin isolation.
- **`foundation_secrets::SecretBag` precedence (approved)**:
  1. **Primary on Cloudflare**: Bind `SECRETS_VAULT` through a Service Binding to the project's local co-deployed `foundation_secrets` DO beside the service.
  2. **Fallback**: Use a scoped vault token over authenticated Hypertext Transfer Protocol Secure (HTTPS) on non-Cloudflare hosts or when no Service Binding exists.
  3. **Deploy-time environment fallback**: Read injected environment variables when no vault binding or token is configured.
  4. **Memory safety**: Store secrets in a `ZeroizeOnDrop` map with redacted `Debug` output, support live refresh, and fail closed when a required manifest key is missing.
- **`ewe_sandbox` manifest auto-discovery (approved)**: Discover `secrets.toml` or `secrets.yaml` beside `Sandboxfile` automatically at deploy time with zero manual `include_str!` calls.
- **Permanent deployment and security rules**:
  - Deploy all Cloudflare Workers through `ewe_sandbox` only, never direct `wrangler deploy`.
  - Keep zero plaintext secrets and zero hardcoded secret defaults in `wrangler.toml`, Rust source files, or the main database.
  - Never modify or delete `~/.userenv`; `foundation-secrets import-env` reads it in read-only mode only.
  - Active Cloudflare Account ID is `88ed2dbb1a668225d78a1fac7fc34d40`, and active Cloudflare Email Sending sender is `auth@ewetumo.com`.

## Open decisions (confirm with owner before implementing)

- **Gap C (Delegated multi-tenant administrator, `GOAL.md#L20-L23`)**: Confirm whether delegated administrator scope (one tenant, several tenants, or `all_tenants`) uses Cedar policies plus local tenant memberships and ships in Release 01.
- **Gap D (Release boundary)**: Confirm release placement for phone sign-in and enterprise compliance evidence.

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
- Wave 9 (Google, Facebook, and X social providers, Issue `#3086` fix, and personal vault deploy guide):
  - Registered `GET /auth/v1/magic-link/verify` in `foundation_auth` and added a scanner-safe `302` redirect to `/setup` or `/login` in `cf-multitenant-auth-app`.
  - Added built-in Google, Facebook, and X OAuth 2.0 and OpenID Connect (OIDC) presets, `UpstreamIdentityProvider`, public `GET /auth/v1/social/providers`, and single-use callback routes.
  - Added loopback mock OAuth and OIDC end-to-end tests (`tests/social_providers_e2e.rs`) and Miniflare service and User Interface (UI) tests for social login buttons.
  - Added `backends/foundation_secrets/docs/deploy-personal-vault-cloudflare.md` with exact `ewe_sandbox` commands and non-destructive `import-env` steps.
  - Verified fresh across `foundation_auth`, `cf-multitenant-auth-app`, WebAssembly (Wasm) builds, and `foundation-ci plan` (`verify-wave9`, 9 of 9 checks pass).

## What is left to do and what we will do

### Wave 10 — Three-Worker hybrid, `SecretBag`, and `ewe_sandbox` deployment
1. Implement `foundation_secrets::SecretBag` (`ZeroizeOnDrop` map, redacted `Debug`, live refresh, fail closed) using Service Binding first on Cloudflare and scoped vault token as fallback.
2. Add automatic `secrets.toml` and `secrets.yaml` discovery beside `Sandboxfile` inside `ewe_sandbox deploy` (no manual `include_str!`).
3. Build the approved three-Worker hybrid (`Auth Core API + AuthStateDo + SecretsVaultDo`, `Zero-DB Web UI Worker`, and `Independent Tenant Product App Worker`).
4. Verify all `RELEASE.md` gates: cross-origin OIDC Authorization Code with PKCE, JWKS verification, auth-code replay rejection, `AuthStateDo` restart persistence, and cross-tenant isolation.
5. Build `ewe_sandbox` from `backends/foundation_sandbox` (with native `Binding::SendEmail`) and deploy the personal `foundation_secrets` Worker plus the three-Worker auth stack via `ewe_sandbox deploy`.

### Wave 11 — Gap C, scenario parity, live social credentials, and story closure
1. Confirm Gap C and Gap D with the owner, update affected stories and plans, and implement delegated multi-tenant administrator support if included in Release 01.
2. Fix `checks/03-scenario-parity` gaps:
   - Add `#[scenario]` methods in `backends/foundation_auth/tests/multitenancy/story_00_ownership.rs` for the nine new Story 00 scenarios and declare step methods directly instead of `Deref`.
   - Remove `Background:` blocks and inline `rust` code fences from Stories 02 and 03 feature files so `03-scenario-parity/check.py` passes.
   - Repair pre-existing broken links in `checks/03-scenario-parity/check.md` and `research/01-external-auth-and-secrets-research.md`.
3. Store real Google, Facebook, and X provider credentials inside the project `foundation_secrets` vault and verify live Cloudflare Edge social sign-in end to end.
4. Run live desktop (`1440x900`) and mobile (`390x844`) browser verification plus live `auth@ewetumo.com` email delivery across the deployed three-Worker stack.
5. Run `letsagent story verify` and `letsagent story close --verified` for Stories `00-platform-ownership`, `02-company-access`, and `03-company-application-sign-in`.

### Carried over from closed workbench `ai-sdk-and-protocol-providers`
1. Fix and close GitHub issue `#3080` for the pre-existing Clippy warning in [file_tools_tests.rs](../../backends/foundation_ai/tests/tools/file_tools_tests.rs#L548).
2. Run live Cloudflare Access validation for `backends/foundation_ai_js_providers/examples/cloudflare_worker` with `ewe_sandbox` after Wave 10 updates. Update [how-to-deploy-ai-js-providers-cloudflare.md](../../backends/foundation_sandbox/docs/guides/how-to-deploy-ai-js-providers-cloudflare.md).

## Blockers

- None.

## Last check report

- Check: Post-merge verification against `origin/master` (`7ca01a34a0`) for PR `#3090`
- Result: pass
- Evidence:
  - `cargo test -p foundation_secrets --all-features` passes (`30/30`), and Clippy (`-D warnings`) exits 0.
  - `cargo test -p foundation_email` passes (`16/16`).
  - `foundation_auth` tests pass (`multitenancy_specs` `63/63`, `social_providers_e2e` `6/6`, `auth_primitives_tests` `15/15`, `authorization_tests` `6/6`).
  - `foundation_deployment_cloudflare` passes (`104/104`) and `foundation_sandbox` deploy, sandboxfile, workload build, and authority tests pass (`65/65`).
  - `foundation_ci` passes (`107/107` tests and `plan`), and WebAssembly (Wasm) checks for `foundation_auth` and `foundation_secrets` exit 0.
