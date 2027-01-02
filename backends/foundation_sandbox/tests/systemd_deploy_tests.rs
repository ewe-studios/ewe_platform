//! Integration tests for native Linux `systemd` service workload deployment.

#![cfg(all(not(target_family = "wasm"), feature = "systemd-deploy"))]

#[cfg(unix)]
use std::collections::BTreeMap;
use std::fs;
use std::io::Write as _;
#[cfg(unix)]
use std::path::PathBuf;
#[cfg(unix)]
use std::sync::{Arc, Mutex};
#[cfg(unix)]
use std::time::Duration;

#[cfg(unix)]
use async_trait::async_trait;
use flate2::write::GzEncoder;
use flate2::Compression;
#[cfg(unix)]
use foundation_context::Ctx;
#[cfg(unix)]
use foundation_installer::{
    CommandError, CommandOutput, CommandRunner, Deployed, InstallerConfig,
};
#[cfg(unix)]
use foundation_nativeapis::native::vfs::NativeFs;
#[cfg(unix)]
use foundation_sandbox::native::workload::{prepare_upload, DeployFiles, DeployInput};
use foundation_sandbox::native::workload_receive::systemd::unpack_archive;
#[cfg(unix)]
use foundation_sandbox::native::workload_receive::systemd::{
    unpack_and_apply, SystemdDeployRuntime,
};
#[cfg(unix)]
use foundation_sandbox::shared::guest_deploy::{
    SystemdRestartPolicy, SystemdServiceSpec, WorkloadKind, WorkloadRequirements,
};
#[cfg(unix)]
use foundation_sandbox::shared::ids::SlaveName;
use foundation_sandbox::shared::limits::ArtifactLimits;
#[cfg(unix)]
use foundation_sandbox::shared::limits::SandboxLimits;
#[cfg(unix)]
use foundation_sandbox::shared::spec::FirecrackerLaunch;

#[cfg(unix)]
#[derive(Debug, Clone, PartialEq, Eq)]
struct RecordedCommand {
    program: String,
    args: Vec<String>,
}

#[cfg(unix)]
struct FakeCommandRunner {
    calls: Mutex<Vec<RecordedCommand>>,
}

#[cfg(unix)]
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

#[cfg(unix)]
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

#[cfg(unix)]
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

#[cfg(unix)]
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

#[cfg(unix)]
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
        "WorkingDirectory=\"/opt/actions-runner-kvm\"",
        "SupplementaryGroups=docker kvm",
        "KillMode=process",
        "EnvironmentFile=-\"/etc/ewe/ewe-kvm-1.env\"",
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
fn systemd_archive_unpack_handles_pax_long_paths_over_100_bytes() {
    let temp = tempfile::tempdir().expect("tempdir");
    let archive_path = temp.path().join("long-path.tar.gz");
    let long_rel_path = "very/deep/nested/directory/structure/for/testing/posix/pax/extension/headers/longer/than/one/hundred/bytes/payload.txt";
    assert!(long_rel_path.len() > 100);

    {
        let file = fs::File::create(&archive_path).expect("create tar.gz");
        let encoder = GzEncoder::new(file, Compression::default());
        let mut builder = tar::Builder::new(encoder);
        let data = b"long-path-content";
        let mut header = tar::Header::new_gnu();
        header.set_size(data.len() as u64);
        header.set_mode(0o644);
        header.set_entry_type(tar::EntryType::Regular);
        builder
            .append_data(&mut header, long_rel_path, &data[..])
            .expect("append long path entry");
        let encoder = builder.into_inner().expect("finish tar builder");
        encoder.finish().expect("finish gzip stream");
    }

    let dest = temp.path().join("unpacked");
    unpack_archive(&archive_path, &dest, &ArtifactLimits::default())
        .expect("long-path tarball unpacks cleanly");
    let unpacked_file = dest.join(long_rel_path);
    assert_eq!(
        fs::read(&unpacked_file).expect("read unpacked long-path file"),
        b"long-path-content"
    );

    // Symlinks must still be rejected.
    let symlink_archive = temp.path().join("symlink.tar.gz");
    {
        let file = fs::File::create(&symlink_archive).expect("create symlink tar.gz");
        let encoder = GzEncoder::new(file, Compression::default());
        let mut builder = tar::Builder::new(encoder);
        let mut header = tar::Header::new_gnu();
        header.set_entry_type(tar::EntryType::Symlink);
        header.set_size(0);
        header.set_mode(0o777);
        builder
            .append_link(&mut header, "bin/link", "/etc/passwd")
            .expect("append symlink");
        let encoder = builder.into_inner().expect("finish symlink builder");
        encoder.finish().expect("finish symlink gzip");
    }
    let symlink_dest = temp.path().join("symlink-dest");
    let err = unpack_archive(&symlink_archive, &symlink_dest, &ArtifactLimits::default())
        .expect_err("symlink entry must be rejected");
    assert!(
        err.to_string().contains("unsupported entry type"),
        "unexpected error for symlink: {err}"
    );
}

