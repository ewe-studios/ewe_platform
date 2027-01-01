---
status: completed
completed: 2027-01-01
---

# Schema validation, compile-time schemas, and Model Context Protocol (MCP)

## Product goals

- `../../GOAL.md`

## Context

`foundation_jsonschema` validates JavaScript Object Notation (JSON) instances across JSON Schema Draft 4 through Draft 2020-12, while `foundation_macros` currently emits only flat primitive JSON schemas in `#[derive(JsonSchema)]`.
To share one typed validation and schema contract across Hypertext Transfer Protocol (HTTP) routes, Connect Remote Procedure Call (ConnectRPC) services, Durable Actions, and Model Context Protocol (MCP) tools without heap allocations at schema definition time, `foundation_jsonschema` needs a constant `ConstSchema` representation and a `Validatable` trait.
Because array schemas require both homogeneous `items` and tuple `prefix_items` (`Draft 2020-12`), `ConstSchema` carries `items: Option<&'static ConstSchema>` and `prefix_items: &'static [ConstSchema]` alongside scalar, object, and reference fields.

`foundation_jsonrpc` provides single JSON-RPC 2.0 messages and framing, but lacks request and response array batching (`Vec<JsonRpcBatchItem>`) required by MCP transports.
On top of `ConstSchema`, `Validatable`, and `foundation_jsonrpc` batching, a new `foundation_mcp` crate exposes `McpTool`, `McpServiceScope`, and MCP protocol handlers over HTTP, Server-Sent Events (SSE), Cloudflare Workers (CF), and standard input/output (stdio).
Service authors declare MCP tools inline via `mcp = { ... }` on `foundation_http` route macros, `#[mcp_tool]` on `#[foundation_connectrpc::service]` methods, standalone `#[foundation_mcp::tool]`, or `DurableAction` bridges, and `HttpApp`, `CfHttpApp`, and ConnectRPC routers auto-register those tools into `McpServiceScope`.

## Rust runtime

Valtron (`#[valtron::test]`)

## Owner's outcome

As an Artificial Intelligence (AI) and tool author, I want `ConstSchema` and `Validatable` in `foundation_jsonschema`, rich `#[derive(JsonSchema)]`, JSON-RPC 2.0 batching in `foundation_jsonrpc`, and a `foundation_mcp` crate that auto-registers HTTP routes, ConnectRPC methods, standalone tools, and Durable Actions into `McpServiceScope` on `HttpApp`, `CfHttpApp`, and ConnectRPC routers.

## Start

Rust types derive `JsonSchema` and `Validatable`, `foundation_jsonrpc` decodes single or batch JSON-RPC 2.0 payloads, and an application registers HTTP routes, ConnectRPC services, standalone tools, or Durable Actions.

## Behaviours

- B1: `ConstSchema` describes static JSON Schema structures including scalar constraints, nested objects, `items: Option<&'static ConstSchema>`, and `prefix_items: &'static [ConstSchema]`.
- B2: `#[derive(JsonSchema)]` generates both `JsonSchema::const_schema()` (`&'static ConstSchema`) and `JsonSchema::json_schema()` (`serde_json::Value`) for primitives, `Option<T>`, `Vec<T>`, tuples, maps, enums, nested structs, and field attributes.
- B3: `Validatable` validates any JSON or typed input against its `ConstSchema` (or custom validator hook) and returns structured `foundation_jsonschema` validation errors.
- B4: `foundation_jsonrpc` encodes and decodes JSON-RPC 2.0 batch requests and batch responses, rejecting empty batches and omitting notifications from batch replies per JSON-RPC 2.0.
- B5: `foundation_mcp` defines `McpTool`, `McpToolMeta`, `McpToolError`, and `McpServiceScope` supporting `initialize`, `tools/list`, and `tools/call` across native HTTP/SSE, CF Workers, and stdio.
- B6: `foundation_http` route macros (`#[get]`, `#[post]`, etc.) accept `mcp = { name = "...", description = "..." }` and emit tool registration metadata without breaking route struct generation.
- B7: `#[foundation_connectrpc::service]` scans `#[mcp_tool(...)]` attributes on trait methods and registers each annotated procedure as an `McpTool` in `McpServiceScope`.
- B8: Standalone `#[foundation_mcp::tool]` generates an `McpTool` implementation from an async Rust function with `Validatable` parameter deserialization.
- B9: `HttpApp`, `CfHttpApp`, and ConnectRPC routers automatically discover and mount registered tools into `McpServiceScope` at a configured MCP endpoint.
- B10: A `DurableAction` bridge exposes registered `foundation_core` / `foundation_durables` actions as `McpTool` entries that submit durable promises or tasks and return handles or settled outcomes.

