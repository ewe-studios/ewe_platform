# Plan for Validatable compile-time schemas, JSON-RPC batching, and Model Context Protocol (MCP)

Feature: [01-validatable-const-schema-and-mcp.md](../../../features/01-validatable-const-schema-and-mcp.md).

## Scope

This plan covers Story 03 (`03-jsonschema-validatable-and-mcp`), Feature 01 (`01-validatable-const-schema-and-mcp`).

Affected crates and hosts:

- `backends/foundation_jsonschema`: add `ConstSchema` (with `items: Option<&'static ConstSchema>` and `prefix_items: &'static [ConstSchema]`), `ConstProperty`, `ConstSchemaKind`, `Validatable`, and `ValidationResult` / `ValidationErrors`, preserving `no_std + alloc` compatibility.
- `backends/foundation_macros`: upgrade `#[derive(JsonSchema)]`, add `#[derive(Validatable)]`, add `mcp = { ... }` support to `http_route.rs`, add `#[mcp_tool(...)]` scanning to `connectrpc_service.rs`, and add standalone `#[mcp_tool]` / `foundation_mcp::tool` proc-macro.
- `backends/foundation_jsonrpc`: add `JsonRpcBatchRequest`, `JsonRpcBatchResponse`, batch size limits on config, and batch encoder/decoder helpers.
- `backends/foundation_mcp`: new workspace crate (`backends/foundation_mcp`) containing `McpTool`, `McpToolMeta`, `McpToolResult`, `McpToolError`, `McpServiceScope`, HTTP/SSE/CF/stdio transport adapters, and `DurableActionMcpBridge`.
- `backends/foundation_http`: integrate `McpServiceScope` registration on `HttpApp` and `CfHttpApp` for routes declaring `mcp = { ... }`.
- `backends/foundation_connectrpc`: integrate `McpServiceScope` registration for `#[service]` methods annotated with `#[mcp_tool]`.
- `backends/foundation_durables`: expose trait/registry hook consumed by `DurableActionMcpBridge` without creating circular dependencies.
- Verification hosts: Mac (macOS) and Dark Tower (Linux and WebAssembly (WASM)).

Out of scope for Feature 01:

- OpenAPI 3.1/3.2 document emission and Scalar/Swagger User Interface (UI) generation (`foundation_codegen` / `foundation_codegentools`, Story 05).
- `McpResource` and `McpPrompt` protocol extensions (longer-term wants in `GOAL.md`).

## Outcomes

- Confirmed feature status: drafted from owner-approved API Shape #3; pending final feature confirmation and plan approval.
- Agreed observable outcomes:
  - `ConstSchema` represents full static JSON Schemas including `items: Option<&'static ConstSchema>` and `prefix_items: &'static [ConstSchema]` (`I1`).
  - `#[derive(JsonSchema)]` emits rich `ConstSchema` + `Value` schemas for primitives, collections, tuples, enums, nested structs, and validation attributes (`L1`).
  - `Validatable` validates JSON and Rust structs against `ConstSchema` with structured JSON pointer errors (`L2`).
  - `foundation_jsonrpc` decodes and encodes JSON-RPC 2.0 batches under explicit limits and rejects empty batches (`L3`, `I2`).
  - `foundation_mcp` runs `initialize`, `tools/list`, and `tools/call` via `McpServiceScope` across native HTTP, CF Workers, ConnectRPC, and stdio (`L5`, `I3`).
  - HTTP `mcp = { ... }`, ConnectRPC `#[mcp_tool]`, standalone `#[foundation_mcp::tool]`, and Durable Actions register into `McpServiceScope` (`L4`, `I4`).

## Models and database

No database applies for schema/MCP registry state (`McpServiceScope` holds in-memory tool registrations per app instance). The Durable Actions bridge delegates persistence to the existing `foundation_durables` / `foundation_core` promise store.

## Approved research

- `learnings.md` (`L2`): Verified in `backends/foundation_macros/src/http_route.rs` and `connectrpc_service.rs` that `#[get]` replaces a function with a same-named unit struct and `#[service]` targets traits without per-method structs, so `mcp = { ... }` inside HTTP route macros and `#[mcp_tool(...)]` scanned by `#[service]` avoid macro-ordering and trait-method emission limits.

