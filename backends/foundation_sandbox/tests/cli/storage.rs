use std::ffi::OsString;

use clap::Parser as _;
use foundation_context::Ctx;
use foundation_nativeapis::native::vfs::NativeFs;
use foundation_sandbox::cli::sandbox::{run, SandboxCli};
use foundation_sandbox::native::storage::{NativeDeploymentManager, NativeStorageMigration};
use foundation_sandbox::shared::host::{HostConfig, SandboxHost};

fn command(args: impl IntoIterator<Item = OsString>) -> SandboxCli {
    SandboxCli::try_parse_from(
        ["ewe_sandbox", "migrate-native-storage"]
            .map(OsString::from)
            .into_iter()
            .chain(args),
    )
    .expect("parse the native migration command")
}

fn configured(root: &std::path::Path) -> Ctx {
    let ctx = Ctx::host();
    ctx.store(NativeFs::for_host(root).expect("open fixture filesystem"));
    ctx.store(SandboxHost::native(HostConfig {
        state_dir: root.join("state"),
        cache_dir: root.join("cache"),
        registry_dir: root.join("registry"),
        ..HostConfig::default()
    }));
    ctx
}

fn confirmation(approval: &NativeStorageMigration) -> [OsString; 6] {
    [
        "--host-id".into(),
        approval.identity().to_string().into(),
        "--state-dir".into(),
        approval.state_dir().as_os_str().into(),
        "--cache-dir".into(),
        approval.cache_dir().as_os_str().into(),
    ]
}

/// See the [native migration guide](../../docs/guides/local/how-to-migrate-native-storage.md).
#[test]
fn native_migration_confirms_both_paths_and_preserves_files() {
    let root = tempfile::tempdir().expect("create fixture root");
    let ctx = configured(root.path());
    let state = root.path().join("state");
    let cache = root.path().join("cache");
    std::fs::create_dir(&state).expect("create old state directory");
    std::fs::create_dir(&cache).expect("create old cache directory");
    std::fs::write(state.join("guest-record"), b"record").expect("write old record");
    std::fs::write(cache.join("workload-file"), b"workload").expect("write old workload");

    let manager = NativeDeploymentManager::from_ctx(&ctx).expect("resolve the manager");
    let approval = crate::pool::block_on(manager.migration())
        .expect("read the binding state")
        .expect("existing files need confirmation");
    let denied = std::process::Command::new(env!("CARGO_BIN_EXE_ewe_sandbox"))
        .arg("migrate-native-storage")
        .env("EWE_SANDBOX_STATE_DIR", &state)
        .env("EWE_SANDBOX_CACHE_DIR", &cache)
        .env("EWE_SANDBOX_REGISTRY_DIR", root.path().join("registry"))
        .stdin(std::process::Stdio::null())
        .output()
        .expect("run migration without a terminal");
    assert!(!denied.status.success());
    let output = String::from_utf8(denied.stdout).expect("displayed paths are text");
    assert!(output.contains(&approval.state_dir().display().to_string()));
    assert!(output.contains(&approval.cache_dir().display().to_string()));
    assert!(output.contains(&approval.identity().to_string()));
    assert!(String::from_utf8_lossy(&denied.stderr).contains("confirm the displayed values"));

    crate::pool::block_on(async {
        assert_eq!(run(ctx.clone(), command(["--show".into()])).await, 0);
        assert!(manager.open().await.is_err());

        let mut incorrect = confirmation(&approval);
        incorrect[5] = approval.state_dir().as_os_str().into();
        assert_ne!(run(ctx.clone(), command(incorrect)).await, 0);
        assert!(manager.open().await.is_err());

        assert_eq!(run(ctx.clone(), command(confirmation(&approval))).await, 0);
        let restarted = configured(root.path());
        let reopened =
            NativeDeploymentManager::from_ctx(&restarted).expect("resolve after restart");
        assert!(reopened.open().await.is_ok());
        assert_eq!(run(restarted.clone(), command([])).await, 0);
        assert_eq!(
            run(restarted.clone(), command(confirmation(&approval))).await,
            0
        );
        let mut wrong_identity = confirmation(&approval);
        wrong_identity[1] = "ef".repeat(32).into();
        assert_ne!(run(restarted, command(wrong_identity)).await, 0);
    });

    assert_eq!(
        std::fs::read(state.join("guest-record")).unwrap(),
        b"record"
    );
    assert_eq!(
        std::fs::read(cache.join("workload-file")).unwrap(),
        b"workload"
    );
}

