//! Check both pages from the MiniJinja example.

#[test]
fn renders_both_registered_templates() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_multi_template"))
        .output()
        .expect("Run the multiple template example");
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, b"Hello, Alex!\nAlex is from Nigeria.\n");
}