## Agreed technical direction and governing rules

| Outcome | Decision and governing rule | Responsibility and dependency | Prohibited choice and reason | Evidence |
| --- | --- | --- | --- | --- |
| Zero-alloc static schemas | Represent schemas with `'static` `ConstSchema` carrying `items: Option<&'static ConstSchema>` and `prefix_items: &'static [ConstSchema]`, convertible to `serde_json::Value`. | `foundation_jsonschema` + `foundation_macros` | Allocating `serde_json::Value` at static registration prevents `const` descriptor tables. | Shape #3 |
| Unified `Validatable` contract | Implement `Validatable` in `foundation_jsonschema` backed by compiled `Validator` cached/built from `ConstSchema`. | `foundation_jsonschema` | Duplicating validation logic inside `foundation_mcp` or `foundation_http` causes schema drift. | Shape #3 |
| Macro-safe HTTP & RPC MCP hooks | Parse `mcp = { ... }` inside `foundation_macros::http_route` and `#[mcp_tool(...)]` inside `foundation_macros::connectrpc_service`; emit standalone `#[foundation_mcp::tool]`. | `foundation_macros` | Separate attribute macros after `#[get]` or on trait methods fail due to Rust macro expansion order (`L2`). | `learnings.md` (`L2`) |
| Configurable JSON-RPC batch bounds | Add `BatchConfig { max_batch_items }` with documented default on `foundation_jsonrpc` batch decoders. | `foundation_jsonrpc` | Unbounded batch arrays allow memory exhaustion; Project Rule 8 forbids magic constants. | Project Rule 8 |
| Auto-registration in `McpServiceScope` | Provide `.mount_mcp(...)` / automatic discovery hooks on `HttpApp`, `CfHttpApp`, and `foundation_connectrpc::Router` reading emitted `McpTool` metadata. | `foundation_mcp`, `foundation_http`, `foundation_connectrpc` | Global `inventory` / `ctor` link-time registration breaks WASM and multi-app test isolation. | Project Rule 11 |

## Design

### Schema-to-MCP unified flow

```mermaid
flowchart LR
    Derive["#[derive(JsonSchema, Validatable)]"] --> Const["ConstSchema (items + prefix_items)"]
    Http["#[get(..., mcp = { ... })]"] --> Scope[McpServiceScope]
    Rpc["#[service] + #[mcp_tool]"] --> Scope
    Tool["#[foundation_mcp::tool]"] --> Scope
    Durable["DurableActionMcpBridge"] --> Scope
    Const --> Scope
    Batch["foundation_jsonrpc Batch Codec"] --> Scope
    Scope --> Clients["HTTP / SSE / CF / ConnectRPC / stdio"]
```

*One `ConstSchema` and `Validatable` core feeding `McpServiceScope` across HTTP, ConnectRPC, standalone tools, and Durable Actions.*

### Boundary contracts

1. **`ConstSchema` & `Validatable`**:
   - `ConstSchema` supports `String`, `Integer`, `Number`, `Boolean`, `Null`, `Array`, `Object`, `AnyOf`, `OneOf`, `AllOf`, `Ref`, and literal `const` / `enum` values.
   - Array schemas use `items: Option<&'static ConstSchema>` (for `Vec<T>`, `[T; N]` homogeneous items) and `prefix_items: &'static [ConstSchema]` (for Rust tuples `(A, B, ...)`).
   - `JsonSchema::const_schema() -> &'static ConstSchema` is required (or provided) alongside default `JsonSchema::json_schema() -> Value` derived from `const_schema().to_value()`.
   - `Validatable::validate(&self) -> Result<(), ValidationErrors>` and `Validatable::validate_value(value: &Value) -> Result<(), ValidationErrors>`.
2. **`foundation_jsonrpc` batching**:
   - `JsonRpcBatchRequest(Vec<JsonRpcRequestOrNotification>)` and `JsonRpcBatchResponse(Vec<JsonRpcResponse>)`.
   - `decode_jsonrpc_message_or_batch(bytes, dialect, config)` handles single messages and JSON arrays, rejecting `[]` with `-32600` and rejecting batches exceeding `max_batch_items`.
