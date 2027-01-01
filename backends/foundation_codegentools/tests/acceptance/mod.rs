//! Executable acceptance scenarios for OpenAPI 3.1/3.2, TS, pure JS + JSDoc, and Rust emitters.

use foundation_codegentools::surface_emit::{
    JsClientConfig, OpenApiInfo, OpenApiVersion, RustClientConfig, TsClientConfig,
};

use crate::infra::{DirectSurfaceEmitDriver, SurfaceEmitProtocol, FULL_SURFACE_FIXTURE};

pub fn scenario_emits_openapi_3_1_and_3_2_with_routes_connect_mcp_and_schemas() {
    let mut driver = DirectSurfaceEmitDriver;
    let ir = driver.scan(FULL_SURFACE_FIXTURE);
    let info = OpenApiInfo::new("Acme Surface API", "1.0.0")
        .with_description("Unified API surface")
        .with_server_url("https://api.acme.test");

    let spec_31 = driver
        .emit_openapi_spec(&ir, OpenApiVersion::V3_1, &info)
        .expect("emit OpenAPI 3.1");
    assert_eq!(spec_31["openapi"], "3.1.0");
    assert_eq!(spec_31["info"]["title"], "Acme Surface API");
    assert_eq!(spec_31["paths"]["/users/{id}"]["get"]["operationId"], "get_user");
    assert_eq!(
        spec_31["paths"]["/users/{id}"]["get"]["x-mcp-tool"]["name"],
        "get_user"
    );
    assert_eq!(
        spec_31["paths"]["/acme.greeter.v1.Greeter/SayHello"]["post"]["x-connect-stream"],
        "unary"
    );
    assert_eq!(
        spec_31["paths"]["/acme.greeter.v1.Greeter/SayHello"]["post"]["x-mcp-tool"]["name"],
        "say_hello"
    );
    assert!(spec_31["components"]["schemas"]["User"].is_object());
    assert!(spec_31["components"]["schemas"]["Role"]["enum"].is_array());
    assert!(spec_31["x-mcp-tools"].is_array());

    let spec_32 = driver
        .emit_openapi_spec(&ir, OpenApiVersion::V3_2, &info)
        .expect("emit OpenAPI 3.2");
    assert_eq!(spec_32["openapi"], "3.2.0");
    assert!(
        spec_32["paths"]["/acme.greeter.v1.Greeter/WatchGreetings"]["post"]["responses"]["200"]
            ["content"]["application/connect+json"]["itemSchema"]
            .is_object(),
        "OpenAPI 3.2 streaming procedure must emit itemSchema"
    );
}

pub fn scenario_emits_typed_typescript_client_for_http_sse_and_connect() {
    let mut driver = DirectSurfaceEmitDriver;
    let ir = driver.scan(FULL_SURFACE_FIXTURE);
    let files = driver
        .emit_ts(&ir, &TsClientConfig::new("AcmeClient"))
        .expect("emit TS client");

    let types = files.get("types.ts").expect("types.ts");
    assert!(types.contains("export interface User"));
    assert!(types.contains("nickname?: string;"));
    assert!(types.contains("export type Role = 'Admin' | 'Member';"));

    let http = files.get("http-client.ts").expect("http-client.ts");
    assert!(http.contains("export class AcmeClient"));
    assert!(http.contains("async getUser("));
    assert!(http.contains("encodeURIComponent"));
    assert!(http.contains("async *streamEvents("));

    let connect = files.get("connect-client.ts").expect("connect-client.ts");
    assert!(connect.contains("export class GreeterClient"));
    assert!(connect.contains("async sayHello("));
    assert!(connect.contains("async *watchGreetings("));
    assert!(connect.contains("chat("));
    assert!(connect.contains("WebSocket"));

    assert!(files.contains_key("index.ts"));
}

pub fn scenario_emits_pure_javascript_esm_with_jsdoc_verified_by_swc() {
    let mut driver = DirectSurfaceEmitDriver;
    let ir = driver.scan(FULL_SURFACE_FIXTURE);
    let files = driver
        .emit_js(&ir, &JsClientConfig::new("AcmeClient"))
        .expect("emit JS client");

    assert!(files.contains_key("types.js"));
    assert!(files.contains_key("http-client.js"));
    assert!(files.contains_key("connect-client.js"));
    assert!(files.contains_key("index.js"));

    let types = files.get("types.js").expect("types.js");
    assert!(types.contains("@typedef {Object} User"));
    assert!(types.contains("@property {string} email"));
    assert!(types.contains("@typedef {'Admin' | 'Member'} Role"));

    let http = files.get("http-client.js").expect("http-client.js");
    assert!(http.contains("@param"));
    assert!(http.contains("@returns {Promise<User>}"));
    assert!(http.contains("async *streamEvents("));

    for (name, source) in &files {
        driver
            .parse_pure_es2022_module(name, source)
            .unwrap_or_else(|e| panic!("emitted JS file `{name}` is not valid pure ES2022: {e}"));
    }
}

pub fn scenario_emits_valid_rust_client_modules_verified_by_syn() {
    let mut driver = DirectSurfaceEmitDriver;
    let ir = driver.scan(FULL_SURFACE_FIXTURE);
    let files = driver
        .emit_rust(&ir, &RustClientConfig::new("AcmeClient"))
        .expect("emit Rust client");

    assert!(files.contains_key("types.rs"));
    assert!(files.contains_key("client.rs"));
    assert!(files.contains_key("mod.rs"));

    let client = files.get("client.rs").expect("client.rs");
    assert!(client.contains("pub struct AcmeClient"));
    assert!(client.contains("pub async fn get_user("));
    assert!(client.contains("pub async fn say_hello("));

    for (name, source) in &files {
        driver
            .parse_rust_module(name, source)
            .unwrap_or_else(|e| panic!("emitted Rust file `{name}` failed syn::parse_file: {e}"));
    }
}
