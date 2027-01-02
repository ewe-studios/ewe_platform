//! Integration tests for the `ewe_wasm_testbed` command-line binary.

use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_ewe_wasm_testbed");

#[test]
fn top_level_help_succeeds() {
    let output = Command::new(BIN)
        .arg("--help")
        .output()
        .expect("run ewe_wasm_testbed --help");
    assert!(output.status.success(), "{output:?}");
    let help = String::from_utf8(output.stdout).expect("help output is UTF-8");
    assert!(help.contains("Usage:"), "{help}");
}
