//! Check the rendered greeting from the TinyTemplate example.

#[test]
fn renders_the_name_and_country() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_hello"))
        .output()
        .expect("Run the greeting example");
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, b"Hello, Alex from Nigeria!\n");
}
