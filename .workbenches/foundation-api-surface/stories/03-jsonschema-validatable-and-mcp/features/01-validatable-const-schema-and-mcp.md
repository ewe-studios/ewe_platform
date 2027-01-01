# Feature: Validatable compile-time schemas, JSON-RPC batching, and Model Context Protocol (MCP)

## Context

Service handlers, Remote Procedure Call (RPC) procedures, Durable Actions, and Model Context Protocol (MCP) tools all validate JavaScript Object Notation (JSON) inputs against schemas.
Writing separate runtime `serde_json::Value` builders and manual validators duplicates definitions and prevents static inspection.
`ConstSchema` stores schema metadata in `'static` memory, including nested properties, homogeneous array `items`, and positional tuple `prefix_items`.
`Validatable` validates incoming JSON or deserialized values against `ConstSchema` using `foundation_jsonschema`.
`foundation_jsonrpc` handles JSON-RPC 2.0 single messages and batches, while `foundation_mcp` exposes `McpTool` and `McpServiceScope` across Hypertext Transfer Protocol (HTTP) routes, ConnectRPC methods, standalone tools, and Durable Actions.

## Scenarios

```gherkin
Feature: Validatable ConstSchema, JSON-RPC batching, and MCP tool registration

  Rule: ConstSchema and rich JsonSchema derive support nested types, collections, tuples, enums, and constraints

    Scenario: Rich JsonSchema derive produces ConstSchema with items and prefix_items
      Given structs and enums deriving JsonSchema with nested structs, Option fields, Vec collections, tuples, and validation attributes
      When the caller inspects the generated ConstSchema and converts it to a JSON Schema document
      Then Vec fields populate items with the element ConstSchema
      And tuple fields populate prefix_items with ordered element ConstSchemas
      And optional fields are omitted from required while preserving doc comments and numeric or string bounds

  Rule: Validatable validates values against ConstSchema and reports structured field errors

    Scenario: Validatable accepts valid input and rejects invalid fields with JSON pointer paths
      Given a request struct deriving JsonSchema and Validatable with minimum, pattern, and required constraints
      When Validatable validates a conforming payload and then validates a payload violating those constraints
      Then the conforming payload succeeds
      And the non-conforming payload returns structured validation errors identifying the failing instance paths

  Rule: foundation_jsonrpc supports JSON-RPC 2.0 batch requests and responses

    Scenario: JSON-RPC batch decoder and encoder process mixed requests and notifications
      Given a JSON-RPC 2.0 batch payload containing two requests and one notification
      When the codec decodes the batch and executes each item
      Then the batch response array contains replies only for the two requests in matching identifier order
      And an empty batch array fails with an Invalid Request JSON-RPC error

  Rule: foundation_mcp implements MCP tool protocol and standalone tool macro

    Scenario: Standalone #[foundation_mcp::tool] registers in McpServiceScope and handles initialize, tools/list, and tools/call
      Given a standalone async function annotated with #[foundation_mcp::tool] taking a Validatable input struct
      When an MCP client calls initialize, tools/list, and tools/call through McpServiceScope
      Then initialize returns server capabilities advertising tools
      And tools/list includes the tool name, description, and ConstSchema-derived inputSchema
      And tools/call validates arguments with Validatable before executing the tool and returning structured MCP content

  Rule: HTTP route macros and ConnectRPC services auto-register MCP tools into McpServiceScope

    Scenario: Route macro with mcp metadata auto-registers into HttpApp and CfHttpApp McpServiceScope
      Given an HTTP route annotated with mcp metadata and mounted on HttpApp or CfHttpApp
      When the application builds its McpServiceScope and receives an MCP tools/list and tools/call request
      Then McpServiceScope lists the HTTP route tool automatically
      And calling the tool via MCP validates input and invokes the route handler

    Scenario: ConnectRPC #[service] method with #[mcp_tool] auto-registers into McpServiceScope
      Given a ConnectRPC service trait with a method annotated with #[mcp_tool]
      When the service registers on a ConnectRPC router attached to McpServiceScope
      Then tools/list exposes the annotated RPC method with its request ConstSchema
      And tools/call invokes the procedure and omits methods without #[mcp_tool]

  Rule: Durable Actions bridge exposes durable operations as MCP tools

    Scenario: Durable Action bridge executes and reports promise handle or result through MCP
      Given a DurableAction registered in a DurableActionMcpBridge inside McpServiceScope
      When an MCP client calls the durable action tool with valid JSON arguments
      Then the bridge validates inputs against the action's ConstSchema and submits the durable promise or task
      And returns the promise identifier and current settlement status in the MCP tool result
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| Build ConstSchema | Entity | A type derives `JsonSchema`. | Emits a `'static` `ConstSchema` tree covering primitives, objects, `items`, `prefix_items`, enums, and bounds. |
| Validate input | Behaviour | A caller invokes `Validatable::validate` or `validate_json`. | Compiles or checks against `ConstSchema` and returns typed validation errors on failure. |
| Decode and encode JSON-RPC batch | Behaviour | A transport receives a JSON array payload. | Parses `JsonRpcBatchRequest`, skips empty batches with `-32600`, executes items, and omits notification responses. |
| Serve MCP lifecycle | Behaviour | An MCP client sends `initialize`, `tools/list`, or `tools/call`. | `McpServiceScope` negotiates protocol version, lists registered tool schemas, validates inputs, and invokes `McpTool::call`. |
| Auto-register route or RPC tool | Behaviour | An application mounts an HTTP route (`mcp = { ... }`) or ConnectRPC service (`#[mcp_tool]`). | Inserts the generated `McpTool` adapter into `McpServiceScope` without duplicate manual wiring. |
| Bridge Durable Action | Behaviour | An MCP client calls a durable action tool. | Validates arguments, creates/executes the `DurableAction` promise, and returns structured MCP status output. |

