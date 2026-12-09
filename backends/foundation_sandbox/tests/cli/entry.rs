//! Tests for the public sandbox command.

use std::process::{Command, Output};

const UNIFIED: &str = env!("CARGO_BIN_EXE_agent_sandbox");

fn invoke(executable: &str, args: &[&str]) -> Output {
    Command::new(executable)
        .args(args)
        .output()
        .expect("the sandbox executable starts")
}

#[test]
fn help_lists_the_host_commands() {
    let output = invoke(UNIFIED, &["--help"]);
    assert!(output.status.success(), "{output:?}");
    let unified = String::from_utf8(output.stdout).expect("command help is text");
    for command in [
        "run", "serve", "create", "exec", "list", "stop", "kill", "doctor",
    ] {
        assert!(unified
            .lines()
            .any(|line| line.split_whitespace().next() == Some(command)));
    }
}

#[test]
fn doctor_accepts_driver_selection_and_preserves_driver_order() {
    let help = invoke(UNIFIED, &["doctor", "--help"]);
    assert!(help.status.success(), "{help:?}");
    let help = String::from_utf8_lossy(&help.stdout);
    for text in [
        "--driver ",
        "--driver-order",
        "firecracker",
        "libkrun",
        "all",
    ] {
        assert!(help.contains(text), "{help}");
    }

    let conflict = invoke(
        UNIFIED,
        &["doctor", "--driver=all", "--driver-order", "libkrun"],
    );
    assert_eq!(conflict.status.code(), Some(2), "{conflict:?}");

    let legacy = invoke(UNIFIED, &["doctor", "--driver-order", "invalid-driver"]);
    assert_eq!(legacy.status.code(), Some(64), "{legacy:?}");
}

#[cfg(not(all(target_os = "linux", feature = "firecracker")))]
#[test]
fn doctor_reports_firecracker_unavailable_and_still_checks_libkrun() {
    let firecracker = invoke(UNIFIED, &["doctor", "--driver=firecracker"]);
    assert_eq!(firecracker.status.code(), Some(1), "{firecracker:?}");
    let report = String::from_utf8_lossy(&firecracker.stdout);
    assert!(report.contains("firecracker: not usable"), "{report}");
    assert!(
        report.contains("Firecracker requires a Linux build"),
        "{report}"
    );
    assert!(!report.contains("libkrun:"), "{report}");

    let all = invoke(UNIFIED, &["doctor", "--driver=all"]);
    let report = String::from_utf8_lossy(&all.stdout);
    assert!(report.contains("firecracker: not usable"), "{report}");
    assert!(report.contains("libkrun:"), "{report}");
    let libkrun_ok = report.lines().any(|line| line == "libkrun: ok");
    assert_eq!(all.status.success(), libkrun_ok, "{report}");
}

#[test]
fn command_preserves_remote_usage_errors() {
    let output = invoke(UNIFIED, &["list", "--connect", "bad-address"]);
    assert_eq!(output.status.code(), Some(64), "{output:?}");
    let stderr = String::from_utf8(output.stderr).expect("diagnostic is text");
    assert!(stderr.contains("the connect address must be"), "{stderr}");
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

// WHY: A remote registration cannot replace this machine's alias.
// WHAT: The command rejects local before it reads the token or connects.
#[cfg(feature = "deploy-cloudflare-cli")]
#[test]
fn registration_rejects_the_reserved_local_alias() {
    let output = invoke(
        UNIFIED,
        &[
            "hosts",
            "add",
            "cloudflare",
            "local",
            "--endpoint",
            "https://example.invalid",
            "--token-file",
            "absent-token",
        ],
    );
    assert_eq!(output.status.code(), Some(125), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stderr).trim(),
        "sandbox hosts: the local host name is reserved"
    );
}

