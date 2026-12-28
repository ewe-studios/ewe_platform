//! Verify Android device host configuration defaults, validation, and runtime discovery.

use std::{fs, net::SocketAddr, path::PathBuf, time::Duration};

use foundation_context::Ctx;
use foundation_ui_native::android_device_host::{
    DeviceConfig, DeviceError, DeviceSelection, DeviceSession, HostMode, RuntimeDiscovery,
};

fn host_context() -> Ctx {
    let ctx = Ctx::host();
    foundation_core::env::install(&ctx, foundation_core::env::system).unwrap();
    ctx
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
