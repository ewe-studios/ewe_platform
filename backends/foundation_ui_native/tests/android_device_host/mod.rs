//! Verify the host session against mock and owned Android test devices.

#![cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]

mod mock_helper;
mod relay;

use foundation_context::Ctx;
use foundation_ui_native::android_device_host::{
    DeviceConfig, DeviceError, DeviceSelection, DeviceSession, HostMode, RuntimeDiscovery,
    ShellOutput,
};
use std::{
    fs,
    net::SocketAddr,
    path::PathBuf,
    time::{Duration, Instant},
};

fn host_context() -> Ctx {
    let ctx = Ctx::host();
    foundation_core::env::install(&ctx, foundation_core::env::system).unwrap();
    ctx
}

fn test_configuration() -> (Ctx, DeviceConfig) {
    let ctx = host_context();
    let config = DeviceConfig::new(
        HostMode::helper_with(
            PathBuf::from(std::env::var_os("EWE_DEVICE_JAVA").unwrap()),
            PathBuf::from(std::env::var_os("EWE_DEVICE_JAR").unwrap()),
        ),
        DeviceSelection::Server {
            address: "127.0.0.1:5037".parse::<SocketAddr>().unwrap(),
            serial: std::env::var("EWE_DEVICE_SERIAL").unwrap(),
        },
    );
    (ctx, config)
}

fn mock_server_config(scenario: &mock_helper::MockScenario, serial: &str) -> DeviceConfig {
    DeviceConfig::new(
        HostMode::helper_with(&scenario.binary, &scenario.scenario_file),
        DeviceSelection::Server {
            address: "127.0.0.1:5037".parse().unwrap(),
            serial: serial.to_owned(),
        },
    )
}

fn deterministic_bytes(len: usize) -> Vec<u8> {
    (0..len)
        .map(|offset| ((offset * 67) ^ (offset >> 8)).to_le_bytes()[0])
        .collect()
}

/// Check if an operating system process still exists in the process table.
///
/// On Unix, `ps -p` reports zombies too, so `false` confirms `waitpid` reaped the child.
/// On Windows, `Child::kill` calls `TerminateProcess`, `Child::wait` calls
/// `WaitForSingleObject`, and dropping `Child` closes the handle with no zombie state.
fn helper_process_present(pid: u32) -> bool {
    #[cfg(unix)]
    {
        std::process::Command::new("ps")
            .args(["-p", &pid.to_string()])
            .output()
            .unwrap()
            .status
            .success()
    }
    #[cfg(windows)]
    {
        let output = std::process::Command::new("tasklist")
            .args(["/FI", &format!("PID eq {pid}"), "/FO", "CSV", "/NH"])
            .output()
            .unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout);
        stdout.contains(&format!(",\"{pid}\","))
    }
}

#[test]
#[ignore = "requires the host JAR, a Java runtime and an owned Android emulator"]
fn dropping_last_owner_reaps_the_helper_during_a_blocked_request() {
    futures_lite::future::block_on(async {
        let (ctx, config) = test_configuration();
        let owner = DeviceSession::open(&ctx, config).await.unwrap();
        let retained = owner.clone();
        let pid = owner.helper_pid().expect("helper mode owns one process");
        drop(owner);

        let mut shell = retained.shell("printf ready; sleep 60").await.unwrap();
        let output = shell.next().await.unwrap().unwrap();
        assert_eq!(output, ShellOutput::Stdout(b"ready".to_vec()));

        let pending = shell.next();
        futures_lite::pin!(pending);
        assert!(futures_lite::future::poll_once(&mut pending)
            .await
            .is_none());
        drop(retained);
        assert!(
            !helper_process_present(pid),
            "the final owner reaps before returning"
        );
        assert!(matches!(pending.await, Err(DeviceError::Closed)));
    });
}

#[test]
#[ignore = "requires the host JAR, embedded JVM library and an owned Android emulator"]
fn dropping_last_owner_cleans_up_embedded_session_during_a_blocked_request() {
    futures_lite::future::block_on(async {
        let (ctx, _) = test_configuration();
        let config = DeviceConfig::new(
            HostMode::embedded_with(
                PathBuf::from(std::env::var_os("EWE_DEVICE_JVM").unwrap()),
                PathBuf::from(std::env::var_os("EWE_DEVICE_JAR").unwrap()),
            ),
            DeviceSelection::Server {
                address: "127.0.0.1:5037".parse().unwrap(),
                serial: std::env::var("EWE_DEVICE_SERIAL").unwrap(),
            },
        );
        let owner = DeviceSession::open(&ctx, config.clone()).await.unwrap();
        let retained = owner.clone();
        assert!(owner.helper_pid().is_none());
        drop(owner);

        let mut shell = retained.shell("printf ready; sleep 60").await.unwrap();
        assert_eq!(
            shell.next().await.unwrap(),
            Some(ShellOutput::Stdout(b"ready".to_vec()))
        );
        let pending = shell.next();
        futures_lite::pin!(pending);
        assert!(futures_lite::future::poll_once(&mut pending)
            .await
            .is_none());
        drop(retained);
        assert!(matches!(pending.await, Err(DeviceError::Closed)));

        let next = DeviceSession::open(&ctx, config).await.unwrap();
        let mut reopened = next.shell("printf reopened").await.unwrap();
        assert_eq!(
            reopened.next().await.unwrap(),
            Some(ShellOutput::Stdout(b"reopened".to_vec()))
        );
        assert_eq!(reopened.next().await.unwrap(), Some(ShellOutput::Exit(0)));
        next.close().await.unwrap();
    });
}