// WHY: The host and the driver select different parts of a create request.
// WHAT: The operator accepts them together and rejects a second endpoint.
#[cfg(feature = "deploy-cloudflare-cli")]
#[test]
fn named_create_selects_the_host_independent_of_the_driver() {
    use clap::Parser as _;
    use foundation_sandbox::cli::sandbox::{SandboxCli, SandboxCommand};

    let args = SandboxCli::try_parse_from([
        "ewe_sandbox",
        "create",
        "--host",
        "darktower",
        "--driver",
        "docker",
        "--name",
        "build",
    ])
    .expect("parse the host, driver and name independently");
    let SandboxCommand::Create(create) = args.command else {
        panic!("the command is not create");
    };
    assert_eq!(
        create.connect.host.expect("host name").to_string(),
        "darktower"
    );
    assert_eq!(create.spec.driver.as_deref(), Some("docker"));
    assert_eq!(create.name.expect("sandbox name").as_str(), "build");

    let conflict = SandboxCli::try_parse_from([
        "ewe_sandbox",
        "create",
        "--host",
        "darktower",
        "--connect",
        "unix:/tmp/other",
        "--name",
        "build",
    ])
    .expect_err("reject two ways to select a host");
    assert_eq!(conflict.kind(), clap::error::ErrorKind::ArgumentConflict);
}

#[cfg(feature = "installer")]
#[test]
// WHY: Release users need the documented operator name.
// WHAT: The new executable uses that name in the installer help.
fn ewe_sandbox_displays_its_install_command() {
    let operator = env!("CARGO_BIN_EXE_ewe_sandbox");
    let output = invoke(operator, &["install", "--help"]);
    assert!(output.status.success(), "{output:?}");
    let help = String::from_utf8(output.stdout).expect("command help is text");
    assert!(
        help.contains("Usage: ewe_sandbox install")
            || help.contains("Usage: ewe_sandbox.exe install"),
        "{help}"
    );
}

#[cfg(feature = "installer")]
#[test]
fn help_describes_the_installer() {
    let output = invoke(UNIFIED, &["install", "--help"]);
    assert!(output.status.success(), "{output:?}");
    let help = String::from_utf8_lossy(&output.stdout);
    for flag in ["--check", "--driver", "--build-tools", "--connect"] {
        assert!(help.contains(flag), "{help}");
    }
}

