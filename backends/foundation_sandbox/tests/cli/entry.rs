//! Tests for both public sandbox command paths.

use std::process::{Command, Output};

const UNIFIED: &str = env!("CARGO_BIN_EXE_agent_sandbox");
const LEGACY: &str = env!("CARGO_BIN_EXE_agent-sandbox");

fn invoke(executable: &str, args: &[&str]) -> Output {
    Command::new(executable)
        .args(args)
        .output()
        .expect("the sandbox executable starts")
}

#[test]
fn both_spellings_list_the_same_commands() {
    let unified = invoke(UNIFIED, &["--help"]);
    let legacy = invoke(LEGACY, &["--help"]);
    assert!(unified.status.success(), "{unified:?}");
    assert!(legacy.status.success(), "{legacy:?}");
    let unified = String::from_utf8(unified.stdout).expect("unified help is text");
    let legacy = String::from_utf8(legacy.stdout).expect("legacy help is text");
    let (_, unified) = unified
        .split_once("Commands:")
        .expect("unified command list");
    let (_, legacy) = legacy.split_once("Commands:").expect("legacy command list");
    assert_eq!(unified, legacy);
    for command in [
        "run", "serve", "create", "exec", "list", "stop", "kill", "doctor",
    ] {
        assert!(unified
            .lines()
            .any(|line| line.split_whitespace().next() == Some(command)));
    }
}

#[test]
fn both_commands_preserve_remote_usage_errors() {
    for program in [UNIFIED, LEGACY] {
        let output = invoke(program, &["list", "--connect", "bad-address"]);
        assert_eq!(output.status.code(), Some(64), "{output:?}");
        let stderr = String::from_utf8(output.stderr).expect("diagnostic is text");
        assert!(stderr.contains("the connect address must be"), "{stderr}");
    }
}

#[cfg(feature = "images")]
#[test]
fn unified_image_list_runs_with_native_context() {
    let directory = std::env::temp_dir().join(format!("ewe-cli-image-list-{}", std::process::id()));
    let output = Command::new(UNIFIED)
        .args(["image", "list"])
        .env("EWE_SANDBOX_CACHE_DIR", &directory)
        .output()
        .expect("the sandbox executable starts");
    if directory.exists() {
        std::fs::remove_dir_all(directory).expect("remove the test directory");
    }
    assert!(output.status.success(), "{output:?}");
}

#[cfg(all(target_os = "linux", feature = "slave"))]
#[test]
fn kernel_init_and_explicit_slave_use_distinct_entry_paths() {
    use foundation_sandbox::cli::slave::is_kernel_init;
    assert!(is_kernel_init(Some("/init"), 1));
    assert!(!is_kernel_init(Some("/init"), 2));
    assert!(!is_kernel_init(Some("agent_sandbox"), 1));

    let help = invoke(UNIFIED, &["slave", "--help"]);
    assert!(help.status.success(), "{help:?}");
    assert!(String::from_utf8_lossy(&help.stdout).contains("--listen"));

    let child = invoke(UNIFIED, &["--unpack-child"]);
    assert_eq!(child.status.code(), Some(64), "{child:?}");
    assert!(String::from_utf8_lossy(&child.stderr).contains("needs a target and options"));
}

#[cfg(all(
    feature = "libkrun-runner",
    any(target_os = "linux", target_os = "macos")
))]
#[test]
fn krun_role_preserves_the_runner_exit_and_diagnostic() {
    let path = std::env::temp_dir()
        .join(format!("ewe-krun-no-config-{}", std::process::id()))
        .join("absent.json");
    let path = path.to_str().expect("configuration path is text");
    let output = invoke(UNIFIED, &["krun", path]);
    assert_eq!(output.status.code(), Some(64), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stderr).contains("absent.json"));

    let output = invoke(UNIFIED, &["krun", "--probe", "--libkrun", path]);
    assert_eq!(output.status.code(), Some(71), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stderr).contains("absent.json"));
}

#[cfg(all(feature = "firecracker", target_os = "linux"))]
#[test]
fn fc_net_role_validates_arguments_without_opening_devices() {
    let help = invoke(UNIFIED, &["fc_net", "--help"]);
    assert!(help.status.success(), "{help:?}");
    let help = String::from_utf8_lossy(&help.stdout);
    for flag in ["--tap", "--mtu", "--poll", "--parent", "--probe"] {
        assert!(help.contains(flag), "{help}");
    }
    let error = invoke(UNIFIED, &["fc_net", "--tap", "fc-tap0"]);
    assert_eq!(error.status.code(), Some(2), "{error:?}");
}

#[cfg(all(target_os = "linux", feature = "slave"))]
#[test]
fn guest_help_accepts_a_non_unicode_root_path() {
    use std::os::unix::ffi::OsStrExt;

    let output = Command::new(UNIFIED)
        .args(["slave", "--plain-root"])
        .arg(std::ffi::OsStr::from_bytes(b"/tmp/guest-\xff"))
        .arg("--help")
        .output()
        .expect("the guest command starts");
    assert!(output.status.success(), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stdout).contains("--plain-root"));
}

#[cfg(feature = "installer")]
#[test]
fn both_command_names_describe_the_installer() {
    for program in [UNIFIED, LEGACY] {
        let output = invoke(program, &["install", "--help"]);
        assert!(output.status.success(), "{output:?}");
        let help = String::from_utf8_lossy(&output.stdout);
        for flag in ["--check", "--driver", "--demo", "--connect"] {
            assert!(help.contains(flag), "{help}");
        }
    }
}
