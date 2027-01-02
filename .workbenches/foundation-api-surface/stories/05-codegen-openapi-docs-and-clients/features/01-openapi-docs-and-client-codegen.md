# Feature: OpenAPI Docs and Multi-Language Client Code Generation

## Context

`ServiceSurfaceIr` is the canonical Intermediate Representation (IR) in `foundation_codegen` for Hypertext Transfer Protocol (HTTP) routes, Connect Remote Procedure Call (ConnectRPC) services, request and response schemas, and error schemas.
`foundation_codegentools` turns `ServiceSurfaceIr` into Open Application Programming Interface (OpenAPI) 3.1 or 3.2 documents, TypeScript (TS) clients, pure JavaScript (JS) + JSDoc clients, and Rust clients.
A pure JavaScript + JSDoc client contains valid ES modules with JSDoc `@typedef`, `@param`, and `@returns` comments and zero TypeScript syntax.
`enable_openapi` registers the OpenAPI specification endpoint and interactive Scalar or Swagger User Interface (UI) on `HttpApp`, `CfHttpApp`, and `WasmHttpApp`.

## Scenarios

```gherkin
Feature: OpenAPI docs and multi-language client code generation

  Rule: ServiceSurfaceIr captures HTTP routes, ConnectRPC methods, and schemas in one model

    Scenario: ServiceSurfaceIr collects HTTP routes and ConnectRPC methods together
      Given a service surface containing one HTTP route and one ConnectRPC unary procedure
      When foundation_codegen builds ServiceSurfaceIr from the scanned surface
      Then ServiceSurfaceIr holds both operations with their request, response, and error schemas

    Scenario: Duplicate operation identifiers or missing schemas fail IR validation
      Given a ServiceSurfaceIr with two operations sharing one operation identifier
      When the emitter validates ServiceSurfaceIr before code generation
      Then validation fails with a duplicate operation error
      And no output files are written

  Rule: OpenAPI emitter produces compliant OpenAPI 3.1 and 3.2 documents

    Scenario: Emitter renders OpenAPI 3.1 document with component schemas
      Given a valid ServiceSurfaceIr with HTTP and ConnectRPC operations
      When foundation_codegentools emits OpenAPI version 3.1
      Then the output JSON declares openapi 3.1.0 with paths and component schemas for every operation

    Scenario: Emitter renders OpenAPI 3.2 document with RPC and streaming extensions
      Given a valid ServiceSurfaceIr with a server-streaming operation
      When foundation_codegentools emits OpenAPI version 3.2
      Then the output JSON declares openapi 3.2.0 and includes the streaming operation metadata

  Rule: Client emitters produce TypeScript, pure JavaScript with JSDoc, and Rust clients

    Scenario: TypeScript emitter produces typed client methods and interfaces
      Given a valid ServiceSurfaceIr
      When foundation_codegentools runs the TypeScript client emitter
      Then the generated TypeScript module exports typed request and response interfaces and async client methods

    Scenario: Pure JavaScript emitter produces zero-build ESM with JSDoc types
      Given a valid ServiceSurfaceIr
      When foundation_codegentools runs the JavaScript JSDoc client emitter
      Then the generated JavaScript module contains JSDoc @typedef, @param, and @returns blocks
      And the generated JavaScript module parses as standard ECMAScript without TypeScript compilation

    Scenario: Rust emitter produces a typed foundation_netio client
      Given a valid ServiceSurfaceIr
      When foundation_codegentools runs the Rust client emitter
      Then the generated Rust module defines typed request and response structs and client methods using HttpClient

  Rule: enable_openapi serves OpenAPI JSON and Scalar or Swagger UI across all HttpApp hosts

    Scenario: Native HttpApp serves OpenAPI JSON and Scalar UI
      Given a native HttpApp configured with enable_openapi using Scalar UI
      When a client requests the OpenAPI JSON path and the docs UI path
      Then the OpenAPI JSON path returns status 200 with application/json content
      And the docs UI path returns status 200 with the Scalar HTML document pointing to the spec path

    Scenario: Native HttpApp serves Swagger UI when Swagger is selected
      Given a native HttpApp configured with enable_openapi using Swagger UI
      When a client requests the docs UI path
      Then the docs UI path returns status 200 with the Swagger UI HTML document

    Scenario: CfHttpApp serves OpenAPI JSON and interactive docs on Cloudflare Workers
      Given a CfHttpApp configured with enable_openapi
      When a Worker request fetches the OpenAPI JSON path and the docs UI path
      Then both routes return status 200 with valid OpenAPI JSON and docs HTML

    Scenario: WasmHttpApp serves OpenAPI JSON and interactive docs in browser WebAssembly
      Given a WasmHttpApp configured with enable_openapi
      When a browser WebAssembly request fetches the OpenAPI JSON path and the docs UI path
      Then both routes return status 200 with valid OpenAPI JSON and docs HTML

    Scenario: Disabling interactive UI exposes only the specification endpoint or returns 404 for docs UI
      Given an HttpApp configured with enable_openapi and docs UI disabled
      When a client requests the docs UI path
      Then the server returns status 404 while the OpenAPI JSON path returns status 200
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| Build `ServiceSurfaceIr` | Behaviour | `foundation_codegen` scans a crate or registered service descriptors. | Produces a validated IR of routes, RPC procedures, schemas, and errors. |
| Emit OpenAPI spec | Entity | Caller selects OpenAPI 3.1 or 3.2 output. | Writes a valid OpenAPI JSON or YAML document. |
| Emit TypeScript client | Entity | Caller runs the TypeScript emitter on `ServiceSurfaceIr`. | Writes `.ts` client modules with interfaces and typed async calls. |
| Emit JavaScript + JSDoc client | Entity | Caller runs the JavaScript emitter on `ServiceSurfaceIr`. | Writes standard `.js`/`.mjs` modules with JSDoc `@typedef`, `@param`, and `@returns`. |
| Emit Rust client | Entity | Caller runs the Rust emitter on `ServiceSurfaceIr`. | Writes typed Rust client modules over `foundation_netio::HttpClient`. |
| Enable OpenAPI docs | Behaviour | App calls `enable_openapi` on `HttpApp`, `CfHttpApp`, or `WasmHttpApp`. | Mounts the spec JSON route and Scalar or Swagger UI route. |

## Scope

Inside:
- `foundation_codegen::ServiceSurfaceIr` data structures and builder/validator.
- `foundation_codegentools` OpenAPI 3.1 and 3.2 emitter, TypeScript emitter, pure JavaScript + JSDoc emitter, and Rust client emitter.
- `enable_openapi` on `HttpApp`, `CfHttpApp`, and `WasmHttpApp` with Scalar UI and Swagger UI.

Outside:
- Legacy provider spec normalization for external cloud vendors (`foundation_openapi::UnifiedGenerator` stays compatible).
- Runtime request validation inside `foundation_jsonschema` (owned by Story 03).

### Data models

| Model | Data and rules | Who controls it |
| --- | --- | --- |
| `ServiceSurfaceIr` | Holds service metadata, unique `OperationIr` entries, named `SchemaIr` entries, and security schemes. | `foundation_codegen` |
| `OperationIr` | Holds `operation_id`, transport kind (`Http`, `ConnectUnary`, `ConnectServerStream`, `ConnectClientStream`, `ConnectBidiStream`), path, method, input, output, and error schemas. | `foundation_codegen` |
| `OpenApiVersion` | Enumerates `V3_1` (`3.1.0`) and `V3_2` (`3.2.0`). | `foundation_codegentools` |
| `ClientTarget` | Enumerates `TypeScript`, `JavaScriptJsDoc`, and `Rust`. | `foundation_codegentools` |
| `OpenApiDocsConfig` | Holds `spec_path` (default `"/openapi.json"`), `docs_path` (default `"/docs"`), and `ui` (`Scalar`, `Swagger`, `Both`, `None`). | `foundation_http` |

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Bound | Every `OperationIr` inside one `ServiceSurfaceIr` has a unique `operation_id`. |
| L2 | Linkage | Every schema reference in an operation resolves to a schema inside `ServiceSurfaceIr::schemas`. |
| L3 | Atomicity | A validation error prevents writing any OpenAPI or client file. |
| L4 | Linkage | The TypeScript, JavaScript + JSDoc, and Rust emitters emit one client method per operation in `ServiceSurfaceIr`. |
| L5 | Bound | Pure JavaScript + JSDoc output contains zero TypeScript-only syntax and parses as standard ECMAScript. |
| L6 | Ordering | `enable_openapi` mounts both `spec_path` and `docs_path` before the app serves requests. |

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | OpenAPI 3.1/3.2, TypeScript, pure JavaScript + JSDoc, and Rust outputs derive from the same `ServiceSurfaceIr`. |
| I2 | All three app hosts (`HttpApp`, `CfHttpApp`, `WasmHttpApp`) support identical `enable_openapi` configuration. |
| I3 | Generated JavaScript + JSDoc clients parse cleanly without a TypeScript compiler. |
