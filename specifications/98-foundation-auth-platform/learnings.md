# Research notes

Ewe plays two roles. It checks upstream identities and issues its own identity tokens to applications.
The two exchanges use separate client registrations and proofs.
Cloudflare can host either runtime. Persistent account state and signing keys have a lifecycle beyond an individual process.
[Evidence and sources](research.md)

`foundation_auth` is an API-only issuer. This research covers web apps only.
`foundation_auth_ui` and `foundation_admin_ui` own separate planned apps and screens. The application supplies its theme.
The current auth UI crate exports types only. `ewe_ui` and `foundation_ui_native` provide the web app system and renderer.
Embedded login is the default. JavaScript mounts the login app. Custom clients can use the API directly.
The backend can run on a Worker, Durable Object, Cloudflare Container, or another compatible host.
The hosted example updates the database, redirects to the admin app, and checks authorization.
The apps may use separate or colocated Durable Objects. The backend remains independent of them.
The proof list includes X, Google, Facebook, emailed magic links, and emailed tokens. Free phone delivery is unverified.
Twilio trial delivery restricts recipients and message content, so it supports controlled tests only.
OpenID Connect redirects, discovery, and token operations keep standard HTTP behavior.
OpenAPI describes HTTP operations. ConnectRPC uses Protobuf service definitions.
The sole next owner decision is the canonical source for HTTP/OpenAPI and ConnectRPC contracts.