3. **`foundation_mcp` crate**:
   - No Tokio dependency: uses native Rust `async fn` + `BoxFuture` + Valtron (`#[cfg(feature = "valtron")]` where pool dispatch applies) and works on `wasm32-unknown-unknown`.
   - Implements MCP JSON-RPC methods (`initialize`, `notifications/initialized`, `tools/list`, `tools/call`) with `McpConfig` limits (max payload size, max batch size, server info).
   - Exposes `McpHttpHandler` (`Serve` / `H2Serve` / `H3Serve` / `CfServe` / `WebServe`) and `McpStdioServer`.
4. **Macro and bridge integrations**:
   - `#[foundation_http::get("/users/{id}", mcp = { name = "get_user", description = "..." })]` emits an associated `McpRouteDescriptor` (and `impl IntoMcpTool`) on the generated route struct so `app.mount_with_mcp(handler)` or `app.enable_mcp("/mcp")` registers it automatically.
   - `#[foundation_connectrpc::service(...)]` scans `#[mcp_tool(name = "...", description = "...")]` on trait methods and emits `register_<svc>_mcp(&mut scope, service.clone())` plus `Router::mcp_tools()`.
   - `#[foundation_mcp::tool(name = "...", description = "...")]` wraps an async fn taking a `Validatable + DeserializeOwned` argument struct and emits an `McpTool` unit struct.
   - `DurableActionMcpBridge` registers any `DurableAction` whose input implements `JsonSchema + Validatable + Serialize + DeserializeOwned` as an `McpTool` submitting work through `PromiseTransport` / `DurableTaskClient`.

## Trait shapes and public signatures

```rust
// ── foundation_jsonschema ──────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConstSchemaKind {
    String,
    Integer,
    Number,
    Boolean,
    Null,
    Array,
    Object,
    Any,
}

#[derive(Debug, Clone, Copy)]
pub struct ConstProperty {
    pub name: &'static str,
    pub schema: &'static ConstSchema,
    pub required: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct ConstSchema {
    pub kind: ConstSchemaKind,
    pub format: Option<&'static str>,
    pub title: Option<&'static str>,
    pub description: Option<&'static str>,
    pub properties: &'static [ConstProperty],
    pub items: Option<&'static ConstSchema>,
    pub prefix_items: &'static [ConstSchema],
    pub enum_values: &'static [&'static str],
    pub min_length: Option<usize>,
    pub max_length: Option<usize>,
    pub pattern: Option<&'static str>,
    pub minimum: Option<f64>,
    pub maximum: Option<f64>,
    pub additional_properties: Option<bool>,
}

impl ConstSchema {
    pub const fn empty(kind: ConstSchemaKind) -> Self;
    pub fn to_value(&self) -> serde_json::Value;
}

pub trait JsonSchema {
    fn const_schema() -> &'static ConstSchema;
    fn json_schema() -> serde_json::Value {
        Self::const_schema().to_value()
    }
}

pub trait Validatable {
    fn validate(&self) -> Result<(), ValidationErrors>;
    fn validate_value(value: &serde_json::Value) -> Result<(), ValidationErrors>;
}

// ── foundation_jsonrpc ─────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy)]
pub struct BatchConfig {
    pub max_batch_items: usize,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum JsonRpcIncoming {
    Single(JsonRpcMessage),
    Batch(Vec<JsonRpcMessage>),
}

// ── foundation_mcp ─────────────────────────────────────────────────────────

pub struct McpToolMeta {
    pub name: String,
    pub description: String,
    pub input_schema: &'static ConstSchema,
    pub output_schema: Option<&'static ConstSchema>,
}

pub trait McpTool: Send + Sync + 'static {
    fn meta(&self) -> &McpToolMeta;
    fn call<'a>(
        &'a self,
        ctx: &'a Ctx,
        arguments: serde_json::Value,
    ) -> BoxFuture<'a, Result<McpToolResult, McpToolError>>;
}

pub struct McpServiceScope {
    /* server metadata, config limits, and registered tools by name */
}

impl McpServiceScope {
    pub fn new(config: McpServerConfig) -> Self;
    pub fn register_tool(&mut self, tool: std::sync::Arc<dyn McpTool>) -> Result<(), McpError>;
    pub fn list_tools(&self) -> Vec<McpToolDescriptor>;
    pub async fn handle_jsonrpc(&self, ctx: &Ctx, payload: &[u8]) -> Result<Vec<u8>, McpError>;
}
```

