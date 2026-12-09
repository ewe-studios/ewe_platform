//! Verify the host session against an owned Android test device.

#![cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]

use foundation_context::Ctx;
use foundation_ui_native::android_device_host::{
    DeviceConfig, DeviceError, DeviceSelection, DeviceSession, HostMode, ShellOutput,
};
use std::{net::SocketAddr, path::PathBuf};

fn test_configuration() -> (Ctx, DeviceConfig) {
    let ctx = Ctx::host();
    foundation_core::env::install(&ctx, foundation_core::env::system).unwrap();
    let config = DeviceConfig::new(
        HostMode::Helper {
            java: PathBuf::from(std::env::var_os("EWE_DEVICE_JAVA").unwrap()),
            jar: PathBuf::from(std::env::var_os("EWE_DEVICE_JAR").unwrap()),
        },
        DeviceSelection::Server {
            address: "127.0.0.1:5037".parse::<SocketAddr>().unwrap(),
            serial: std::env::var("EWE_DEVICE_SERIAL").unwrap(),
        },
    );
    (ctx, config)
}

#[cfg(unix)]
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
        let present = std::process::Command::new("ps")
            .args(["-p", &pid.to_string()])
            .output()
            .unwrap()
            .status
            .success();
        assert!(!present, "the final owner reaps before returning");
        assert!(matches!(pending.await, Err(DeviceError::Closed)));
    });
}

#[cfg(feature = "tasks")]
#[test]
#[ignore = "requires a Java runtime, the fixture APK and an owned Android emulator"]
fn both_host_modes_transfer_files_and_activate_the_same_screen_control() {
    use foundation_tasks::{TaskContext, TaskEnv};
    use foundation_ui_native::tasks::{device::android::Screen, device::Options, NativeBuildEnv};
    use std::{fs, path::Path};

    futures_lite::future::block_on(async {
        let (ctx, helper) = test_configuration();
        let jar = PathBuf::from(std::env::var_os("EWE_DEVICE_JAR").unwrap());
        let jvm = PathBuf::from(std::env::var_os("EWE_DEVICE_JVM").unwrap());
        let apk = PathBuf::from(std::env::var_os("EWE_DEVICE_APK").unwrap());
        let serial = std::env::var("EWE_DEVICE_SERIAL").unwrap();
        let embedded = DeviceConfig::new(
            HostMode::Embedded { jvm, jar },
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
        let data: Vec<u8> = (0..131_072_usize)
            .map(|offset| ((offset * 67) ^ (offset >> 8)).to_le_bytes()[0])
            .collect();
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
fn a_missing_helper_runtime_returns_a_startup_error() {
    futures_lite::future::block_on(async {
        let ctx = Ctx::host();
        foundation_core::env::install(&ctx, foundation_core::env::system).unwrap();
        let directory = tempfile::tempdir().unwrap();
        let config = DeviceConfig::new(
            HostMode::Helper {
                java: directory.path().join("missing-java"),
                jar: directory.path().join("missing-adapter.jar"),
            },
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
#[ignore = "requires the host JAR, embedded JVM library and an owned Android emulator"]
fn closing_an_embedded_session_wakes_its_shell_and_keeps_the_jvm_available() {
    futures_lite::future::block_on(async {
        let (ctx, _) = test_configuration();
        let config = DeviceConfig::new(
            HostMode::Embedded {
                jvm: PathBuf::from(std::env::var_os("EWE_DEVICE_JVM").unwrap()),
                jar: PathBuf::from(std::env::var_os("EWE_DEVICE_JAR").unwrap()),
            },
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

mod relay;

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
            HostMode::Helper {
                java,
                jar: jar.clone(),
            },
            HostMode::Embedded { jvm, jar },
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
