---
status: completed
completed: 2027-01-01
---

# Generate OpenAPI Docs and Multi-Language Clients from Service Surface IR

## Product goals

- `../../GOAL.md#what-we-want`

## Context

`ServiceSurfaceIr` is the single Intermediate Representation (IR) in `foundation_codegen` that captures Hypertext Transfer Protocol (HTTP) routes, Connect Remote Procedure Call (ConnectRPC) services, schema definitions, and typed errors.
Open Application Programming Interface (OpenAPI) 3.1 and 3.2 are machine-readable specifications that describe HTTP and Remote Procedure Call (RPC) endpoints and JavaScript Object Notation (JSON) schemas.
`foundation_codegentools` reads `ServiceSurfaceIr` and emits OpenAPI specifications and typed client libraries.
Interactive documentation pages (Scalar and Swagger User Interface (UI)) let developers inspect and call endpoints directly from a browser.
`enable_openapi` mounts the OpenAPI JSON route and the selected interactive UI route on `HttpApp`, `CfHttpApp`, and `WasmHttpApp`.

## Rust runtime

Valtron (`#[valtron::test]`).

## Owner's outcome

As a client and Application Programming Interface (API) consumer, I want `foundation_codegen` and `foundation_codegentools` to emit OpenAPI 3.1 and 3.2, interactive Scalar and Swagger docs, TypeScript (TS) and pure JavaScript (JS) + JSDoc clients, and Rust clients from one source of truth.

## Start

`foundation_codegen` scans Rust crates and `foundation_openapi` normalizes external provider specs, while `foundation_http` serves routes on native, Cloudflare Workers (`CfHttpApp`), and browser WebAssembly (`WasmHttpApp`).
Service authors still lack one IR that emits OpenAPI 3.1 and 3.2, interactive docs, and multi-language client Software Development Kits (SDKs).

## Behaviours

- B1: `foundation_codegen::ServiceSurfaceIr` extracts HTTP routes, ConnectRPC methods, input schemas, output schemas, and error schemas into one model.
- B2: `foundation_codegentools` emits a valid OpenAPI 3.1 or 3.2 specification document from `ServiceSurfaceIr`.
- B3: `foundation_codegentools` emits a typed TypeScript client with request, response, and error types from `ServiceSurfaceIr`.
- B4: `foundation_codegentools` emits a pure JavaScript client with complete JSDoc annotations and no build step from `ServiceSurfaceIr`.
- B5: `foundation_codegentools` emits a Rust client backed by `foundation_netio` (`HttpClient` and `PreparedRequest`) from `ServiceSurfaceIr`.
- B6: `enable_openapi` exposes the OpenAPI specification route and Scalar or Swagger UI on `HttpApp`, `CfHttpApp`, and `WasmHttpApp`.
- B7: `foundation_codegentools` rejects invalid or incomplete `ServiceSurfaceIr` definitions with a typed error instead of emitting broken code.

## Examples

### Example: Emit OpenAPI 3.2, TypeScript, pure JavaScript, and Rust clients from one service

A service author defines an HTTP route and a ConnectRPC service in Rust.
`foundation_codegen` builds one `ServiceSurfaceIr`.
`foundation_codegentools` emits an OpenAPI 3.2 JSON document, a TypeScript client module, a pure JavaScript + JSDoc module, and a Rust client module.
`enable_openapi` serves the OpenAPI JSON and Scalar UI on `HttpApp`, `CfHttpApp`, and `WasmHttpApp`.

#### Narratives

1. A service author registers HTTP routes and ConnectRPC procedures in a crate.
2. `foundation_codegen` scans the crate and produces `ServiceSurfaceIr`.
3. `foundation_codegentools` emits an OpenAPI 3.1 or 3.2 specification from `ServiceSurfaceIr`.
4. `foundation_codegentools` emits TypeScript, pure JavaScript + JSDoc, and Rust client files from the same IR.
5. The application calls `enable_openapi` on `HttpApp`, `CfHttpApp`, or `WasmHttpApp`.
6. A browser loads the interactive Scalar or Swagger UI and fetches the OpenAPI specification.

#### Activities

- Build IR: scan routes, procedures, and schemas into `ServiceSurfaceIr`.
- Emit targets: write OpenAPI 3.1 or 3.2, TypeScript, pure JavaScript + JSDoc, and Rust clients.
- Serve docs: attach OpenAPI JSON and Scalar or Swagger UI to all app hosts.

### Example: Negative case — unresolved schema or duplicate operation identifier fails generation

A service defines two operations with the same operation identifier or references a missing schema name.
`foundation_codegentools` stops before writing files and returns a typed validation error identifying the conflicting or missing symbol.

#### Narratives

1. A caller passes a `ServiceSurfaceIr` with duplicate operation identifiers or a dangling schema reference.
2. The emitter validates the IR before rendering output.
3. Generation stops with a typed error and writes zero partial files.

#### Activities

- Validate IR: check operation uniqueness and schema references.
- Fail cleanly: report exact offending symbol without writing output.

## Entities and aggregates

| Entity or aggregate | Role |
| --- | --- |
| `ServiceSurfaceIr` | Canonical description of HTTP endpoints, ConnectRPC procedures, schemas, and errors. |
| OpenAPI emitter | Renders OpenAPI 3.1.0 or 3.2.0 documents from `ServiceSurfaceIr`. |
| TypeScript client emitter | Renders typed TypeScript client functions and interfaces. |
| JavaScript JSDoc client emitter | Renders zero-build JavaScript modules with JSDoc `@typedef`, `@param`, and `@returns` tags. |
| Rust client emitter | Renders typed Rust client structs over `foundation_netio::HttpClient`. |
| OpenAPI docs middleware or routes | Serves `/openapi.json` and Scalar or Swagger HTML pages on all `HttpApp` variants. |

## End

One service definition drives OpenAPI 3.1 and 3.2 specifications, live Scalar and Swagger docs across native, Workers, and browser hosts, and typed TypeScript, JavaScript + JSDoc, and Rust clients.

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | research-approval | during-writing | Every research note has the owner's approval. |
| 02 | 01-openapi-docs-and-client-codegen | after-feature | Proves `ServiceSurfaceIr`, OpenAPI 3.1/3.2, TS, JS+JSDoc, Rust emitters, and `enable_openapi` on all three app kinds. |
| 03 | 10-stack-rust | after-story | Confirms Rust build, tests, and workspace lints pass. |

## Authority and boundaries

- `foundation_codegen` owns `ServiceSurfaceIr` construction and validation.
- `foundation_codegentools` owns OpenAPI 3.1/3.2, TypeScript, pure JavaScript + JSDoc, and Rust client emitters.
- `foundation_http` owns `enable_openapi` integration on `HttpApp`, `CfHttpApp`, and `WasmHttpApp`.
- `foundation_jsonschema` owns `ConstSchema` definitions consumed by `ServiceSurfaceIr`.
