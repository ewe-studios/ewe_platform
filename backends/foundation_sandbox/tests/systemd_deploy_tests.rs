//! Integration tests for native Linux `systemd` service workload deployment.

#![cfg(all(not(target_family = "wasm"), feature = "systemd-deploy"))]

use std::collections::BTreeMap;
use std::fs;
use std::io::Write as _;
use std::path::PathBuf;
use std::process::Command as ProcessCommand;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use flate2::write::GzEncoder;
use flate2::Compression;
use foundation_context::Ctx;
use foundation_installer::{
    CommandError, CommandOutput, CommandRunner, Deployed, InstallerConfig,
};
use foundation_nativeapis::native::vfs::NativeFs;
use foundation_sandbox::native::workload::{prepare_upload, DeployFiles, DeployInput};
use foundation_sandbox::native::workload_receive::systemd::{
    unpack_and_apply, unpack_archive, SystemdDeployRuntime,
};
use foundation_sandbox::shared::guest_deploy::{
    SystemdRestartPolicy, SystemdServiceSpec, WorkloadKind, WorkloadRequirements,
};
use foundation_sandbox::shared::ids::SlaveName;
use foundation_sandbox::shared::limits::{ArtifactLimits, SandboxLimits};
use foundation_sandbox::shared::spec::FirecrackerLaunch;

#[derive(Debug, Clone, PartialEq, Eq)]
struct RecordedCommand {
    program: String,
    args: Vec<String>,
}

struct FakeCommandRunner {
    calls: Mutex<Vec<RecordedCommand>>,
}

impl FakeCommandRunner {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            calls: Mutex::new(Vec::new()),
        })
    }

    fn calls(&self) -> Vec<RecordedCommand> {
        self.calls.lock().expect("command log lock").clone()
    }
}

#[async_trait]
impl CommandRunner for FakeCommandRunner {
    async fn run(&self, program: &str, args: &[String]) -> Result<CommandOutput, CommandError> {
        self.calls.lock().expect("command log lock").push(RecordedCommand {
            program: program.to_string(),
            args: args.to_vec(),
        });
        // Simulate a missing service user so `useradd --create-home` executes.
        if program == "id" && args.first().map(String::as_str) == Some("-u") {
            return Ok(CommandOutput {
                status: 1,
                stdout: String::new(),
                stderr: "no such user".to_string(),
            });
        }
        if program == "systemctl" && args.first().map(String::as_str) == Some("is-active") {
            return Ok(CommandOutput {
                status: 0,
                stdout: "active\n".to_string(),
                stderr: String::new(),
            });
        }
        Ok(CommandOutput {
            status: 0,
            stdout: String::new(),
            stderr: String::new(),
        })
    }
}

fn test_installer_config(root: &std::path::Path) -> InstallerConfig {
    InstallerConfig {
        install_root: root.join("install"),
        systemd_unit_dir: root.join("systemd"),
        start_timeout: Duration::from_secs(5),
        start_poll_interval: Duration::from_millis(1),
        ..InstallerConfig::default()
    }
}

fn write_raw_tar_gz(path: &std::path::Path, entry_name: &str, payload: &[u8]) {
    let mut header = [0u8; 512];
    let name_bytes = entry_name.as_bytes();
    header[..name_bytes.len()].copy_from_slice(name_bytes);
    header[100..108].copy_from_slice(b"0000644\0");
    header[108..116].copy_from_slice(b"0000000\0");
    header[116..124].copy_from_slice(b"0000000\0");
    let size_octal = format!("{:011o}\0", payload.len());
    header[124..136].copy_from_slice(size_octal.as_bytes());
    header[136..148].copy_from_slice(b"00000000000\0");
    header[148..156].copy_from_slice(b"        ");
    header[156] = b'0';
    header[257..263].copy_from_slice(b"ustar\0");
    header[263..265].copy_from_slice(b"00");
    let checksum: u32 = header.iter().map(|byte| u32::from(*byte)).sum();
    let checksum_octal = format!("{checksum:06o}\0 ");
    header[148..156].copy_from_slice(checksum_octal.as_bytes());

    let file = fs::File::create(path).expect("create crafted tar.gz");
    let mut encoder = GzEncoder::new(file, Compression::default());
    encoder.write_all(&header).expect("write tar header");
    encoder.write_all(payload).expect("write tar payload");
    let remainder = payload.len() % 512;
    if remainder != 0 {
        let padding = vec![0u8; 512 - remainder];
        encoder.write_all(&padding).expect("write tar padding");
    }
    encoder.write_all(&[0u8; 1024]).expect("write tar trailer");
    encoder.finish().expect("finish gzip stream");
}

