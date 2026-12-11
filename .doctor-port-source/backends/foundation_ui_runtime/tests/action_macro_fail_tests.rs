#[test]
fn compile_errors() {
    if super::diagnostic_fixtures::run_in_workspace(concat!(module_path!(), "::compile_errors")) {
        return;
    }
    trybuild::TestCases::new().compile_fail("tests/trybuild/action/fail_*.rs");
}