/// See the [native migration guide](../../docs/guides/local/how-to-migrate-native-storage.md).
#[test]
fn native_migration_reports_fresh_roots_without_binding_them() {
    let root = tempfile::tempdir().expect("create fixture root");
    let ctx = configured(root.path());
    assert_eq!(
        crate::pool::block_on(run(ctx, command(["--show".into()]))),
        0
    );
    assert!(!root
        .path()
        .join("state/.native-storage-state.toml")
        .exists());
    assert!(!root
        .path()
        .join("cache/.native-storage-cache.toml")
        .exists());
}

#[test]
fn native_migration_requires_all_three_explicit_values() {
    let args = [
        "ewe_sandbox",
        "migrate-native-storage",
        "--state-dir",
        "/state",
        "--cache-dir",
        "/cache",
    ];
    assert!(SandboxCli::try_parse_from(args).is_err());
}

/// See the [native migration guide](../../docs/guides/local/how-to-migrate-native-storage.md).
#[test]
fn native_serve_rejects_a_foreign_listener_identity_before_binding() {
    let root = tempfile::tempdir().expect("create fixture root");
    let ctx = configured(root.path());
    let manager = NativeDeploymentManager::from_ctx(&ctx).expect("resolve the manager");
    assert!(crate::pool::block_on(manager.migration())
        .expect("initialize the configured host identity")
        .is_none());
    let foreign = foundation_sandbox::host_client::HostIdentity::new([221; 32]);
    ctx.store(foreign.clone());
    let serve = SandboxCli::try_parse_from(["ewe_sandbox", "serve", "--listen", "tcp:127.0.0.1:0"])
        .expect("parse the test listener");

    assert_ne!(crate::pool::block_on(run(ctx.clone(), serve)), 0);
    assert_eq!(
        ctx.get::<foundation_sandbox::host_client::HostIdentity>()
            .as_deref(),
        Some(&foreign)
    );
    assert!(!root
        .path()
        .join("state/.native-storage-state.toml")
        .exists());
    assert!(!root
        .path()
        .join("cache/.native-storage-cache.toml")
        .exists());
}

/// See the [native migration guide](../../docs/guides/local/how-to-migrate-native-storage.md).
#[test]
fn native_migration_requires_the_distinct_enrollment_identity() {
    use foundation_sandbox::host_client::FileHostRegistry;
    use foundation_storage::DeploymentStore;

    let root = tempfile::tempdir().expect("create fixture root");
    let ctx = configured(root.path());
    let registry = root.path().join("registry");
    let state = root.path().join("state");
    std::fs::create_dir(&registry).expect("create the configured registry");
    std::fs::create_dir(&state).expect("create the saved state");
    crate::pool::block_on(async {
        let registry_id = FileHostRegistry::new(&ctx, NativeFs::new(&registry).unwrap())
            .local_identity(&ctx)
            .await
            .unwrap();
        let enrollment_id = FileHostRegistry::new(&ctx, NativeFs::new(&state).unwrap())
            .local_identity(&ctx)
            .await
            .unwrap();
        assert_ne!(registry_id, enrollment_id);
        let manager = NativeDeploymentManager::from_ctx(&ctx).unwrap();
        let approval = manager.migration().await.unwrap().unwrap();
        let confirms_enrollment = |identity: &foundation_sandbox::host_client::HostIdentity| {
            confirmation(&approval).into_iter().chain([
                OsString::from("--enrollment-id"),
                identity.to_string().into(),
            ])
        };

        assert_ne!(run(ctx.clone(), command(confirmation(&approval))).await, 0);
        assert_ne!(
            run(ctx.clone(), command(confirms_enrollment(&registry_id))).await,
            0
        );
        assert!(!state.join(".native-storage-state.toml").exists());
        assert_eq!(
            run(ctx.clone(), command(confirms_enrollment(&enrollment_id))).await,
            0
        );
        assert_eq!(
            run(ctx.clone(), command(confirms_enrollment(&enrollment_id))).await,
            0
        );
        let pair = manager.open().await.unwrap();
        assert_eq!(pair.key(), &registry_id);
        assert_eq!(pair.managed_identity(), &enrollment_id);
    });
}
