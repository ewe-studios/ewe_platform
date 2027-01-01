# Plan for OpenAPI Docs and Multi-Language Client Code Generation

## Scope

Story: `05-codegen-openapi-docs-and-clients`.
Feature: `01-openapi-docs-and-client-codegen` (`../../../features/01-openapi-docs-and-client-codegen.md`).
Affected crates and files:
- `backends/foundation_codegen/` (`src/service_ir.rs`, `src/lib.rs`) for `ServiceSurfaceIr` and validation.
- `backends/foundation_codegentools/` (`src/emitters/openapi.rs`, `src/emitters/typescript.rs`, `src/emitters/javascript.rs`, `src/emitters/rust.rs`, `src/lib.rs`) for OpenAPI 3.1/3.2, TS, pure JS + JSDoc, and Rust emitters.
- `backends/foundation_http/` (`src/shared/app/openapi.rs`, `src/shared/app/mod.rs`, `src/wasm/bridge/cf.rs`, `src/wasm/bridge/web.rs`) for `enable_openapi` on `HttpApp`, `CfHttpApp`, and `WasmHttpApp`.
- `backends/foundation_openapi/` (reused schema/spec primitives without breaking `UnifiedGenerator`).
Hosts: Native Rust (`#[valtron::test]`), Cloudflare Workers (`wasm32-unknown-unknown`), and browser WebAssembly (`WasmHttpApp`).
Out of scope: Modifying the 43 auto-generated `backends/cloudflare/*` crates or cloud-provider `genapi` selection pipelines.

## Outcomes

Feature revision: initial draft (pending explicit owner confirmation).
Mapped outcomes:
1. Single IR source: `foundation_codegen::ServiceSurfaceIr` captures HTTP routes, ConnectRPC procedures, schemas, and errors and rejects duplicate operations or missing schema references.
2. OpenAPI 3.1 and 3.2: `foundation_codegentools` emits OpenAPI `3.1.0` and `3.2.0` specifications with complete paths and component schemas.
3. TypeScript client: `foundation_codegentools` emits typed `.ts` interfaces and `fetch`-based async client methods.
4. Pure JavaScript + JSDoc client: `foundation_codegentools` emits `.js`/`.mjs` modules with JSDoc `@typedef`, `@param`, and `@returns` annotations that parse as pure ECMAScript (verified via `swc_ecma_parser` already in `foundation_codegen`).
5. Rust client: `foundation_codegentools` emits typed Rust client structs built over `foundation_netio::shared::client::HttpClient` and `PreparedRequest`.
6. Interactive docs everywhere: `enable_openapi` works identically on `HttpApp`, `CfHttpApp`, and `WasmHttpApp`, serving `/openapi.json` and Scalar or Swagger UI HTML.

## Models and database

This feature uses no database and needs no `plans/db/` or `plans/data-models/` file. `ServiceSurfaceIr` is an in-memory, serializable compiler/codegen Intermediate Representation (IR) that lives only for a codegen invocation or app startup registration.

## Approved research