#[cfg(feature = "tasks")]
#[test]
#[ignore = "requires a Java runtime, the fixture APK and an owned Android emulator"]
fn both_host_modes_transfer_files_and_activate_the_same_screen_control() {
    use foundation_tasks::{TaskContext, TaskEnv};
    use foundation_ui_native::tasks::{device::android::Screen, device::Options, NativeBuildEnv};
    use std::path::Path;

    futures_lite::future::block_on(async {
        let (ctx, helper) = test_configuration();
        let jar = PathBuf::from(std::env::var_os("EWE_DEVICE_JAR").unwrap());
        let jvm = PathBuf::from(std::env::var_os("EWE_DEVICE_JVM").unwrap());
        let apk = PathBuf::from(std::env::var_os("EWE_DEVICE_APK").unwrap());
        let serial = std::env::var("EWE_DEVICE_SERIAL").unwrap();
        let embedded = DeviceConfig::new(
            HostMode::embedded_with(jvm, jar),
            DeviceSelection::Server {
                address: "127.0.0.1:5037".parse().unwrap(),
                serial,
            },
        );
        let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        ctx.store(TaskEnv::native(&ctx));
        ctx.store(NativeBuildEnv::new(workspace.clone()));
        let tasks = TaskContext::new(ctx.clone());
        let output = workspace.join(".artefacts/android-device-host");
        fs::create_dir_all(&output).unwrap();
        let directory = tempfile::tempdir_in(output).unwrap();
        let source = directory.path().join("source.bin");
        let copy = directory.path().join("copy.bin");
        let screenshot = directory.path().join("screen.png");
        let data = deterministic_bytes(131_072);
        fs::write(&source, &data).unwrap();
        let package = "ewe.android.host.fixture";
        for config in [helper, embedded] {
            let session = DeviceSession::open(&ctx, config).await.unwrap();
            let mut command = session
                .shell("printf out; printf err >&2; exit 7")
                .await
                .unwrap();
            let mut stdout = Vec::new();
            let mut stderr = Vec::new();
            let mut status = None;
            while let Some(message) = command.next().await.unwrap() {
                match message {
                    ShellOutput::Stdout(bytes) => stdout.extend(bytes),
                    ShellOutput::Stderr(bytes) => stderr.extend(bytes),
                    ShellOutput::Exit(code) => status = Some(code),
                }
            }
            assert_eq!(stdout, b"out");
            assert_eq!(stderr, b"err");
            assert_eq!(status, Some(7));

            let remote = "/data/local/tmp/ewe-device-host-spec.bin";
            session.upload(&source, remote).await.unwrap();
            session.download(remote, &copy).await.unwrap();
            assert_eq!(fs::read(&copy).unwrap(), data);
            assert!(session
                .download("/data/local/tmp/ewe-device-host-spec-absent", &copy)
                .await
                .is_err());
            assert_eq!(fs::read(&copy).unwrap(), data);

            session.install(&apk).await.unwrap();
            session
                .launch("ewe.android.host.fixture/.HelloActivity")
                .await
                .unwrap();
            let screen =
                Screen::from_session(&tasks, &session, package, &Options::default()).unwrap();
            screen
                .wait(&["hello", "Refresh greeting"], &[])
                .await
                .unwrap();
            screen.tap("Refresh greeting", &["hello"]).await.unwrap();
            screen
                .wait(&["hello after refresh"], &["hello"])
                .await
                .unwrap();
            let remote_png = "/data/local/tmp/ewe-device-host-spec.png";
            screen
                .shell(&["screencap", "-p", remote_png])
                .await
                .unwrap();
            session.download(remote_png, &screenshot).await.unwrap();
            assert!(fs::read(&screenshot)
                .unwrap()
                .starts_with(b"\x89PNG\r\n\x1a\n"));
            screen
                .shell(&["rm", "-f", remote, remote_png])
                .await
                .unwrap();
            screen.shell(&["pm", "uninstall", package]).await.unwrap();
            session.close().await.unwrap();
        }
    });
}

#[test]
fn default_host_mode_is_helper() {
    assert_eq!(
        HostMode::default(),
        HostMode::Helper {
            java: None,
            jar: None,
        }
    );
    let selection = DeviceSelection::Server {
        address: "127.0.0.1:5037".parse().unwrap(),
        serial: "emulator-5562".into(),
    };
    let default_cfg = DeviceConfig::with_selection(selection);
    assert_eq!(default_cfg.mode(), &HostMode::helper());

    let helper_cfg = default_cfg.clone().jar("/tmp/device-host-standalone.jar");
    assert_eq!(
        helper_cfg.mode(),
        &HostMode::Helper {
            java: None,
            jar: Some(PathBuf::from("/tmp/device-host-standalone.jar")),
        }
    );

    let embedded_cfg = helper_cfg.jvm("/tmp/libjvm");
    assert_eq!(
        embedded_cfg.mode(),
        &HostMode::Embedded {
            jvm: Some(PathBuf::from("/tmp/libjvm")),
            jar: Some(PathBuf::from("/tmp/device-host-standalone.jar")),
        }
    );

    let back_to_helper = embedded_cfg.java("/tmp/java");
    assert_eq!(
        back_to_helper.mode(),
        &HostMode::Helper {
            java: Some(PathBuf::from("/tmp/java")),
            jar: Some(PathBuf::from("/tmp/device-host-standalone.jar")),
        }
    );
}

