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
fn hosts_command_runs_with_default_features() {
    let output = invoke(&["hosts"]);
    assert!(output.status.success(), "{output:?}");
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
