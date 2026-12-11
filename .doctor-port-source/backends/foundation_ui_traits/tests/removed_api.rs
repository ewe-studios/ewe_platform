#[path = "support/diagnostic_fixtures.rs"]
mod diagnostic_fixtures;
#[test]
fn retired_operation_type_is_unavailable() {
    if diagnostic_fixtures::run_in_workspace(concat!(
        module_path!(),
        "::retired_operation_type_is_unavailable"
    )) {
        return;
    }
    trybuild::TestCases::new().compile_fail("tests/trybuild/fail_dom_op_removed.rs");
}
