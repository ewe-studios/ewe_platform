//! Integration tests for the `ewe_registrar` command-line binary.

use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_ewe_registrar");

#[test]
fn top_level_help_prints_usage() {
    let output = Command::new(BIN)
        .arg("--help")
        .output()
        .expect("run ewe_registrar --help");
    let combined = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(combined.contains("Usage: ewe_registrar"), "{combined}");
}
