# Research notes

Ewe plays two roles. It checks upstream identities and issues its own identity tokens to applications.
The two exchanges use separate client registrations and proofs.
Cloudflare can host either runtime. Persistent account state and signing keys have a lifecycle beyond an individual process.
[Evidence and sources](research.md)

`foundation_auth` is an API-only issuer. It contains no screens or rendering.
`foundation_auth_ui` is the intended owner of shared Rust login screens and theme integration.
The current crate exports request and response types only. The shared view does not exist yet.
The application supplies its theme.
Existing web and native renderers display the view. JavaScript mounts it for embedded login.
The Cloudflare host wires it in for hosted login.
Custom clients can use the same API without `foundation_auth_ui`.
Hosted login redirects to a dedicated authentication service. Both login paths use the same API.
The separate administration panel also consumes that API.
After hosted login, the service updates its internal database. An optional signed webhook can notify an application-chosen endpoint.
The legacy `cf-login-app` example consumes `foundation_auth_ui` types and owns its templates. Those templates do not establish the future UI crate design.
OpenID Connect redirect, discovery, and token behavior remains standard HTTP behavior.
OpenAPI describes HTTP operations. ConnectRPC uses Protobuf service definitions.
The owner has not selected the canonical contract source or generation direction.
