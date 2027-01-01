//! Integration tests for the `ewe_testbed` command-line binary.

use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_ewe_testbed");

#[test]
fn top_level_help_prints_subcommands() {
    let output = Command::new(BIN)
        .arg("--help")
        .output()
        .expect("run ewe_testbed --help");
    assert!(output.status.success(), "{output:?}");
    let help = String::from_utf8(output.stdout).expect("help output is UTF-8");
    assert!(help.contains("testbed"), "{help}");
}
