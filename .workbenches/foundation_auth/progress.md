# Progress

Updated: 2027-01-02

## Active unit

This workbench jointly owns `foundation_auth` and `foundation_secrets`.
Waves 1 through 4 are merged into `master` via Pull Request (PR) `#3064`.
Waves 5 through 11, Gap C (`DelegatedAdmin`), Gap D (Release 02), workspace `binaries/` thin wrappers, `Sandboxfile` `NAME`/`VAR`, passkey auto-device-name detection, live Cloudflare Edge checks, and all Critical and High adversarial security fixes are complete on `origin/foundation_auth`.

## Current step

Fresh Release 01 verification passed across Stories `00-platform-ownership`, `02-company-access`, and `03-company-application-sign-in`.
All three stories are ready for closure via `letsagent.py story close --verified` while the workbench stays open for the next goal.

## What we were working on

- Closing `ai-sdk-and-protocol-providers` (`edc41a2502`), fixing carried-over issue `#3080` (`b723c48f20`), and running the live Cloudflare Access check for the Artificial Intelligence (AI) Worker (`db44b04e4c`).
- Completing Wave 10: `foundation_secrets::SecretBag`, `ewe_sandbox` manifest auto-discovery with `D1`/`SERVICE`/`NAME`/`VAR` (`Sandboxfile`-only, zero `wrangler.toml` on all 4 auth Workers), three-Worker hybrid stack (`auth-core`, `web-ui`, `acme-app`) with `AuthStateDo`, and live Cloudflare Edge verification (`cf-multitenant-auth-app` and `cf-hybrid-auth-stack`, with real `SEND_EMAIL` `auth@ewetumo.com` magic link and email one-time passcode (OTP) delivery).
- Implementing Gap C (`DelegatedAdmin` with migration `032`, Cedar policies, 70 executable scenarios; `145/145` `multitenancy_specs`) and Gap D (Release 02).
- Adding passkey auto-device-name detection across `cf-multitenant-auth-app` and `cf-login-app`.
- Refactoring workspace binaries into thin `binaries/` wrappers (Groups 1 through 3), retiring `agent_sandbox`, and updating Continuous Integration (CI) and scripts.
- Fixing all 5 Critical and 8 High findings from the fresh adversarial review and tracking Medium and Low items in `#3109` (plus `#3093`, `#3102`, `#3104`).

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

- **Gap C — Delegated multi-tenant administrator (`DelegatedAdmin`) (approved)**:
  - **Scope**: `SuperAdmin` assigns `DelegatedAdmin` to one tenant, several tenants, or all tenants, and updates, lists, or revokes assignments.
  - **Tenant boundary**: Inside assigned active tenants, `DelegatedAdmin` views members, invites or removes `Member` and `Admin`, manages `Member` and `Admin` roles, and reads, creates, updates, or deletes tenant apps while each tenant's local access rules govern actions inside that tenant.
  - **Denials and boundaries**: Denied outside assigned scope and inside suspended tenants. Cannot self-escalate, edit local tenant access rules, access the instance administration app, grant, update, list, or revoke `DelegatedAdmin` or `SuperAdmin`, harm `TenantOwner`, `SuperAdmin`, or a peer `DelegatedAdmin`, or perform `SuperAdmin`-only actions (platform setup, signing keys, secrets vault, global identity providers, create, delete, suspend, or reactivate tenants, or appoint or transfer `TenantOwner`). Non-`SuperAdmin` users cannot grant, update, list, or revoke `DelegatedAdmin`.
  - **Release placement**: Release 01 (Story `02-company-access`), implemented with Cedar policies plus local tenant memberships.
- **Gap D — Release 02 boundary (approved)**:
  - Phone sign-in and enterprise compliance evidence move to Release 02 (outside Release 01).

## Open decisions (confirm with owner before implementing)

None.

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
  - Added production docs (`README.md`, `thinking-and-deployment-guide.md`, `production-guide.md`) and Rule 20 sandbox guide (`backends/foundation_sandbox/docs/guides/cloudflare/how-to-deploy-secrets-vault-cloudflare.md`).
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

- Closed `ai-sdk-and-protocol-providers` (`edc41a2502`), fixed carried-over issue `#3080` (`b723c48f20`), logged follow-up issue `#3093` (`severity: low`), and completed the live Cloudflare Access check for the AI Worker (`db44b04e4c`, updated [how-to-deploy-ai-js-providers-cloudflare.md](../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-deploy-ai-js-providers-cloudflare.md)).
- Wave 10 (`SecretBag`, `ewe_sandbox` `Sandboxfile`-only deploy, three-Worker hybrid stack, and live Cloudflare Edge verification):
  - Implemented `foundation_secrets::SecretBag` (`c144a11dea`) and hardened `http://` loopback validation and fail-closed partial Tier 2 config (`29/29` `foundation_secrets` tests, Clippy zero warnings, Wasm check passes).
  - Added `foundation_sandbox` `secrets.toml` and `secrets.yaml` auto-discovery plus `D1`, `SERVICE`, `NAME`, and `VAR` directives (`45de693e18`, `f19b661ee3`), removing `wrangler.toml` from all 4 auth example Workers.
  - Built the three-Worker hybrid stack (`auth-core`, `web-ui`, `acme-app`) with SQLite-backed `AuthStateDo` (`9825c3097f`) and verified live Cloudflare Edge deployments for `cf-multitenant-auth-app` and `cf-hybrid-auth-stack`, including real `SEND_EMAIL` `auth@ewetumo.com` magic link and email OTP delivery.
