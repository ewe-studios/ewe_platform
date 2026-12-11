#[test]
fn wasm_entrypoint_compile_tests() {
    if super::diagnostic_fixtures::run_in_workspace(concat!(
        module_path!(),
        "::wasm_entrypoint_compile_tests"
    )) {
        return;
    }
    let t = trybuild::TestCases::new();
    t.pass("tests/trybuild/pass/*.rs");
    t.compile_fail("tests/trybuild/fail/*.rs");
}