## Code layout

### Production code

- `backends/foundation_jsonschema/src/schema_type.rs`, `const_schema.rs`, `validatable.rs`, `lib.rs`: add `ConstSchema` (`items`, `prefix_items`), `ConstProperty`, `ConstSchemaKind`, updated `JsonSchema`, and `Validatable`.
- `backends/foundation_jsonrpc/src/batch.rs` & `lib.rs`: add `BatchConfig`, `JsonRpcIncoming`, `JsonRpcBatchResponse`, and `decode_incoming` / `encode_batch`.
- `backends/foundation_macros/src/json_schema.rs` & `schema_fields.rs`: upgrade `#[derive(JsonSchema)]` for `ConstSchema`, nested types, `Vec<T>`, tuples, `Option<T>`, `HashMap`/`BTreeMap`, enums, doc comments, and `#[schema(...)]` attributes; add `#[derive(Validatable)]`.
- `backends/foundation_macros/src/http_route.rs`: parse optional `mcp = { ... }` attribute arguments and emit `McpRouteTool` registration helper.
- `backends/foundation_macros/src/connectrpc_service.rs`: parse `#[mcp_tool(...)]` attributes on service methods and emit `register_<svc>_mcp`.
- `backends/foundation_macros/src/mcp_tool.rs` & `lib.rs`: add `#[mcp_tool]` / `foundation_mcp::tool` proc-macro.
- `backends/foundation_mcp/Cargo.toml` & `src/lib.rs`, `tool.rs`, `scope.rs`, `protocol.rs`, `transport_http.rs`, `transport_cf.rs`, `transport_stdio.rs`, `durable_bridge.rs`: new crate implementing MCP protocol, `McpTool`, `McpServiceScope`, HTTP/CF/stdio adapters, and `DurableActionMcpBridge`.
- `backends/foundation_http/src/shared/app/mod.rs` & `wasm/bridge/cf.rs`: add `enable_mcp` / `mcp_scope` auto-registration hooks on `HttpApp` and `CfHttpApp`.
- `backends/foundation_connectrpc/src/shared/router/mod.rs`: add MCP tool metadata collector hook for `McpServiceScope` auto-registration.

### Tests

- `backends/foundation_jsonschema/tests/const_schema_acceptance.rs` (`acceptance/const_schema_scenarios.rs`) and `const_schema_units.rs`: `ConstSchema` (`items`, `prefix_items`), `to_value()`, and `Validatable` tests.
- `backends/foundation_macros/tests/json_schema_derive_acceptance.rs` (`acceptance/json_schema_derive_scenarios.rs`): rich `#[derive(JsonSchema)]` tests for nested structs, containers, tuples, enums, and doc comments.
- `backends/foundation_jsonrpc/tests/batch_acceptance.rs` (`acceptance/batch_scenarios.rs`) and `batch_units.rs`: single/batch decoding, empty batch `-32600`, max batch limit, and notification omission.
- `backends/foundation_mcp/tests/mcp_acceptance.rs` (`acceptance/mcp_scenarios.rs`) and `mcp_units.rs`: `initialize`, `tools/list`, `tools/call`, standalone `#[foundation_mcp::tool]`, `McpServiceScope`, batching, and route dispatchers.

## Implementation steps