#[test]
fn systemd_workload_unpack_and_activation_renders_unit_with_fake_runner() {
    let _pool = foundation_core::valtron::initialize_pool(42, None);
    let temp = tempfile::tempdir().expect("tempdir");
    let source_dir = temp.path().join("source");
    let staging_dir = temp.path().join("staging");
    fs::create_dir_all(source_dir.join("bin")).expect("create source bin");
    fs::create_dir_all(&staging_dir).expect("create staging dir");
    fs::write(
        source_dir.join("bin/run-runner.sh"),
        "#!/bin/sh\nexec echo runner\n",
    )
    .expect("write runner script");

    let mut env = BTreeMap::new();
    env.insert("RUNNER_ALLOW_RUNASROOT".to_string(), "0".to_string());
    let spec = SystemdServiceSpec {
        name: "ewe-kvm-1".to_string(),
        version: "2.323.0".to_string(),
        exec_path: "bin/run-runner.sh".to_string(),
        args: vec!["--ephemeral".to_string()],
        env,
        user: Some("runner".to_string()),
        restart: Some(SystemdRestartPolicy::Always),
        working_dir: Some("/opt/actions-runner-kvm".to_string()),
        supplementary_groups: vec!["docker".to_string(), "kvm".to_string()],
        kill_mode: Some("process".to_string()),
        create_home: true,
        environment_file: Some("/etc/ewe/ewe-kvm-1.env".to_string()),
    };

    let ctx = Ctx::host();
    let limits = SandboxLimits::default();
    let requirements = WorkloadRequirements {
        name: "ewe-kvm-1".parse::<SlaveName>().expect("valid name"),
        kind: WorkloadKind::Systemd(spec.clone()),
        firecracker_launch: FirecrackerLaunch::HostDefault,
        expected_id: None,
        runtime: None,
        preset: None,
    };

    // Package the directory twice and verify deterministic SHA-256 output.
    let first = futures::executor::block_on(prepare_upload(
        &ctx,
        DeployFiles {
            source: Arc::new(NativeFs::new(&source_dir).expect("source fs")),
            staging: Arc::new(NativeFs::new(&staging_dir).expect("staging fs")),
        },
        DeployInput::Systemd {
            source: PathBuf::new(),
            spec: spec.clone(),
        },
        requirements.clone(),
        limits.clone(),
    ))
    .expect("first prepare_upload succeeds");
    let first_sha = first.metadata().sha256.clone();

    let second = futures::executor::block_on(prepare_upload(
        &ctx,
        DeployFiles {
            source: Arc::new(NativeFs::new(&source_dir).expect("source fs")),
            staging: Arc::new(NativeFs::new(&staging_dir).expect("staging fs")),
        },
        DeployInput::Systemd {
            source: PathBuf::new(),
            spec: spec.clone(),
        },
        requirements,
        limits,
    ))
    .expect("second prepare_upload succeeds");
    assert_eq!(first_sha, second.metadata().sha256);

    // Find the staged archive file in staging_dir and activate it on the host side.
    let staged_archive = fs::read_dir(&staging_dir)
        .expect("read staging dir")
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .find(|path| path.extension().and_then(|ext| ext.to_str()) == Some("gz"))
        .expect("staged .tar.gz archive exists");

    let runner = FakeCommandRunner::new();
    let config = test_installer_config(temp.path());
    let runtime = SystemdDeployRuntime::new(config.clone(), runner.clone());

    let deployed = futures::executor::block_on(unpack_and_apply(
        &ctx,
        &staged_archive,
        &spec,
        &ArtifactLimits::default(),
        &runtime,
    ))
    .expect("unpack_and_apply succeeds");

    match deployed {
        Deployed::Systemd { unit, version, .. } => {
            assert_eq!(unit, "ewe-ewe-kvm-1.service");
            assert_eq!(version, "2.323.0");
        }
        other => panic!("expected Deployed::Systemd, got {other:?}"),
    }

    assert_runner_unit_and_commands(&config, &runner);

    futures::executor::block_on(first.close()).expect("close first");
    futures::executor::block_on(second.close()).expect("close second");
}

