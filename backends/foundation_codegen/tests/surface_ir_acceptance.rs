//! Executable acceptance test suite for `foundation_codegen::surface_ir`.

mod acceptance;
mod infra;

#[test]
fn collects_http_connect_mcp_and_schemas_together() {
    acceptance::scenario_collects_http_connect_mcp_and_schemas_together();
}

#[test]
fn workspace_scan_merges_multiple_files() {
    acceptance::scenario_workspace_scan_merges_multiple_files();
}

#[test]
fn duplicate_operation_or_missing_schema_fails_validation() {
    acceptance::scenario_duplicate_operation_or_missing_schema_fails_validation();
}
