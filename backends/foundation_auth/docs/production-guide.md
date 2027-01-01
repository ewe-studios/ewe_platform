# foundation_auth Production Guide

## Glossary

| Term | Meaning |
| :--- | :--- |
| Cross-Site Request Forgery (`CSRF`) | Attack that tricks a browser into sending unintended authenticated mutations |
| Identity Provider (`IdP`) | Server that authenticates users and issues sessions or tokens |
| JSON Web Key Set (`JWKS`) | Public key set published at `/.well-known/jwks.json` for token verification |
| JSON Web Token (`JWT`) | Signed token format carrying claims and audience values |
| Key Encryption Key (`KEK`) | Master key protecting stored secrets or TOTP key material |
| Multi-Factor Authentication (`MFA`) | Second verification factor required after primary sign-in |
| One-Time Password (`OTP`) | Short-lived numeric verification code sent once by email |
| OpenID Connect (`OIDC`) | Identity layer over OAuth 2.0 providing discovery, tokens, and userinfo |
| Proof Key for Code Exchange (`PKCE`) | Code challenge extension that prevents authorization code interception |
| Proof of Work (`PoW`) | Challenge puzzle required before public registration when `dev_mode` is off |
| Request for Comments (`RFC`) | Internet standards specification document (such as RFC 6238 or RFC 8417) |
| Security Event Token (`SET`) | Signed RFC 8417 token announcing account disable or identifier changes |
| Structured Query Language (`SQL`) | Relational database query language used across SQLite, Turso, and D1 |
| Terms of Service (`ToS`) | Legal agreement gated during login when an active version is unaccepted |
| Time-Based One-Time Password (`TOTP`) | RFC 6238 authenticator code computed over 30-second steps |
| WebAssembly (`Wasm`) | Portable binary target used by Cloudflare Workers |
| Web Authentication (`WebAuthn`) | Browser passkey registration and assertion standard |

---

## Architecture

`IdpHandlerCore` runs identical route, policy, audit, and Cedar logic on both Cloudflare Workers (`Wasm`) and native Rust HTTP servers.

```mermaid
flowchart LR
  Client["Browser or API Client"] -->|"HTTP or HTTPS"| Runtime["Cloudflare Worker or Native HttpServer"]
  Runtime -->|"SimpleIncomingRequest"| Core["IdpHandlerCore"]
  Core -->|"RouteAccessPolicy + CSRF"| Policy["Default-Deny Gate"]
  Policy -->|"Pending Audit Gate"| Audit["SqlAuditSink (audit_logs)"]
  Core -->|"Users, Sessions, Tenants"| DB["D1 or Turso/SQLite (31 DB_CORE Migrations)"]
  Core -->|"Tenant and Report Policies"| Cedar["foundation_cedar (cedar_policies)"]
  Core -->|"Proofs, Links, OTP, Invites"| Email["foundation_email (EmailSender)"]
  Runtime -.->|"Optional Secret Fetch"| Secrets["foundation_secrets"]
```

*Caption: Request, policy, storage, email, and secret boundaries around `IdpHandlerCore`.*

---

## Quickstart

### Cloudflare Workers (`Wasm`)

Use the feature set verified in [cf-multitenant-auth-app/Cargo.toml](../examples/cf-multitenant-auth-app/Cargo.toml):

```toml
foundation_auth = { path = "../..", default-features = false, features = ["server", "wasm", "webauthn"] }
```

1. Bind a Cloudflare D1 database as `DB` in `wrangler.toml`.
2. Run all 31 `DB_CORE` migrations from `foundation_db::core::schema` on initialization:

```rust
let runner = MigrationRunner::from_static(&DB_CORE);
runner.run_async(&foundation_db::EmptyFs::new(), storage.as_ref()).await?;
```

3. Use a `KeyValueStore` whose `take_is_atomic()` returns `true`, such as D1 (`DELETE ... RETURNING`) or a Durable Object. `IdpServer::try_new` rejects non-atomic caches such as Workers KV unless `allow_non_atomic_cache` is set.
4. Set `session_key` (32+ bytes), `totp_keys` (`TotpKeyRing`), `allowed_origins`, `email_from`, and `platform_setup_secret` from Worker secrets.
5. Keep `dev_mode` as `false` in production so `POST /auth/v1/dev/register` stays disabled.

### Native Rust server

Enable the `server-native` feature (together with `turso` when using local SQLite/Turso storage) in [Cargo.toml](../Cargo.toml):

```toml
foundation_auth = { path = "../..", features = ["server-native"] }
```

1. Construct `IdpConfig::new(issuer_url, &ctx)?` with persistent `session_key`, `totp_keys`, and `allowed_origins`.
2. Build `IdpServer::try_new(config, storage, ctx)?` and call `start_sweeper(shutdown)` to remove expired cache challenges.
3. Start the server with `server.server("127.0.0.1:8080")` or call `server.into_handler_core()` for custom adapters.