- Wave 11 documentation and scenario parity checks:
  - Fixed all broken links in `checks/03-scenario-parity/check.md` and `research/01-external-auth-and-secrets-research.md`: `checks/02-docs/check.py` passes (`0` problems).
  - Aligned Stories `00`, `02`, and `03` with `checks/03-scenario-parity/check.py` (`7` feature files, `0` problems).
- Gap C (`DelegatedAdmin`) and Gap D (Release 02):
  - Added database migration `032` (`0025` SQLite, `0005` PostgreSQL) creating `delegated_admins`, `delegated_admin_tenants`, and `tenant_apps`.
  - Implemented `DelegatedAdminService`, `SqlDelegatedAdminService`, tenant lifecycle rename/delete/reactivate, local Cedar access rules, and HTTP routes with 70 executable `#[scenario]` tests (`145/145` live `multitenancy_specs`).
  - Logged pre-existing `foundation_db` test warning as issue `#3102` (`severity: low`).
- Passkey auto-device-name detection (`af48b62dbd`):
  - Added browser and Operating System (OS) passkey device-name detection across `cf-multitenant-auth-app` and `cf-login-app`.
- Workspace `binaries/` thin-wrapper refactor (`bf7983742e`, `f96d422757`):
  - Moved Group 1 through Group 3 workspace binaries into thin `binaries/` wrappers, retired `agent_sandbox`, and updated CI workflows and scripts.
- Fresh adversarial security review:
  - Fixed all 5 Critical and 8 High findings across the three-Worker hybrid auth stack (`c9bf752b0d`), tenant Cedar rule preservation across `suspend_tenant` and `reactivate_tenant`, linked `TenantOwner` local-rule access, `has_delegated_scope_for` active-status enforcement, and `SecretBag` `http://` loopback and partial Tier 2 fail-closed checks.
  - Tracked remaining Medium and Low findings in issue `#3109` (alongside `#3093`, `#3102`, and `#3104`).

## What is left to do and what we will do

- Close Stories `00-platform-ownership`, `02-company-access`, and `03-company-application-sign-in` via `letsagent.py story close --verified`.
- Keep the `foundation_auth` workbench open for the next goal discussion with the owner.
- Configure live Google, Facebook, and X OAuth provider credentials as an external environment step when ready.

## Blockers

None.

## Last check report

- Check: Fresh Release 01 verification pass for Stories `00-platform-ownership`, `02-company-access`, and `03-company-application-sign-in` (2027-01-02)
- Result: pass
- Evidence:
  - Merged `origin/master` (`dbe25c7115`) cleanly into `foundation_auth`.
  - Replaced three `eprintln!` calls in `backends/foundation_auth/src/server/services/pow_service.rs` with `tracing::warn!` and applied `cargo fmt`.
  - `letsagent.py story verify` exits `0` with `missing: []` for `00-platform-ownership`, `02-company-access`, and `03-company-application-sign-in`.
  - `python3 -B .workbenches/foundation_auth/checks/02-docs/check.py .workbenches/foundation_auth` exits `0` (`57 files; 0 problems`).
  - `/tmp/ts-venv/bin/python3 -B .workbenches/foundation_auth/checks/03-scenario-parity/check.py .workbenches/foundation_auth` exits `0` (`7 feature files; 0 problems`).
  - `cargo fmt --check -p foundation_auth -p foundation_secrets` exits `0`.
  - `cargo clippy --offline --no-deps -p foundation_auth --features server-test --all-targets -- -D warnings` exits `0`.
  - `cargo clippy --offline --no-deps -p foundation_secrets --all-targets -- -D warnings` exits `0`.
  - `cargo test --offline -p foundation_auth --profile uat --test multitenancy_specs --features server-test` exits `0` (`146 passed; 0 failed; 0 ignored`).
  - `cargo test --offline -p foundation_secrets` exits `0` (`29 passed; 0 failed; 0 ignored`).
  - `cargo check --offline -p foundation_auth --target wasm32-unknown-unknown --no-default-features --features "server,wasm,webauthn"` exits `0`.
  - Telemetry check passes: `146` `tracing` sites in `backends/foundation_auth/src/`, `44` in `backends/foundation_secrets/src/`, and `0` ad-hoc `println!`, `eprintln!`, or `dbg!` calls in library code.
  - Live Cloudflare Edge deployments (`ewe_sandbox deploy --host promise-demo`): `https://cf-multitenant-auth-app.trinoxf.workers.dev` (receipt `1b5b88954ed6`, 32 migrations, owner-verified Platform Owner Setup), `https://cf-hybrid-auth-core.trinoxf.workers.dev`, `https://cf-hybrid-web-ui.trinoxf.workers.dev`, and `https://cf-hybrid-acme-app.trinoxf.workers.dev`.
  - Live `SEND_EMAIL` (`auth@ewetumo.com`) verified for ownership setup email, magic link, and email OTP (`delivery_status: "sent"`).
  - Live desktop (`1440x900`) and mobile (`390x844`) browser checks passed with `0` console errors, `0` page errors, and `0` horizontal overflow.
  - Live Google, Facebook, and X provider credentials remain an external configuration item while loopback mock OAuth and OIDC End-to-End (E2E) tests pass.
