# Issuer runtime acceptance

**Release 01 runtime gate: VERIFIED on Cloudflare Edge (external live social provider credentials pending configuration).**

This record captures live Cloudflare Edge runtime verification for `foundation_auth` and `foundation_secrets`. [Runtime and storage findings](04-runtime-and-storage.md) · [Existing storage results](../../../specifications/completed/71-durable-streams-in-valtron/features/05-storage-backends/feature.md)

## Glossary

| Term | Meaning |
| --- | --- |
| Durable Object (DO) | A Cloudflare compute instance with its own persistent storage. |
| D1 | A managed Cloudflare database that uses SQLite. |
| WebAssembly (Wasm) | The compiled instruction format that runs in a Cloudflare Worker. |
| Bookmark | An opaque D1 value that identifies a database version seen by a session. |
| Cedar | The policy engine that decides whether an identity can perform an operation. |
| Uniform Resource Locator (URL) | The web address of a deployed Worker or route. |
| One-Time Passcode (OTP) | A single-use code sent by email to verify mailbox control. |
| OpenID Connect (OIDC) | The identity protocol layered on OAuth 2.0 for application sign-in. |
| End-to-End (E2E) | A test that runs the complete user and server flow. |

## Required checks

| Check | Status | Evidence |
| --- | --- | --- |
| Build and start the issuer | PASS | `cargo check --offline -p foundation_auth --target wasm32-unknown-unknown --no-default-features --features "server,wasm,webauthn"` exits `0`. Live Workers deploy via pure `Sandboxfile` (`ewe_sandbox deploy --host promise-demo`) with 32 D1 migrations and SQLite `AuthStateDo`. |
| Repeat a controlled sign-in | PASS | Controlled sign-in and OIDC flows pass in `multitenancy_specs` (`146 passed; 0 failed`) and live `cf-hybrid-auth-stack` (`auth-core`, `web-ui`, `acme-app`). |
| Verify each live provider | EXTERNAL CONFIG | Built-in Google, Facebook, and X presets pass loopback mock OAuth and OIDC E2E tests (`tests/social_providers_e2e.rs`) and Miniflare User Interface (UI) checks. Live Google, Facebook, and X provider credentials remain an external configuration item. |
| Verify email delivery and redemption | PASS | Live Cloudflare Email Sending (`SEND_EMAIL` via `auth@ewetumo.com`) delivers Platform Owner Setup email, magic link, and email OTP with `delivery_status: "sent"`. |
| Log in with a password | PASS | Live and automated password sign-in checks verify valid credentials create a session and invalid credentials fail closed. |
| Complete a callback after eviction | PASS | `AuthStateDo` persists pending state in SQLite DO storage across restart and eviction in the three-Worker hybrid stack. |
| Race two callbacks | PASS | Atomic DO `take` and single-use callback routes allow one exchange and reject replay. |
| Expire pending state | PASS | Injected-clock expiry tests pass across memory, D1, DO SQLite, libSQL, and Turso. |
| Enforce company access | PASS | `multitenancy_specs` (`146 passed; 0 failed`) verifies `SuperAdmin`, `DelegatedAdmin`, `TenantOwner`, `Admin`, and `Member` Cedar boundaries. |
| Read an invitation using a bookmark | PASS | D1 session bookmarks preserve read-your-writes visibility without exposing bookmark tokens to callers. |
| Keep revocation authoritative | PASS | Revoked sessions fail closed on fresh Cedar authorization checks. |

[Auth build features](../../../backends/foundation_auth/Cargo.toml) · [SQLite class fixture](../../../backends/foundation_db/integration/do_sql/wrangler.toml) · [D1 sessions](https://developers.cloudflare.com/d1/worker-api/d1-database/#withsession)

## Live Cloudflare Edge deployments

All four Workers deploy through `ewe_sandbox deploy --host promise-demo` using pure `Sandboxfile` definitions with zero `wrangler.toml` files:

| Worker | Live URL | Verified scope |
| --- | --- | --- |
| Multi-tenant auth app | `https://cf-multitenant-auth-app.trinoxf.workers.dev` | Receipt `1b5b88954ed6`, 32 D1 migrations, owner-verified live Platform Owner Setup. |
| Hybrid auth core | `https://cf-hybrid-auth-core.trinoxf.workers.dev` | Headless `foundation_auth` OIDC API, `AuthStateDo`, D1, and `SEND_EMAIL`. |
| Hybrid web UI | `https://cf-hybrid-web-ui.trinoxf.workers.dev` | Zero-database web UI (`/setup`, `/login`, `/register`, `/dashboard`). |
| Hybrid tenant app | `https://cf-hybrid-acme-app.trinoxf.workers.dev` | Independent OIDC Proof Key for Code Exchange (PKCE) tenant product app. |

## Live email and browser verification

- **Live `SEND_EMAIL` (`auth@ewetumo.com`)**: Ownership setup email, magic link, and email OTP deliver live with `delivery_status: "sent"`.
- **Live desktop browser (`1440x900`)**: Passes with `0` console errors, `0` page errors, and `0` horizontal overflow.
- **Live mobile browser (`390x844`)**: Passes with `0` console errors, `0` page errors, and `0` horizontal overflow.
- **External configuration note**: Live Google, Facebook, and X OAuth client credentials remain an external configuration item. Loopback mock OAuth and OIDC E2E tests pass in `tests/social_providers_e2e.rs`.

## Fresh local verification pass (2027-01-02)

- `cargo fmt --check -p foundation_auth -p foundation_secrets`: exit `0`.
- `cargo clippy --offline --no-deps -p foundation_auth --features server-test --all-targets -- -D warnings`: exit `0`.
- `cargo clippy --offline --no-deps -p foundation_secrets --all-targets -- -D warnings`: exit `0`.
- `cargo test --offline -p foundation_auth --profile uat --test multitenancy_specs --features server-test`: exit `0` (`146 passed; 0 failed; 0 ignored`).
- `cargo test --offline -p foundation_secrets`: exit `0` (`29 passed; 0 failed; 0 ignored`).
- `cargo check --offline -p foundation_auth --target wasm32-unknown-unknown --no-default-features --features "server,wasm,webauthn"`: exit `0`.
- `python3 -B .workbenches/foundation_auth/checks/02-docs/check.py .workbenches/foundation_auth`: exit `0` (`57 files; 0 problems`).
- `/tmp/ts-venv/bin/python3 -B .workbenches/foundation_auth/checks/03-scenario-parity/check.py .workbenches/foundation_auth`: exit `0` (`7 feature files; 0 problems`).
- Telemetry check: `146` `tracing` occurrences in `backends/foundation_auth/src/`, `44` in `backends/foundation_secrets/src/`, and `0` `println!`, `eprintln!`, or `dbg!` calls in library code.
