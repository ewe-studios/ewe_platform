# Upgrade the Ewe Platform API Surface

## North star

Give `ewe_platform` services one cohesive, ergonomic, protocol-safe Application Programming Interface (API) surface across Hypertext Transfer Protocol (HTTP), Connect Remote Procedure Call (ConnectRPC), Model Context Protocol (MCP), Open Application Programming Interface (OpenAPI) documentation, Cloudflare Workers and Durable Objects (DOs), and observability without giving up native Rust speed, WebAssembly (WASM) portability, or Deterministic Simulation Testing (DST).

## Context

The platform already owns deep transport, storage, security, and Cloudflare infrastructure (`foundation_http`, `foundation_netio`, `foundation_connectrpc`, `foundation_jsonschema`, `foundation_jsonrpc`, `foundation_codegen`, `foundation_codegentools`, `foundation_durables`, `foundation_ai`, `foundation_logging`, and `backends/cloudflare/*`).
This workbench closes the application-layer developer experience gaps identified in the oRPC comparison across six owner-approved API shapes.

## What we want

- As a service author, I want protocol-safe async HTTP middleware, preserved route parameters, streaming multipart parsing, working Cross-Origin Resource Sharing (CORS), response compression, and static caching across HTTP/1.1, HTTP/2, HTTP/3, Cloudflare Workers, and browser WASM.
- As an RPC author, I want complete ConnectRPC client and server interceptors, exposed typed and frame middleware, full-duplex ConnectRPC over WebSocket with DO hibernation, typed `ErrorDetail`, and multiplexed HTTP/2 and HTTP/3 pools.
- As an Artificial Intelligence (AI) and tool author, I want `foundation_jsonschema::Validatable` with `ConstSchema` and a `foundation_mcp` crate that auto-registers HTTP routes, ConnectRPC methods, and Durable Actions as MCP tools.
- As a Cloudflare developer, I want a feature-gated `foundation_cloudflare_ext` crate with formalized hibernating WebSocket DOs and D1 Sessions API bookmark propagation.
- As a client and API consumer, I want `foundation_codegen` and `foundation_codegentools` to emit OpenAPI 3.1/3.2, interactive Scalar and Swagger docs, TypeScript and pure JavaScript clients, and Rust clients from one source of truth.
- As an operator, I want structured JavaScript Object Notation (JSON) logging, transport-injected OpenTelemetry Protocol (OTLP) export, World Wide Web Consortium (W3C) trace propagation, and `Ctx`-injected metrics.

## Activities across the stories

Stories will follow the six approved tracks in release order after the owner selects the first story.

## Longer-term wants

- Media over QUIC (MoQ) integration (`moq-net`, `hang`, `moq-mux` over `foundation_netio::webtransport::WtSession`).
- Optional `McpResource` and `McpPrompt` traits on `McpServiceScope` after `McpTool` ships.
