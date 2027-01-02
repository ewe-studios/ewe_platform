//! Integration tests for the `ewe_sandbox_address_reporter` command-line binary.

use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_ewe_sandbox_address_reporter");

#[test]
fn standalone_command_reads_and_checks_the_manifest_before_reporting() {
    let help = Command::new(BIN).arg("--help").output().unwrap();
    assert!(help.status.success());
    let help = String::from_utf8(help.stdout).unwrap();
    assert!(help.contains("--manifest"));
    assert!(help.contains("--state"));

    let invalid_manifest = concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml");
    let rejected = Command::new(BIN)
        .args(["--manifest", invalid_manifest])
        .output()
        .unwrap();
    assert!(!rejected.status.success());
    let message = String::from_utf8(rejected.stderr).unwrap();
    assert!(message.contains("invalid address reporter manifest syntax or fields"));

    let same_file = Command::new(BIN)
        .args(["--manifest", invalid_manifest, "--state", invalid_manifest])
        .output()
        .unwrap();
    assert!(!same_file.status.success());
    let message = String::from_utf8(same_file.stderr).unwrap();
    assert!(message.contains("the reporter state file path is not available"));
}
