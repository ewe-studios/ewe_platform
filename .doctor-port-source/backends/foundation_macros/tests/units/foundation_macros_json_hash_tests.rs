#[test]
fn json_hash_compile_tests() {
    if super::diagnostic_fixtures::run_in_workspace(concat!(
        module_path!(),
        "::json_hash_compile_tests"
    )) {
        return;
    }
    let t = trybuild::TestCases::new();
    t.pass("tests/trybuild/pass/json_hash_basic.rs");
    t.compile_fail("tests/trybuild/fail/json_hash_missing_serialize.rs");
}
