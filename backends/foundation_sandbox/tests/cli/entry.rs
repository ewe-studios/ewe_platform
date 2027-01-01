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
fn version_prints_the_installed_operator_version() {
    let output = invoke(UNIFIED, &["--version"]);
    assert!(output.status.success(), "{output:?}");
    let stdout = String::from_utf8(output.stdout).expect("the operator version is text");
    assert_eq!(
        stdout.split_whitespace().last(),
        Some(env!("CARGO_PKG_VERSION"))
    );
    assert!(output.stderr.is_empty(), "{:?}", output.stderr);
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

#[cfg(all(unix, feature = "images"))]
#[test]
fn image_build_rejects_a_recipe_larger_than_its_input_limit() {
    let path = std::env::temp_dir().join(format!("ewe-recipe-limit-{}", std::process::id()));
    let file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .expect("create the oversized recipe");
    let max = foundation_sandbox::shared::limits::BuildLimits::default().max_file_bytes;
    file.set_len(max + 1).expect("set the fixture size");
    drop(file);
    let output = Command::new(UNIFIED)
        .args(["image", "build", "--file"])
        .arg(&path)
        .output()
        .expect("run the image command");
    std::fs::remove_file(&path).expect("remove the recipe fixture");
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains(&format!("is larger than the limit {max} bytes")),
        "{stderr}"
    );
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
    let root = tempfile::tempdir().expect("create doctor fixture");
    let diagnose = |driver| {
        Command::new(UNIFIED)
            .args(["doctor", driver])
            .env("EWE_SANDBOX_CACHE_DIR", root.path().join("cache"))
            .env("EWE_SANDBOX_STATE_DIR", root.path().join("state"))
            .env("EWE_SANDBOX_REGISTRY_DIR", root.path().join("registry"))
            .output()
            .expect("run the doctor command")
    };
    let firecracker = diagnose("--driver=firecracker");
    assert_eq!(firecracker.status.code(), Some(1), "{firecracker:?}");
    let report = String::from_utf8_lossy(&firecracker.stdout);
    assert!(report.contains("firecracker: not usable"), "{report}");
    assert!(
        report.contains("Firecracker requires a Linux build"),
        "{report}"
    );
    assert!(!report.contains("libkrun:"), "{report}");

    let all = diagnose("--driver=all");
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
        .env("EWE_SANDBOX_CACHE_DIR", directory.join("cache"))
        .env("EWE_SANDBOX_STATE_DIR", directory.join("state"))
        .env("EWE_SANDBOX_REGISTRY_DIR", directory.join("registry"))
        .output()
        .expect("the sandbox executable starts");
    if directory.exists() {
        std::fs::remove_dir_all(directory).expect("remove the test directory");
    }
    if cfg!(unix) {
        assert!(output.status.success(), "{output:?}");
    } else {
        assert_eq!(output.status.code(), Some(125), "{output:?}");
        let stderr = String::from_utf8(output.stderr).expect("diagnostic is text");
        assert!(
            stderr.contains("local image operations require a Linux or macOS host"),
            "{stderr}"
        );
    }
}

#[cfg(all(unix, feature = "images"))]
#[test]
fn image_verify_rejects_corruption_with_manual_policy() {
    use foundation_sandbox::shared::{images::ImageManifest, spec::GuestArch};
    use sha2::{Digest as _, Sha256};

    let cache = tempfile::tempdir_in(env!("CARGO_MANIFEST_DIR"))
        .expect("create the image verification directory");
    let key = "0123456789abcdef0123456789abcdef";
    let command = || {
        let mut command = Command::new(UNIFIED);
        command
            .env("EWE_SANDBOX_CACHE_DIR", cache.path().join("cache"))
            .env("EWE_SANDBOX_STATE_DIR", cache.path().join("state"))
            .env("EWE_SANDBOX_REGISTRY_DIR", cache.path().join("registry"))
            .env("EWE_SANDBOX_IMAGE_VERIFICATION", "manual");
        command
    };
    let bound = command()
        .args(["image", "list"])
        .output()
        .expect("bind fresh roots");
    assert!(bound.status.success(), "{bound:?}");
    let image = cache.path().join("cache/images/store").join(key);
    std::fs::create_dir_all(&image).expect("image directory");
    let disk = image.join("rootfs.ext4");
    std::fs::write(&disk, b"good").expect("valid image");
    let manifest = ImageManifest::new(
        key.to_owned(),
        GuestArch::host(),
        format!("{:x}", Sha256::digest(b"good")),
        4,
    );
    std::fs::write(
        image.join("manifest.json"),
        serde_json::to_vec(&manifest).expect("manifest encodes"),
    )
    .expect("write manifest");
    let verify = || {
        command()
            .args(["image", "verify", key])
            .output()
            .expect("the sandbox executable starts")
    };
    let intact = verify();
    assert!(intact.status.success(), "{intact:?}");
    assert_eq!(
        String::from_utf8_lossy(&intact.stdout).trim(),
        format!("Verified image {key}")
    );
    std::fs::write(&disk, b"bad!").expect("same-length corruption");
    let corrupt = verify();
    assert_eq!(corrupt.status.code(), Some(125), "{corrupt:?}");
    assert!(
        String::from_utf8_lossy(&corrupt.stderr).contains("artifact hash mismatch: expected"),
        "{corrupt:?}"
    );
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
#[cfg(all(feature = "native-lan", feature = "deploy-cloudflare-cli"))]
#[test]
fn registration_rejects_the_reserved_local_alias() {
    for args in [
        vec![
            "hosts",
            "add",
            "https",
            "local",
            "--endpoint",
            "https://example.invalid",
            "--token-file",
            "absent-token",
            "--ca-file",
            "absent-ca",
        ],
        vec![
            "hosts",
            "add",
            "cloudflare",
            "local",
            "--endpoint",
            "https://example.invalid",
            "--token-file",
            "absent-token",
        ],
    ] {
        let output = invoke(UNIFIED, &args);
        assert_eq!(output.status.code(), Some(125), "{output:?}");
        assert_eq!(
            String::from_utf8_lossy(&output.stderr).trim(),
            "sandbox hosts: the local host name is reserved"
        );
    }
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
    for target in ["firecracker", "libkrun", "docker", "cloudflare"] {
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

#[cfg(feature = "deploy-cloudflare-cli")]
#[test]
fn personal_cloudflare_create_requires_an_owner_email_in_both_modes() {
    let project = std::env::temp_dir().join(format!("ewe-cf-default-{}", std::process::id()));
    std::fs::create_dir_all(&project).expect("create the empty project root");
    let project = project.to_str().expect("project path text");
    let output = invoke(
        UNIFIED,
        &[
            "create",
            "cloudflare",
            "--name",
            "alice",
            "--project-root",
            project,
        ],
    );
    assert_eq!(output.status.code(), Some(2));
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(error.contains("provisioning needs --email"), "{error}");

    let access = invoke(
        UNIFIED,
        &[
            "create",
            "cloudflare",
            "--name",
            "alice",
            "--with-cf-access",
        ],
    );
    assert_eq!(access.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&access.stderr).contains("provisioning needs --email"));
}

/// [Recover a failed container read](../../docs/guides/cloudflare/how-to-provision-a-personal-cloudflare-worker.md#recover-a-failed-container-read).
#[cfg(feature = "deploy-cloudflare-cli")]
#[test]
fn personal_cloudflare_recovery_requires_access_and_an_application_name() {
    for arguments in [
        vec![
            "create",
            "cloudflare",
            "--name",
            "alice",
            "--confirm-container-prewrite-failure",
            "application",
        ],
        vec![
            "create",
            "cloudflare",
            "--name",
            "alice",
            "--with-cf-access",
            "--confirm-container-prewrite-failure",
        ],
    ] {
        let output = invoke(UNIFIED, &arguments);
        assert_eq!(output.status.code(), Some(2), "{output:?}");
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(
            error.contains("--confirm-container-prewrite-failure"),
            "{error}"
        );
    }

    let output = invoke(
        UNIFIED,
        &[
            "create",
            "cloudflare",
            "--name",
            "alice",
            "--with-cf-access",
            "--confirm-container-prewrite-failure",
            "application",
        ],
    );
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stderr).contains("provisioning needs --email"));
}