---

## Production authentication methods

| Method | Primary routes | Implementation details |
| :--- | :--- | :--- |
| Password (Argon2id) | `POST /auth/v1/users/register`, `POST /auth/v1/oidc/authorize` | Enforces `PasswordPolicy` (default length 12, mixed case, digit, special, 5 failed attempts lock 15 minutes) |
| WebAuthn passkeys | `POST /auth/v1/webauthn/*`, `POST /auth/v1/passkey/login/*`, `DELETE /auth/v1/webauthn/{id}`, `PUT /auth/v1/webauthn/{id}` | Pure-Rust `ES256` and `EdDSA` verifier (`webauthn` feature); enforces clone counter checks and atomic cache consumption |
| Bidirectional passkey/password | `POST /auth/v1/passkey/login/*` and account password update | A passkey-first user can add a password later, and a password-first user can register a passkey and sign in either way |
| Magic link | `POST /auth/v1/magic-link/request`, `POST /auth/v1/magic-link/verify` | Single-use SHA-256 hashed tokens delivered by `EmailSender`; default TTL 900 seconds (`magic_link_ttl_seconds`) |
| 6-digit email `OTP` | `POST /auth/v1/email-otp/request`, `POST /auth/v1/email-otp/verify` | 6 decimal digits (`email_otp_length`), 600-second TTL, max 5 failed attempts (`email_otp_max_attempts`), single-use consumption |
| `TOTP` `MFA` | `POST /auth/v1/mfa/totp/enroll/start`, `POST /auth/v1/mfa/totp/enroll/confirm`, `POST /auth/v1/mfa` | RFC 6238 SHA-1 6-digit codes; secrets encrypted at rest with ChaCha20-Poly1305 using `TotpKeyRing` |
| Password reset | `POST /auth/v1/users/request_reset`, `PUT /auth/v1/users/{id}/reset` | Single-use reset code hashed in cache; default TTL 15 minutes (`password_reset_ttl`) |
| Social `OIDC` | `GET {prefix}/authorize?provider=...`, `GET {prefix}/callback` | PKCE and encrypted upstream client secrets via `ProviderService`; gates unaccepted `ToS` via `tos_page_url` or `206` |
| `OIDC` Provider | `{prefix}/.well-known/openid-configuration`, `/.well-known/jwks.json`, `/authorize`, `/token`, `/userinfo`, `/introspect`, `/device/authorize` | Issues `EdDSA` tokens; restricts `aud` claims via `OAuthClient::allowed_audiences` (defaults to `client.id` when empty) |

---

## Production security architecture

All six production security controls are enforced directly inside [routes.rs](../src/server/handlers/routes.rs), [policy.rs](../src/server/handlers/policy.rs), [core.rs](../src/server/handlers/core.rs), and [audit_service.rs](../src/server/services/audit_service.rs).

1. **Default-deny route policies**: `Route::policy` in [routes.rs](../src/server/handlers/routes.rs) uses an exhaustive `match` returning `RouteAccessPolicy` (`Public`, `ClientAuth`, `Authenticated`, or `Admin`). New routes cannot compile without declaring an access policy.
2. **Session-only caps (`allow_bearer: false`)**: Account, `MFA`, passkey, invitation, and `Admin` routes set `allow_bearer: false`. Bearer access tokens fail closed with `403 Forbidden` on those endpoints.
3. **Fail-closed `SqlAuditSink`**: Every route with `Route::audit_metadata()` passes through `audit_door`. It writes an `AuditOutcome::Pending` row to `audit_logs` before running the handler. When `IdpConfig::audit_required` is `true` (default), an audit write failure aborts the mutation with HTTP `503`.
4. **Primary-database active checks and sole-owner lockout protection**: `authenticate_caller` reloads the user record from SQL on every request. It rejects deleted, disabled, or locked accounts. `revoke_user` refuses to revoke any `bootstrap_admin_emails` entry or the last active admin account (`409 Conflict`).
5. **Audience and `CSRF` checks**: `OAuthClient::allows_audience` permits only `allowed_audiences` (or `self.id` when empty), and `JwtVerifier` verifies `allowed_audiences`. `check_csrf_for_cookie_mutation` checks `Origin`, `Referer`, and `Sec-Fetch-Site` against `effective_allowed_origins()` on every cookie-authenticated `POST`, `PUT`, and `DELETE`. Enable `with_strict_csrf_headers(true)` in browser-only deployments to reject requests that omit both `Origin` and `Sec-Fetch-Site`.
6. **RFC 8417 Security Event Tokens (`SET`)**: `SecurityEventsService` signs and emits `SET` events through `SecurityEventPublisher`. Downstream verifiers apply them via `InMemoryRevocationList` so revoked credentials stop immediately.

---

## Multi-tenancy operations runbook