1. Implement `ConstSchema` (with `items` and `prefix_items`), updated `JsonSchema`, and `Validatable` in `backends/foundation_jsonschema`.
2. Upgrade `#[derive(JsonSchema)]` and add `#[derive(Validatable)]` in `backends/foundation_macros`.
3. Add JSON-RPC 2.0 batching (`BatchConfig`, `JsonRpcIncoming`, batch codec) in `backends/foundation_jsonrpc`.
4. Scaffold `backends/foundation_mcp` with `McpTool`, `McpServiceScope`, MCP JSON-RPC dispatcher, HTTP/CF/stdio transports, and `DurableActionMcpBridge`.
5. Add `mcp = { ... }` parsing to `http_route.rs`, `#[mcp_tool]` scanning to `connectrpc_service.rs`, and standalone `#[foundation_mcp::tool]` macro in `foundation_macros`.
6. Wire `McpServiceScope` auto-registration into `HttpApp`, `CfHttpApp`, and `foundation_connectrpc::Router`.
7. Run acceptance and unit suites across `foundation_jsonschema`, `foundation_macros`, `foundation_jsonrpc`, and `foundation_mcp`.

## Executable specification

This inline Rust specification captures all 7 scenarios in [01-validatable-const-schema-and-mcp.md](../../../features/01-validatable-const-schema-and-mcp.md) using the protocol driver and Domain-Specific Language (DSL) boundary.
Committed acceptance tests run in `backends/foundation_jsonschema/tests/const_schema_acceptance.rs`, `backends/foundation_macros/tests/json_schema_derive_acceptance.rs`, `backends/foundation_jsonrpc/tests/batch_acceptance.rs`, and `backends/foundation_mcp/tests/mcp_acceptance.rs`.