#[cfg(feature = "deploy-cloudflare-cli")]
#[test]
fn personal_creation_account_override_applies_to_one_command() {
    let root = tempfile::tempdir_in(env!("CARGO_MANIFEST_DIR")).unwrap();
    let directory = root.path().join("deploy/cf");
    std::fs::create_dir_all(&directory).unwrap();
    let manifest = directory.join("personal.toml");
    let default_account = "a".repeat(32);
    let second_account = "b".repeat(32);

    for (manifest_account, override_account, expected) in [
        (
            default_account.as_str(),
            None,
            "CLOUDFLARE_API_TOKEN is required",
        ),
        (
            second_account.as_str(),
            None,
            "project plan selects another Cloudflare account",
        ),
        (
            second_account.as_str(),
            Some(second_account.as_str()),
            "CLOUDFLARE_API_TOKEN is required",
        ),
        (
            default_account.as_str(),
            Some(second_account.as_str()),
            "project plan selects another Cloudflare account",
        ),
        (
            default_account.as_str(),
            None,
            "CLOUDFLARE_API_TOKEN is required",
        ),
    ] {
        let text = format!(
            r#"
project = "fixture"
account_id = "{manifest_account}"
access_team = "fixture"
worker_upload = "unused.bin"
[plan]
bindings = []
migrations = []
containers = []
routes = []
secrets = []
[plan.worker]
name = "fixture"
main = "index.js"
compatibility_date = "2026-05-12"
"#
        );
        std::fs::write(&manifest, text).unwrap();
        let mut command = Command::new(UNIFIED);
        command
            .args([
                "create",
                "cloudflare",
                "--name",
                "dev",
                "--email",
                "owner@example.test",
                "--project-root",
            ])
            .arg(root.path())
            .env("EWE_SANDBOX_CONFIG_DIR", root.path())
            .env("EWE_SANDBOX_REGISTRY_DIR", root.path())
            .env("CLOUDFLARE_ACCOUNT_ID", &default_account)
            .env_remove("CLOUDFLARE_API_TOKEN");
        if let Some(account) = override_account {
            command.args(["--account-id", account]);
        }
        let result = command.output().unwrap();
        assert_eq!(result.status.code(), Some(125));
        let error = String::from_utf8(result.stderr).unwrap();
        assert!(error.contains(expected), "{error}");
        assert!(!root.path().join("personal-deployments").exists());
    }
}

