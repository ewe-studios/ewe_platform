//! Integration tests for the `ewe_sandbox` operator binary.

use std::process::{Command, Output};

const OPERATOR: &str = env!("CARGO_BIN_EXE_ewe_sandbox");

fn invoke(args: &[&str]) -> Output {
    Command::new(OPERATOR)
        .args(args)
        .output()
        .expect("run ewe_sandbox binary")
}

#[test]
fn top_level_help_lists_default_operator_commands() {
    let output = invoke(&["--help"]);
    assert!(output.status.success(), "{output:?}");
    let help = String::from_utf8(output.stdout).expect("command help is UTF-8");
    assert!(help.contains("deploy"), "{help}");
    assert!(help.contains("cloudflare"), "{help}");
    assert!(help.contains("hosts"), "{help}");
}

#[test]
fn deploy_and_cloudflare_help_are_enabled_by_default() {
    let deploy_output = invoke(&["deploy", "--help"]);
    assert!(deploy_output.status.success(), "{deploy_output:?}");
    let deploy_help = String::from_utf8(deploy_output.stdout).expect("deploy help is UTF-8");
    assert!(deploy_help.contains("--env"), "{deploy_help}");

    let cloudflare_output = invoke(&["cloudflare", "--help"]);
    assert!(cloudflare_output.status.success(), "{cloudflare_output:?}");
    let cloudflare_help =
        String::from_utf8(cloudflare_output.stdout).expect("cloudflare help is UTF-8");
    assert!(cloudflare_help.contains("cloudflare"), "{cloudflare_help}");
}

#[test]
fn cloudflare_help_names_inputs_and_keeps_credentials_out_of_arguments() {
    let output = invoke(&["deploy", "cloudflare", "--help"]);
    assert!(output.status.success(), "{output:?}");
    let help = String::from_utf8(output.stdout).expect("CLI help is text");
    for option in [
        "--name",
        "--email",
        "--account-id",
        "--worker-main",
        "--guest-image",
        "--token-file",
    ] {
        assert!(help.contains(option), "help omits {option}");
    }
    assert!(!help.contains("--api-token"));
}

#[test]
fn direct_cloudflare_create_rejects_an_incomplete_identity_before_reading_credentials() {
    let command = |identity_args: &[&str]| {
        Command::new(OPERATOR)
            .args([
                "deploy",
                "cloudflare",
                "--name",
                "dev",
                "--worker-main",
                "missing.js",
                "--guest-image",
                "guest:latest",
                "--token-file",
                "missing-token",
            ])
            .args(identity_args)
            .env("CLOUDFLARE_ACCOUNT_ID", "a".repeat(32))
            .env_remove("CLOUDFLARE_API_TOKEN")
            .output()
            .expect("CLI runs")
    };

    let missing_email = command(&[]);
    assert!(!missing_email.status.success());
    let missing_email = String::from_utf8_lossy(&missing_email.stderr);
    assert!(missing_email.contains("--email"), "{missing_email}");

    let invalid_account = command(&[
        "--email",
        "owner@example.test",
        "--account-id",
        "invalid-account",
    ]);
    assert!(!invalid_account.status.success());
    let invalid_account = String::from_utf8_lossy(&invalid_account.stderr);
    assert!(
        invalid_account.contains("32-digit hexadecimal"),
        "{invalid_account}"
    );
    assert!(!invalid_account.contains("CLOUDFLARE_API_TOKEN"));
}

#[test]
fn deploy_fails_closed_when_required_manifest_secret_is_missing_from_env() {
    let dir = tempfile::tempdir().expect("create tempdir");
    std::fs::write(
        dir.path().join("Sandboxfile"),
        "FROM ewe/Cloudflare:0.5.0\n",
    )
    .expect("write Sandboxfile");
    std::fs::write(
        dir.path().join("secrets.toml"),
        "[prod]\nvault = \"auth-prod\"\nMISSING_CLI_SECRET = \"auth/missing_cli_secret\"\n",
    )
    .expect("write secrets.toml");

    let output = Command::new(OPERATOR)
        .current_dir(dir.path())
        .args(["deploy", "--name", "auth-core", "."])
        .env_remove("MISSING_CLI_SECRET")
        .output()
        .expect("run ewe_sandbox deploy");
    assert!(!output.status.success(), "CLI deploy must fail closed");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("MISSING_CLI_SECRET"),
        "CLI stderr must name the missing secret key: {stderr}"
    );
}