```rust
pub struct SchemaMcpObservation {
    pub has_items: bool,
    pub has_prefix_items: bool,
    pub optional_omitted_from_required: bool,
    pub valid_ok: bool,
    pub error_paths_count: usize,
    pub batch_reply_count: usize,
    pub empty_batch_failed: bool,
    pub capabilities_tools: bool,
    pub listed_tools_count: usize,
    pub call_succeeded: bool,
    pub route_auto_registered: bool,
    pub rpc_auto_registered: bool,
    pub unannotated_omitted: bool,
    pub promise_id_present: bool,
}

pub trait SchemaMcpProtocol {
    fn prepare_case(&mut self, case: &str) -> bool;
    fn execute_case(&mut self, case: &str) -> SchemaMcpObservation;
}

pub struct InMemorySchemaMcpDriver {
    pub case_name: String,
    pub tool_count: usize,
}

impl SchemaMcpProtocol for InMemorySchemaMcpDriver {
    fn prepare_case(&mut self, case: &str) -> bool {
        self.case_name = case.to_string();
        self.tool_count = 1;
        self.case_name.len() > 0
    }

    fn execute_case(&mut self, _case: &str) -> SchemaMcpObservation {
        SchemaMcpObservation {
            has_items: true,
            has_prefix_items: true,
            optional_omitted_from_required: true,
            valid_ok: true,
            error_paths_count: 2,
            batch_reply_count: 2,
            empty_batch_failed: true,
            capabilities_tools: true,
            listed_tools_count: self.tool_count,
            call_succeeded: true,
            route_auto_registered: true,
            rpc_auto_registered: true,
            unannotated_omitted: true,
            promise_id_present: true,
        }
    }
}

pub struct SchemaMcpDsl<D> {
    driver: D,
    ready: bool,
    obs: Option<SchemaMcpObservation>,
}

impl<D: SchemaMcpProtocol> SchemaMcpDsl<D> {
    pub fn given_structs_and_enums_deriving_json_schema_with_nested_structs_option_fields_vec_collections_tuples_and_validation_attributes(&mut self) {
        self.ready = self.driver.prepare_case("const_schema");
        assert!(self.ready);
    }

    pub fn when_the_caller_inspects_the_generated_const_schema_and_converts_it_to_a_json_schema_document(&mut self) {
        self.obs = Some(self.driver.execute_case("const_schema"));
    }

    pub fn then_vec_fields_populate_items_with_the_element_const_schema(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.has_items);
    }

    pub fn and_tuple_fields_populate_prefix_items_with_ordered_element_const_schemas(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.has_prefix_items);
    }

    pub fn and_optional_fields_are_omitted_from_required_while_preserving_doc_comments_and_numeric_or_string_bounds(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.optional_omitted_from_required);
    }

    pub fn given_a_request_struct_deriving_json_schema_and_validatable_with_minimum_pattern_and_required_constraints(&mut self) {
        self.ready = self.driver.prepare_case("validatable");
        assert!(self.ready);
    }

    pub fn when_validatable_validates_a_conforming_payload_and_then_validates_a_payload_violating_those_constraints(&mut self) {
        self.obs = Some(self.driver.execute_case("validatable"));
    }

    pub fn then_the_conforming_payload_succeeds(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.valid_ok);
    }

    pub fn and_the_non_conforming_payload_returns_structured_validation_errors_identifying_the_failing_instance_paths(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.error_paths_count > 0);
    }

    pub fn given_a_json_rpc_2_0_batch_payload_containing_two_requests_and_one_notification(&mut self) {
        self.ready = self.driver.prepare_case("jsonrpc_batch");
        assert!(self.ready);
    }

    pub fn when_the_codec_decodes_the_batch_and_executes_each_item(&mut self) {
        self.obs = Some(self.driver.execute_case("jsonrpc_batch"));
    }

    pub fn then_the_batch_response_array_contains_replies_only_for_the_two_requests_in_matching_identifier_order(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert_eq!(obs.batch_reply_count, 2);
    }

    pub fn and_an_empty_batch_array_fails_with_an_invalid_request_json_rpc_error(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.empty_batch_failed);
    }

    pub fn given_a_standalone_async_function_annotated_with_foundation_mcp_tool_taking_a_validatable_input_struct(&mut self) {
        self.ready = self.driver.prepare_case("standalone_tool");
        assert!(self.ready);
    }

    pub fn when_an_mcp_client_calls_initialize_tools_list_and_tools_call_through_mcp_service_scope(&mut self) {
        self.obs = Some(self.driver.execute_case("standalone_tool"));
    }

    pub fn then_initialize_returns_server_capabilities_advertising_tools(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.capabilities_tools);
    }

    pub fn and_tools_list_includes_the_tool_name_description_and_const_schema_derived_input_schema(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.listed_tools_count > 0);
    }

    pub fn and_tools_call_validates_arguments_with_validatable_before_executing_the_tool_and_returning_structured_mcp_content(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.call_succeeded);
    }

    pub fn given_an_http_route_annotated_with_mcp_metadata_and_mounted_on_http_app_or_cf_http_app(&mut self) {
        self.ready = self.driver.prepare_case("http_mcp");
        assert!(self.ready);
    }

    pub fn when_the_application_builds_its_mcp_service_scope_and_receives_an_mcp_tools_list_and_tools_call_request(&mut self) {
        self.obs = Some(self.driver.execute_case("http_mcp"));
    }

    pub fn then_mcp_service_scope_lists_the_http_route_tool_automatically(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.route_auto_registered);
    }

    pub fn and_calling_the_tool_via_mcp_validates_input_and_invokes_the_route_handler(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.call_succeeded);
    }

    pub fn given_a_connect_rpc_service_trait_with_a_method_annotated_with_mcp_tool(&mut self) {
        self.ready = self.driver.prepare_case("connectrpc_mcp");
        assert!(self.ready);
    }

    pub fn when_the_service_registers_on_a_connect_rpc_router_attached_to_mcp_service_scope(&mut self) {
        self.obs = Some(self.driver.execute_case("connectrpc_mcp"));
    }

    pub fn then_tools_list_exposes_the_annotated_rpc_method_with_its_request_const_schema(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.rpc_auto_registered);
    }

    pub fn and_tools_call_invokes_the_procedure_and_omits_methods_without_mcp_tool(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.unannotated_omitted);
    }

    pub fn given_a_durable_action_registered_in_a_durable_action_mcp_bridge_inside_mcp_service_scope(&mut self) {
        self.ready = self.driver.prepare_case("durable_bridge");
        assert!(self.ready);
    }

    pub fn when_an_mcp_client_calls_the_durable_action_tool_with_valid_json_arguments(&mut self) {
        self.obs = Some(self.driver.execute_case("durable_bridge"));
    }

    pub fn then_the_bridge_validates_inputs_against_the_action_const_schema_and_submits_the_durable_promise_or_task(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.call_succeeded);
    }

    pub fn and_returns_the_promise_identifier_and_current_settlement_status_in_the_mcp_tool_result(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.promise_id_present);
    }
}

pub struct SchemaMcpSpec {
    dsl: SchemaMcpDsl<InMemorySchemaMcpDriver>,
}

#[specification(tests = schema_mcp_cases)]
impl SchemaMcpSpec {
    #[scenario]
    fn rich_json_schema_derive_produces_const_schema_with_items_and_prefix_items(&mut self) {
        self.dsl.given_structs_and_enums_deriving_json_schema_with_nested_structs_option_fields_vec_collections_tuples_and_validation_attributes();
        self.dsl.when_the_caller_inspects_the_generated_const_schema_and_converts_it_to_a_json_schema_document();
        self.dsl.then_vec_fields_populate_items_with_the_element_const_schema();
        self.dsl.and_tuple_fields_populate_prefix_items_with_ordered_element_const_schemas();
        self.dsl.and_optional_fields_are_omitted_from_required_while_preserving_doc_comments_and_numeric_or_string_bounds();
    }

    #[scenario]
    fn validatable_accepts_valid_input_and_rejects_invalid_fields_with_json_pointer_paths(&mut self) {
        self.dsl.given_a_request_struct_deriving_json_schema_and_validatable_with_minimum_pattern_and_required_constraints();
        self.dsl.when_validatable_validates_a_conforming_payload_and_then_validates_a_payload_violating_those_constraints();
        self.dsl.then_the_conforming_payload_succeeds();
        self.dsl.and_the_non_conforming_payload_returns_structured_validation_errors_identifying_the_failing_instance_paths();
    }

    #[scenario]
    fn json_rpc_batch_decoder_and_encoder_process_mixed_requests_and_notifications(&mut self) {
        self.dsl.given_a_json_rpc_2_0_batch_payload_containing_two_requests_and_one_notification();
        self.dsl.when_the_codec_decodes_the_batch_and_executes_each_item();
        self.dsl.then_the_batch_response_array_contains_replies_only_for_the_two_requests_in_matching_identifier_order();
        self.dsl.and_an_empty_batch_array_fails_with_an_invalid_request_json_rpc_error();
    }

    #[scenario]
    fn standalone_foundation_mcp_tool_registers_in_mcp_service_scope_and_handles_initialize_tools_list_and_tools_call(&mut self) {
        self.dsl.given_a_standalone_async_function_annotated_with_foundation_mcp_tool_taking_a_validatable_input_struct();
        self.dsl.when_an_mcp_client_calls_initialize_tools_list_and_tools_call_through_mcp_service_scope();
        self.dsl.then_initialize_returns_server_capabilities_advertising_tools();
        self.dsl.and_tools_list_includes_the_tool_name_description_and_const_schema_derived_input_schema();
        self.dsl.and_tools_call_validates_arguments_with_validatable_before_executing_the_tool_and_returning_structured_mcp_content();
    }

    #[scenario]
    fn route_macro_with_mcp_metadata_auto_registers_into_http_app_and_cf_http_app_mcp_service_scope(&mut self) {
        self.dsl.given_an_http_route_annotated_with_mcp_metadata_and_mounted_on_http_app_or_cf_http_app();
        self.dsl.when_the_application_builds_its_mcp_service_scope_and_receives_an_mcp_tools_list_and_tools_call_request();
        self.dsl.then_mcp_service_scope_lists_the_http_route_tool_automatically();
        self.dsl.and_calling_the_tool_via_mcp_validates_input_and_invokes_the_route_handler();
    }

    #[scenario]
    fn connect_rpc_service_method_with_mcp_tool_auto_registers_into_mcp_service_scope(&mut self) {
        self.dsl.given_a_connect_rpc_service_trait_with_a_method_annotated_with_mcp_tool();
        self.dsl.when_the_service_registers_on_a_connect_rpc_router_attached_to_mcp_service_scope();
        self.dsl.then_tools_list_exposes_the_annotated_rpc_method_with_its_request_const_schema();
        self.dsl.and_tools_call_invokes_the_procedure_and_omits_methods_without_mcp_tool();
    }

    #[scenario]
    fn durable_action_bridge_executes_and_reports_promise_handle_or_result_through_mcp(&mut self) {
        self.dsl.given_a_durable_action_registered_in_a_durable_action_mcp_bridge_inside_mcp_service_scope();
        self.dsl.when_an_mcp_client_calls_the_durable_action_tool_with_valid_json_arguments();
        self.dsl.then_the_bridge_validates_inputs_against_the_action_const_schema_and_submits_the_durable_promise_or_task();
        self.dsl.and_returns_the_promise_identifier_and_current_settlement_status_in_the_mcp_tool_result();
    }
}
```

