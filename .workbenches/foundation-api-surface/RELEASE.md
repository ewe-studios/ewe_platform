# Releases

## 01 - Foundation API Surface

Delivers the six approved API surface tracks across `foundation_http`, `foundation_connectrpc`, `foundation_jsonschema`, `foundation_mcp`, `foundation_cloudflare_ext`, `foundation_codegen`, `foundation_codegentools`, `foundation_netio`, and `foundation_logging`.

| Story | Capability at launch |
| --- | --- |
| `01-http-middleware-and-routing` | Protocol-safe async `HttpMiddleware`, `RouteParams`, CORS headers, streaming compression, response logging, CSRF, and static caching. |
| `02-connectrpc-interceptors-and-ws` | GET and streaming client interceptors, `HooksInterceptor`, exposed `TypedMiddleware`/`FrameMiddleware`, ConnectRPC over WebSocket, typed `ErrorDetail`, H2/H3 pools, and `generate!` filter fix. |
| `03-jsonschema-validatable-and-mcp` | `ConstSchema`, `Validatable`, rich `#[derive(JsonSchema)]`, JSON-RPC batching, and `foundation_mcp` with auto-registration and Durable Actions bridge. |
| `04-cloudflare-ext-consolidation` | Feature-gated `foundation_cloudflare_ext`, `HibernatingWsHub<A>` with socket attachments, and D1 Sessions API bookmarks. |
| `05-codegen-openapi-docs-and-clients` | Unified `ServiceSurfaceIr`, OpenAPI 3.1/3.2, Scalar/Swagger UI on all `HttpApp` kinds, TypeScript/JavaScript clients, and Rust clients. |
| `06-observability-and-netio-upgrades` | `foundation_logging` JSON + `OtlpTransport`, W3C `TraceContext` and `MetricsRegistry` in `Ctx`, `ClientInterceptor`, streaming multipart parser, and `SimpleResponse` helpers. |

### Estimation

To be estimated per story once the owner confirms the first story.

### Deadline

No date.