fn assert_runner_unit_and_commands(config: &InstallerConfig, runner: &FakeCommandRunner) {
    let current_link = config.install_root.join("ewe-kvm-1/current");
    assert_eq!(
        fs::read_link(&current_link).expect("current symlink exists"),
        config.install_root.join("ewe-kvm-1/2.323.0")
    );
    assert!(current_link.join("bin/run-runner.sh").is_file());

    let unit_path = config.systemd_unit_dir.join("ewe-ewe-kvm-1.service");
    let unit_text = fs::read_to_string(&unit_path).expect("rendered unit file exists");
    for expected in [
        "WorkingDirectory=/opt/actions-runner-kvm",
        "SupplementaryGroups=docker kvm",
        "KillMode=process",
        "EnvironmentFile=-/etc/ewe/ewe-kvm-1.env",
        "User=runner",
        "Restart=always",
    ] {
        assert!(
            unit_text.contains(expected),
            "missing {expected} in unit:\n{unit_text}"
        );
    }

    let calls = runner.calls();
    assert!(
        calls.iter().any(|call| {
            call.program == "useradd"
                && call.args.iter().any(|arg| arg == "--create-home")
                && call.args.iter().any(|arg| arg == "runner")
        }),
        "expected useradd --create-home runner in {calls:?}"
    );
    assert!(
        calls
            .iter()
            .any(|call| call.program == "systemctl" && call.args == ["daemon-reload"]),
        "expected systemctl daemon-reload in {calls:?}"
    );
    assert!(
        calls.iter().any(|call| {
            call.program == "systemctl" && call.args == ["enable", "--now", "ewe-ewe-kvm-1.service"]
        }),
        "expected systemctl enable --now in {calls:?}"
    );
    assert!(
        calls.iter().any(|call| {
            call.program == "systemctl" && call.args == ["is-active", "ewe-ewe-kvm-1.service"]
        }),
        "expected systemctl is-active in {calls:?}"
    );
}

#[test]
fn systemd_archive_unpack_rejects_path_traversal_and_absolute_paths() {
    let temp = tempfile::tempdir().expect("tempdir");
    let limits = ArtifactLimits::default();

    let traversal_archive = temp.path().join("traversal.tar.gz");
    write_raw_tar_gz(&traversal_archive, "../escape.txt", b"bad");
    let dest_one = temp.path().join("dest-one");
    let err = unpack_archive(&traversal_archive, &dest_one, &limits)
        .expect_err("path traversal must fail");
    assert!(
        err.to_string().contains("unsafe path"),
        "unexpected error for traversal: {err}"
    );
    assert!(!temp.path().join("escape.txt").exists());

    let absolute_archive = temp.path().join("absolute.tar.gz");
    write_raw_tar_gz(&absolute_archive, "/etc/evil.conf", b"bad");
    let dest_two = temp.path().join("dest-two");
    let err = unpack_archive(&absolute_archive, &dest_two, &limits)
        .expect_err("absolute path must fail");
    assert!(
        err.to_string().contains("unsafe path"),
        "unexpected error for absolute path: {err}"
    );
}

#[test]
fn ewe_sandbox_deploy_systemd_help_lists_required_flags() {
    let binary = env!("CARGO_BIN_EXE_ewe_sandbox");
    let output = ProcessCommand::new(binary)
        .args(["deploy", "systemd", "--help"])
        .output()
        .expect("ewe_sandbox deploy systemd --help runs");
    assert!(output.status.success(), "{output:?}");
    let stdout = String::from_utf8(output.stdout).expect("help output is UTF-8");
    for flag in [
        "--host",
        "--name",
        "--source",
        "--exec",
        "--version",
        "--arg",
        "--user",
        "--group",
        "--working-dir",
        "--kill-mode",
        "--create-home",
        "--env-file",
        "--restart",
    ] {
        assert!(
            stdout.contains(flag),
            "expected {flag} in deploy systemd --help:\n{stdout}"
        );
    }
}
