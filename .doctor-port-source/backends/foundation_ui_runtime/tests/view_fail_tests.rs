//! Check the diagnostics users see when a template cannot compile.

#[test]
fn invalid_templates_report_the_offending_input() {
    if super::diagnostic_fixtures::run_in_workspace(concat!(
        module_path!(),
        "::invalid_templates_report_the_offending_input"
    )) {
        return;
    }
    trybuild::TestCases::new().compile_fail("tests/trybuild/view/fail_*.rs");
}