## Scope

This feature covers `ConstSchema` (including `items` and `prefix_items`), `Validatable`, rich `#[derive(JsonSchema)]`, `foundation_jsonrpc` batching, the `foundation_mcp` crate, `mcp = { ... }` on `foundation_http` route macros, `#[mcp_tool]` on `#[foundation_connectrpc::service]`, standalone `#[foundation_mcp::tool]`, `McpServiceScope` auto-registration in `HttpApp`, `CfHttpApp`, and ConnectRPC routers, and the Durable Actions MCP bridge.
OpenAPI emission (`ServiceSurfaceIr`), `McpResource`, and `McpPrompt` remain outside this feature.

### Data models

| Model | Data and rules | Who controls it |
| --- | --- | --- |
| ConstSchema | `'static` schema node holding kind, title, description, properties, required keys, `items`, `prefix_items`, enum variants, and numeric/string bounds. | `foundation_jsonschema` |
| JsonRpcBatch | Ordered list of JSON-RPC 2.0 requests and notifications; empty array is invalid (`-32600`). | `foundation_jsonrpc` |
| McpToolMeta | Tool name, description, input `ConstSchema`, optional output `ConstSchema`, and read-only/destructive hints. | `foundation_mcp` |
| McpServiceScope | Thread-safe tool registry and JSON-RPC dispatcher shared across native HTTP, CF Workers, ConnectRPC, and stdio. | `foundation_mcp` |

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Linkage | Every `ConstSchema` generated by `#[derive(JsonSchema)]` converts deterministically to the same `serde_json::Value` schema returned by `JsonSchema::json_schema()`. |
| L2 | Authority | `Validatable` rejects any input violating `ConstSchema` before an MCP tool, HTTP MCP adapter, or Durable Action executes. |
| L3 | Bound | `foundation_jsonrpc` batch decoding rejects empty arrays (`[]`) with JSON-RPC `-32600` and enforces caller-configured max batch size and frame size limits. |
| L4 | Linkage | Only HTTP routes with `mcp = { ... }` and ConnectRPC methods with `#[mcp_tool]` register automatically into `McpServiceScope`; unannotated endpoints stay hidden from MCP `tools/list`. |
| L5 | Authority | `McpServiceScope` runs identically on native and WebAssembly (`wasm32-unknown-unknown`) targets without global mutable state. |

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | `ConstSchema` requires zero heap allocation to declare as a `const` item, using `&'static` slices and `Option<&'static ConstSchema>` for `items` and `prefix_items`. |
| I2 | Notifications inside a JSON-RPC 2.0 batch never produce a response entry in the returned batch array. |
| I3 | `HttpApp`, `CfHttpApp`, and ConnectRPC routers expose one consistent `McpServiceScope` endpoint without changing existing non-MCP routes. |
| I4 | Durable Action MCP calls preserve deterministic idempotency keys and never bypass `foundation_core` / `foundation_durables` validation. |
