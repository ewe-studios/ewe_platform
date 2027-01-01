## Index

| ID | Topic | Unit | Date |
| --- | --- | --- | --- |
| Imported | Findings imported from `specifications/98-foundation-auth-platform/` | pre-workbench | 2026-12-30 |
| L1 | Crate boundary between `foundation_auth` and `foundation_secrets` | task-02 | 2026-12-30 |
| L2 | Simplified `foundation_secrets` architecture without Sigillo replay tables or `.env` files | task-02 | 2026-12-30 |
| L3 | Six `remy-id` production controls and zero Cedar or RBAC/ReBAC inside the identity service | task-02 | 2026-12-30 |
| L4 | Pure-Rust passkeys on Wasm via `shared::webauthn` and missing `foundation_db` migration | task-02 | 2026-12-30 |
| L5 | Cloudflare D1 batch SQL comment splitting and JS byte-array BLOB decoding | wave-1 | 2026-12-30 |
| L6 | `foundation_http` `:id` path parameter syntax and debug Argon2 test timeout budget | wave-1 | 2026-12-30 |
| L7 | Portable `foundation_auth` server core on Wasm via `default-features = false` on `foundation_http` and pure-Rust `shared::webauthn` | wave-2 | 2026-12-30 |
| L8 | Turso lock re-entry on open `AsyncQueryStream` and Cedar `policy_text` vs `entities_json` storage | wave-3 | 2026-12-30 |
| L9 | Full `foundation_auth` + `foundation_cedar` + `foundation_email` + `foundation_db` stack runs natively on Cloudflare Workers D1 in 4 ms | wave-4 | 2026-12-30 |
| L10 | `foundation_secrets` per-environment vaults, `foundation_secrets::worker` DO isolation, Cloudflare Access via `ewe_sandbox`, and non-destructive `import-env` | wave-5 | 2026-12-31 |
| L11 | Story 00 setup drift: fail-closed owner config, `/setup` web gate, vault pointers, and `ewe_sandbox` deployment | wave-8 | 2026-12-31 |
| L12 | Scanner-safe `GET /auth/v1/magic-link/verify` redirects and built-in Google, Facebook, and X OAuth presets | wave-9 | 2026-12-31 |
| L13 | `SecretBag` Service Binding-first precedence forcing local co-deployed `foundation_secrets` beside services | wave-9 | 2026-12-31 |
| L14 | `Sandboxfile` `NAME`/`VAR` directives replace `wrangler.toml`, and thin `binaries/` wrappers isolate CLI crates | wave-10 | 2027-01-01 |