#[cfg(feature = "installer")]
#[test]
fn install_returns_the_registered_task_failure() {
    let output = invoke(UNIFIED, &["install", "--connect", "bad-address"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(error.contains("sandbox:install"), "{error}");
    assert!(error.contains("the connect address must be"), "{error}");
}

#[test]
fn create_target_help_lists_execution_targets_and_connection_options() {
    let help = invoke(UNIFIED, &["create", "--help"]);
    assert!(help.status.success(), "{help:?}");
    let text = String::from_utf8_lossy(&help.stdout);
    for target in ["firecracker", "libkrun", "docker", "nested", "cloudflare"] {
        assert!(
            text.lines()
                .any(|line| line.split_whitespace().next() == Some(target)),
            "{text}"
        );
    }

    let help = invoke(UNIFIED, &["create", "cloudflare", "container", "--help"]);
    assert!(help.status.success(), "{help:?}");
    let text = String::from_utf8_lossy(&help.stdout);
    for flag in [
        "--connect",
        "--token-file",
        "--image",
        "--kernel",
        "--network",
    ] {
        assert!(text.contains(flag), "{text}");
    }
    let unsupported = invoke(UNIFIED, &["create", "cloudflare", "do-only"]);
    assert_eq!(unsupported.status.code(), Some(2), "{unsupported:?}");
}

#[test]
fn create_target_and_driver_are_checked_before_connection() {
    let rejected = invoke(
        UNIFIED,
        &[
            "create",
            "docker",
            "--driver",
            "firecracker",
            "--connect",
            "not-an-address",
            "--image",
            "alpine",
        ],
    );
    assert_eq!(rejected.status.code(), Some(64), "{rejected:?}");
    let error = String::from_utf8_lossy(&rejected.stderr);
    assert!(
        error.contains("target driver docker conflicts with requested driver firecracker"),
        "{error}"
    );

    for form in [
        vec!["create", "docker", "--driver", "docker"],
        vec!["create", "--driver", "docker"],
        vec!["create"],
        vec!["create", "cloudflare", "container"],
        vec!["create", "nested", "--parent", "0123456789ab"],
    ] {
        let mut args = form;
        args.extend(["--connect", "not-an-address", "--image", "alpine"]);
        let output = invoke(UNIFIED, &args);
        assert_eq!(output.status.code(), Some(64), "{output:?}");
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(
            error.contains("the connect address must be"),
            "{args:?}: {error}"
        );
    }
}

#[test]
fn create_nested_requires_a_parent() {
    let missing = invoke(
        UNIFIED,
        &[
            "create",
            "nested",
            "--connect",
            "not-an-address",
            "--rootfs",
            "/guest.ext4",
        ],
    );
    assert_eq!(missing.status.code(), Some(64), "{missing:?}");
    let error = String::from_utf8_lossy(&missing.stderr);
    assert!(
        error.contains("parent is set exactly when driver is `nested`"),
        "{error}"
    );

    let extra = invoke(
        UNIFIED,
        &[
            "create",
            "firecracker",
            "--parent",
            "0123456789ab",
            "--connect",
            "not-an-address",
            "--rootfs",
            "/guest.ext4",
        ],
    );
    assert_eq!(extra.status.code(), Some(64), "{extra:?}");
    let error = String::from_utf8_lossy(&extra.stderr);
    assert!(
        error.contains("parent is set exactly when driver is `nested`"),
        "{error}"
    );
}

#[cfg(all(feature = "native-lan", feature = "deploy-cloudflare-cli"))]
#[test]
fn serve_network_flags_refuse_ambiguous_arguments_and_token_only_mode() {
    let help = invoke(UNIFIED, &["serve", "--help"]);
    assert!(help.status.success(), "{help:?}");
    let help = String::from_utf8(help.stdout).expect("help is text");
    for flag in [
        "--listen",
        "--address",
        "--port",
        "--endpoint",
        "--driver",
        "--driver-order",
    ] {
        assert!(help.contains(flag), "{flag}");
    }

    for args in [
        &["serve", "--address", "0.0.0.0"][..],
        &[
            "serve",
            "--address",
            "0.0.0.0",
            "--port",
            "7070",
            "--listen",
            "unix:/tmp/old.sock",
        ],
        &[
            "serve",
            "--driver",
            "docker",
            "--driver-order",
            "firecracker,docker",
        ],
    ] {
        let output = invoke(UNIFIED, args);
        assert!(!output.status.success(), "{output:?}");
    }
    let output = invoke(
        UNIFIED,
        &[
            "serve",
            "--address",
            "0.0.0.0",
            "--port",
            "7070",
            "--token-file",
            "absent",
        ],
    );
    assert_eq!(output.status.code(), Some(64), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stderr).contains("need managed TLS"));
}

#[cfg(all(feature = "native-lan", feature = "deploy-cloudflare-cli"))]
#[test]
fn hosts_add_rejects_invalid_input_before_creating_the_registry() {
    use std::io::Write as _;
    use std::process::Stdio;

    let registry = std::env::temp_dir().join(format!("ewe-host-invalid-{}", std::process::id()));
    assert!(!registry.exists());
    for args in [
        vec!["hosts", "add", "native-host"],
        vec!["hosts", "add", "https", "native-host"],
    ] {
        let mut child = Command::new(UNIFIED)
            .args(args)
            .env("EWE_SANDBOX_REGISTRY_DIR", &registry)
            .stdin(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("run host registration");
        child
            .stdin
            .take()
            .expect("test input")
            .write_all(b"invalid-invitation\n")
            .expect("write the test input");
        let output = child.wait_with_output().expect("registration exits");
        assert!(!output.status.success(), "{output:?}");
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(error.contains("invitation is invalid"), "{error}");
        assert!(!registry.exists());
    }
    for mode in ["https", "cloudflare"] {
        let mut args = vec![
            "hosts",
            "add",
            mode,
            "native-host",
            "--endpoint",
            "http://127.0.0.1:65535",
            "--token-file",
            "missing-token",
        ];
        if mode == "https" {
            args.extend(["--ca-file", "missing-ca"]);
        }
        let output = Command::new(UNIFIED)
            .args(args)
            .env("EWE_SANDBOX_REGISTRY_DIR", &registry)
            .output()
            .expect("run explicit registration");
        assert!(!output.status.success(), "{output:?}");
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(error.contains("needs an HTTPS address"), "{error}");
        assert!(!registry.exists());
    }
}

#[cfg(all(feature = "native-lan", feature = "deploy-cloudflare-cli"))]
#[test]
fn hosts_add_rejects_mixed_registration_modes() {
    for args in [
        vec![
            "hosts",
            "add",
            "native-host",
            "--endpoint",
            "https://localhost",
        ],
        vec!["hosts", "add", "native-host", "https", "other-host"],
        vec![
            "hosts",
            "add",
            "https",
            "native-host",
            "--token-file",
            "token",
        ],
    ] {
        let output = invoke(UNIFIED, &args);
        assert_eq!(output.status.code(), Some(2), "{output:?}");
    }
}