#[test]
fn runtime_discovery_follows_explicit_java_home_path_and_standard_order() {
    let root = tempfile::tempdir().unwrap();
    let java_name = if cfg!(windows) { "java.exe" } else { "java" };
    let jvm_rel = if cfg!(target_os = "macos") {
        "lib/server/libjvm.dylib"
    } else if cfg!(target_os = "linux") {
        "lib/server/libjvm.so"
    } else {
        "bin/server/jvm.dll"
    };

    let make_jdk = |name: &str| {
        let home = root.path().join(name);
        let java = home.join("bin").join(java_name);
        let jvm = home.join(jvm_rel);
        fs::create_dir_all(java.parent().unwrap()).unwrap();
        fs::create_dir_all(jvm.parent().unwrap()).unwrap();
        fs::write(&java, b"java").unwrap();
        fs::write(&jvm, b"jvm").unwrap();
        (home, java, jvm)
    };

    let (_, explicit_java, explicit_jvm) = make_jdk("explicit-jdk");
    let (java_home, home_java, home_jvm) = make_jdk("java-home-jdk");
    let (_, path_java, path_jvm) = make_jdk("path-jdk");
    let (_, std_java, std_jvm) = make_jdk("standard-root/temurin-21");

    let path_dir = path_java.parent().unwrap().to_path_buf();
    let std_root = root.path().join("standard-root");

    // 1. Explicit override takes precedence over JAVA_HOME, PATH, and standard roots.
    let all_present = RuntimeDiscovery::new(
        Some(java_home),
        vec![path_dir.clone()],
        vec![std_root.clone()],
    );
    assert_eq!(
        all_present.resolve_java(Some(&explicit_java)).unwrap(),
        explicit_java
    );
    assert_eq!(
        all_present.resolve_jvm(Some(&explicit_jvm)).unwrap(),
        explicit_jvm
    );

    // Missing explicit override never falls back to JAVA_HOME, PATH, or standard roots.
    let missing_explicit = root.path().join("absent-runtime");
    assert!(matches!(
        all_present.resolve_java(Some(&missing_explicit)),
        Err(DeviceError::Startup(_))
    ));
    assert!(matches!(
        all_present.resolve_jvm(Some(&missing_explicit)),
        Err(DeviceError::Startup(_))
    ));

    // 2. JAVA_HOME takes precedence over PATH and standard roots.
    assert_eq!(all_present.resolve_java(None).unwrap(), home_java);
    assert_eq!(all_present.resolve_jvm(None).unwrap(), home_jvm);

    // 3. PATH takes precedence over standard roots (including symlinked java for libjvm).
    #[cfg(unix)]
    let (effective_path_dir, expected_path_java) = {
        let link_dir = root.path().join("bin-links");
        fs::create_dir_all(&link_dir).unwrap();
        let symlink = link_dir.join(java_name);
        std::os::unix::fs::symlink(&path_java, &symlink).unwrap();
        (link_dir, symlink)
    };
    #[cfg(not(unix))]
    let (effective_path_dir, expected_path_java) = (path_dir, path_java);

    let path_only = RuntimeDiscovery::new(None, vec![effective_path_dir], vec![std_root.clone()]);
    assert_eq!(path_only.resolve_java(None).unwrap(), expected_path_java);
    assert_eq!(
        path_only.resolve_jvm(None).unwrap(),
        fs::canonicalize(&path_jvm).unwrap()
    );

    // 4. Standard JDK roots apply when JAVA_HOME and PATH have no runtime.
    let std_only = RuntimeDiscovery::new(None, Vec::new(), vec![std_root]);
    assert_eq!(std_only.resolve_java(None).unwrap(), std_java);
    assert_eq!(std_only.resolve_jvm(None).unwrap(), std_jvm);

    // 5. Missing everywhere returns a typed Startup error.
    let empty = RuntimeDiscovery::new(None, Vec::new(), Vec::new());
    assert!(matches!(
        empty.resolve_java(None),
        Err(DeviceError::Startup(_))
    ));
    assert!(matches!(
        empty.resolve_jvm(None),
        Err(DeviceError::Startup(_))
    ));
}

#[test]
fn jar_discovery_follows_explicit_env_and_workspace_order() {
    let root = tempfile::tempdir().unwrap();
    let explicit_jar = root.path().join("explicit.jar");
    let env_jar = root.path().join("env.jar");
    let ws_jar = root
        .path()
        .join("ws/mobile/android/device-host/build/libs/device-host-standalone.jar");
    fs::write(&explicit_jar, b"jar").unwrap();
    fs::write(&env_jar, b"jar").unwrap();
    fs::create_dir_all(ws_jar.parent().unwrap()).unwrap();
    fs::write(&ws_jar, b"jar").unwrap();

    let jar_lookup = RuntimeDiscovery::new(None, Vec::new(), Vec::new())
        .with_env_jar(Some(env_jar.clone()))
        .with_workspace_roots(vec![root.path().join("ws")]);
    assert_eq!(
        jar_lookup.resolve_jar(Some(&explicit_jar)).unwrap(),
        explicit_jar
    );
    assert_eq!(jar_lookup.resolve_jar(None).unwrap(), env_jar);
    let ws_only = RuntimeDiscovery::new(None, Vec::new(), Vec::new())
        .with_workspace_roots(vec![root.path().join("ws")]);
    assert_eq!(ws_only.resolve_jar(None).unwrap(), ws_jar);
    let empty = RuntimeDiscovery::new(None, Vec::new(), Vec::new());
    assert!(matches!(
        empty.resolve_jar(None),
        Err(DeviceError::Startup(_))
    ));
}