#[cfg(all(feature = "native-lan", feature = "deploy-cloudflare-cli"))]
#[test]
fn personal_creation_rejects_a_different_alias_before_provider_access() {
    use foundation_context::Ctx;
    use foundation_nativeapis::native::vfs::NativeFs;
    use foundation_sandbox::host_client::{
        FileHostRegistry, HostEndpoint, HostIdentity, HostRegistration, HostRegistry,
        RegisteredHost,
    };
    use foundation_sandbox::shared::personal_host::PersonalHostKey;

    let root = tempfile::tempdir_in(env!("CARGO_MANIFEST_DIR")).unwrap();
    let project = root.path().join("deploy/cf");
    std::fs::create_dir_all(&project).unwrap();
    std::fs::write(
        project.join("personal.toml"),
        r#"
project = "fixture"
access_team = "fixture"
worker_upload = "unused.bin"
[plan]
bindings = []
migrations = []
containers = []
routes = []
secrets = []
[plan.worker]
name = "fixture"
main = "index.js"
compatibility_date = "2026-05-12"
"#,
    )
    .unwrap();
    let ctx = Ctx::host();
    let files = NativeFs::new(root.path()).unwrap();
    let registry = FileHostRegistry::new(&ctx, files);
    let account = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let owner = "alice@example.test";
    let host = PersonalHostKey::new(account, owner, "dev").unwrap();
    crate::pool::block_on(registry.insert_host(RegisteredHost {
        registration: HostRegistration {
            name: "saved-dev".parse().unwrap(),
            endpoint: HostEndpoint::CloudflareToken {
                url: "https://dev.example.test".into(),
                host,
            },
            credential: "unused".into(),
        },
        identity: HostIdentity::new([7; 32]),
    }))
    .unwrap();

    let output = Command::new(UNIFIED)
        .args([
            "create",
            "cloudflare",
            "--name",
            "dev",
            "--host",
            "different-dev",
            "--email",
            owner,
            "--account-id",
            account,
            "--project-root",
        ])
        .arg(root.path())
        .env("EWE_SANDBOX_CONFIG_DIR", root.path())
        .env("EWE_SANDBOX_REGISTRY_DIR", root.path())
        .env_remove("CLOUDFLARE_API_TOKEN")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(125));
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(
        error.contains("already has a different saved host alias"),
        "{error}"
    );

    check_saved_project_alias_before_provider_access(root.path());
}

#[cfg(all(feature = "native-lan", feature = "deploy-cloudflare-cli"))]
fn check_saved_project_alias_before_provider_access(root: &std::path::Path) {
    for (alias, constraints, expected) in [
        ("unsaved", Vec::new(), "host unsaved is not registered"),
        (
            "saved-dev",
            vec!["--name", "wrong-plane"],
            "the requested identity differs from the saved host",
        ),
        (
            "saved-dev",
            vec!["--account-id", "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"],
            "the requested identity differs from the saved host",
        ),
        (
            "saved-dev",
            Vec::new(),
            "the host credential could not be read",
        ),
    ] {
        let output = Command::new(UNIFIED)
            .args(["create", "cloudflare", "--host", alias, "--project-root"])
            .arg(root)
            .args(constraints)
            .env("EWE_SANDBOX_CONFIG_DIR", root)
            .env("EWE_SANDBOX_REGISTRY_DIR", root)
            .env_remove("CLOUDFLARE_ACCOUNT_ID")
            .env_remove("CLOUDFLARE_API_TOKEN")
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(125));
        let error = String::from_utf8(output.stderr).unwrap();
        assert!(error.contains(expected), "{error}");
        assert!(!root.join("personal-deployments").exists());
    }
}
#[cfg(all(feature = "native-lan", feature = "deploy-cloudflare-cli"))]
#[test]
fn cloudflare_access_is_opt_in_for_create_and_registration() {
    use clap::Parser as _;
    use foundation_sandbox::cli::sandbox::SandboxCli;

    SandboxCli::try_parse_from([
        "ewe_sandbox",
        "create",
        "cloudflare",
        "--name",
        "alice",
        "--email",
        "alice@example.com",
        "--account-id",
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
    ])
    .expect("the token form with its owner and account override");
    SandboxCli::try_parse_from([
        "ewe_sandbox",
        "create",
        "cloudflare",
        "--name",
        "alice",
        "--with-cf-access",
        "--email",
        "alice@example.com",
    ])
    .expect("the Access form");

    let missing_token = SandboxCli::try_parse_from([
        "ewe_sandbox",
        "hosts",
        "add",
        "cloudflare",
        "personal",
        "--endpoint",
        "https://worker.example/",
    ])
    .expect_err("the token form needs --token-file");
    assert_eq!(
        missing_token.kind(),
        clap::error::ErrorKind::MissingRequiredArgument
    );
    SandboxCli::try_parse_from([
        "ewe_sandbox",
        "hosts",
        "add",
        "cloudflare",
        "personal",
        "--endpoint",
        "https://worker.example/",
        "--token-file",
        "token",
    ])
    .expect("the token form");
    SandboxCli::try_parse_from([
        "ewe_sandbox",
        "hosts",
        "add",
        "cloudflare",
        "personal",
        "--endpoint",
        "https://worker.example/",
        "--with-cf-access",
    ])
    .expect("the Access form");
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

    // WHY: A registry path shared with another run hides a created directory.
    // WHAT: use a private directory, and remove it when the test ends.
    let directory = tempfile::tempdir().expect("create the test directory");
    let registry = directory.path().join("registry");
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
        ];
        // WHY: The Cloudflare command needs a token file unless Access signs in.
        // WHAT: use a missing token file; the endpoint check runs before the read.
        args.extend(["--token-file", "missing-token"]);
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

/// See the [local server log guide](../../docs/guides/local/how-to-run-local-sandboxes.md).
#[test]
fn serve_opens_private_logs_for_startup_failures_and_appends_on_restart() {
    let home = tempfile::Builder::new()
        .prefix(".cli-serve-log-")
        .tempdir_in(env!("CARGO_MANIFEST_DIR"))
        .expect("create a private test home");
    let runtime = tempfile::Builder::new()
        .prefix("runtime-")
        .tempdir_in(home.path())
        .expect("create a private runtime directory");
    let home_path = home.path();
    let overridden = home_path.join("override");
    for (directory, explicit) in [
        (home_path.join("config/ewe_sandbox"), false),
        (overridden, true),
    ] {
        for level in ["DEBUG", "trace"] {
            let mut command = Command::new(UNIFIED);
            command
                .args(["serve", "--listen", "invalid", "--log-level", level])
                .env("HOME", home_path)
                .env("USERPROFILE", home_path)
                .env("XDG_RUNTIME_DIR", runtime.path());
            for variable in [
                "EWE_SANDBOX_CONFIG_DIR",
                "EWE_SANDBOX_STATE_DIR",
                "EWE_SANDBOX_CACHE_DIR",
                "EWE_SANDBOX_REGISTRY_DIR",
                "XDG_CACHE_HOME",
                "XDG_CONFIG_HOME",
                "LOCALAPPDATA",
            ] {
                command.env_remove(variable);
            }
            if explicit {
                command.env("EWE_SANDBOX_CONFIG_DIR", &directory);
            }
            let output = command.output().expect("run native serve");
            assert!(!output.status.success(), "{output:?}");
        }
        let path = directory.join("logs/server.log");
        let log = std::fs::read_to_string(&path).expect("read the attempted restart log");
        assert_eq!(log.matches("stage=\"startup\"").count(), 2, "{log}");
        assert_eq!(log.matches("stage=\"serve\"").count(), 2, "{log}");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            assert_eq!(
                std::fs::metadata(path).unwrap().permissions().mode() & 0o777,
                0o600
            );
        }
    }
}