See the [imported research findings](#research-findings) section below for prior decisions from `98-foundation-auth-platform`.
Add new non-obvious findings as `## L1`, `## L2`, and so on using `cause -> effect` format.

# Research findings

- The issuer callback looks up a verified email. A separate service already supports stable provider account links. [Login and membership](discovery/03-login-and-membership.md)
- A hostname selects an account boundary. A company session identifies a local company user, including when the service owner enters the company. [Ownership and tenancy](discovery/02-ownership-and-tenancy.md)
- Durable Objects can host request handling while an injected repository stores permanent company records in D1. [Runtime and storage](discovery/04-runtime-and-storage.md)
- A D1 bookmark guarantees a minimum database version. Another administrator can change a role after that version. [Runtime and storage](discovery/04-runtime-and-storage.md)
- The existing storage fixture exercises object storage. The launch also requires a provider callback after restart and a Cedar permission decision. [Runtime acceptance](discovery/05-runtime-acceptance.md)

The [earlier research](research.md) preserves provider details, platform comparisons, and links to the original source evidence.

A controlled provider permits repeatable callback failures. A live sign-in verifies the deployed provider registration and the resulting company session.

Native and Workers test runners can call the same behavior scenarios. Each runner supplies drivers for its runtime.

The repository owns read continuity. The D1 adapter interprets the bookmark. Application callers use the repository without handling a provider token.

The social callback already passes its stored context to the current store. Constructor injection removes that repeated argument. [Storage discovery](discovery/04-runtime-and-storage.md)

Company invitations grant the invited role. Member is the default role. The sole SuperAdmin appoints or transfers the TenantOwner and changes other roles directly. [Company authority](discovery/02-ownership-and-tenancy.md)

Buffa generates one Rust message type with support for binary Protocol Buffers and JavaScript Object Notation (JSON) through Serde. Both interfaces use the same authorization rules.

OpenAPI describes the web endpoints. Buffa generates their shared message types from Protocol Buffers definitions. Each adapter maps core results to its protocol.

A company session proves only part of sign-in. An independent application also needs to verify the issuer’s signed identity statement.

One reusable service can serve a product with many tenants. Each tenant keeps its own members and access rules.

Enterprise customers need evidence that the service meets their requirements.

Company access and application sign-in have different success checks. Company access requires membership and permission to use the application. Application sign-in requires the application to confirm the local company identity. [Company access research](stories/02-company-access/research/00-company-access.md) · [Application sign-in research](stories/03-company-application-sign-in/research/00-openid-login-system.md)

A verified company identity can support both an allowed report request and a denied report request. Company policy determines the result.

An account link lets sign-in methods change independently of the permissions a company gives its member.

The company access scenario starts with an established platform owner and an existing company. Its starting conditions depend on earlier outcomes.

The owner can manage the platform before any company exists. Creating a company gives the owner a separate place to act for that company.

The person who requests an invitation and the person who accepts it have different authority. Sending an invitation leaves membership unchanged.

The word “platform” needs a shared meaning before it can define what a person owns.

A marketplace can be a tenant. A tenant app uses that tenant’s accounts. The central administration app uses instance accounts.

An agreed definition applies only to the term the owner defines.

Invitation acceptance and account activation have different results.
The recipient activates the invited tenant account by completing sign-in setup after accepting the invitation. The account becomes active with the invited role.
A website and a mobile app can recognise the same tenant account. Each resource request still needs the tenant's permission.

A tenant has one TenantOwner. Only the SuperAdmin appoints or transfers it. A transfer replaces every tenant policy of the former owner. The former owner becomes a Member with only the membership policy. The new owner receives the full owner policy set.

Member is the default invitation role. An Admin invites a Member. The TenantOwner invites a Member or an Admin. Acceptance grants only the role that the invitation offers.

A suspended tenant denies all tenant app access. The suspension keeps membership records and role assignments. The SuperAdmin keeps platform access.

Two sign-in examples described the same steps with different results. One now starts with no pending report request. The other starts with a pending sales report and ends with the report open.

The `Account` value identifies one account in one tenant. A tenant name alone cannot detect a switch to another account in the same tenant.

`[defaults] powerset = true` runs every feature combination for every package. This selects mutually exclusive configurations and live-service tests. Issue #1549 tracks the per-crate mapping that isolates these features while it still runs every flag.

Each executable specification test is a `#[scenario]`, not a `#[when]`. The annotation marks the whole scenario; the method body holds the Given, When, and Then calls.

A scenario names the role of a value. The test or the scenario DSL chooses the concrete value, so a value change does not change the scenario. A literal appears only when the literal is the behaviour: a boundary, a format rule, or the exact case.

`Given` is the context before the trigger. `When` is the trigger. `Then` observes the result of the `When` block and never repeats the action.

A story executable specification is generic over the protocol trait. The protocol driver implements the service trait and the protocol state. The same scenarios run against HTTP, RPC, page, or in-process protocol drivers.
A service-only spec is a unit or integration test, not a story executable specification.

The story chain is goal → examples → narratives → activities → behaviours → features → executable specification → protocol driver. The protocol driver is implementation only.

The example story comes first. Each example starts with the story in the owner's words. Under it are the narratives, then the activities. The behaviours link the activities to the features.

Production code and test code live in separate blocks. `src/` holds the service trait, the domain types, the errors, and the production identifiers. `tests/protocol_drivers/` holds the protocol trait and one driver for each protocol. `tests/` holds the spec, the DSL, the test actor names, and the test values. A test actor name is never a service parameter.

An error type uses `derive_more::{Display, Error}`. Each variant has a `#[display("...")]` message.

A step used by two scenarios lives in the shared layer. A scenario keeps a local DSL to show its own steps. The local DSL calls the shared steps.

The executable examples name roles. The protocol driver maps each role to an alias unique in the run. External systems have a port in `src/` and a stub in `tests/stubs/`.

A sample protocol driver that implements the service is a fake system under test. It hides the system and lets the specification pass without it. The mutation check catches it: change a production operation and the locked specification must fail.

## L1

`foundation_auth` currently holds generic sealing, Key Encryption Key (KEK) and Data Encryption Key (DEK) envelopes, Key Management Service (KMS) backends, `WebCryptoSealer`, and memory zeroization inside `src/keystore/` -> move those primitives into a new `foundation_secrets` crate and make `foundation_auth` depend on `foundation_secrets`.

## L2

Sigillo's public routes, full-history replay table, and `.env` disk files add exposure and complexity -> restrict `foundation_secrets` to Cloudflare Service Bindings (`workers_dev = false`), store `(scope, name) -> sealed_blob` with Additional Authenticated Data (AAD) and Durable Stream audit logs, and inject secret-free Yet Another Markup Language (YAML) manifest variables in memory with Command-Line Interface (CLI) redaction and empty-allowlist revocation triggers.

## L3

`remy-id` contains zero Cedar code and forbids application-level Role-Based Access Control (RBAC) or Relationship-Based Access Control (ReBAC), relying on six hard authorization boundaries -> adopt default-deny route declarations with coverage tests, credential-kind caps blocking Model Context Protocol (MCP) and bearer tokens from admin deletes, fail-closed audit-before-mutation middleware, primary-database revocation and sole-owner lockout checks, per-client audience isolation with same-origin Cross-Site Request Forgery (CSRF) checks, and Request for Comments (RFC) 8417 Security Event Tokens (SETs) with a local `isRevoked` hook in `foundation_auth`.

## L4

`webauthn-rs` links native OpenSSL and fails on WebAssembly (Wasm), while `cf-login-app` runs only D1 password login today -> use pure-Rust `shared::webauthn` (`serde_cbor`, `p256`, `ed25519-compact`) on Wasm, add the missing `passkeys` migration in `foundation_db` (Issue #3065) to validate passkeys in `cf-login-app`, and keep live OpenID Connect (OIDC) social logins under the unverified runtime acceptance gate.

## L5

Naive semicolon splitting in `foundation_db` D1 batch execution sends comment-only SQL chunks that Miniflare D1 rejects (Issue #3068), and D1 returns BLOB columns as JavaScript numeric arrays that fell back to JSON text (Issue #3069) -> parse SQL with a state-machine splitter (`split_sql_statements`) and decode JavaScript byte arrays (`0..=255`) as `DataValue::Blob(Vec<u8>)` in `d1_wasm.rs`.

## L6

`foundation_http` routes use `:id` parameter syntax while eight routes in `idp_server.rs` used `{id}` and silently failed to match parameterized requests; multi-attempt Argon2 debug tests also exceed 60 seconds under parallel load -> register all `idp_server.rs` dynamic routes with `:id` and give multi-Argon2 debug tests in `session.rs` a 180-second timeout without weakening production Argon2 defaults.

## L7

`foundation_auth`'s `server` feature pulled native `foundation_http` defaults (`netio-defaults`, `multi`), `webauthn-rs`/OpenSSL, and native-only `argon2` -> set `default-features = false` on `foundation_http`, move `argon2` to shared dependencies, gate native HTTP adapters behind `not(target_family = "wasm")`, replace `webauthn-rs` with `shared::webauthn`, and wire `foundation_email::EmailSender` so the complete OpenID Connect (OIDC), passkey, magic link, and email one-time passcode (OTP) server core compiles cleanly on `wasm32-unknown-unknown`.

## L8

Holding an open `AsyncQueryStream` across a nested `foundation_cedar::load_from_store` call re-enters the Turso SQLite connection lock and deadlocks concurrent tests; storing custom JSON grants in `cedar_policies.entities_json` also fails Cedar entity deserialization -> drop every `AsyncQueryStream` before issuing subsequent `QueryStore` calls and encode report permits directly in `cedar_policies.policy_text` with `entities_json = NULL`.

## L9

`IdpHandlerCore`, `foundation_cedar`, `foundation_email`, and all 31 `foundation_db` `DB_CORE` migrations compile into one standalone Cloudflare Workers WebAssembly (Wasm) bundle (`cf-multitenant-auth-app`) and start in 4 ms on live Cloudflare D1 -> use `D1KvStore` with atomic `DELETE ... RETURNING` and `D1CapturedEmailSender` for demo inbox inspection, and always add `[hidden] { display: none !important; }` whenever badge classes set explicit `display: inline-flex`.

## L10

Shared vault tables, account-wide Durable Object (DO) vaults, multi-vault pulls, and `.env` writes weaken isolation -> isolate each environment in one named vault. Give each vault its own Structured Query Language (SQL) table, Key Encryption Key (KEK), and `environment` lock. Embed `VaultRegistryDo`, `SecretsVaultDo`, and `SecretsEdgeRouter` from `foundation_secrets::worker` (`features = ["worker"]`, matching `foundation_promise::worker`) inside each project crate so projects share zero `DO` namespaces. Restrict runtime callers to single-vault pulls and use `foundation-secrets vault copy` for explicit template promotion. Deploy behind Cloudflare Access via `ewe_sandbox` (`workers_dev = false`), connect `foundation-secrets --url` using bearer tokens plus Cloudflare Access flags, and run `import-env` read-only.

## L11

Story 00 drifted from owner intent because three layers omitted explicit setup boundaries -> unclaimed deployments broke fail-closed ownership.
First, backend-only Gherkin scenarios missed the `/setup` web gate, so unclaimed apps showed login and registration pages.
Second, `multitenancy.rs` fell back to `else { user.email.clone() }` when `platform_owner_email` was unset, letting any signed-in email claim ownership.
Third, `cf-multitenant-auth-app` placed `PLATFORM_SETUP_SECRET` in `wrangler.toml` with a hardcoded Rust default fallback.

Permanent rule for every instance:
- Fail closed (`Forbidden` or `ServiceUnavailable`) when `PLATFORM_OWNER_EMAIL` or `PLATFORM_SETUP_SECRET` is missing.
- Reject any signed-in email that differs from `PLATFORM_OWNER_EMAIL` in both `start_setup` and `establish_owner`.
- Redirect `/`, `/login`, `/register`, and `/dashboard` to `/setup` while `super_admin` is absent.
- Close `/setup` permanently after ownership closes and redirect to `/dashboard` or `/login`.
- Store only non-secret `foundation_secrets` vault pointers (`SECRETS_ENVIRONMENT`, `SECRETS_VAULT_NAME`, `SECRETS_SETUP_SECRET_KEY`, `SECRETS_OWNER_EMAIL_KEY`) in config.
- Never place secret values or hardcoded defaults in `wrangler.toml`, Rust code, or the main database.
- Restrict `/api/demo/outbox` to an authenticated `SuperAdmin` (`401` unauthenticated, `403` non-SuperAdmin, `200` `SuperAdmin`).
- Deploy Cloudflare Workers exclusively through `ewe_sandbox` (`Sandboxfile` and `Sandboxfile.wrangler`), not direct `wrangler deploy`.

## L12

Email clients and security scanners open magic-link Uniform Resource Locators (URLs) with `GET`, and `routes.rs` registered only `POST /auth/v1/magic-link/verify` (Issue `#3086`) -> register `GET /auth/v1/magic-link/verify` in `foundation_auth` and intercept browser `GET` clicks in the web edge Worker with a scanner-safe `302` redirect to `/setup?magic_token=` or `/login?magic_token=` so the browser explicitly submits `POST`.
Replacing `NoopIdentityProvider` with `UpstreamIdentityProvider` plus built-in Google, Facebook, and X OAuth 2.0 and OpenID Connect (OIDC) presets enables secret-free provider discovery (`GET /auth/v1/social/providers`) and loopback end-to-end verification without hardcoding secrets in config.

## L13

Allowing Cloudflare services to default to remote token pulls encourages shared cross-project vaults and extra network hops -> make `foundation_secrets::SecretBag` resolve through a Cloudflare Service Binding (`SECRETS_VAULT`) first so every Cloudflare project deploys a local `foundation_secrets` Durable Object (DO) beside its services.
Use a scoped vault token over authenticated Hypertext Transfer Protocol Secure (HTTPS) as the fallback for non-Cloudflare hosts or environments without Service Bindings, and let `ewe_sandbox deploy` auto-discover `secrets.toml` or `secrets.yaml` beside `Sandboxfile`.

## L14

Keeping `wrangler.toml` beside `Sandboxfile` splits Worker names, bindings, and non-secret variables across two files, and compiling heavy Command-Line Interface (CLI) binaries inside library crates inflates build graphs -> declare Worker names and non-secret variables directly in `Sandboxfile` with `NAME` and `VAR` (zero `wrangler.toml` files in auth examples), and place thin binary entry points under `binaries/` so library crates stay lean.
