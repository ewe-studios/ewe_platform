# Progress

Updated: 2027-01-01

## Active unit

All six stories (`01` through `06`) implemented and verified live on branch `foundation-api-surface`.

## Current step

Committing and pushing Story 04 (`foundation_cloudflare_ext` + `foundation_db` D1 sessions), updating `letsagent` checkpoint, and preparing final story verification summary.

## Done

- **Story 01 (`foundation_http`)**: `HttpMiddleware`, `RouteParams`, CORS response headers, streaming `CompressionMiddleware`, status/duration `LoggerMiddleware`, `CsrfMiddleware`, and `spec-by-example` tests (commit `111ad4df0a`).
- **Story 03a (`foundation_jsonschema` + `foundation_macros`)**: `ConstSchema`, `Validatable`, rich `#[derive(JsonSchema)]`, `no_std + alloc`, and `clippy -D warnings` (commit `111ad4df0a`).
- **Story 02 (`foundation_connectrpc` + `foundation_macros`)**: GET and streaming client interceptors, `HooksInterceptor`, `TypedMiddleware`/`FrameMiddleware`, `ConnectRpcServeWs` + `WsTransport` (`0x04` metadata + `ConnectWsAttachment`), typed `ErrorDetail`, `H2Pool`/`H3Pool`, and `generate!` filter fix (commit `c0c3af4f7f`).
- **Story 03b (`foundation_jsonrpc` + `foundation_mcp` + `foundation_macros`)**: JSON-RPC batching, `foundation_mcp` crate (`McpTool`, `McpServiceScope`, future-ready `McpResource`/`McpPrompt`), `#[foundation_mcp::tool]`, and `mcp = { ... }` on `foundation_http` route macros (commit `e87d6c8bb0`).
- **Story 06 (`foundation_logging` + `foundation_netio` + `foundation_deployment`)**: JSON logging, transport-injected `OtlpTransport`, W3C `TraceContext`, `MetricsRegistry`, `ClientInterceptor`, `MultipartBody` promotion, streaming `MultipartStreamParser`, and `SimpleResponse` helpers (commit `c7f59ecb77`).
- **Story 05 (`foundation_codegen` + `foundation_codegentools` + `foundation_http`)**: Unified `ServiceSurfaceIr`, OpenAPI 3.1/3.2, TypeScript, pure JavaScript + JSDoc, Rust client emitters, `genapi` CLI, and `OpenApiDocsHandler` Scalar/Swagger UI (commit `d939a9451f`).
- **Story 04 (`foundation_cloudflare_ext` + `foundation_db`)**: Feature-gated DO packs, `HibernatingWsHub<A>` with socket attachments and auto-response, `D1SessionMiddleware`, `D1DatabaseSession::batch`, and `wasm32` target verification.

## Next

- Align story `## Executable specification` file references in `.workbenches/foundation-api-surface/stories/` and commit them cleanly through `scenario_gate.py`.
- Run fresh verification checks (`letsagent verify`) and cross-platform/Dark Tower Linux verification before closing stories.

## Blockers

- None.

## Last check report

- Check: `cargo test -p foundation_cloudflare_ext --all-features --offline` + `wasm32-unknown-unknown` + `clippy -D warnings`
- Result: pass
- Evidence: exit 0; 11/11 acceptance tests, 8/8 unit/proptest tests, 7/7 feature checks, wasm32 check, and clippy passed with 0 warnings.