#[cfg(all(unix, feature = "operator-cli"))]
fn stop_operator_fixture(child: &mut std::process::Child) -> bool {
    if child
        .try_wait()
        .expect("inspect the test listener")
        .is_some()
    {
        return false;
    }
    let pid = i32::try_from(child.id()).expect("child process identifier");
    // SAFETY: Signal only the child which this test started.
    assert_eq!(unsafe { libc::kill(pid, libc::SIGTERM) }, 0);
    for _ in 0..100 {
        if let Some(status) = child.try_wait().expect("poll the test listener") {
            return status.success();
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    child
        .kill()
        .expect("stop the test listener after its deadline");
    child.wait().expect("reap the test listener");
    false
}

#[cfg(all(unix, feature = "operator-cli"))]
#[test]
fn implicit_network_discovery_rejects_a_tampered_record_without_socket_fallback() {
    use std::process::Stdio;

    let directory =
        std::path::Path::new("/tmp").join(format!("ewe-cli-local-test-{}", std::process::id()));
    std::fs::create_dir(&directory).expect("create a clean external process fixture");
    let command = || {
        let mut child = Command::new(env!("CARGO_BIN_EXE_ewe_sandbox"));
        child
            .env("EWE_SANDBOX_CONFIG_DIR", &directory)
            .env_remove("EWE_SANDBOX_STATE_DIR")
            .env_remove("EWE_SANDBOX_REGISTRY_DIR");
        child
    };
    let mut unix_server = command()
        .args(["serve", "--driver", "docker"])
        .stdout(Stdio::null())
        .stderr(Stdio::inherit())
        .spawn()
        .expect("start the default socket listener");
    let checked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let socket = directory.join("state/control.sock");
        let mut ready = false;
        for _ in 0..50 {
            if !directory.join(".server.json").exists() {
                let exited = unix_server.try_wait().expect("poll the local listener");
                assert!(
                    exited.is_none(),
                    "serve exited before discovery: {exited:?}"
                );
                std::thread::sleep(std::time::Duration::from_millis(100));
                continue;
            }
            let hosts = command()
                .args(["hosts", "--probe-timeout-seconds", "1"])
                .output()
                .expect("query the registered hosts");
            let output = String::from_utf8_lossy(&hosts.stdout);
            if output.contains("local unix:") {
                assert!(output.contains("control.sock"), "{output}");
                ready = true;
                break;
            }
            assert!(
                unix_server.try_wait().unwrap().is_none(),
                "serve exited before listing"
            );
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        assert!(
            ready,
            "the local socket must appear without saved remote hosts: {socket:?}"
        );
        let record = directory.join(".server.json");
        let original = std::fs::read(&record).expect("read the published record");
        std::fs::write(&record, b"not a correct record").expect("tamper with the record");
        let list = command()
            .arg("list")
            .output()
            .expect("connect an independent command");
        std::fs::write(&record, original).expect("restore the record for orderly shutdown");
        assert!(!list.status.success(), "{list:?}");
        let stderr = String::from_utf8_lossy(&list.stderr);
        assert!(
            stderr.contains("the local listener record is invalid"),
            "{stderr}"
        );
    }));
    let stopped = stop_operator_fixture(&mut unix_server);
    std::fs::remove_dir_all(directory).expect("remove the fixture directory");
    if let Err(panic) = checked {
        std::panic::resume_unwind(panic);
    }
    assert!(stopped, "the socket listener must stop cleanly");
}

