# Research 98 · The Foundation authentication platform

For current owner decisions and acceptance requirements, see the [discovery index](discovery/index.md).
This document preserves the earlier research.

## North star

Complete `foundation_auth` as a reusable OpenID Connect issuer for applications.
This research covers web applications. `foundation_auth` stays API-only, with no screens or rendering.
The intended design has separate login and administration web apps: `foundation_auth_ui` and `foundation_admin_ui`.
Both apps use the Ewe UI system for web through `ewe_ui` and the `foundation_ui_native` renderer.
The current `foundation_auth_ui` crate exports request and response types only. It has no login screens or theme logic yet.
The application supplies its theme. Both apps and custom clients consume the same `foundation_auth` API.
Cloudflare is one deployment target. Issuer behavior, account identity, and the login experience belong to the platform across deployments.

This document records research. The owner discussion proceeds one decision at a time.

## Glossary

| Term | Meaning |
| --- | --- |
| Application programming interface (API) | A defined way for software to request operations from another service. |
| OpenID Connect (OIDC) | A protocol through which an application verifies who signed in. |
| Hypertext Transfer Protocol (HTTP) | The protocol used for standard web requests and responses. |
| Issuer | The service that authenticates users and signs identity tokens for applications. |
| Relying party | An application that trusts an issuer and verifies its identity tokens. |
| Subject | An account identifier within one issuer. |
| OAuth 2.0 | A protocol for delegated access. Some social providers use it to let a client read a user profile. |
| Proof Key for Code Exchange (PKCE) | A protocol that binds an authorization code to its originating client request. |
| Nonce | A value a client sends and later checks in its identity token. |
| JSON Web Key Set (JWKS) | A published set of public keys that clients use to verify signatures. JSON means JavaScript Object Notation. |
| OpenAPI Specification (OpenAPI) | A format that describes HTTP API operations. |
| Protocol Buffers (Protobuf) | A language-neutral format for defining messages and service methods. |
| ConnectRPC | A remote procedure call protocol that uses Protobuf service definitions. |
| Durable Object (DO) | A Cloudflare compute instance with private persistent storage. |
| WebAssembly (Wasm) | A compiled instruction format that Cloudflare Workers can execute. |

## Platform and package research

| Package | Research focus | Source evidence |
| --- | --- | --- |
| `foundation_auth` | API-only issuer behavior, provider sign-in, email proof, local accounts, and sessions across deployments. | The [issuer](../../backends/foundation_auth/src/server/idp_server.rs) and [provider tests](../../backends/foundation_auth/tests/integration/social_upstream/mod.rs) provide the starting point. It contains no screens or rendering. |
| `foundation_auth_ui` | The planned web login app and screens. The application supplies its theme. | The [current crate](../../backends/foundation_auth_ui/src/lib.rs) exports request and response types only. |
| `foundation_admin_ui` | The planned, separate web administration app and screens. | The [provider administration handlers](../../backends/foundation_auth/src/server/handlers/provider_admin.rs) cover provider configuration. The inspected checkout has no dedicated administration UI crate. |
| Web rendering | How both web apps use the Ewe UI system and supplied theme. | The [web renderer](../../backends/foundation_wasm_ui/docs/theming.md) supports scoped themes. The [renderer crate](../../backends/foundation_ui_native/README.md) is named `foundation_ui_native`; `ewe_ui` provides the web app shell. |

A theme controls presentation. Account identity, provider verification, and authorization decisions belong to the issuer.
The review distinguishes a reusable login flow from the rendering and deployment choices that deliver it.

```mermaid
flowchart LR
    App[Relying application] -->|Default: JavaScript mount or direct crate use| Login[foundation_auth_ui web app]
    App -->|Hosted sign-in redirect| Hosted[Dedicated auth service]
    App -->|Custom client| Issuer[foundation_auth API]
    Login -->|Same API| Issuer
    Hosted -->|Same API| Issuer
    Theme[Application-supplied theme] --> Login
    Login --> Web[Web renderer]
    Admin[foundation_admin_ui web app] -->|Separate API consumer| Issuer
    Issuer --> Provider[X, Google, Facebook, emailed magic link, or emailed token]
    Issuer --> Store[Internal account database]
    Hosted -. Optional signed notification after login .-> AppHook[Application-chosen endpoint]
    Login -->|Redirect after login| Admin
```

