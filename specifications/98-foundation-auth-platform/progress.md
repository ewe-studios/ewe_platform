# Research status

The research covers web apps only. `foundation_auth` is an API-only issuer with no screens or rendering.
`foundation_auth_ui` and `foundation_admin_ui` own separate planned web apps and screens. The application supplies its theme.
Both apps use `ewe_ui` and the `foundation_ui_native` renderer. The current auth UI crate exports types only.
Embedded login is the default. JavaScript mounts the login app. Custom clients can use the API directly.
Hosted login redirects to a dedicated service. The host can be a plain Worker, Durable Object, Cloudflare Container, or compatible platform.
The hosted example updates the internal database, redirects to the administration app, and still checks authorization.
The login and administration apps may use separate or colocated Durable Objects. The backend does not depend on either app.
The current proof list includes X, Google, Facebook, emailed magic links, and emailed tokens.
Phone remains optional. Twilio trial delivery supports verified recipients and predefined content for controlled tests; free public delivery is unverified.
OpenID Connect redirect, discovery, and token behavior remains standard HTTP behavior.
The only next owner decision is the canonical source for HTTP/OpenAPI and ConnectRPC contracts.
[Research](research.md)