#[cfg(all(unix, feature = "operator-cli"))]
#[test]
fn managed_listener_publishes_and_removes_local_discovery_for_separate_processes() {
    use std::process::Stdio;

    let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(format!(".managed-test-{}", std::process::id()));
    std::fs::create_dir_all(&directory).expect("create the external process fixture");
    let command = || {
        let mut child = Command::new(env!("CARGO_BIN_EXE_ewe_sandbox"));
        child
            .env("EWE_SANDBOX_CONFIG_DIR", &directory)
            .env_remove("EWE_SANDBOX_STATE_DIR")
            .env_remove("EWE_SANDBOX_REGISTRY_DIR");
        child
    };
    let reserved = std::net::TcpListener::bind("127.0.0.1:0").expect("reserve a loopback port");
    let port = reserved
        .local_addr()
        .expect("read the reserved port")
        .port()
        .to_string();
    drop(reserved);
    let mut server = command()
        .args([
            "serve",
            "--address",
            "127.0.0.1",
            "--port",
            &port,
            "--driver",
            "docker",
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::inherit())
        .spawn()
        .expect("start a private managed listener");
    let checked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        for _ in 0..50 {
            if directory.join(".server.json").is_file() {
                break;
            }
            assert!(
                server.try_wait().unwrap().is_none(),
                "managed listener exited"
            );
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        let record =
            std::fs::read_to_string(directory.join(".server.json")).expect("read local discovery");
        assert!(
            record.contains(&format!("https://127.0.0.1:{port}")),
            "{record}"
        );
        assert!(!record.contains("PRIVATE KEY"));
        let discovery: serde_json::Value = serde_json::from_str(&record).unwrap();
        assert_eq!(discovery["version"], 1);
        let endpoints = discovery["endpoints"].as_array().unwrap();
        assert_eq!(endpoints.len(), 2);
        assert_eq!(endpoints[0]["type"], "unix");
        assert_eq!(endpoints[1]["type"], "https");
        assert_eq!(endpoints[1]["credential"], "local-certificate");
        let https = command()
            .args(["list", "--local-transport", "https"])
            .output()
            .expect("select published HTTPS");
        assert!(
            https.status.success(),
            "{}",
            String::from_utf8_lossy(&https.stderr)
        );
        let listed = command()
            .arg("list")
            .output()
            .expect("implicit client command");
        assert!(
            listed.status.success(),
            "{}",
            String::from_utf8_lossy(&listed.stderr)
        );
        let hosts = command()
            .arg("hosts")
            .output()
            .expect("probe the managed listener");
        assert!(hosts.status.success(), "{hosts:?}");
        let output = String::from_utf8_lossy(&hosts.stdout);
        assert!(
            output.contains("local unix:") && output.contains(" HTTP running"),
            "{output}"
        );
    }));
    let stopped = stop_operator_fixture(&mut server);
    let clean = !directory.join(".server.json").exists();
    std::fs::remove_dir_all(&directory).expect("remove the fixture directory");
    if let Err(panic) = checked {
        std::panic::resume_unwind(panic);
    }
    assert!(stopped, "the managed listener must stop cleanly");
    assert!(
        clean,
        "shutdown must remove this listener's discovery record"
    );
}

#[cfg(feature = "operator-cli")]
#[test]
fn hosts_keeps_failed_registrations_in_the_output() {
    use foundation_context::Ctx;
    use foundation_nativeapis::native::vfs::NativeFs;
    use foundation_sandbox::host_client::{
        FileHostRegistry, HostEndpoint, HostIdentity, HostRegistration, HostRegistry,
        RegisteredHost,
    };

    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(format!(".cli-host-probe-{}", std::process::id()));
    let registry_path = root.join("registry");
    std::fs::create_dir_all(&registry_path).expect("create test registry");
    let ctx = Ctx::host();
    let files = NativeFs::new(&registry_path).expect("open test registry");
    let registry = FileHostRegistry::new(&ctx, files);
    let endpoint = "https://127.0.0.1:1";
    crate::pool::block_on(registry.insert_host(RegisteredHost {
        registration: HostRegistration {
            name: "offline-host".parse().expect("valid fixture name"),
            endpoint: HostEndpoint::Cloudflare {
                url: endpoint.to_string(),
            },
            credential: "private-test-reference".to_string(),
        },
        identity: HostIdentity::new([5; 32]),
    }))
    .expect("save a registered but offline host");
    #[cfg(unix)]
    let registry_path = {
        let link = root.join("registry-link");
        std::os::unix::fs::symlink(&registry_path, &link).expect("link the configured registry");
        link
    };
    let output = Command::new(env!("CARGO_BIN_EXE_ewe_sandbox"))
        .args(["hosts", "--probe-timeout-seconds", "1"])
        .env("EWE_SANDBOX_CONFIG_DIR", &root)
        .env("EWE_SANDBOX_REGISTRY_DIR", &registry_path)
        .output()
        .expect("list the saved host");
    std::fs::remove_dir_all(&root).expect("remove fixture");
    assert!(output.status.success(), "{output:?}");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(
        stdout.trim(),
        format!("offline-host {endpoint} HTTPS bearer registered (ping failed)")
    );
    assert!(!stdout.contains("private-test-reference"), "{stdout}");
    assert!(!stderr.contains("private-test-reference"), "{stderr}");
}

#[cfg(all(target_os = "linux", feature = "slave"))]
#[test]
fn standalone_slave_log_level_controls_only_standard_error() {
    let default = invoke(UNIFIED, &["slave", "--listen", "bad-address"]);
    let trace = invoke(
        UNIFIED,
        &["slave", "--listen", "bad-address", "--log-level", "TRACE"],
    );
    assert!(default.stdout.is_empty() && trace.stdout.is_empty());
    let default = String::from_utf8_lossy(&default.stderr);
    let trace = String::from_utf8_lossy(&trace.stderr);
    assert!(default.contains("DEBUG"), "{default}");
    assert!(!default.contains("resolve listener"), "{default}");
    assert!(trace.contains("TRACE"), "{trace}");
    assert!(trace.contains("resolve listener"), "{trace}");
}

