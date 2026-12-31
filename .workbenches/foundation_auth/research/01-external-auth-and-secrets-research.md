---
approved: true
approved-by: user
approval-quote: "And service binding only access. Approved"
session-id: d592ed27-81d4-4932-84d5-e259495e93fb
content-sha256: 3639a77e88ed2f8c2e1bbfbb40c05205204b8004c5e7c6b1fd1ae72048d1c580
---

# External authentication and secrets research

This note records findings from six codebases and settles the boundaries between `foundation_auth` and `foundation_secrets`.

## Glossary

| Term | Meaning |
| --- | --- |
| Additional Authenticated Data (AAD) | Unencrypted context data bound to an encrypted payload to prevent tampering or swaps. |
| Command-Line Interface (CLI) | A terminal program that runs commands and passes variables to child processes. |
| Cross-Site Request Forgery (CSRF) | An attack that tricks a signed-in browser into sending an unwanted state-changing request. |
| D1 | A managed Cloudflare database built on SQLite. |
| Data Encryption Key (DEK) | A symmetric key that encrypts one secret or payload directly. |
| Hypertext Transfer Protocol (HTTP) | The standard protocol for web requests and responses. |
| JavaScript Object Notation (JSON) | A text format for structured data exchange. |
| JSON Web Token (JWT) | A compact, signed JSON token that carries identity or security claims. |
| Key Encryption Key (KEK) | A master key that wraps and protects Data Encryption Keys. |
| Key Management Service (KMS) | A hardware or cloud service that stores root keys and wraps Data Encryption Keys. |
| Model Context Protocol (MCP) | A protocol that lets a tool client call backend tools with bearer credentials. |
| OpenID Connect (OIDC) | A standard identity layer on top of OAuth 2.0 that issues signed identity tokens. |
| Questions and answers (Q&A) | A concise summary of owner questions, answers, corrections, and confirmed decisions. |
| Relationship-Based Access Control (ReBAC) | An authorization model that checks graph relationships between users and resources. |
| Request for Comments (RFC) | A numbered specification document from the Internet Engineering Task Force. |
| Role-Based Access Control (RBAC) | An authorization model that grants permissions based on named user roles. |
| Security Event Token (SET) | A signed token defined by RFC 8417 that announces session revocation or security events. |
| WebAssembly (Wasm) | A portable binary instruction format that runs inside Cloudflare Workers. |
| Yet Another Markup Language (YAML) | A human-readable configuration format used here for secret-free environment mappings. |

## 1. Question clarified

How does Ewe split authentication and secrets management between `foundation_auth` and `foundation_secrets` across Cloudflare Workers, baremetal servers, and WebAssembly (Wasm)?
Which production security controls from external systems must `foundation_auth` adopt before release?
Which capabilities belong in the initial `foundation_secrets` scope, and which features wait for later stories?

## 2. Sources and grounded evidence

This review inspects six sources:

| Source | Location | Key evidence inspected |
| --- | --- | --- |
| Pi | `/Users/darkvoid/Dev/explorations/src.pi/pi` | Client credential workflows, session patterns, and local environment handling. |
| Roam | `/Volumes/MacSSD/GitSources/src.pi-ai/pi/apps/roam` | Key-custody versus ciphertext separation and crash-resumable `VaultMigration` key rotation. |
| `remy-id` | `/Volumes/MacSSD/GitSources/src.Ged/remy-id` | Route access maps, token caps, fail-closed audits, and Request for Comments (RFC) 8417 events. |
| `remy-secrets` | `/Volumes/MacSSD/GitSources/src.Ged/remy-secrets` | Version `0.15.1`, 20 commits ahead of Sigillo: service patterns, access controls, and CLI injection. |
| Upstream Sigillo | `/Volumes/MacSSD/GitSources/src.Siglio/sigillo` | Release `sigillo@0.15.0`: full-history replay table, passkey approval gate, `fnox` plugin, and dashboard headers. |
| `foundation_auth` | [Crate manifest](../../../backends/foundation_auth/Cargo.toml) | Existing sealing modules in [keystore](../../../backends/foundation_auth/src/keystore/mod.rs), pure-Rust WebAuthn, and Cloudflare Worker example. |

## 3. Misconceptions resolved

Three misconceptions affect earlier notes:

1. **`remy-id` uses no Cedar and forbids application-level RBAC or ReBAC.** Earlier notes assume `remy-id` shares Cedar, Role-Based Access Control (RBAC), or Relationship-Based Access Control (ReBAC) helpers. Inspection shows zero Cedar code in `remy-id`. `remy-id` also forbids application-level RBAC and ReBAC inside the identity service.
2. **`cf-login-app` covers only email and password login.** The [Cloudflare Worker example](../../../backends/foundation_auth/examples/cf-login-app/src/lib.rs) runs password authentication over D1 only. It runs zero OpenID Connect (OIDC) or social login flows.
3. **Live social login remains unverified.** The [runtime acceptance gate](../discovery/05-runtime-acceptance.md) remains **UNVERIFIED** for live Google, Facebook, and X provider exchanges.