#[cfg(unix)]
struct FailingRestartRunner {
    fail_restart: std::sync::atomic::AtomicBool,
}

#[cfg(unix)]
#[async_trait]
impl CommandRunner for FailingRestartRunner {
    async fn run(&self, program: &str, args: &[String]) -> Result<CommandOutput, CommandError> {
        if program == "systemctl" && args.first().map(String::as_str) == Some("is-active") {
            return Ok(CommandOutput {
                status: 0,
                stdout: "active\n".to_string(),
                stderr: String::new(),
            });
        }
        if program == "systemctl"
            && args.first().map(String::as_str) == Some("restart")
            && self
                .fail_restart
                .load(std::sync::atomic::Ordering::SeqCst)
        {
            return Ok(CommandOutput {
                status: 1,
                stdout: String::new(),
                stderr: "simulated restart failure".to_string(),
            });
        }
        Ok(CommandOutput {
            status: 0,
            stdout: String::new(),
            stderr: String::new(),
        })
    }
}

#[cfg(unix)]
#[test]
fn systemd_same_version_redeploy_rollback_preserves_previous_version_files() {
    let temp = tempfile::tempdir().expect("tempdir");
    let ctx = Ctx::host();
    let config = test_installer_config(temp.path());
    let runner = Arc::new(FailingRestartRunner {
        fail_restart: std::sync::atomic::AtomicBool::new(false),
    });
    let runtime = SystemdDeployRuntime::new(config.clone(), runner.clone());

    let spec = SystemdServiceSpec {
        name: "svc-rollback".to_string(),
        version: "1.0.0".to_string(),
        exec_path: "bin/app".to_string(),
        args: Vec::new(),
        env: BTreeMap::new(),
        user: Some("root".to_string()),
        restart: Some(SystemdRestartPolicy::OnFailure),
        working_dir: None,
        supplementary_groups: Vec::new(),
        kill_mode: Some("process".to_string()),
        create_home: false,
        environment_file: None,
    };

    let archive_v1 = temp.path().join("v1-good.tar.gz");
    write_raw_tar_gz(&archive_v1, "bin/app", b"#!/bin/sh\necho good-v1\n");
    futures::executor::block_on(unpack_and_apply(
        &ctx,
        &archive_v1,
        &spec,
        &ArtifactLimits::default(),
        &runtime,
    ))
    .expect("initial v1 deploy succeeds");

    let app_path = config.install_root.join("svc-rollback/1.0.0/bin/app");
    let unit_path = config.systemd_unit_dir.join("ewe-svc-rollback.service");
    let initial_unit = fs::read_to_string(&unit_path).expect("initial unit file");
    assert_eq!(
        fs::read(&app_path).expect("read initial binary"),
        b"#!/bin/sh\necho good-v1\n"
    );

    // Redeploy the same version with a broken payload and a failing restart.
    runner
        .fail_restart
        .store(true, std::sync::atomic::Ordering::SeqCst);
    let mut broken_spec = spec.clone();
    broken_spec.kill_mode = Some("mixed".to_string());
    let archive_v1_broken = temp.path().join("v1-broken.tar.gz");
    write_raw_tar_gz(&archive_v1_broken, "bin/app", b"#!/bin/sh\necho broken\n");

    let err = futures::executor::block_on(unpack_and_apply(
        &ctx,
        &archive_v1_broken,
        &broken_spec,
        &ArtifactLimits::default(),
        &runtime,
    ))
    .expect_err("redeploy with failing systemctl restart must fail");
    assert!(
        err.to_string().contains("simulated restart failure"),
        "unexpected error: {err}"
    );

    // Previous version files, symlink, and unit file must all be restored intact.
    assert_eq!(
        fs::read(&app_path).expect("restored binary"),
        b"#!/bin/sh\necho good-v1\n"
    );
    assert_eq!(
        fs::read_link(config.install_root.join("svc-rollback/current"))
            .expect("current symlink"),
        config.install_root.join("svc-rollback/1.0.0")
    );
    assert_eq!(
        fs::read_to_string(&unit_path).expect("restored unit file"),
        initial_unit
    );
    let remaining_backups: Vec<_> = fs::read_dir(config.install_root.join("svc-rollback"))
        .expect("read service root")
        .filter_map(Result::ok)
        .filter(|entry| entry.file_name().to_string_lossy().starts_with(".backup-"))
        .collect();
    assert!(
        remaining_backups.is_empty(),
        "backup directory should be restored and gone: {remaining_backups:?}"
    );
}

#[cfg(feature = "deploy-cloudflare-cli")]
#[test]
fn ewe_sandbox_deploy_systemd_help_lists_required_flags() {
    let stdout =
        foundation_sandbox::cli::entry::render_help_from(["ewe_sandbox", "deploy", "systemd", "--help"])
            .expect("ewe_sandbox deploy systemd --help parses")
            .expect("ewe_sandbox deploy systemd --help renders help text");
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
