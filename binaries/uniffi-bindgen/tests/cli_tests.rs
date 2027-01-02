//! Integration tests for the `uniffi-bindgen` command-line binary.

use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_uniffi-bindgen");

#[test]
fn top_level_help_succeeds() {
    let output = Command::new(BIN)
        .arg("--help")
        .output()
        .expect("run uniffi-bindgen --help");
    assert!(output.status.success(), "{output:?}");
    let help = String::from_utf8(output.stdout).expect("help output is UTF-8");
    assert!(help.contains("generate"), "{help}");
}