All platform ownership, tenant lifecycle, invitation, and Cedar policy routes live in [multitenancy.rs](../src/server/handlers/multitenancy.rs), [ownership.rs](../src/ownership.rs), [company_access.rs](../src/company_access.rs), and [tenant_cedar.rs](../src/server/services/tenant_cedar.rs).

### Step 1: Claim sole `SuperAdmin` ownership (zero stored deployer secret)

The service checks `platform_setup_secret` only in memory and never writes the secret, its hash, or a separate flag to SQL.

1. Check `GET /auth/v1/platform/ownership` and confirm `state` is `"open"`.
2. Register and sign in as the intended platform owner (`POST /auth/v1/users/register`, then `POST /auth/v1/oidc/authorize`).
3. Send `POST /auth/v1/platform/ownership/start` with `{ "secret": "<PLATFORM_SETUP_SECRET>" }` using the owner's session cookie.
4. Read the mailbox proof token delivered by `EmailSender` to `platform_owner_email` (or the signed-in owner email when unset).
5. Send `POST /auth/v1/platform/ownership/claim` with `{ "token": "<mailbox_proof_token>" }` using the owner's session cookie.
6. Verify `GET /auth/v1/platform/ownership` now returns `state: "closed"` and your user ID. Any second claim attempt returns `409 Conflict`.

### Step 2: Create and suspend tenants

Only the sole `SuperAdmin` may create or suspend tenants.

1. Create a tenant with `POST /auth/v1/tenants`:

```json
{ "id": "acme", "subdomain": "acme", "name": "Acme Corp" }
```

2. List tenants with `GET /auth/v1/tenants`.
3. Suspend a tenant with `POST /auth/v1/tenants/beta/suspend`. Suspension preserves member rows and updates Cedar policies so authorization checks return `"denied"`.

### Step 3: Appoint and transfer the sole `TenantOwner` atomically

Each tenant has at most one `TenantOwner`. Transfers update `tenant_owner`, `tenant_memberships`, and `cedar_policies` in one SQL batch.

1. Appoint an initial owner by sending `POST /auth/v1/tenants/acme/owner` as `SuperAdmin` with `{ "account_id": "<sam_id>" }`.
2. Ensure the receiving account holds an `active` membership in that tenant (for example via `POST /auth/v1/tenants/acme/roles` with `{ "action": "grant", "account_id": "<pat_id>", "role": "administrator" }`).
3. Transfer ownership atomically by sending `POST /auth/v1/tenants/acme/owner` as `SuperAdmin` with `{ "from_account_id": "<sam_id>", "to_account_id": "<pat_id>" }`.

### Step 4: Invite and activate tenant members

1. Sign in as an authorized tenant owner or administrator and call `POST /auth/v1/tenants/acme/invitations` with `{ "email": "alex@acme.test", "role": "ordinary_member" }`.
2. Retrieve the invitation ID and mailbox proof delivered by `EmailSender`.
3. Accept the invitation via `POST /auth/v1/tenants/acme/invitations/accept` with `{ "invitation_id": "<id>", "proof": "<mailbox_proof>" }`. The created account starts in `"inactive"` state.
4. Activate the account via `POST /auth/v1/tenants/acme/invitations/activate` with `{ "account_id": "<account_id>", "password": "<strong_password>" }` (or `google_auth_code`). The account transitions to `"active"`.
5. Inspect active members and linked authentication methods with `GET /auth/v1/tenants/acme/members`.

### Step 5: Evaluate Cedar resource and tenant-boundary policies

Call `POST /auth/v1/tenants/{id}/authorize` with an authenticated session or bearer token:

- **Application boundary**: `{ "service": "acme" }` evaluates `access_tenant_app` in namespace `tenant:acme`. Cross-tenant (`{ "service": "beta" }` on `/tenants/acme/authorize`) and central admin (`central_admin`) requests return `"denied"`.
- **Report permission**: `{ "report": "sales" }` checks tenant application access first and then evaluates `read_report` in namespace `tenant_reports:acme`. Unassigned reports return `"denied"`.
- **Tenant action**: `{ "action": "invite_member" }` evaluates the action against `TENANT_CEDAR_SCHEMA` in namespace `tenant:acme`.

---

## Live reference applications

- **[cf-multitenant-auth-app](../examples/cf-multitenant-auth-app/src/lib.rs)**: Complete Cloudflare Worker (`D1`, `IdpHandlerCore`, `foundation_email`, `foundation_cedar`) with service tests in [test_service.mjs](../examples/cf-multitenant-auth-app/test_service.mjs) and User Interface (`UI`) tests in [test_ui.mjs](../examples/cf-multitenant-auth-app/test_ui.mjs).
- **[cf-login-app](../examples/cf-login-app/src/lib.rs)**: Cloudflare Worker login application (`SessionManager`, `D1WasmStorage`, `foundation_auth::webauthn`) proving passkey-first and password-first sign-in flows in [test.mjs](../examples/cf-login-app/test.mjs).