#[test]
fn a_missing_helper_runtime_returns_a_startup_error() {
    futures_lite::future::block_on(async {
        let ctx = host_context();
        let directory = tempfile::tempdir().unwrap();
        let config = DeviceConfig::new(
            HostMode::helper_with(
                directory.path().join("missing-java"),
                directory.path().join("missing-adapter.jar"),
            ),
            DeviceSelection::Server {
                address: "127.0.0.1:5037".parse().unwrap(),
                serial: "unselected-device".into(),
            },
        );
        assert!(matches!(
            DeviceSession::open(&ctx, config).await,
            Err(DeviceError::Startup(_))
        ));
    });
}

#[test]
fn a_missing_embedded_jvm_returns_a_startup_error() {
    futures_lite::future::block_on(async {
        let ctx = host_context();
        let directory = tempfile::tempdir().unwrap();
        let config = DeviceConfig::new(
            HostMode::embedded_with(
                directory.path().join("missing-libjvm"),
                directory.path().join("missing-adapter.jar"),
            ),
            DeviceSelection::Server {
                address: "127.0.0.1:5037".parse().unwrap(),
                serial: "unselected-device".into(),
            },
        );
        assert!(matches!(
            DeviceSession::open(&ctx, config).await,
            Err(DeviceError::Startup(_))
        ));
    });
}

#[test]
fn an_invalid_device_configuration_returns_invalid_config() {
    futures_lite::future::block_on(async {
        let ctx = host_context();
        let directory = tempfile::tempdir().unwrap();
        let mode = HostMode::helper_with(
            directory.path().join("java"),
            directory.path().join("adapter.jar"),
        );
        let address: SocketAddr = "127.0.0.1:5037".parse().unwrap();

        let empty_serial = DeviceConfig::new(
            mode.clone(),
            DeviceSelection::Direct {
                address,
                serial: String::new(),
            },
        );
        assert!(matches!(
            DeviceSession::open(&ctx, empty_serial).await,
            Err(DeviceError::InvalidConfig)
        ));

        let zero_timeout = DeviceConfig::new(
            mode.clone(),
            DeviceSelection::Server {
                address,
                serial: "emulator-5562".into(),
            },
        )
        .socket_timeout(Duration::ZERO);
        assert!(matches!(
            DeviceSession::open(&ctx, zero_timeout).await,
            Err(DeviceError::InvalidConfig)
        ));

        let tiny_frame = DeviceConfig::new(
            mode.clone(),
            DeviceSelection::Server {
                address,
                serial: "emulator-5562".into(),
            },
        )
        .frame_limit(63);
        assert!(matches!(
            DeviceSession::open(&ctx, tiny_frame).await,
            Err(DeviceError::InvalidConfig)
        ));

        let zero_queue = DeviceConfig::new(
            mode,
            DeviceSelection::Server {
                address,
                serial: "emulator-5562".into(),
            },
        )
        .queue_capacity(0);
        assert!(matches!(
            DeviceSession::open(&ctx, zero_queue).await,
            Err(DeviceError::InvalidConfig)
        ));
    });
}

#[test]
fn an_invalid_or_unreachable_device_returns_error_and_reaps_helper() {
    futures_lite::future::block_on(async {
        let ctx = host_context();
        let scenario = mock_helper::MockScenario::new("normal");

        let invalid = mock_server_config(&scenario, "invalid-device!");
        assert!(matches!(
            DeviceSession::open(&ctx, invalid).await,
            Err(DeviceError::Remote(_))
        ));

        let absent = mock_server_config(&scenario, "missing-device");
        assert!(matches!(
            DeviceSession::open(&ctx, absent).await,
            Err(DeviceError::Connection(_))
        ));
    });
}

#[test]
fn direct_device_selection_verifies_identity_and_runs_operations() {
    futures_lite::future::block_on(async {
        let ctx = host_context();
        let scenario = mock_helper::MockScenario::new("normal");
        let address: SocketAddr = "127.0.0.1:5563".parse().unwrap();

        let mismatched = DeviceConfig::new(
            HostMode::helper_with(&scenario.binary, &scenario.scenario_file),
            DeviceSelection::Direct {
                address,
                serial: "wrong-serial".into(),
            },
        );
        assert!(matches!(
            DeviceSession::open(&ctx, mismatched).await,
            Err(DeviceError::Remote(_))
        ));

        let valid = DeviceConfig::new(
            HostMode::helper_with(&scenario.binary, &scenario.scenario_file),
            DeviceSelection::Direct {
                address,
                serial: "EMULATOR-DIRECT-1".into(),
            },
        )
        .socket_timeout(Duration::from_secs(12));
        let session = DeviceSession::open(&ctx, valid).await.unwrap();

        let mut open_check = session.shell("echo-open").await.unwrap();
        assert_eq!(
            open_check.next().await.unwrap(),
            Some(ShellOutput::Stdout(
                b"direct|127.0.0.1|5563|EMULATOR-DIRECT-1|12000".to_vec()
            ))
        );
        assert_eq!(open_check.next().await.unwrap(), Some(ShellOutput::Exit(0)));

        let mut split = session.shell("split-streams").await.unwrap();
        assert_eq!(
            split.next().await.unwrap(),
            Some(ShellOutput::Stdout(b"out".to_vec()))
        );
        assert_eq!(
            split.next().await.unwrap(),
            Some(ShellOutput::Stderr(b"err".to_vec()))
        );
        assert_eq!(split.next().await.unwrap(), Some(ShellOutput::Exit(7)));

        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("direct-source.bin");
        let copy = dir.path().join("direct-copy.bin");
        let data = deterministic_bytes(4096);
        fs::write(&source, &data).unwrap();
        session
            .upload(&source, "/data/local/tmp/direct.bin")
            .await
            .unwrap();
        session
            .download("/data/local/tmp/direct.bin", &copy)
            .await
            .unwrap();
        assert_eq!(fs::read(&copy).unwrap(), data);
        session.close().await.unwrap();
    });
}