#[cfg(feature = "deploy-cloudflare-cli")]
#[test]
fn deploy_selects_client_files_without_shadowing_legacy_subcommands() {
    use clap::Parser as _;
    use foundation_sandbox::cli::sandbox::SandboxCli;

    for args in [
        vec![
            "ewe_sandbox",
            "deploy",
            "--host",
            "tower",
            "--name",
            "web",
            ".",
        ],
        vec![
            "ewe_sandbox",
            "deploy",
            "--name",
            "web",
            "./builds/web.tar.gz",
        ],
        vec![
            "ewe_sandbox",
            "deploy",
            "--host",
            "tower",
            "--name",
            "web",
            "--rootfs",
            "./builds/guest.ext4",
            "--kernel",
            "./builds/vmlinux",
        ],
        vec![
            "ewe_sandbox",
            "deploy",
            "fetch",
            "--host",
            "tower",
            "--name",
            "web",
            "/probe",
        ],
        vec!["ewe_sandbox", "deploy", "fetch", "--name", "web"],
        vec!["ewe_sandbox", "deploy", "project", "--help"],
        vec!["ewe_sandbox", "deploy", "cloudflare", "--help"],
    ] {
        match SandboxCli::try_parse_from(&args) {
            Ok(_) => assert!(!args.contains(&"--help"), "{args:?}"),
            Err(error) if args.contains(&"--help") => {
                assert_eq!(error.kind(), clap::error::ErrorKind::DisplayHelp, "{error}");
            }
            Err(error) => panic!("{args:?}: {error}"),
        }
    }

    for args in [
        vec!["ewe_sandbox", "deploy", "fetch", "--host", "tower"],
        vec![
            "ewe_sandbox",
            "deploy",
            "--name",
            "web",
            "--rootfs",
            "guest.ext4",
        ],
        vec![
            "ewe_sandbox",
            "deploy",
            "--name",
            "web",
            "--kernel",
            "vmlinux",
        ],
        vec![
            "ewe_sandbox",
            "deploy",
            "--name",
            "web",
            ".",
            "--rootfs",
            "guest.ext4",
            "--kernel",
            "vmlinux",
        ],
    ] {
        assert!(SandboxCli::try_parse_from(&args).is_err(), "{args:?}");
    }
}

#[cfg(all(
    feature = "libkrun-runner",
    any(target_os = "linux", target_os = "macos")
))]
#[test]
fn krun_rejects_a_malformed_configuration() {
    let path = std::env::temp_dir().join(format!("ewe-krun-bad-{}.json", std::process::id()));
    std::fs::write(&path, b"{invalid").expect("create the invalid configuration");
    let output = Command::new(UNIFIED)
        .arg("krun")
        .arg(&path)
        .output()
        .expect("run the standalone guest runner");
    std::fs::remove_file(path).expect("remove the configuration fixture");
    assert_eq!(output.status.code(), Some(64), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stderr).contains("bad JSON"));
}

#[cfg(feature = "deploy-cloudflare-cli")]
#[test]
fn deploy_preset_accepts_the_default_project_and_refuses_a_disk_override() {
    use clap::Parser as _;
    use foundation_sandbox::cli::sandbox::SandboxCli;

    let command = [
        "ewe_sandbox",
        "deploy",
        "--host",
        "native",
        "--name",
        "assistant",
        "--preset",
        "agent_rpc",
    ];
    SandboxCli::try_parse_from(command).expect("load the preset from the current directory");
    SandboxCli::try_parse_from(command.into_iter().chain(["./agent"]))
        .expect("select an explicit project directory");
    let error = SandboxCli::try_parse_from(command.into_iter().chain([
        "--rootfs",
        "disk.ext4",
        "--kernel",
        "vmlinux",
    ]))
    .expect_err("do not override the preset's verified root and kernel");
    assert_eq!(error.kind(), clap::error::ErrorKind::ArgumentConflict);
}

#[cfg(feature = "deploy-cloudflare-cli")]
#[test]
fn deploy_parses_worker_secrets_and_cloudflare_access_flags() {
    use clap::Parser as _;
    use foundation_sandbox::cli::sandbox::SandboxCli;

    for args in [
        vec![
            "ewe_sandbox",
            "deploy",
            "--host",
            "cf-personal",
            "--name",
            "ai-worker",
            "--secret",
            "OPENAI_API_KEY",
            "--secret",
            "GEMINI_API_KEY",
            "--with-cf-access",
            "--allow-email",
            "owner@example.com",
            "--allow-email",
            "guest@example.com",
            ".",
        ],
        vec![
            "ewe_sandbox",
            "deploy",
            "--host",
            "cf-personal",
            "--name",
            "ai-worker",
            "--with-cf-access",
            ".",
        ],
    ] {
        SandboxCli::try_parse_from(&args).unwrap_or_else(|err| panic!("{args:?}: {err}"));
    }

    for args in [
        // --allow-email requires --with-cf-access
        vec![
            "ewe_sandbox",
            "deploy",
            "--name",
            "ai-worker",
            "--allow-email",
            "owner@example.com",
            ".",
        ],
        // --secret conflicts with --rootfs
        vec![
            "ewe_sandbox",
            "deploy",
            "--name",
            "guest",
            "--secret",
            "OPENAI_API_KEY",
            "--rootfs",
            "disk.ext4",
            "--kernel",
            "vmlinux",
        ],
        // --with-cf-access conflicts with --preset
        vec![
            "ewe_sandbox",
            "deploy",
            "--name",
            "assistant",
            "--preset",
            "agent_rpc",
            "--with-cf-access",
        ],
    ] {
        assert!(SandboxCli::try_parse_from(&args).is_err(), "{args:?}");
    }
}

#[cfg(all(windows, feature = "operator-cli"))]
struct WindowsLocalOperator {
    directory: std::path::PathBuf,
    child: Option<std::process::Child>,
}

#[cfg(all(windows, feature = "operator-cli"))]
impl WindowsLocalOperator {
    fn new() -> Self {
        let directory = std::env::temp_dir().join(format!("ewe-pipe-cli-{}", std::process::id()));
        std::fs::create_dir(&directory).expect("create isolated operator fixture");
        std::fs::create_dir(directory.join("bin")).expect("create standalone operator directory");
        std::fs::copy(
            env!("CARGO_BIN_EXE_ewe_sandbox"),
            directory.join("bin/ewe_sandbox.exe"),
        )
        .expect("stage the standalone Windows operator");
        Self {
            directory,
            child: None,
        }
    }

    fn command(&self) -> Command {
        let mut command = Command::new(self.directory.join("bin/ewe_sandbox.exe"));
        command
            .current_dir(&self.directory)
            .env("EWE_SANDBOX_CONFIG_DIR", self.directory.join("settings"))
            .env_remove("EWE_SANDBOX_STATE_DIR")
            .env_remove("EWE_SANDBOX_REGISTRY_DIR")
            .env_remove("EWE_SANDBOX_CONNECT");
        command
    }

