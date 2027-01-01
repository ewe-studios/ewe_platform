//! Executable acceptance test suite for `foundation_codegentools::surface_emit`.

mod acceptance;
mod infra;

#[test]
fn emits_openapi_3_1_and_3_2_with_routes_connect_mcp_and_schemas() {
    acceptance::scenario_emits_openapi_3_1_and_3_2_with_routes_connect_mcp_and_schemas();
}

#[test]
fn emits_typed_typescript_client_for_http_sse_and_connect() {
    acceptance::scenario_emits_typed_typescript_client_for_http_sse_and_connect();
}

#[test]
fn emits_pure_javascript_esm_with_jsdoc_verified_by_swc() {
    acceptance::scenario_emits_pure_javascript_esm_with_jsdoc_verified_by_swc();
}

#[test]
fn emits_valid_rust_client_modules_verified_by_syn() {
    acceptance::scenario_emits_valid_rust_client_modules_verified_by_syn();
}