## Examples

### Example: Auto-register HTTP, ConnectRPC, standalone, and Durable Action tools into McpServiceScope

An application defines a `#[get("/users/{id}", mcp = { ... })]` route, a ConnectRPC trait method annotated with `#[mcp_tool]`, a standalone `#[foundation_mcp::tool]` function, and a `DurableAction` bridge.
Each input type uses `#[derive(JsonSchema, Validatable)]` producing a compile-time `ConstSchema` with nested objects, `items`, and `prefix_items` tuple rules.
When the application mounts those handlers on `HttpApp` or `CfHttpApp`, `McpServiceScope` automatically contains all four tools.
An MCP client sends a JSON-RPC 2.0 batch containing `tools/list` and `tools/call` with invalid arguments, and receives the tool catalog alongside a structured schema validation error in the batch reply.

#### Narratives

1. Input structs derive `JsonSchema` and `Validatable` with `ConstSchema` carrying `items` and `prefix_items`.
2. Route macros (`mcp = { ... }`), service traits (`#[mcp_tool]`), standalone `#[foundation_mcp::tool]`, and Durable Actions emit tool descriptors.
3. `HttpApp` and `CfHttpApp` auto-register those tools into `McpServiceScope`.
4. An MCP client sends a JSON-RPC 2.0 batch request for `tools/list` and `tools/call`.
5. `Validatable` rejects bad tool arguments with structured errors while valid calls invoke the route, RPC, standalone tool, or durable action.

#### Activities

- Compile-time schema and validation: build `ConstSchema` and `Validatable` through rich `#[derive(JsonSchema)]`.
- Batch JSON-RPC 2.0 messages: decode and encode request/response arrays in `foundation_jsonrpc`.
- Auto-register MCP tools: collect HTTP routes, ConnectRPC methods, standalone tools, and Durable Actions into `McpServiceScope`.

## Entities and aggregates

- **ConstSchema**: Compile-time `'static` JSON Schema descriptor supporting scalars, objects, `items`, and `prefix_items`.
- **Validatable**: Trait validating typed or JSON inputs against `ConstSchema` and returning structured errors.
- **McpTool**: Named tool contract with input/output `ConstSchema` and async execution returning MCP content or structured errors.
- **McpServiceScope**: Registry and JSON-RPC 2.0 MCP dispatcher mounted automatically on `HttpApp`, `CfHttpApp`, and ConnectRPC routers.

## End

One compile-time schema definition drives runtime validation, HTTP and ConnectRPC inputs, Durable Actions, and MCP tool discovery with zero duplicate schema maintenance.

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | 01-validatable-const-schema-and-mcp | after-feature | Executable specification, unit tests, macro tests, and WASM checks pass for Feature 01. |
| 02 | 02-story-verification | after-story | Full story checks pass on required hosts. |

## Authority and boundaries

This story owns `ConstSchema`, `Validatable`, rich `#[derive(JsonSchema)]`, `foundation_jsonrpc` batching, the `foundation_mcp` crate, `mcp = { ... }` on HTTP route macros, `#[mcp_tool]` on `#[service]`, `#[foundation_mcp::tool]`, `McpServiceScope` auto-registration, and the Durable Actions bridge.
OpenAPI 3.1/3.2 document emission and Scalar/Swagger User Interface (UI) generation belong to Story 05, while `McpResource` and `McpPrompt` extensions remain longer-term wants.