    fn start(&mut self, args: &[&str]) {
        self.child = Some(
            self.command()
                .arg("serve")
                .args(args)
                .stdout(std::process::Stdio::null())
                .spawn()
                .expect("start isolated Windows operator"),
        );
    }

    fn rejects_serve(&self, args: &[&str]) {
        let mut child = self
            .command()
            .arg("serve")
            .args(args)
            .stdout(std::process::Stdio::null())
            .spawn()
            .expect("start the rejected Windows operator");
        for _ in 0..250 {
            if let Some(status) = child.try_wait().expect("poll the rejected operator") {
                assert!(!status.success(), "serve {args:?} unexpectedly succeeded");
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        child.kill().expect("stop the unexpected listener");
        child.wait().expect("reap the unexpected listener");
        panic!("serve {args:?} unexpectedly stayed active");
    }

    fn record(&self) -> std::path::PathBuf {
        self.directory.join("settings/.server.json")
    }

    fn wait_for_endpoints(&mut self, types: &[&str]) -> serde_json::Value {
        for _ in 0..250 {
            if let Ok(bytes) = std::fs::read(self.record()) {
                let record: serde_json::Value =
                    serde_json::from_slice(&bytes).expect("discovery JSON");
                assert_eq!(record["version"], 1);
                let endpoints = record["endpoints"].as_array().expect("endpoints");
                if endpoints
                    .iter()
                    .map(|entry| entry["type"].as_str().unwrap())
                    .eq(types.iter().copied())
                {
                    return record;
                }
            }
            assert!(
                self.child.as_mut().unwrap().try_wait().unwrap().is_none(),
                "Windows operator exited"
            );
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        panic!("Windows endpoints did not publish: {types:?}");
    }

    fn list(&self, options: &[&str]) -> Output {
        self.command()
            .arg("list")
            .args(options)
            .output()
            .expect("run independent List")
    }

    fn terminate(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            child.wait().expect("reap the Windows process");
        }
    }
}

#[cfg(all(windows, feature = "operator-cli"))]
impl Drop for WindowsLocalOperator {
    fn drop(&mut self) {
        self.terminate();
        if let Err(error) = std::fs::remove_dir_all(&self.directory) {
            eprintln!("cannot remove the Windows operator fixture: {error}");
        }
    }
}

#[cfg(all(windows, feature = "operator-cli"))]
#[test]
fn windows_operator_discovers_its_private_pipe_and_preserves_network_auth() {
    let mut fixture = WindowsLocalOperator::new();
    fixture.start(&[]);
    let mut record = fixture.wait_for_endpoints(&["named-pipe"]);
    assert_eq!(record["endpoints"][0]["credential"], "same-windows-account");
    let output = fixture.list(&[]);
    assert!(output.status.success(), "{output:?}");
    let hosts = fixture
        .command()
        .arg("hosts")
        .output()
        .expect("list host endpoints");
    assert!(hosts.status.success(), "{hosts:?}");
    assert!(String::from_utf8_lossy(&hosts.stdout).contains("HTTP same-account running"));
    fixture.rejects_serve(&["--socket", "explicit.sock"]);
    fixture.rejects_serve(&[]);
    assert!(fixture
        .list(&["--local-transport", "socket"])
        .status
        .success());

    let original = std::fs::read(fixture.record()).unwrap();
    record["endpoints"][0]["name"] = serde_json::Value::String("unexpected-pipe".to_owned());
    std::fs::write(fixture.record(), serde_json::to_vec(&record).unwrap()).unwrap();
    let denied = fixture.list(&[]);
    assert!(!denied.status.success(), "{denied:?}");
    assert!(String::from_utf8_lossy(&denied.stderr).contains("does not match this account"));
    std::fs::write(fixture.record(), original).unwrap();

    fixture.terminate();
    assert!(
        fixture.record().is_file(),
        "a hard stop leaves the stale record for this check"
    );
    let stale = fixture.list(&[]);
    assert!(!stale.status.success(), "{stale:?}");
    assert!(String::from_utf8_lossy(&stale.stderr).contains("local listener has stopped"));

    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
        .to_string();
    fixture.start(&["--address", "127.0.0.1", "--port", &port]);
    fixture.wait_for_endpoints(&["named-pipe", "https"]);
    let local = fixture.list(&[]);
    let https = fixture.list(&["--local-transport", "https"]);
    assert!(local.status.success(), "{local:?}");
    assert!(https.status.success(), "{https:?}");
    assert_eq!(local.stdout, https.stdout);
    fixture.terminate();

    fixture.start(&["--address", "127.0.0.1", "--port", &port, "--no-socket"]);
    fixture.wait_for_endpoints(&["https"]);
    let network_only = fixture.list(&[]);
    assert!(network_only.status.success(), "{network_only:?}");
    assert!(!fixture
        .list(&["--local-transport", "socket"])
        .status
        .success());
}

#[cfg(all(feature = "native-lan", feature = "deploy-cloudflare-cli"))]
#[test]
fn personal_cloudflare_registration_aliases_require_access_and_validate_the_same_endpoint() {
    for command in [
        vec!["cloudflare", "add"],
        vec!["hosts", "add", "cloudflare"],
    ] {
        let mut args = command.clone();
        args.extend(["personal", "--endpoint", "http://invalid.example/"]);
        let missing_token = invoke(UNIFIED, &args);
        assert!(!missing_token.status.success());
        assert!(String::from_utf8_lossy(&missing_token.stderr).contains("--token-file"));
        args.extend(["--token-file", "unread-legacy-token"]);
        let invalid = invoke(UNIFIED, &args);
        assert!(!invalid.status.success());
        assert!(String::from_utf8_lossy(&invalid.stderr).contains("needs an HTTPS address"));
        let mut access = command;
        access.extend([
            "personal",
            "--endpoint",
            "http://invalid.example/",
            "--with-cf-access",
        ]);
        let invalid = invoke(UNIFIED, &access);
        assert!(!invalid.status.success());
        assert!(String::from_utf8_lossy(&invalid.stderr).contains("needs an HTTPS address"));
    }
}

#[cfg(all(feature = "native-lan", feature = "deploy-cloudflare-cli"))]
#[test]
fn cloudflare_refresh_refuses_legacy_and_missing_refresh_credentials() {
    use foundation_context::Ctx;
    use foundation_nativeapis::native::vfs::NativeFs;
    use foundation_sandbox::host_client::{
        FileHostCredentials, FileHostRegistry, HostCredentials, HostEndpoint, HostIdentity,
        HostRegistration, HostRegistry, RegisteredHost,
    };
    use foundation_sandbox::shared::{
        limits::SandboxLimits,
        personal_host::{PersonalHostKey, PersonalHostSession},
        Secret,
    };
    let ctx = Ctx::host();
    let fixture = std::env::temp_dir().join(format!(
        "sandbox-refresh-{}",
        foundation_sandbox::shared::ids::SandboxId::generate(&ctx)
    ));
    std::fs::create_dir(&fixture).unwrap();
    let fs = NativeFs::new(&fixture).unwrap();
    let registry = FileHostRegistry::new(&ctx, fs.clone());
    let credentials = FileHostCredentials::new(fs, &SandboxLimits::default());
    let url = String::from("https://worker.example.test/");
    for (name, endpoint, reason) in [
        (
            "old",
            HostEndpoint::Cloudflare { url: url.clone() },
            "legacy bearer",
        ),
        (
            "personal",
            HostEndpoint::CloudflarePersonal {
                url: url.clone(),
                session: PersonalHostSession {
                    host: PersonalHostKey::new(
                        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
                        "owner@example.test",
                        "personal",
                    )
                    .unwrap(),
                    signed_in_email: "owner@example.test".into(),
                    application: "application".into(),
                    audience: "audience".into(),
                },
            },
            "sign-in cannot be renewed",
        ),
    ] {
        let secret = Secret::new("private-test-value-to-preserve");
        let reference = crate::pool::block_on(credentials.store(&ctx, &secret)).unwrap();
        let host = RegisteredHost {
            registration: HostRegistration {
                name: name.parse().unwrap(),
                endpoint,
                credential: reference.clone(),
            },
            identity: HostIdentity::new([7; 32]),
        };
        crate::pool::block_on(registry.insert_host(host.clone())).unwrap();
        let output = Command::new(UNIFIED)
            .args(["cloudflare", "refresh", "--host", name])
            .env("EWE_SANDBOX_CONFIG_DIR", &fixture)
            .env("EWE_SANDBOX_REGISTRY_DIR", &fixture)
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert!(
            String::from_utf8_lossy(&output.stderr).contains(reason),
            "{output:?}"
        );
        assert!(!String::from_utf8_lossy(&output.stderr).contains(secret.expose()));
        assert_eq!(
            crate::pool::block_on(credentials.read(&reference))
                .unwrap()
                .expose(),
            secret.expose()
        );
        assert_eq!(
            crate::pool::block_on(registry.host(&host.registration.name)).unwrap(),
            host
        );
    }
    std::fs::remove_dir_all(fixture).unwrap();
}

// See ../../docs/guides/release/how-to-install-staged-release-artifacts.md#check-local-readiness-with-the-preview-operator
#[test]
fn doctor_keeps_optional_drivers_separate_from_default_readiness() {
    use foundation_sandbox::native::doctor::ready;
    use foundation_sandbox::shared::{
        driver::{Capabilities, HostReport},
        ids::DriverId,
    };
    let report = |driver, usable| HostReport {
        driver,
        usable,
        checks: vec![],
        capabilities: Capabilities::default(),
    };
    let reports = [
        report(DriverId::Docker, true),
        report(DriverId::Firecracker, false),
    ];
    assert!(!ready(&reports, Some(DriverId::Firecracker)));
    assert!(!ready(&reports, Some(DriverId::Libkrun)));
    assert!(ready(&reports, Some(DriverId::Docker)));
    assert!(ready(&reports, None));
    assert!(!ready(&reports[1..], None));
}

#[cfg(all(windows, feature = "installer"))]
#[test]
fn windows_install_points_to_remote_setup() {
    let output = invoke(env!("CARGO_BIN_EXE_ewe_sandbox"), &["install"]);
    assert_eq!(output.status.code(), Some(1));
    let message = String::from_utf8_lossy(&output.stderr);
    assert!(message.contains("ewe_sandbox install"), "{message}");
    assert!(message.contains("https://ewe-studios.github.io/ewe-sandbox/#host-setup"));
    assert!(!message.contains("agent_sandbox install"));
}

#[cfg(all(unix, feature = "images", feature = "installer", feature = "libkrun"))]
#[test]
fn doctor_explains_missing_local_assets_and_formatter() {
    let root = tempfile::tempdir().expect("create empty host");
    let output = Command::new(UNIFIED)
        .args(["doctor", "--driver=libkrun"])
        .env("EWE_SANDBOX_CACHE_DIR", root.path().join("cache"))
        .env("EWE_SANDBOX_STATE_DIR", root.path().join("state"))
        .env("EWE_SANDBOX_REGISTRY_DIR", root.path().join("registry"))
        .env("EWE_MKFS_EXT4", root.path().join("missing"))
        .output()
        .expect("run doctor");
    let report = String::from_utf8_lossy(&output.stdout);
    assert!(report.contains("release_catalog: failed"), "{report}");
    assert!(report.contains("ewe_sandbox install"), "{report}");
    assert!(report.contains("mkfs.ext4: failed"), "{report}");
}