#[test]
fn a_malformed_frame_returns_malformed_reply() {
    futures_lite::future::block_on(async {
        let ctx = host_context();
        for mode in [
            "malformed-zero-frame",
            "malformed-oversize-frame",
            "malformed-unknown-status",
            "malformed-invalid-utf8",
        ] {
            let scenario = mock_helper::MockScenario::new(mode);
            let config = mock_server_config(&scenario, "emulator-5562");
            assert!(
                matches!(
                    DeviceSession::open(&ctx, config).await,
                    Err(DeviceError::MalformedReply)
                ),
                "expected MalformedReply during open for mode {mode}"
            );
        }

        let scenario = mock_helper::MockScenario::new("normal");
        for shell_cmd in [
            "malformed-shell-kind",
            "malformed-shell-exit",
            "malformed-unknown-status",
            "malformed-invalid-utf8",
        ] {
            let config = mock_server_config(&scenario, "emulator-5562");
            let session = DeviceSession::open(&ctx, config).await.unwrap();
            let mut shell = session.shell(shell_cmd).await.unwrap();
            assert!(
                matches!(shell.next().await, Err(DeviceError::MalformedReply)),
                "expected MalformedReply for shell command {shell_cmd}"
            );
            session.close().await.unwrap();
        }
    });
}

#[test]
fn an_unexpected_helper_exit_reports_startup_or_io_failure() {
    futures_lite::future::block_on(async {
        let ctx = host_context();
        let exit_open = mock_helper::MockScenario::new("exit-on-open");
        let config = mock_server_config(&exit_open, "emulator-5562");
        assert!(matches!(
            DeviceSession::open(&ctx, config).await,
            Err(DeviceError::Startup(_))
        ));

        let mid_exit = mock_helper::MockScenario::new("normal");
        let session = DeviceSession::open(&ctx, mock_server_config(&mid_exit, "emulator-5562"))
            .await
            .unwrap();
        let pid = session.helper_pid().expect("helper mode owns one process");
        let mut shell = session.shell("exit-mid-shell").await.unwrap();
        assert_eq!(
            shell.next().await.unwrap(),
            Some(ShellOutput::Stdout(b"partial".to_vec()))
        );
        assert!(matches!(shell.next().await, Err(DeviceError::Io(_))));
        assert!(matches!(
            session.shell("echo-open").await,
            Err(DeviceError::Closed | DeviceError::Io(_))
        ));
        session.close().await.unwrap();
        assert!(!helper_process_present(pid));
    });
}

#[test]
fn a_slow_helper_startup_returns_startup_timeout_and_reaps_helper() {
    futures_lite::future::block_on(async {
        let ctx = host_context();
        let scenario = mock_helper::MockScenario::new("stall-on-open");
        let config = mock_server_config(&scenario, "emulator-5562")
            .startup_timeout(Duration::from_millis(500));
        let started = Instant::now();
        let result = DeviceSession::open(&ctx, config).await;
        assert!(matches!(result, Err(DeviceError::StartupTimeout)));
        assert!(
            started.elapsed() < Duration::from_secs(5),
            "startup timeout must abort and reap the stalled helper promptly"
        );
    });
}

#[test]
fn dropping_last_owner_reaps_mock_helper_during_a_blocked_request() {
    futures_lite::future::block_on(async {
        let ctx = host_context();
        let scenario = mock_helper::MockScenario::new("normal");
        let owner = DeviceSession::open(&ctx, mock_server_config(&scenario, "emulator-5562"))
            .await
            .unwrap();
        let retained = owner.clone();
        let pid = owner.helper_pid().expect("helper mode owns one process");
        drop(owner);
        assert!(helper_process_present(pid));

        let mut shell = retained.shell("block").await.unwrap();
        assert_eq!(
            shell.next().await.unwrap(),
            Some(ShellOutput::Stdout(b"ready".to_vec()))
        );
        let pending = shell.next();
        futures_lite::pin!(pending);
        assert!(futures_lite::future::poll_once(&mut pending)
            .await
            .is_none());

        drop(retained);
        assert!(
            !helper_process_present(pid),
            "the final owner must terminate and reap the helper before returning"
        );
        assert!(matches!(pending.await, Err(DeviceError::Closed)));
    });
}