## 4. Knowledge gaps and remaining uncertainty

- **Missing `passkeys` migration in `foundation_db` (Issue #3065):** `foundation_auth` contains pure-Rust WebAuthn ceremony modules in [shared WebAuthn](../../../backends/foundation_auth/src/shared/webauthn/mod.rs). However, `foundation_db` lacks the `passkeys` table migration required to validate passkeys inside `cf-login-app`.
- **Unimplemented `remy-id` controls in `foundation_auth`:** `foundation_auth` lacks all six production authorization controls from `remy-id`. Specifically, `services/security_events_service.rs` does not exist yet in the server services directory.
- **Passkey approval gate design for `foundation_secrets`:** Upstream Sigillo uses a passkey approval gate for sensitive secret reads. The team defers that gate to a later story, so its ceremony flow remains open.

## 5. Settled architectural decisions

```mermaid
flowchart LR
    WorkerApp[Platform Worker] -->|Cloudflare Service Binding only| SecretsWorker[foundation_secrets private Worker]
    SecretsWorker -->|Writes audit events| AuditStream[Durable Stream audit log]
    Owner[Platform or Cloudflare account owner] -->|Reads| AuditStream
    CLI[Secrets CLI] -->|Reads secret-free YAML manifest| SecretsWorker
    CLI -->|Injects environment variables and redacts output| ChildProc[In-memory child process]
    Auth[foundation_auth] -->|Depends on| SecretsCrate[foundation_secrets crate]
```

*Caption: Private `foundation_secrets` architecture with Service Binding isolation, Durable Stream auditing, and zero `.env` files on disk.*

### Decision 1: Crate boundary between `foundation_auth` and `foundation_secrets`

The team moves generic sealing and key custody primitives from `foundation_auth` into a new `foundation_secrets` crate.
`foundation_auth` depends on `foundation_secrets`.
The moved primitives come from [keystore](../../../backends/foundation_auth/src/keystore/mod.rs) and include:

- Generic sealing helpers ([sealing module](../../../backends/foundation_auth/src/keystore/sealing.rs)).
- Key Encryption Key (KEK) and Data Encryption Key (DEK) envelopes ([KEK module](../../../backends/foundation_auth/src/keystore/kek.rs)).
- Key Management Service (KMS) backends ([KMS module](../../../backends/foundation_auth/src/keystore/kms.rs)).
- `WebCryptoSealer` ([WebCrypto module](../../../backends/foundation_auth/src/keystore/webcrypto.rs)).
- Memory zeroization primitives.

**Reason:** Separating generic secret storage from OIDC and session logic lets other platform crates seal secrets without identity handlers.

### Decision 2: Simplified `foundation_secrets` architecture

`foundation_secrets` adopts the improvements from `remy-secrets` and Roam while omitting complex Sigillo features:

- **Private Service-Binding-only Worker:** The Cloudflare Worker sets `workers_dev = false` and defines zero public routes or custom domains. Callers reach it only through Cloudflare Service Bindings.
- **Current-value store plus Durable Stream audit log:** The encrypted store saves `(scope, name) -> sealed_blob` with Additional Authenticated Data (AAD) binding and key rotation metadata. Instead of Sigillo's full-history replay table, it writes mutations and reads to a Durable Stream audit log. Only the platform or Cloudflare account owner reads that audit log.
- **Key-custody separation and crash-resumable rotation:** `foundation_secrets` separates key custody from ciphertext storage. It adopts the `VaultMigration` pattern from Roam so key rotation resumes safely after a crash.
- **Manifest-driven in-memory injection:** A secret-free Yet Another Markup Language (YAML) manifest declares `shared:` keys plus per-environment sections. Passing `--env <name>` merges the named environment over `shared:`. The Command-Line Interface (CLI) fails closed on missing mapped secrets and injects variables into memory or child processes. It writes zero `.env` files to disk.
- **Streaming output redactor:** The CLI provides an entropy-based streaming output redactor as a standard feature to mask leaked secrets in output.
- **Explicit scope access and revocation trigger:** Token policies use explicit `'all' | 'selected'` access rules. An empty-allowlist trigger revokes tokens immediately so cascade deletes never cause silent privilege escalation.
- **Deferred items:** The team defers four Sigillo features to later stories: the passkey approval gate, the `fnox` batch plugin, browser dashboard security headers, and the `ADMIN_EMAILS` dashboard allowlist.

**Reason:** Service Bindings eliminate public attack surface, Durable Streams simplify audit history, and in-memory injection prevents disk leaks.

### Decision 3: Must-have authorization controls for `foundation_auth` (from `remy-id`)

`foundation_auth` adopts six production controls proved in `remy-id`:

1. **Default-deny route declarations and exhaustiveness tests:** Declare explicit access policy on every route in [routes](../../../backends/foundation_auth/src/server/handlers/routes.rs) and [core handlers](../../../backends/foundation_auth/src/server/handlers/core.rs). Verify complete route coverage in [routing correctness tests](../../../backends/foundation_auth/tests/integration/auth_correctness/routing.rs).
2. **Credential-kind privilege caps:** Enforce token-kind limits in [client authentication](../../../backends/foundation_auth/src/client_auth/mod.rs) and [core handlers](../../../backends/foundation_auth/src/server/handlers/core.rs). Block bearer tokens and Model Context Protocol (MCP) tokens from destructive administration actions.
3. **Fail-closed audit-before-mutation middleware:** Require audit log writes to succeed before mutating state in the server `handlers/` layer.
4. **Primary-database revocation checks and sole-owner lockout protection:** Read revocation status from the primary database before accepting tokens. Block actions that delete or demote the sole `SuperAdmin` or `TenantOwner` in [user service](../../../backends/foundation_auth/src/server/services/user_service.rs) and [server storage](../../../backends/foundation_auth/src/server/storage.rs).
5. **Per-client audience isolation and CSRF protection:** Isolate issued token audiences per client in [token service](../../../backends/foundation_auth/src/server/services/token_service.rs). Enforce same-origin Cross-Site Request Forgery (CSRF) checks on cookie writes in [core handlers](../../../backends/foundation_auth/src/server/handlers/core.rs).
6. **RFC 8417 Security Event Tokens (SETs) and local revocation hook:** Support signed SETs in [JSON Web Token (JWT) helpers](../../../backends/foundation_auth/src/shared/jwt.rs) and a new `services/security_events_service.rs`. Expose a local `isRevoked` hook in [shared middleware](../../../backends/foundation_auth/src/shared/middleware.rs).

**Reason:** These six controls block multi-tenant privilege escalations, stale-replica token reuse, and accidental owner lockouts in production.

### Decision 4: Passkeys on Cloudflare Workers

`remy-id` omits passkey support entirely.
`foundation_auth` drops `webauthn-rs` on Wasm targets so Wasm builds need no native OpenSSL.
Instead, `shared::webauthn` uses pure-Rust `serde_cbor`, `p256`, and `ed25519-compact` ([WebAuthn module](../../../backends/foundation_auth/src/shared/webauthn/mod.rs)).
`cf-login-app` validates passkey registration and login once `foundation_db` includes the missing `passkeys` migration (Issue #3065).

**Reason:** Pure-Rust cryptography compiles cleanly to Wasm and matches the platform's existing `shared::webauthn` design.

## Questions and answers (Q&A)

| Question | Answer and evidence | Confirmed decision |
| --- | --- | --- |
| Does `remy-id` use Cedar or application-level RBAC/ReBAC? | No. `remy-id` has zero Cedar code and forbids application-level RBAC or ReBAC inside the identity service. | Keep `foundation_auth` focused on OIDC, sessions, and hard authorization boundaries. |
| Where do sealing, KEK/DEK, KMS, `WebCryptoSealer`, and zeroization live? | They live in `foundation_auth/src/keystore/` today. | Move them into `foundation_secrets` and make `foundation_auth` depend on `foundation_secrets`. |
| How do callers access the `foundation_secrets` Worker? | Public Hypertext Transfer Protocol (HTTP) routes increase exposure, while Service Bindings keep traffic internal. | Use `workers_dev = false` with zero public routes and allow Service Binding access only. |
| Does `foundation_secrets` copy Sigillo's history table and `.env` output? | No. Sigillo's replay table adds complexity, and `.env` files risk disk leaks. | Store current `(scope, name) -> sealed_blob`, log to Durable Streams, and inject YAML-mapped variables in memory. |
| Which `remy-id` safety rules are mandatory for `foundation_auth`? | Default-deny routes, credential caps, fail-closed audits, primary revocation checks, audience/CSRF guards, and RFC 8417 SETs. | Adopt all six controls across `routes.rs`, `core.rs`, `client_auth/`, `services/`, and `shared/`. |
| How do passkeys run on Cloudflare Workers? | `webauthn-rs` needs OpenSSL, while `foundation_auth` already has pure-Rust `shared::webauthn`. | Use pure-Rust `shared::webauthn` on Wasm and validate in `cf-login-app` once Issue #3065 lands. |