The diagram shows two distinct web apps that use the same issuer API.
The application supplies the theme. JavaScript mounts the login app for the default embedded mode.
Hosted mode redirects to a dedicated authentication service, such as a Cloudflare Durable Object.
The backend can run in a plain Cloudflare Worker, Durable Object, Cloudflare Container, or another compatible host.
The host wires in the login app. After login, it updates the internal database and redirects to the administration app.
The administration app still checks authorization. The two apps may use separate or colocated Durable Objects; this choice remains undecided.
The current `foundation_auth_ui` crate exports types only. The web app and screens do not exist yet.
The example mounts the login app with [`ewe_ui`](../../bin/ewe_ui/README.md). It redirects to the separate administration app after login.
The issuer keeps standard OpenID Connect redirect, discovery, and token behavior over HTTP.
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

[Issuer routes](../../backends/foundation_auth/src/server/handlers/routes.rs) · [Handler implementation](../../backends/foundation_auth/src/server/handlers/core.rs) · [Token service](../../backends/foundation_auth/src/server/services/token_service.rs) · [Storage](../../backends/foundation_auth/src/server/storage.rs) · [Existing Worker example](../../backends/foundation_auth/examples/cf-login-app/src/lib.rs)

## API contract and code generation research

The shared issuer API must serve HTTP and ConnectRPC clients. OpenAPI describes HTTP operations.
ConnectRPC uses Protobuf service definitions. OpenAPI or Swagger tooling can describe the HTTP side.
The OpenAPI tooling and Protobuf definitions may need a shared contract.
The owner has not selected the canonical source or generation direction.

The repository provides two relevant examples: [OpenAPI support](../../backends/foundation_openapi/src/lib.rs) and [ConnectRPC code generation](../../backends/foundation_connectrpc/README.md#code-generation).
The ConnectRPC example uses Protobuf definitions and Rust code-first methods. This offers a concrete alternative to OpenAPI-first generation.

## Identity sources

| Method | Evidence and limits |
| --- | --- |
| Google | Google supports OIDC discovery and signed identity tokens. Its stable subject identifies the account. Email can change. |
| Facebook | The owner includes Facebook in the current proof list. Live provider login remains unverified. |
| Twitter/X | X is in the current proof list. The fixture matches the nested user identifier, but it gives no live login evidence. |
| Emailed magic link | Mailbox access can establish an email identity. A mail scanner can open a link before its recipient. A confirmation page separates link preview from redemption. |
| Emailed token | Token entry can establish an email identity. Expiry, attempt limits, and single-use redemption need research. |
| Phone | Optional if free delivery proves viable. No free public service is confirmed. Twilio trial delivery supports verified recipients for controlled tests only. |

The X fixture uses a form secret. X documents Basic client authentication for confidential web applications.
X documents optional email through the `users.email` scope and the `confirmed_email` profile field. The fixture uses different field names.
It also returns a refresh token without requesting `offline.access`. These differences limit conclusions about a real registered X application.
[Provider tests](../../backends/foundation_auth/tests/integration/social_upstream/mod.rs) · [Upstream client](../../backends/foundation_auth/src/shared/upstream_client.rs) · [X token exchange](https://docs.x.com/fundamentals/authentication/oauth-2-0/user-access-token) · [X user profile](https://docs.x.com/x-api/users/get-my-user) · [Twilio trial limits](https://www.twilio.com/docs/usage/trials)

Earlier research covered GitHub. The owner has not included GitHub in the latest proof list.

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

## Owner decision and open question

The owner selects web-only login and administration apps. `foundation_auth_ui` and `foundation_admin_ui` own distinct screens.
The embedded login app is the default. It uses `ewe_ui` and the `foundation_ui_native` renderer.
The application supplies its theme. JavaScript mounts the login app. The current crate exports types only; the screens do not exist yet.
Hosted login redirects to a dedicated service. The backend can run on a plain Worker, Durable Object, Cloudflare Container, or compatible host.
The host wires in the login app, calls the same issuer API, updates the internal database, and redirects to the administration app.
The administration app still checks authorization. Its Durable Object may be separate from or colocated with the login app.
The backend remains independent of the web apps. Custom clients can use its API directly.
The latest proof list includes X, Google, Facebook, emailed magic links, and emailed tokens. Phone is optional if free delivery proves viable.
Twilio trial delivery is limited to verified recipients and predefined message content, so it supports controlled tests only. No free public phone delivery is confirmed.

The issuer keeps standard OpenID Connect redirect, discovery, and token behavior over HTTP.
HTTP/OpenAPI and ConnectRPC need a shared contract. OpenAPI describes HTTP operations. ConnectRPC uses Protobuf service definitions.
The next owner question is: should Protobuf service definitions generate both ConnectRPC and HTTP/OpenAPI contracts, or should another source be canonical?

[Social identity broker research](../../specifications/completed/57-foundation-social-and-keychain/social-login-requirements.md) · [Earlier application specification](../../specifications/48-foundation-auth-app/start.md)