#[test]
fn delayed_sink_streams_exact_bytes_across_bounded_frames() {
    futures_lite::future::block_on(async {
        let ctx = host_context();
        let scenario = mock_helper::MockScenario::new("normal");
        let frame_limit = 256usize;
        let config = mock_server_config(&scenario, "emulator-5562")
            .frame_limit(frame_limit)
            .queue_capacity(1);
        let session = DeviceSession::open(&ctx, config).await.unwrap();

        let mut shell = session.shell("stream-many").await.unwrap();
        let mut received = Vec::new();
        let mut frame_count = 0usize;
        let mut status = None;
        while let Some(event) = shell.next().await.unwrap() {
            match event {
                ShellOutput::Stdout(chunk) => {
                    assert!(
                        chunk.len() <= frame_limit - 2,
                        "chunk size {} exceeds bounded frame payload",
                        chunk.len()
                    );
                    frame_count += 1;
                    received.extend_from_slice(&chunk);
                    // Delay the Rust consumer between bounded frames.
                    std::thread::sleep(Duration::from_millis(2));
                }
                ShellOutput::Stderr(chunk) => panic!("unexpected stderr: {chunk:?}"),
                ShellOutput::Exit(code) => status = Some(code),
            }
        }
        assert!(frame_count >= 16, "expected many bounded frames");
        assert_eq!(received, deterministic_bytes(4096));
        assert_eq!(status, Some(0));

        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("upload.bin");
        let copy = dir.path().join("download.bin");
        let transfer_data = deterministic_bytes(8192);
        fs::write(&source, &transfer_data).unwrap();
        fs::write(&copy, b"preserve-on-failure").unwrap();

        session
            .upload(&source, "/data/local/tmp/bounded.bin.slow")
            .await
            .unwrap();
        let staged_leftovers = fs::read_dir(&scenario.store_dir)
            .unwrap()
            .filter_map(Result::ok)
            .filter(|entry| entry.file_name().to_string_lossy().starts_with(".tmp-"))
            .count();
        assert_eq!(staged_leftovers, 0);

        assert!(matches!(
            session.download("/data/local/tmp/absent.bin", &copy).await,
            Err(DeviceError::Remote(_))
        ));
        assert_eq!(fs::read(&copy).unwrap(), b"preserve-on-failure");

        session
            .download("/data/local/tmp/bounded.bin.slow", &copy)
            .await
            .unwrap();
        assert_eq!(fs::read(&copy).unwrap(), transfer_data);
        session.close().await.unwrap();
    });
}

#[test]
#[ignore = "requires the host JAR, embedded JVM library and an owned Android emulator"]
fn closing_an_embedded_session_wakes_its_shell_and_keeps_the_jvm_available() {
    futures_lite::future::block_on(async {
        let (ctx, _) = test_configuration();
        let config = DeviceConfig::new(
            HostMode::embedded_with(
                PathBuf::from(std::env::var_os("EWE_DEVICE_JVM").unwrap()),
                PathBuf::from(std::env::var_os("EWE_DEVICE_JAR").unwrap()),
            ),
            DeviceSelection::Server {
                address: "127.0.0.1:5037".parse().unwrap(),
                serial: std::env::var("EWE_DEVICE_SERIAL").unwrap(),
            },
        );
        let session = DeviceSession::open(&ctx, config.clone()).await.unwrap();
        assert!(session.helper_pid().is_none());

        let mut shell = session.shell("printf ready; sleep 60").await.unwrap();
        assert_eq!(
            shell.next().await.unwrap(),
            Some(ShellOutput::Stdout(b"ready".to_vec()))
        );
        let pending = shell.next();
        futures_lite::pin!(pending);
        assert!(futures_lite::future::poll_once(&mut pending)
            .await
            .is_none());
        session.close().await.unwrap();
        assert!(matches!(pending.await, Err(DeviceError::Closed)));

        let next = DeviceSession::open(&ctx, config).await.unwrap();
        let mut shell = next.shell("printf reopened").await.unwrap();
        assert_eq!(
            shell.next().await.unwrap(),
            Some(ShellOutput::Stdout(b"reopened".to_vec()))
        );
        assert_eq!(shell.next().await.unwrap(), Some(ShellOutput::Exit(0)));
        next.close().await.unwrap();
    });
}

#[test]
#[ignore = "requires a host JAR and an owned Android emulator"]
fn a_broken_connection_cannot_retarget_the_session() {
    futures_lite::future::block_on(async {
        let (ctx, _) = test_configuration();
        let java = PathBuf::from(std::env::var_os("EWE_DEVICE_JAVA").unwrap());
        let jvm = PathBuf::from(std::env::var_os("EWE_DEVICE_JVM").unwrap());
        let jar = PathBuf::from(std::env::var_os("EWE_DEVICE_JAR").unwrap());
        let serial = std::env::var("EWE_DEVICE_SERIAL").unwrap();
        for mode in [
            HostMode::helper_with(java, jar.clone()),
            HostMode::embedded_with(jvm, jar),
        ] {
            let mut relay = relay::Relay::start();
            let config = DeviceConfig::new(
                mode,
                DeviceSelection::Server {
                    address: relay.address,
                    serial: serial.clone(),
                },
            );
            let session = DeviceSession::open(&ctx, config).await.unwrap();
            let mut shell = session.shell("printf ready; sleep 60").await.unwrap();
            assert_eq!(
                shell.next().await.unwrap(),
                Some(ShellOutput::Stdout(b"ready".to_vec()))
            );
            let pending = shell.next();
            futures_lite::pin!(pending);
            assert!(futures_lite::future::poll_once(&mut pending)
                .await
                .is_none());
            relay.cut();
            assert!(matches!(pending.await, Err(DeviceError::Connection(_))));
            assert!(matches!(
                session.shell("printf still-selected").await,
                Err(DeviceError::Connection(_))
            ));
            session.close().await.unwrap();
        }
    });
}

