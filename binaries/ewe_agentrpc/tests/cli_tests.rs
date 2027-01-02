//! Command-line integration tests for the `ai_agentrpc` binary.

#![cfg(unix)]

use tempfile::TempDir;

const LEGACY_SIGNING_KEY: &str =
    include_str!("../../../backends/foundation_auth/tests/fixtures/test-only-ed25519-key.pem");

#[test]
fn native_operator_prints_top_level_help() {
    for flag in ["--help", "-h"] {
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_ewe_agentrpc"))
            .arg(flag)
            .output()
            .expect("run the agent operator");
        assert!(output.status.success(), "{flag} must succeed");
        assert!(
            output.stderr.is_empty(),
            "{flag} must write help to standard output"
        );
        let help = String::from_utf8(output.stdout).expect("help text");
        assert!(help.contains("usage: ai_agentrpc serve"));
        assert!(help.contains("usage: ai_agentrpc keys"));
    }

    let output = std::process::Command::new(env!("CARGO_BIN_EXE_ewe_agentrpc"))
        .arg("unknown-command")
        .output()
        .expect("run the agent operator");
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("unknown command"));
}

#[test]
fn kek_cli_migrate_runs_against_a_legacy_state_directory() {
    let dir = TempDir::new().expect("temp dir");
    let state = dir.path();
    let legacy = state.join("bootstrap-signing-key.pem");
    std::fs::write(&legacy, LEGACY_SIGNING_KEY).expect("write the legacy key");
    let kek = state.join("kek");
    std::fs::write(&kek, [9u8; 32]).expect("write the KEK");

    let output = std::process::Command::new(env!("CARGO_BIN_EXE_ewe_agentrpc"))
        .args([
            "keys",
            "migrate",
            "--state-dir",
            &state.display().to_string(),
            "--kek-file",
            &kek.display().to_string(),
        ])
        .output()
        .expect("run agent-rpc");
    assert!(
        output.status.success(),
        "agent-rpc failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(!legacy.exists(), "the clear-text file is removed");
    assert!(
        state.join("keys").join("secret-signing.json").exists(),
        "the sealed record is written"
    );
}
