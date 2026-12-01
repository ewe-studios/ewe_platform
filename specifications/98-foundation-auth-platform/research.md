# Research 98 · The Foundation authentication platform

## North star

Complete `foundation_auth` as a reusable OpenID Connect issuer for applications.
Provide one reusable login user interface (UI) in `foundation_auth_ui` and a dedicated administration panel in `foundation_auth_admin`.
An application supplies its theme and reuses the sign-in experience across web and native surfaces.
Cloudflare is one deployment target. Issuer behavior, account identity, and the login experience belong to the platform across deployments.

This document records research. The owner discussion proceeds one decision at a time.

## Glossary

| Term | Meaning |
| --- | --- |
| OpenID Connect (OIDC) | A protocol through which an application verifies who signed in. |
| Issuer | The service that authenticates users and signs identity tokens for applications. |
| Relying party | An application that trusts an issuer and verifies its identity tokens. |
| Subject | An account identifier within one issuer. |
| OAuth 2.0 | A protocol for delegated access. Some social providers use it to let a client read a user profile. |
| Proof Key for Code Exchange (PKCE) | A protocol that binds an authorization code to its originating client request. |
| Nonce | A value a client sends and later checks in its identity token. |
| JSON Web Key Set (JWKS) | A published set of public keys that clients use to verify signatures. JSON means JavaScript Object Notation. |
| Durable Object (DO) | A Cloudflare compute instance with private persistent storage. |
| WebAssembly (Wasm) | A compiled instruction format that Cloudflare Workers can execute. |

## Platform and package research

| Package | Research focus | Source evidence |
| --- | --- | --- |
| `foundation_auth` | Issuer behavior, provider sign-in, email proof, local accounts, and sessions across deployments. | The [issuer](../../backends/foundation_auth/src/server/idp_server.rs) and [provider tests](../../backends/foundation_auth/tests/integration/social_upstream/mod.rs) provide the starting point. |
| `foundation_auth_ui` | A reusable sign-in experience that accepts an application theme. | The [current crate](../../backends/foundation_auth_ui/src/lib.rs) exports request and response types. It does not yet supply the sign-in screens. |
| `foundation_auth_admin` | A dedicated panel for administrators of the identity platform. | The [provider administration handlers](../../backends/foundation_auth/src/server/handlers/provider_admin.rs) cover provider configuration. The reviewed checkout has no dedicated panel crate. |
| Web and native rendering | How the same login flow and theme appear through each renderer. | The [web renderer](../../backends/foundation_wasm_ui/docs/theming.md) supports scoped themes. The [native integration crate](../../backends/foundation_ui_native/README.md) uses the repository name `foundation_ui_native`. |

A theme controls presentation. Account identity, provider verification, and authorization decisions belong to the issuer.
The review distinguishes a reusable login flow from the rendering and deployment choices that deliver it.

```mermaid
flowchart LR
    App[Relying application] -->|Authorization request| Issuer[foundation_auth]
    Login[foundation_auth_ui] -->|Sign-in| Issuer
    Theme[Application theme] --> Login
    Login --> Web[Web renderer]
    Login --> Native[Native renderer]
    Admin[foundation_auth_admin] -->|Authorized administration| Issuer
    Issuer --> Provider[Google, GitHub, X, or email]
    Issuer -->|Identity token| App
```