#[test]
#[ignore = "requires a host JAR, Java runtime and an owned Android emulator with direct ADB port"]
fn direct_selection_verifies_serial_and_runs_in_both_modes() {
    futures_lite::future::block_on(async {
        let (ctx, server_config) = test_configuration();
        let java = PathBuf::from(std::env::var_os("EWE_DEVICE_JAVA").unwrap());
        let jvm = PathBuf::from(std::env::var_os("EWE_DEVICE_JVM").unwrap());
        let jar = PathBuf::from(std::env::var_os("EWE_DEVICE_JAR").unwrap());
        let server_serial = std::env::var("EWE_DEVICE_SERIAL").unwrap();

        let direct_address = if let Ok(value) = std::env::var("EWE_DEVICE_DIRECT_ADDRESS") {
            value.parse::<SocketAddr>().unwrap()
        } else {
            let console_port: u16 = server_serial
                .strip_prefix("emulator-")
                .expect("set EWE_DEVICE_DIRECT_ADDRESS for non-emulator devices")
                .parse()
                .unwrap();
            SocketAddr::from(([127, 0, 0, 1], console_port + 1))
        };

        let direct_serial = if let Ok(value) = std::env::var("EWE_DEVICE_DIRECT_SERIAL") {
            value
        } else {
            let probe = DeviceSession::open(&ctx, server_config).await.unwrap();
            let mut shell = probe.shell("getprop ro.serialno").await.unwrap();
            let mut out = Vec::new();
            while let Some(event) = shell.next().await.unwrap() {
                if let ShellOutput::Stdout(bytes) = event {
                    out.extend(bytes);
                }
            }
            probe.close().await.unwrap();
            String::from_utf8(out).unwrap().trim().to_owned()
        };

        let mismatch = DeviceConfig::new(
            HostMode::helper_with(java.clone(), jar.clone()),
            DeviceSelection::Direct {
                address: direct_address,
                serial: "wrong-device-serial".into(),
            },
        );
        assert!(matches!(
            DeviceSession::open(&ctx, mismatch).await,
            Err(DeviceError::Remote(_) | DeviceError::Connection(_))
        ));

        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("direct-source.bin");
        let copy = dir.path().join("direct-copy.bin");
        let data = deterministic_bytes(65_536);
        fs::write(&source, &data).unwrap();

        for mode in [
            HostMode::helper_with(java, jar.clone()),
            HostMode::embedded_with(jvm, jar),
        ] {
            let config = DeviceConfig::new(
                mode,
                DeviceSelection::Direct {
                    address: direct_address,
                    serial: direct_serial.clone(),
                },
            );
            let session = DeviceSession::open(&ctx, config).await.unwrap();
            let mut shell = session.shell("printf direct-ok").await.unwrap();
            assert_eq!(
                shell.next().await.unwrap(),
                Some(ShellOutput::Stdout(b"direct-ok".to_vec()))
            );
            assert_eq!(shell.next().await.unwrap(), Some(ShellOutput::Exit(0)));

            let remote = "/data/local/tmp/ewe-direct-spec.bin";
            session.upload(&source, remote).await.unwrap();
            session.download(remote, &copy).await.unwrap();
            assert_eq!(fs::read(&copy).unwrap(), data);

            let mut clean = session.shell(format!("rm -f {remote}")).await.unwrap();
            while clean.next().await.unwrap().is_some() {}
            session.close().await.unwrap();
        }
    });
}

#[test]
#[ignore = "requires a host JAR, Java runtime and an owned Android emulator"]
fn delayed_sink_transfers_exact_file_bytes_across_many_frames_on_device() {
    futures_lite::future::block_on(async {
        let (ctx, _) = test_configuration();
        let java = PathBuf::from(std::env::var_os("EWE_DEVICE_JAVA").unwrap());
        let jvm = PathBuf::from(std::env::var_os("EWE_DEVICE_JVM").unwrap());
        let jar = PathBuf::from(std::env::var_os("EWE_DEVICE_JAR").unwrap());
        let serial = std::env::var("EWE_DEVICE_SERIAL").unwrap();

        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("throttled-source.bin");
        let copy = dir.path().join("throttled-copy.bin");
        let data = deterministic_bytes(262_144);
        fs::write(&source, &data).unwrap();

        for mode in [
            HostMode::helper_with(java, jar.clone()),
            HostMode::embedded_with(jvm, jar),
        ] {
            let mut relay = relay::Relay::start_throttled(4096, Duration::from_millis(2));
            let config = DeviceConfig::new(
                mode,
                DeviceSelection::Server {
                    address: relay.address,
                    serial: serial.clone(),
                },
            );
            let session = DeviceSession::open(&ctx, config).await.unwrap();
            let remote = "/data/local/tmp/ewe-throttled-spec.bin";
            session.upload(&source, remote).await.unwrap();
            session.download(remote, &copy).await.unwrap();
            assert_eq!(fs::read(&copy).unwrap(), data);

            let mut clean = session.shell(format!("rm -f {remote}")).await.unwrap();
            while clean.next().await.unwrap().is_some() {}
            session.close().await.unwrap();
            relay.cut();
        }
    });
}