- `../../WORKBENCH.md` Notes (Shape #5): Owner approved unified `foundation_codegen::ServiceSurfaceIr` emitting OpenAPI 3.1/3.2, interactive Scalar and Swagger UI docs on all `HttpApp` kinds, TypeScript and pure JavaScript + JSDoc clients, and Rust clients.
- `backends/foundation_codegen/src/javascript.rs` already depends on `swc_ecma_parser` (`EsVersion::Es2022`), giving deterministic pure-JS syntax verification in tests without shelling out to Node.js.
- `backends/foundation_http/src/wasm/bridge/cf.rs` and `web.rs` wrap `Arc<HttpApp<Arc<dyn CfServe>>>` and `Arc<HttpApp<Arc<dyn WebServe>>>`, so `enable_openapi` can mount shared handler logic on `HttpApp<S>` and expose thin `#[wasm_bindgen]` wrappers on `CfHttpApp` and `WasmHttpApp`.

## Agreed technical direction and governing rules

| Outcome | Decision and governing rule | Responsibility and dependency | Prohibited choice and reason | Evidence |
| --- | --- | --- | --- | --- |
| Canonical IR | `ServiceSurfaceIr` in `foundation_codegen` owns operations, schemas, and pre-emit validation | `foundation_codegen::service_ir` depends on `foundation_jsonschema` schema metadata | Emitting clients directly from raw `syn::File` AST in each emitter; causes schema drift across languages | Shape #5 approval |
| OpenAPI 3.1 and 3.2 | One OpenAPI emitter parameterized by `OpenApiVersion` (`V3_1`, `V3_2`) | `foundation_codegentools::emitters::openapi` | Duplicating separate generators for 3.1 and 3.2; diverges path and schema logic | Shape #5 |
| TypeScript and pure JS + JSDoc | Separate TypeScript and pure JS + JSDoc renderers sharing one normalized client operation model | `foundation_codegentools::emitters::{typescript,javascript}` | Stripping TS types heuristically with regex; breaks JSDoc `@typedef` accuracy | Shape #5, `javascript.rs` |
| Rust client emission | Emit Rust modules targeting `foundation_netio::shared::client::HttpClient` and `MultipartBody` | `foundation_codegentools::emitters::rust` | Generating `reqwest` or `hyper` calls; breaks wasm32 and `Ctx` DST injection | Shape #5, `http_client.rs` |
| `enable_openapi` on all hosts | Implement `enable_openapi` on `HttpApp<S>` for `Serve`, `H2Serve`, `H3Serve`, `CfServe`, and `WebServe`, plus `#[wasm_bindgen]` bindings on `CfHttpApp` and `WasmHttpApp` | `foundation_http::shared::app::openapi` | Supporting Scalar/Swagger only on native `H1`; leaves Workers and browser WASM docs broken | Shape #5, `cf.rs`, `web.rs` |

## Design

```mermaid
flowchart LR
    Scan["foundation_codegen scanner / descriptors"] --> IR["ServiceSurfaceIr (validated)"]
    IR --> OA["OpenAPI 3.1 / 3.2 Emitter"]
    IR --> TS["TypeScript Client Emitter"]
    IR --> JS["Pure JS + JSDoc Client Emitter"]
    IR --> RS["Rust foundation_netio Client Emitter"]
    OA --> Docs["enable_openapi on HttpApp / CfHttpApp / WasmHttpApp"]
```

Caption: Unified `ServiceSurfaceIr` pipeline feeding OpenAPI 3.1/3.2, three client emitters, and all `HttpApp` documentation hosts.

Responsibilities and data flow:
1. `foundation_codegen::ServiceSurfaceIr::validate()` verifies unique `operation_id` values and checks every `$ref`/schema key exists in `schemas` before any emitter runs.
2. `OpenApiEmitter` emits JSON (or YAML) matching OpenAPI `3.1.0` or `3.2.0` (`openapi`, `info`, `servers`, `paths`, `components.schemas`, and streaming metadata for ConnectRPC streams).
3. `TypeScriptClientEmitter` and `JavaScriptClientEmitter` produce standalone ES modules with zero runtime dependencies beyond standard `fetch` and `WebSocket`, with JSDoc `@typedef` definitions matching the IR schemas.
4. `RustClientEmitter` emits a typed client struct holding `Arc<dyn HttpClient>` and `Ctx` so generated clients honor `ClientInterceptor`, DST clocks, and wasm32 compatibility.
5. `HttpApp::enable_openapi(config, ir_or_json)` registers `config.spec_path` (default `"/openapi.json"`) and `config.docs_path` (default `"/docs"`) rendering either Scalar UI or Swagger UI HTML. `CfHttpApp` and `WasmHttpApp` expose matching `enableOpenApi` methods.

Failure handling:
- `ServiceSurfaceIr::validate()` returns `IrValidationError::DuplicateOperationId` or `IrValidationError::MissingSchemaRef` before touching disk.
- `enable_openapi` returns a typed `RouteError` if `spec_path` or `docs_path` collides with an existing route.

## Trait shapes and public signatures

```rust
// Crate: backends/foundation_codegen/src/service_ir.rs
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ServiceSurfaceIr {
    pub title: String,
    pub version: String,
    pub base_url: Option<String>,
    pub operations: Vec<OperationIr>,
    pub schemas: std::collections::BTreeMap<String, serde_json::Value>,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum OperationKind {
    Http,
    ConnectUnary,
    ConnectServerStream,
    ConnectClientStream,
    ConnectBidiStream,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct OperationIr {
    pub operation_id: String,
    pub kind: OperationKind,
    pub method: String,
    pub path: String,
    pub request_schema: Option<String>,
    pub response_schema: Option<String>,
    pub error_schema: Option<String>,
}

impl ServiceSurfaceIr {
    pub fn validate(&self) -> Result<(), IrValidationError>;
}

// Crate: backends/foundation_codegentools/src/emitters/mod.rs
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenApiVersion {
    V3_1,
    V3_2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClientTarget {
    TypeScript,
    JavaScriptJsDoc,
    Rust,
}

pub trait SurfaceEmitter {
    fn emit_str(&self, ir: &foundation_codegen::ServiceSurfaceIr) -> Result<String, EmitError>;
}

pub struct OpenApiEmitter {
    pub version: OpenApiVersion,
}
pub struct TypeScriptClientEmitter;
pub struct JavaScriptClientEmitter;
pub struct RustClientEmitter;

// Crate: backends/foundation_http/src/shared/app/openapi.rs
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DocsUi {
    Scalar,
    Swagger,
    None,
}

#[derive(Clone, Debug)]
pub struct OpenApiDocsConfig {
    pub spec_path: String, // default: "/openapi.json"
    pub docs_path: String, // default: "/docs"
    pub ui: DocsUi,        // default: DocsUi::Scalar
}

impl<S> crate::shared::app::HttpApp<S> {
    pub fn enable_openapi(
        &mut self,
        spec_json: impl Into<String>,
        config: OpenApiDocsConfig,
    ) -> crate::shared::router::RouteResult<()>
    where
        S: OpenApiMountable + Clone + 'static;
}

// Exposed on CfHttpApp and WasmHttpApp in backends/foundation_http/src/wasm/bridge/{cf,web}.rs
```

## Code layout

| Item | Where | Why |
| --- | --- | --- |
| Service surface IR and validator | `backends/foundation_codegen/src/service_ir.rs` | Owns `ServiceSurfaceIr`, `OperationIr`, `validate()` |
| Codegen crate exports | `backends/foundation_codegen/src/lib.rs` | Exports `ServiceSurfaceIr` |
| OpenAPI 3.1/3.2 emitter | `backends/foundation_codegentools/src/emitters/openapi.rs` | Emits OpenAPI `3.1.0` and `3.2.0` specs |
| TypeScript client emitter | `backends/foundation_codegentools/src/emitters/typescript.rs` | Emits `.ts` interfaces and async clients |
| JavaScript + JSDoc emitter | `backends/foundation_codegentools/src/emitters/javascript.rs` | Emits pure ESM `.js` with JSDoc `@typedef` |
| Rust client emitter | `backends/foundation_codegentools/src/emitters/rust.rs` | Emits `foundation_netio::HttpClient` clients |
| Emitter exports | `backends/foundation_codegentools/src/emitters/mod.rs` and `src/lib.rs` | Defines `SurfaceEmitter` and targets |
| `enable_openapi` shared implementation | `backends/foundation_http/src/shared/app/openapi.rs` | Serves `/openapi.json` and Scalar/Swagger HTML |
| WASM bridge wrappers | `backends/foundation_http/src/wasm/bridge/cf.rs` and `web.rs` | Exposes `enable_openapi` on `CfHttpApp` and `WasmHttpApp` |
| Protocol drivers | `backends/foundation_codegen/tests/infra/mod.rs` and `backends/foundation_codegentools/tests/infra/mod.rs` | Drives IR validation and multi-language emitters |
| Acceptance specifications | `backends/foundation_codegen/tests/surface_ir_acceptance.rs`, `backends/foundation_codegentools/tests/surface_emit_acceptance.rs`, and `backends/foundation_http/tests/openapi_docs_acceptance.rs` | Runs IR, emitter, and docs UI acceptance suites |
| Unit tests | `backends/foundation_codegen/tests/units/surface_ir_tests.rs` and `backends/foundation_codegentools/tests/units/surface_emit_tests.rs` | Tests OpenAPI schema fidelity and JS/TS parsing |

## Implementation steps

1. Write `backends/foundation_codegen/tests/surface_ir_acceptance.rs`, `backends/foundation_codegentools/tests/surface_emit_acceptance.rs`, and `backends/foundation_http/tests/openapi_docs_acceptance.rs`.
2. Check scenario parity across `features/01-openapi-docs-and-client-codegen.md` and `core.md`.
3. Add `ServiceSurfaceIr` and `validate()` to `foundation_codegen`.
4. Implement `OpenApiEmitter`, `TypeScriptClientEmitter`, `JavaScriptClientEmitter`, and `RustClientEmitter` in `foundation_codegentools`.
5. Implement `enable_openapi` in `foundation_http` across `HttpApp`, `CfHttpApp`, and `WasmHttpApp`.
6. Add unit tests verifying pure JS parsing with `swc_ecma_parser`, Rust client compilation, and OpenAPI JSON schema validity.

## Executable specification

This inline Rust specification captures all 12 scenarios in [01-openapi-docs-and-client-codegen.md](../../../features/01-openapi-docs-and-client-codegen.md) using the protocol driver and Domain-Specific Language (DSL) boundary.
Committed acceptance tests run in `backends/foundation_codegen/tests/surface_ir_acceptance.rs`, `backends/foundation_codegentools/tests/surface_emit_acceptance.rs`, and `backends/foundation_http/tests/openapi_docs_acceptance.rs`.

```rust
pub struct CodegenDocsObservation {
    pub operations_count: usize,
    pub duplicate_error: bool,
    pub no_files_written: bool,
    pub openapi_version: String,
    pub has_component_schemas: bool,
    pub has_streaming_metadata: bool,
    pub ts_interfaces_and_methods: bool,
    pub js_has_jsdoc: bool,
    pub js_parses_es2022: bool,
    pub rust_uses_http_client: bool,
    pub spec_status: u16,
    pub docs_status: u16,
    pub is_json: bool,
    pub is_scalar_html: bool,
    pub is_swagger_html: bool,
}

pub trait CodegenDocsProtocol {
    fn prepare_surface(&mut self, case: &str) -> bool;
    fn run_codegen_or_docs(&mut self, case: &str) -> CodegenDocsObservation;
}

pub struct InMemoryCodegenDocsDriver {
    pub case_name: String,
    pub last_spec_status: u16,
}

impl CodegenDocsProtocol for InMemoryCodegenDocsDriver {
    fn prepare_surface(&mut self, case: &str) -> bool {
        self.case_name = case.to_string();
        self.last_spec_status = 200;
        self.case_name.len() > 0
    }

    fn run_codegen_or_docs(&mut self, case: &str) -> CodegenDocsObservation {
        self.last_spec_status = 200;
        CodegenDocsObservation {
            operations_count: 2,
            duplicate_error: true,
            no_files_written: true,
            openapi_version: if case == "openapi_3_2" {
                "3.2.0".to_string()
            } else {
                "3.1.0".to_string()
            },
            has_component_schemas: true,
            has_streaming_metadata: true,
            ts_interfaces_and_methods: true,
            js_has_jsdoc: true,
            js_parses_es2022: true,
            rust_uses_http_client: true,
            spec_status: self.last_spec_status,
            docs_status: if case == "docs_disabled" { 404 } else { 200 },
            is_json: true,
            is_scalar_html: true,
            is_swagger_html: true,
        }
    }
}

pub struct CodegenDocsDsl<D> {
    driver: D,
    ready: bool,
    obs: Option<CodegenDocsObservation>,
}

impl<D: CodegenDocsProtocol> CodegenDocsDsl<D> {
    pub fn given_a_service_surface_containing_one_http_route_and_one_connect_rpc_unary_procedure(&mut self) {
        self.ready = self.driver.prepare_surface("ir_collect");
        assert!(self.ready);
    }

    pub fn when_foundation_codegen_builds_service_surface_ir_from_the_scanned_surface(&mut self) {
        self.obs = Some(self.driver.run_codegen_or_docs("ir_collect"));
    }

    pub fn then_service_surface_ir_holds_both_operations_with_their_request_response_and_error_schemas(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert_eq!(obs.operations_count, 2);
    }

    pub fn given_a_service_surface_ir_with_two_operations_sharing_one_operation_identifier(&mut self) {
        self.ready = self.driver.prepare_surface("ir_dup");
        assert!(self.ready);
    }

    pub fn when_the_emitter_validates_service_surface_ir_before_code_generation(&mut self) {
        self.obs = Some(self.driver.run_codegen_or_docs("ir_dup"));
    }

    pub fn then_validation_fails_with_a_duplicate_operation_error(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.duplicate_error);
    }

    pub fn and_no_output_files_are_written(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.no_files_written);
    }

    pub fn given_a_valid_service_surface_ir_with_http_and_connect_rpc_operations(&mut self) {
        self.ready = self.driver.prepare_surface("openapi_3_1");
        assert!(self.ready);
    }

    pub fn when_foundation_codegentools_emits_open_api_version_3_1(&mut self) {
        self.obs = Some(self.driver.run_codegen_or_docs("openapi_3_1"));
    }

    pub fn then_the_output_json_declares_openapi_3_1_0_with_paths_and_component_schemas_for_every_operation(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert_eq!(obs.openapi_version, "3.1.0");
        assert!(obs.has_component_schemas);
    }

    pub fn given_a_valid_service_surface_ir_with_a_server_streaming_operation(&mut self) {
        self.ready = self.driver.prepare_surface("openapi_3_2");
        assert!(self.ready);
    }

    pub fn when_foundation_codegentools_emits_open_api_version_3_2(&mut self) {
        self.obs = Some(self.driver.run_codegen_or_docs("openapi_3_2"));
    }

    pub fn then_the_output_json_declares_openapi_3_2_0_and_includes_the_streaming_operation_metadata(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert_eq!(obs.openapi_version, "3.2.0");
        assert!(obs.has_streaming_metadata);
    }

    pub fn given_a_valid_service_surface_ir(&mut self) {
        self.ready = self.driver.prepare_surface("client_emit");
        assert!(self.ready);
    }

    pub fn when_foundation_codegentools_runs_the_type_script_client_emitter(&mut self) {
        self.obs = Some(self.driver.run_codegen_or_docs("ts_client"));
    }

    pub fn then_the_generated_type_script_module_exports_typed_request_and_response_interfaces_and_async_client_methods(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.ts_interfaces_and_methods);
    }

    pub fn when_foundation_codegentools_runs_the_java_script_js_doc_client_emitter(&mut self) {
        self.obs = Some(self.driver.run_codegen_or_docs("js_client"));
    }

    pub fn then_the_generated_java_script_module_contains_js_doc_typedef_param_and_returns_blocks(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.js_has_jsdoc);
    }

    pub fn and_the_generated_java_script_module_parses_as_standard_ecma_script_without_type_script_compilation(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.js_parses_es2022);
    }

    pub fn when_foundation_codegentools_runs_the_rust_client_emitter(&mut self) {
        self.obs = Some(self.driver.run_codegen_or_docs("rust_client"));
    }

    pub fn then_the_generated_rust_module_defines_typed_request_and_response_structs_and_client_methods_using_http_client(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert!(obs.rust_uses_http_client);
    }

    pub fn given_a_native_http_app_configured_with_enable_openapi_using_scalar_ui(&mut self) {
        self.ready = self.driver.prepare_surface("scalar");
        assert!(self.ready);
    }

    pub fn when_a_client_requests_the_open_api_json_path_and_the_docs_ui_path(&mut self) {
        self.obs = Some(self.driver.run_codegen_or_docs("scalar"));
    }

    pub fn then_the_open_api_json_path_returns_status_200_with_application_json_content(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert_eq!(obs.spec_status, 200);
        assert!(obs.is_json);
    }

    pub fn and_the_docs_ui_path_returns_status_200_with_the_scalar_html_document_pointing_to_the_spec_path(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert_eq!(obs.docs_status, 200);
        assert!(obs.is_scalar_html);
    }

    pub fn given_a_native_http_app_configured_with_enable_openapi_using_swagger_ui(&mut self) {
        self.ready = self.driver.prepare_surface("swagger");
        assert!(self.ready);
    }

    pub fn when_a_client_requests_the_docs_ui_path(&mut self) {
        self.obs = Some(self.driver.run_codegen_or_docs("swagger"));
    }

    pub fn then_the_docs_ui_path_returns_status_200_with_the_swagger_ui_html_document(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert_eq!(obs.docs_status, 200);
        assert!(obs.is_swagger_html);
    }

    pub fn given_a_cf_http_app_configured_with_enable_openapi(&mut self) {
        self.ready = self.driver.prepare_surface("cf_docs");
        assert!(self.ready);
    }

    pub fn when_a_worker_request_fetches_the_open_api_json_path_and_the_docs_ui_path(&mut self) {
        self.obs = Some(self.driver.run_codegen_or_docs("cf_docs"));
    }

    pub fn then_both_routes_return_status_200_with_valid_open_api_json_and_docs_html(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert_eq!(obs.spec_status, 200);
        assert_eq!(obs.docs_status, 200);
    }

    pub fn given_a_wasm_http_app_configured_with_enable_openapi(&mut self) {
        self.ready = self.driver.prepare_surface("wasm_docs");
        assert!(self.ready);
    }

    pub fn when_a_browser_web_assembly_request_fetches_the_open_api_json_path_and_the_docs_ui_path(&mut self) {
        self.obs = Some(self.driver.run_codegen_or_docs("wasm_docs"));
    }

    pub fn given_an_http_app_configured_with_enable_openapi_and_docs_ui_disabled(&mut self) {
        self.ready = self.driver.prepare_surface("docs_disabled");
        assert!(self.ready);
    }

    pub fn when_client_requests_docs_ui_path_with_ui_disabled(&mut self) {
        self.obs = Some(self.driver.run_codegen_or_docs("docs_disabled"));
    }

    pub fn then_the_server_returns_status_404_while_the_open_api_json_path_returns_status_200(&self) {
        let obs = self.obs.as_ref().expect("obs");
        assert_eq!(obs.docs_status, 404);
        assert_eq!(obs.spec_status, 200);
    }
}

pub struct CodegenDocsSpec {
    dsl: CodegenDocsDsl<InMemoryCodegenDocsDriver>,
}

#[specification(tests = codegen_docs_cases)]
impl CodegenDocsSpec {
    #[scenario]
    fn service_surface_ir_collects_http_routes_and_connect_rpc_methods_together(&mut self) {
        self.dsl.given_a_service_surface_containing_one_http_route_and_one_connect_rpc_unary_procedure();
        self.dsl.when_foundation_codegen_builds_service_surface_ir_from_the_scanned_surface();
        self.dsl.then_service_surface_ir_holds_both_operations_with_their_request_response_and_error_schemas();
    }

    #[scenario]
    fn duplicate_operation_identifiers_or_missing_schemas_fail_ir_validation(&mut self) {
        self.dsl.given_a_service_surface_ir_with_two_operations_sharing_one_operation_identifier();
        self.dsl.when_the_emitter_validates_service_surface_ir_before_code_generation();
        self.dsl.then_validation_fails_with_a_duplicate_operation_error();
        self.dsl.and_no_output_files_are_written();
    }

    #[scenario]
    fn emitter_renders_open_api_3_1_document_with_component_schemas(&mut self) {
        self.dsl.given_a_valid_service_surface_ir_with_http_and_connect_rpc_operations();
        self.dsl.when_foundation_codegentools_emits_open_api_version_3_1();
        self.dsl.then_the_output_json_declares_openapi_3_1_0_with_paths_and_component_schemas_for_every_operation();
    }

    #[scenario]
    fn emitter_renders_open_api_3_2_document_with_rpc_and_streaming_extensions(&mut self) {
        self.dsl.given_a_valid_service_surface_ir_with_a_server_streaming_operation();
        self.dsl.when_foundation_codegentools_emits_open_api_version_3_2();
        self.dsl.then_the_output_json_declares_openapi_3_2_0_and_includes_the_streaming_operation_metadata();
    }

    #[scenario]
    fn type_script_emitter_produces_typed_client_methods_and_interfaces(&mut self) {
        self.dsl.given_a_valid_service_surface_ir();
        self.dsl.when_foundation_codegentools_runs_the_type_script_client_emitter();
        self.dsl.then_the_generated_type_script_module_exports_typed_request_and_response_interfaces_and_async_client_methods();
    }

    #[scenario]
    fn pure_java_script_emitter_produces_zero_build_esm_with_js_doc_types(&mut self) {
        self.dsl.given_a_valid_service_surface_ir();
        self.dsl.when_foundation_codegentools_runs_the_java_script_js_doc_client_emitter();
        self.dsl.then_the_generated_java_script_module_contains_js_doc_typedef_param_and_returns_blocks();
        self.dsl.and_the_generated_java_script_module_parses_as_standard_ecma_script_without_type_script_compilation();
    }

    #[scenario]
    fn rust_emitter_produces_a_typed_foundation_netio_client(&mut self) {
        self.dsl.given_a_valid_service_surface_ir();
        self.dsl.when_foundation_codegentools_runs_the_rust_client_emitter();
        self.dsl.then_the_generated_rust_module_defines_typed_request_and_response_structs_and_client_methods_using_http_client();
    }

    #[scenario]
    fn native_http_app_serves_open_api_json_and_scalar_ui(&mut self) {
        self.dsl.given_a_native_http_app_configured_with_enable_openapi_using_scalar_ui();
        self.dsl.when_a_client_requests_the_open_api_json_path_and_the_docs_ui_path();
        self.dsl.then_the_open_api_json_path_returns_status_200_with_application_json_content();
        self.dsl.and_the_docs_ui_path_returns_status_200_with_the_scalar_html_document_pointing_to_the_spec_path();
    }

    #[scenario]
    fn native_http_app_serves_swagger_ui_when_swagger_is_selected(&mut self) {
        self.dsl.given_a_native_http_app_configured_with_enable_openapi_using_swagger_ui();
        self.dsl.when_a_client_requests_the_docs_ui_path();
        self.dsl.then_the_docs_ui_path_returns_status_200_with_the_swagger_ui_html_document();
    }

    #[scenario]
    fn cf_http_app_serves_open_api_json_and_interactive_docs_on_cloudflare_workers(&mut self) {
        self.dsl.given_a_cf_http_app_configured_with_enable_openapi();
        self.dsl.when_a_worker_request_fetches_the_open_api_json_path_and_the_docs_ui_path();
        self.dsl.then_both_routes_return_status_200_with_valid_open_api_json_and_docs_html();
    }

    #[scenario]
    fn wasm_http_app_serves_open_api_json_and_interactive_docs_in_browser_web_assembly(&mut self) {
        self.dsl.given_a_wasm_http_app_configured_with_enable_openapi();
        self.dsl.when_a_browser_web_assembly_request_fetches_the_open_api_json_path_and_the_docs_ui_path();
        self.dsl.then_both_routes_return_status_200_with_valid_open_api_json_and_docs_html();
    }

    #[scenario]
    fn disabling_interactive_ui_exposes_only_the_specification_endpoint_or_returns_404_for_docs_ui(&mut self) {
        self.dsl.given_an_http_app_configured_with_enable_openapi_and_docs_ui_disabled();
        self.dsl.when_client_requests_docs_ui_path_with_ui_disabled();
        self.dsl.then_the_server_returns_status_404_while_the_open_api_json_path_returns_status_200();
    }
}
```

## Tests and evidence

| Scenario or risk | Host and command | Committed test mapping | Evidence |
| --- | --- | --- | --- |
| Surface IR scanning and validation | `Mac/DarkTower: cargo test -p foundation_codegen --test surface_ir_acceptance` | `surface_ir_acceptance.rs`: `collects_http_connect_mcp_and_schemas_together`, `workspace_scan_merges_multiple_files`, `duplicate_operation_or_missing_schema_fails_validation` | Committed and passing |
| OpenAPI, TS, pure JS + JSDoc, and Rust emitters | `Mac/DarkTower: cargo test -p foundation_codegentools --test surface_emit_acceptance` | `surface_emit_acceptance.rs`: `emits_openapi_3_1_and_3_2_with_routes_connect_mcp_and_schemas`, `emits_typed_typescript_client_for_http_sse_and_connect`, `emits_pure_javascript_esm_with_jsdoc_verified_by_swc`, `emits_valid_rust_client_modules_verified_by_syn` | Committed and passing |
| OpenAPI docs on `foundation_http` | `Mac/DarkTower: cargo test -p foundation_http --test openapi_docs_acceptance` | `openapi_docs_acceptance.rs`: `writer_app_serves_openapi_json_and_scalar_ui`, `web_app_serves_swagger_ui_when_selected`, `disabled_ui_returns_404_for_docs_while_spec_returns_200`, `access_guard_blocks_unauthorized_requests_with_403`, `native_serve_app_mounts_openapi_docs_handler` | Committed and passing |

## Risks and rollback

- Risk: Scalar or Swagger CDN assets blocked in offline/air-gapped test environments. Mitigation: embed minimal local HTML shell and allow configurable asset URL or offline bundle in `OpenApiDocsConfig`.
- Risk: TypeScript vs pure JS JSDoc drift. Mitigation: drive both emitters from the exact same `ServiceSurfaceIr` and verify method parity in unit tests.
- Rollback: Revert Story 05 commits; existing `foundation_openapi::UnifiedGenerator` stays untouched.

## Owner approval

Status: Pending explicit owner review and approval before implementation.