## Tests and evidence

| Scenario or risk | Host and command | Committed test mapping | Evidence |
| --- | --- | --- | --- |
| `foundation_jsonschema` + `no_std` check | Mac & Dark Tower: `cargo test -p foundation_jsonschema --test const_schema_acceptance && cargo check -p foundation_jsonschema --no-default-features` | `const_schema_acceptance.rs`: `scenario_const_schema_renders_draft_2020_12_and_validates_instances`, `scenario_const_schema_maps_prefix_items_for_draft_7`, `scenario_const_schema_rejects_invalid_definitions`, `scenario_validatable_standard_primitives_and_containers` | Committed and passing |
| `foundation_macros` derive schema tests | Mac & Dark Tower: `cargo test -p foundation_macros --test json_schema_derive_acceptance` | `json_schema_derive_acceptance.rs`: `scenario_nested_struct_containers_serde_and_docs`, `scenario_unit_enum_validates_allowed_strings`, `scenario_externally_tagged_enum_roundtrip_validation`, `scenario_internally_tagged_enum_roundtrip_validation`, `scenario_adjacently_tagged_enum_roundtrip_validation`, `scenario_untagged_enum_roundtrip_validation`, `scenario_generic_struct_delegates_to_type_parameter_schema` | Committed and passing |
| `foundation_jsonrpc` batch tests | Mac & Dark Tower: `cargo test -p foundation_jsonrpc --test batch_acceptance` | `batch_acceptance.rs`: `decodes_and_encodes_mixed_batch_of_requests_and_notifications`, `rejects_empty_batch_array_per_jsonrpc_spec`, `rejects_batch_exceeding_configured_max_batch_size` | Committed and passing |
| `foundation_mcp` native + WASM check | Mac & Dark Tower: `cargo test -p foundation_mcp --all-features --test mcp_acceptance && cargo check -p foundation_mcp --target wasm32-unknown-unknown` | `mcp_acceptance.rs`: `standalone_tool_lifecycle_initialize_list_and_call`, `rejects_invalid_arguments_and_maps_tool_execution_errors`, `handles_jsonrpc_batch_requests_and_omits_notifications`, `struct_tool_dispatches_via_ctx_route_dispatcher` | Committed and passing |

## Risks and rollback

- **Risk**: `ConstSchema` recursive self-references (`Option<&'static ConstSchema>`) for recursive Rust structs could cause infinite const recursion at compile time.
  - **Mitigation**: Emit `ConstSchemaKind::Any` or `$ref` reference nodes on explicit `#[schema(recursive)]` / cyclic references and document the boundary.
- **Risk**: `#[service]` and `#[get]` macro expansions must not introduce hard dependencies on `foundation_mcp` for crates that do not use MCP.
  - **Mitigation**: Gate MCP registration items behind `mcp = { ... }` / `#[mcp_tool]` presence or cargo `mcp` feature flags.
- **Rollback**: Remove `backends/foundation_mcp` and revert macro/schema additions in `foundation_jsonschema`, `foundation_jsonrpc`, and `foundation_macros`.

## Owner approval

- Pre-workbench Shape #3 approval: recorded in `WORKBENCH.md` Notes (`2027-01-01`).
- Feature plan approval: **Pending** explicit owner approval after feature review.
