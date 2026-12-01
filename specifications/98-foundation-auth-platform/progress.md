# Research status

The research records `foundation_auth` as an API-only issuer with no screens or rendering.
Embedded login is the default. The owner selects `foundation_auth_ui` to own shared Rust login screens and theme integration.
The application supplies its theme. Existing web and native renderers display the view. JavaScript mounts it.
The Cloudflare host wires the view in for hosted login. The current crate exports types only; the view does not exist yet.
Custom clients can use the same API without `foundation_auth_ui`.
Hosted login redirects to a dedicated authentication service. Both login modes and the separate administration panel use the same API.
After hosted login, the service updates its internal database and may send signed data to an application-chosen endpoint.
OpenID Connect redirect, discovery, and token behavior remains standard HTTP behavior.
The next owner decision is the canonical contract source for HTTP/OpenAPI and ConnectRPC generation.
The Cloudflare comparison remains a deployment case study.
[Research](research.md)
