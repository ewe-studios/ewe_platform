//! Integration tests for the `ewe_wasm_bins` command-line binary.

use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_ewe_wasm_bins");

#[test]
fn top_level_help_prints_subcommands() {
    let output = Command::new(BIN)
        .arg("--help")
        .output()
        .expect("run ewe_wasm_bins --help");
    assert!(output.status.success(), "{output:?}");
    let help = String::from_utf8(output.stdout).expect("help output is UTF-8");
    assert!(help.contains("list"), "{help}");
    assert!(help.contains("generate"), "{help}");
}