#[test]
fn hosts_command_runs_with_default_features() {
    let output = invoke(&["hosts"]);
    assert!(output.status.success(), "{output:?}");
}

fn isolated_tcp_serve(root: &std::path::Path, extra: &[&std::ffi::OsStr]) -> Output {
    Command::new(OPERATOR)
        .args(["serve", "--listen", "tcp:127.0.0.1:0"])
        .args(extra)
        .env_remove("EWE_SANDBOX_TOKEN")
        .env("EWE_SANDBOX_CONFIG_DIR", root)
        .output()
        .expect("start the operator fixture")
}

#[test]
fn tcp_serve_without_a_token_is_usage() {
    let root = tempfile::tempdir().expect("create listener fixture");
    let output = isolated_tcp_serve(root.path(), &[]);
    assert_eq!(output.status.code(), Some(64), "{output:?}");
}

#[test]
fn empty_token_file_is_usage() {
    let root = tempfile::tempdir().expect("create listener fixture");
    let path = root.path().join("token");
    std::fs::write(&path, b"").expect("write empty token file");
    let output = isolated_tcp_serve(root.path(), &["--token-file".as_ref(), path.as_os_str()]);
    assert_eq!(output.status.code(), Some(64), "{output:?}");
}

#[test]
fn oversized_token_file_line_is_usage() {
    let root = tempfile::tempdir().expect("create listener fixture");
    let path = root.path().join("token");
    let limit = foundation_sandbox::shared::limits::SandboxLimits::default().max_error_message;
    std::fs::write(&path, vec![b'a'; limit + 1]).expect("write oversized token");
    let output = isolated_tcp_serve(root.path(), &["--token-file".as_ref(), path.as_os_str()]);
    assert_eq!(output.status.code(), Some(64), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stderr).contains("exceeds the credential size limit"));
}

#[test]
fn native_migration_without_terminal_requires_confirmation() {
    let root = tempfile::tempdir().expect("create fixture root");
    let state = root.path().join("state");
    let cache = root.path().join("cache");
    std::fs::create_dir(&state).expect("create old state directory");
    std::fs::create_dir(&cache).expect("create old cache directory");
    std::fs::write(state.join("guest-record"), b"record").expect("write old record");
    std::fs::write(cache.join("workload-file"), b"workload").expect("write old workload");

    let denied = Command::new(OPERATOR)
        .arg("migrate-native-storage")
        .env("EWE_SANDBOX_STATE_DIR", &state)
        .env("EWE_SANDBOX_CACHE_DIR", &cache)
        .env("EWE_SANDBOX_REGISTRY_DIR", root.path().join("registry"))
        .stdin(std::process::Stdio::null())
        .output()
        .expect("run migration without a terminal");
    assert!(!denied.status.success());
    let stdout = String::from_utf8(denied.stdout).expect("displayed paths are text");
    let canonical_state = state.canonicalize().expect("canonical state directory");
    let canonical_cache = cache.canonicalize().expect("canonical cache directory");
    assert!(
        stdout.contains(&canonical_state.display().to_string()),
        "{stdout}"
    );
    assert!(
        stdout.contains(&canonical_cache.display().to_string()),
        "{stdout}"
    );
    assert!(String::from_utf8_lossy(&denied.stderr).contains("confirm the displayed values"));
}

#[cfg(feature = "operator-cli")]
#[test]
fn ewe_sandbox_displays_its_install_command() {
    let output = invoke(&["install", "--help"]);
    assert!(output.status.success(), "{output:?}");
    let help = String::from_utf8(output.stdout).expect("command help is text");
    assert!(
        help.contains("Usage: ewe_sandbox install")
            || help.contains("Usage: ewe_sandbox.exe install"),
        "{help}"
    );
}

#[cfg(all(windows, feature = "operator-cli"))]
#[test]
fn windows_install_points_to_remote_setup() {
    let output = invoke(&["install"]);
    assert_eq!(output.status.code(), Some(1));
    let message = String::from_utf8_lossy(&output.stderr);
    assert!(message.contains("ewe_sandbox install"), "{message}");
    assert!(message.contains("https://ewe-studios.github.io/ewe-sandbox/#host-setup"));
    assert!(!message.contains("agent_sandbox install"));
}