struct FakeAdbServer {
    address: SocketAddr,
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
    join: Option<std::thread::JoinHandle<()>>,
}

impl FakeAdbServer {
    fn start() -> Self {
        use std::io::{Read as _, Write as _};
        use std::net::TcpListener;
        use std::sync::{
            atomic::{AtomicBool, Ordering},
            Arc,
        };

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let stop = Arc::new(AtomicBool::new(false));
        let keep_stop = stop.clone();
        let join = std::thread::spawn(move || {
            while !keep_stop.load(Ordering::Acquire) {
                let Ok((mut stream, _)) = listener.accept() else {
                    break;
                };
                if keep_stop.load(Ordering::Acquire) {
                    break;
                }
                std::thread::spawn(move || {
                    let mut len_buf = [0u8; 4];
                    while stream.read_exact(&mut len_buf).is_ok() {
                        let len = usize::from_str_radix(
                            std::str::from_utf8(&len_buf).unwrap_or("0000"),
                            16,
                        )
                        .unwrap_or(0);
                        let mut cmd = vec![0u8; len];
                        if stream.read_exact(&mut cmd).is_err()
                            || stream.write_all(b"OKAY").is_err()
                        {
                            break;
                        }
                        let text = String::from_utf8_lossy(&cmd);
                        if text.ends_with(":features") {
                            let _ = stream.write_all(b"0008shell_v2");
                            let _ = stream.flush();
                        } else if text.starts_with("shell,v2,raw:printf ready") {
                            let _ = stream.write_all(&[1, 5, 0, 0, 0]);
                            let _ = stream.write_all(b"ready");
                            let _ = stream.flush();
                            let mut sink = [0u8; 16];
                            while matches!(stream.read(&mut sink), Ok(n) if n > 0) {}
                            break;
                        } else if text.starts_with("shell,v2,raw:printf reopened") {
                            let _ = stream.write_all(&[1, 8, 0, 0, 0]);
                            let _ = stream.write_all(b"reopened");
                            let _ = stream.write_all(&[3, 1, 0, 0, 0, 0]);
                            let _ = stream.flush();
                            break;
                        }
                    }
                });
            }
        });
        Self {
            address,
            stop,
            join: Some(join),
        }
    }
}

impl Drop for FakeAdbServer {
    fn drop(&mut self) {
        self.stop.store(true, std::sync::atomic::Ordering::Release);
        let _ = std::net::TcpStream::connect(self.address);
        if let Some(join) = self.join.take() {
            join.join().unwrap();
        }
    }
}

#[test]
#[ignore = "requires a host JAR, Java runtime, and JVM library"]
fn discovered_runtimes_clean_up_on_drop_in_both_host_modes() {
    let fake = FakeAdbServer::start();

    futures_lite::future::block_on(async {
        let ctx = host_context();
        let jar = PathBuf::from(std::env::var_os("EWE_DEVICE_JAR").unwrap());
        let selection = DeviceSelection::Server {
            address: fake.address,
            serial: "fake-device-1".into(),
        };

        // 1. Default mode is HostMode::Helper with runtime discovery, and Drop reaps child.
        let helper_cfg = DeviceConfig::with_selection(selection.clone()).jar(&jar);
        let owner = DeviceSession::open(&ctx, helper_cfg).await.unwrap();
        let retained = owner.clone();
        let pid = owner.helper_pid().expect("default helper mode owns child");
        drop(owner);
        let mut shell = retained.shell("printf ready; sleep 60").await.unwrap();
        assert_eq!(
            shell.next().await.unwrap(),
            Some(ShellOutput::Stdout(b"ready".to_vec()))
        );
        let pending = shell.next();
        futures_lite::pin!(pending);
        assert!(futures_lite::future::poll_once(&mut pending)
            .await
            .is_none());
        drop(retained);
        assert!(!helper_process_present(pid));
        assert!(matches!(pending.await, Err(DeviceError::Closed)));

        // 2. HostMode::Embedded with runtime discovery also cleans up on Drop and keeps JVM usable.
        let embedded_cfg = DeviceConfig::new(HostMode::embedded(), selection).jar(jar);
        let emb_owner = DeviceSession::open(&ctx, embedded_cfg.clone())
            .await
            .unwrap();
        let emb_retained = emb_owner.clone();
        assert!(emb_owner.helper_pid().is_none());
        drop(emb_owner);
        let mut emb_shell = emb_retained.shell("printf ready; sleep 60").await.unwrap();
        assert_eq!(
            emb_shell.next().await.unwrap(),
            Some(ShellOutput::Stdout(b"ready".to_vec()))
        );
        let emb_pending = emb_shell.next();
        futures_lite::pin!(emb_pending);
        assert!(futures_lite::future::poll_once(&mut emb_pending)
            .await
            .is_none());
        drop(emb_retained);
        assert!(matches!(emb_pending.await, Err(DeviceError::Closed)));

        let reopened = DeviceSession::open(&ctx, embedded_cfg).await.unwrap();
        let mut next_shell = reopened.shell("printf reopened").await.unwrap();
        assert_eq!(
            next_shell.next().await.unwrap(),
            Some(ShellOutput::Stdout(b"reopened".to_vec()))
        );
        assert_eq!(next_shell.next().await.unwrap(), Some(ShellOutput::Exit(0)));
        reopened.close().await.unwrap();
    });
}