The diagram shows logical responsibilities. It leaves the location of the sign-in screen open.
[OIDC Core](https://openid.net/specs/openid-connect-core-1_0.html) · [Discovery](https://openid.net/specs/openid-connect-discovery-1_0.html)

## What the repository establishes

Source snapshot: `9dd331997e6`. This review reads the implementation and existing tests. It includes no live sign-in or conformance run.

| Area | Observation | Why it matters |
| --- | --- | --- |
| Discovery and browser sign-in | The server registers discovery, authorization, token, UserInfo, callback, and key-set routes. The ordinary authorization handler returns a login prompt. The social callback can issue a downstream code. | A registered route alone gives no evidence that an independent application can finish the full browser flow. |
| Client support | Discovery advertises public clients and device grants. The code exchange reads a client secret. Token dispatch covers code, refresh, and client credentials. | Client software can select a flow that the endpoint does not complete. |
| Downstream proof | The social flow has upstream PKCE and an upstream nonce. The downstream code path does not preserve the application's challenge and nonce through that flow. | The application and upstream provider have distinct exchanges with distinct proofs. |
| Tokens and keys | The issuer signs identity tokens. The key-set handler emits one fixed key identifier and places a text-encoded public key in its key-material field. | A native token-generation test cannot establish compatibility with a standard client. Key persistence and rotation also affect returning clients. |
| Account and grant storage | Database code exists for users, clients, authorization codes, and refresh tokens. The issuer uses memory for pending social callbacks. | Code consumption spans a lookup and deletion. Refresh-token issuance lacks a corresponding storage call in the reviewed path. Runtime restarts also affect pending callbacks. |
| User information | The UserInfo handler reads email from access-token claims. The reviewed access-token generator omits email. | Applications cannot assume the returned email matches the account record. |
| Local accounts | The existing Cloudflare password example uses D1. The account model and provider administration helpers serve different purposes. | The example does not establish an administrator-only user directory or passwordless sign-in. |

[Issuer routes](../../backends/foundation_auth/src/server/handlers/routes.rs) · [Handler implementation](../../backends/foundation_auth/src/server/handlers/core.rs) · [Token service](../../backends/foundation_auth/src/server/services/token_service.rs) · [Storage](../../backends/foundation_auth/src/server/storage.rs) · [Existing Worker example](../../examples/cf-login-app/src/lib.rs)

## Identity sources

| Method | Evidence and limits |
| --- | --- |
| Google | Google supports OIDC discovery and signed identity tokens. Its stable subject identifies the account. Email can change. |
| GitHub | The OAuth user profile supplies an account identifier. A public profile can omit email. The email endpoint provides verification and primary-address information with the appropriate access. |
| Twitter/X | X documents OAuth 2.0 with PKCE and a signed-in user endpoint. The fixture matches the nested user identifier. The fixture supplies neither live login evidence nor evidence of email access. |
| Magic link | Mailbox access can establish an email identity. A mail scanner can open a link before its recipient. A confirmation page separates link preview from redemption. |
| Emailed code | Code entry can establish the same email identity. Short codes make expiry, attempt limits, and durable single-use redemption important. Password reset is a separate operation. |

The X fixture uses a form secret. X documents Basic client authentication for confidential web applications.
X documents optional email through the `users.email` scope and the `confirmed_email` profile field. The fixture uses different field names.
It also returns a refresh token without requesting `offline.access`. These differences limit conclusions about a real registered X application.
[Provider tests](../../backends/foundation_auth/tests/integration/social_upstream/mod.rs) · [Upstream client](../../backends/foundation_auth/src/shared/upstream_client.rs) · [X token exchange](https://docs.x.com/fundamentals/authentication/oauth-2-0/user-access-token) · [X user profile](https://docs.x.com/x-api/users/get-my-user)

A provider subject and a local user represent different records. Two methods can report the same address with different evidence of control.
Account linking, identity recovery, and administrator bootstrap affect whether one person keeps a stable local subject.
A directory can show users and linked methods without exposing proofs or provider credentials.
The current research leaves account linking policy and administrator powers open.
[Google identity](https://developers.google.com/identity/openid-connect/openid-connect) · [GitHub email](https://docs.github.com/en/rest/users/emails) · [Cloudflare email sending](https://developers.cloudflare.com/email-service/)

## Deployment case study · Cloudflare

| Question | Worker and SQLite-backed Durable Object | Worker and Cloudflare Container |
| --- | --- | --- |
| Where does Rust run? | The Worker runtime executes Wasm. The repository already exercises object storage and individual authentication components. | A container runs a native Rust executable. A Worker and an object manage routing and lifecycle. |
| What survives a restart? | Object SQLite persists. Process memory does not. Transactions cover one object's storage. | Local container disk is ephemeral. A Cloudflare-only design could use a Worker binding to D1 or a storage object through a private adapter. |
| What affects compatibility? | The full issuer, cryptography, async storage, and outbound provider requests lack a combined runtime result. The current passkey dependency uses native OpenSSL. | Native dependencies fit this model more directly. The interface to durable Cloudflare storage still needs investigation. |
| How do secrets and keys behave? | Worker secret bindings can supply credentials. Public keys and signing key identifiers still need continuity across deployments. | The Worker can supply secrets at startup. Container replacement and key rotation are separate events. |
| What affects operations? | Object eviction, per-object throughput, and execution limits affect sign-in. Object alarms can schedule cleanup. | Cold starts can delay callbacks. Containers add compute charges and need the Workers Paid plan. Outbound access is configurable. |

The object design keeps state and execution together. The container design reduces uncertainty around native libraries while introducing a storage boundary.
Neither host resolves the protocol findings above. Neither has a verified full Ewe issuer result in this review.
[Object storage](https://developers.cloudflare.com/durable-objects/api/sqlite-storage-api/) · [Object lifecycle](https://developers.cloudflare.com/durable-objects/concepts/durable-object-lifecycle/) · [Rust Workers](https://developers.cloudflare.com/workers/languages/rust/) · [Container architecture](https://developers.cloudflare.com/containers/concepts/architecture/) · [Container secrets](https://developers.cloudflare.com/containers/examples/env-vars-and-secrets/) · [Container pricing](https://developers.cloudflare.com/containers/platform/pricing/)

## Current owner discussion

Should applications redirect users to an issuer-hosted sign-in screen, embed the shared sign-in screens in the application, or support both?
The choice determines where the user enters credentials and where the application's theme takes effect.
An embedded entry screen can still open a provider's authorization page in the system browser.

[Social identity broker research](../completed/57-foundation-social-and-keychain/social-login-requirements.md) · [Earlier application specification](../48-foundation-auth-app/start.md)
