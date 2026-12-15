//! Exercise the verified native directories through the storage manager.

use std::path::Path;

use foundation_context::Ctx;
use foundation_nativeapis::native::vfs::NativeFs;
use foundation_sandbox::host_client::{FileHostRegistry, HostIdentity};
use foundation_sandbox::native::storage::NativeDeploymentManager;
use foundation_sandbox::shared::control::{RecordStore, SandboxState};
use foundation_sandbox::shared::driver::StoredRecord;
use foundation_sandbox::shared::host::{HostConfig, SandboxHost};
use foundation_sandbox::shared::ids::DriverId;
use foundation_sandbox::shared::spec::{RootFs, SandboxSpec};
use foundation_storage::{DeploymentStore, DeploymentStoreProvider};

const STATE_MARKER: &str = ".native-storage-state.toml";
const CACHE_MARKER: &str = ".native-storage-cache.toml";
const ANCHOR: &str = "registry/sandbox-hosts/native-storage.toml";

fn context(root: &Path, state: &Path, cache: &Path) -> Ctx {
    crate::pool::pool();
    let ctx = foundation_core::env::host();
    ctx.store(NativeFs::for_host(root).unwrap());
    ctx.store(SandboxHost::native(HostConfig {
        registry_dir: root.join("registry"),
        state_dir: state.to_path_buf(),
        cache_dir: cache.to_path_buf(),
        ..HostConfig::default()
    }));
    ctx
}

async fn open_fixture(ctx: &Ctx) -> foundation_sandbox::native::storage::NativeDeploymentStore {
    let manager = NativeDeploymentManager::from_ctx(ctx).expect("configure fixture storage");
    if let Some(approval) = manager.migration().await.expect("inspect fixture storage") {
        manager
            .migrate(&approval)
            .await
            .expect("authorize test fixture data");
    }
    manager.open().await.expect("open fixture storage")
}

#[cfg(all(
    unix,
    feature = "testing",
    any(feature = "workload-delivery", feature = "native-lan")
))]
pub(super) async fn bind_fixture(ctx: &Ctx) {
    ctx.store(open_fixture(ctx).await);
}

#[cfg(unix)]
pub(super) async fn record_fixture(
    ctx: &Ctx,
    state: &Path,
) -> std::sync::Arc<foundation_sandbox::native::record::FileRecordStore> {
    let ctx = ctx.fork();
    ctx.store(foundation_sandbox::native::host::native_host_file_system().unwrap());
    ctx.store(SandboxHost::native(HostConfig {
        state_dir: state.to_path_buf(),
        cache_dir: state.join(".fixture-cache"),
        registry_dir: state.join(".fixture-registry"),
        ..HostConfig::default()
    }));
    std::sync::Arc::clone(open_fixture(&ctx).await.repository())
}

#[cfg(all(target_os = "linux", feature = "firecracker", feature = "testing"))]
pub(super) async fn configured_records(
    ctx: &Ctx,
) -> std::sync::Arc<foundation_sandbox::native::record::FileRecordStore> {
    std::sync::Arc::clone(open_fixture(ctx).await.repository())
}

#[test]
fn fresh_pair_reopens_and_rejects_a_foreign_key() {
    crate::pool::block_on(async {
        let root = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
        let state = root.path().join("config/ewe_sandbox/state");
        let cache = root.path().join("config/ewe_sandbox/cache");
        let ctx = context(root.path(), &state, &cache);
        let manager = NativeDeploymentManager::from_ctx(&ctx).unwrap();
        let pair = manager.open().await.unwrap();
        assert_eq!(
            pair.repository().dir(),
            state.canonicalize().unwrap().join("records")
        );
        assert_eq!(pair.cache_files().root(), cache.canonicalize().unwrap());
        let key = pair.key().clone();
        let record = StoredRecord {
            id: "000000000001".parse().unwrap(),
            driver: DriverId::Docker,
            spec: SandboxSpec::new(RootFs::ContainerImage("alpine:3.22".into())),
            state: SandboxState::Ready,
            created_unix_ms: 1,
            expires_at_unix_ms: None,
            endpoint: None,
            manifest: None,
        };
        let record_id = record.id.clone();
        pair.repository().put(record).await.unwrap();
        assert!(manager.migration().await.unwrap().is_none());
        std::fs::write(cache.join("guest"), b"saved guest").unwrap();

        let fresh = context(root.path(), &state, &cache);
        let reopened = NativeDeploymentManager::from_ctx(&fresh).unwrap();
        let pair = DeploymentStoreProvider::open(&reopened, key.clone())
            .await
            .unwrap();
        assert_eq!(pair.key(), &key);
        let records = pair.repository().list().await.unwrap();
        assert_eq!(records.len(), 1);
        assert_eq!(records[0].id, record_id);
        pair.repository().remove(&record_id).await.unwrap();
        assert!(pair.repository().list().await.unwrap().is_empty());
        assert_eq!(std::fs::read(cache.join("guest")).unwrap(), b"saved guest");
        assert!(
            DeploymentStoreProvider::open(&reopened, HostIdentity::new([7; 32]))
                .await
                .is_err()
        );
        fresh.store(HostIdentity::new([8; 32]));
        assert!(NativeDeploymentManager::from_ctx(&fresh)
            .unwrap()
            .open()
            .await
            .is_err());
        let identity_file = root.path().join("registry/sandbox-hosts/local.toml");
        std::fs::remove_file(&identity_file).unwrap();
        let fresh = context(root.path(), &state, &cache);
        assert!(NativeDeploymentManager::from_ctx(&fresh)
            .unwrap()
            .open()
            .await
            .is_err());
        let registry_files = NativeFs::new(root.path().join("registry")).unwrap();
        assert!(FileHostRegistry::new(&fresh, registry_files)
            .local_identity(&fresh)
            .await
            .is_err());
        assert!(!identity_file.exists());
    });
}

#[test]
fn migration_preserves_existing_files_and_requires_the_same_roots() {
    crate::pool::block_on(async {
        let root = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
        let state = root.path().join("state");
        let cache = root.path().join("cache");
        std::fs::create_dir_all(state.join("records")).unwrap();
        std::fs::create_dir_all(state.join("workload-authority")).unwrap();
        std::fs::create_dir(&cache).unwrap();
        std::fs::write(state.join("records/guest.json"), b"legacy guest").unwrap();
        std::fs::write(
            state.join("workload-authority/selected.toml"),
            b"generation",
        )
        .unwrap();
        std::fs::write(cache.join("workload"), b"legacy upload").unwrap();

        let ctx = context(root.path(), &state, &cache);
        let manager = NativeDeploymentManager::from_ctx(&ctx).unwrap();
        assert!(manager
            .open()
            .await
            .err()
            .expect("migration required")
            .to_string()
            .contains("migrate-native-storage"));
        let approval = manager
            .migration()
            .await
            .unwrap()
            .expect("explicit migration");
        assert_eq!(approval.state_dir(), state.canonicalize().unwrap());
        assert_eq!(approval.cache_dir(), cache.canonicalize().unwrap());
        let other_cache = root.path().join("other-cache");
        let changed = context(root.path(), &state, &other_cache);
        assert!(NativeDeploymentManager::from_ctx(&changed)
            .unwrap()
            .migrate(&approval)
            .await
            .is_err());
        assert!(!root.path().join(ANCHOR).exists());

        manager.migrate(&approval).await.unwrap();
        manager.migrate(&approval).await.unwrap();
        let pair = manager.open().await.unwrap();
        assert_eq!(pair.key(), approval.identity());
        assert_eq!(
            std::fs::read(state.join("records/guest.json")).unwrap(),
            b"legacy guest"
        );
        assert_eq!(
            std::fs::read(state.join("workload-authority/selected.toml")).unwrap(),
            b"generation"
        );
        assert_eq!(
            std::fs::read(cache.join("workload")).unwrap(),
            b"legacy upload"
        );
    });
}

#[test]
fn only_pending_publication_can_restore_a_missing_role() {
    crate::pool::block_on(async {
        let root = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
        let state = root.path().join("state");
        let cache = root.path().join("cache");
        let ctx = context(root.path(), &state, &cache);
        let manager = NativeDeploymentManager::from_ctx(&ctx).unwrap();
        let identity = manager.open().await.unwrap().key().clone();

        let anchor = root.path().join(ANCHOR);
        let complete = std::fs::read_to_string(&anchor).unwrap();
        let pending = complete.replace("phase = \"complete\"", "phase = \"pending\"");
        assert_ne!(complete, pending);
        std::fs::write(&anchor, pending).unwrap();
        std::fs::remove_file(cache.join(CACHE_MARKER)).unwrap();
        assert_eq!(manager.open().await.unwrap().key(), &identity);
        assert_eq!(std::fs::read_to_string(&anchor).unwrap(), complete);

        std::fs::remove_file(cache.join(CACHE_MARKER)).unwrap();
        std::fs::remove_file(state.join(STATE_MARKER)).unwrap();
        let fresh = context(root.path(), &state, &cache);
        let manager = NativeDeploymentManager::from_ctx(&fresh).unwrap();
        assert!(manager.migration().await.is_err());
        assert!(manager.open().await.is_err());
        assert!(!cache.join(CACHE_MARKER).exists());
        assert!(!state.join(STATE_MARKER).exists());
    });
}

#[test]
fn opposite_role_marker_blocks_binding_without_a_registry_record() {
    crate::pool::block_on(async {
        let root = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
        let state = root.path().join("state");
        let cache = root.path().join("cache");
        let ctx = context(root.path(), &state, &cache);
        let manager = NativeDeploymentManager::from_ctx(&ctx).unwrap();
        manager.open().await.unwrap();
        std::fs::remove_file(root.path().join(ANCHOR)).unwrap();
        std::fs::remove_file(state.join(STATE_MARKER)).unwrap();
        let swapped = context(root.path(), &cache, &state);
        let manager = NativeDeploymentManager::from_ctx(&swapped).unwrap();
        assert!(manager.migration().await.is_err());
        assert!(manager.open().await.is_err());
        assert!(!root.path().join(ANCHOR).exists());
    });
}

#[test]
fn altered_paths_and_corrupt_markers_reject_without_replacement() {
    crate::pool::block_on(async {
        let root = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
        let state = root.path().join("state");
        let cache = root.path().join("cache");
        let ctx = context(root.path(), &state, &cache);
        let manager = NativeDeploymentManager::from_ctx(&ctx).unwrap();
        manager.open().await.unwrap();
        let foreign_cache = root.path().join("other-cache");
        std::fs::create_dir(&foreign_cache).unwrap();
        let changed = context(root.path(), &state, &foreign_cache);
        assert!(NativeDeploymentManager::from_ctx(&changed)
            .unwrap()
            .open()
            .await
            .is_err());
        assert!(!foreign_cache.join(CACHE_MARKER).exists());

        std::fs::write(cache.join(CACHE_MARKER), b"invalid = [").unwrap();
        assert!(manager.open().await.is_err());
        assert_eq!(
            std::fs::read(cache.join(CACHE_MARKER)).unwrap(),
            b"invalid = ["
        );
    });
}

#[test]
fn concurrent_initialization_leaves_one_complete_binding() {
    crate::pool::block_on(async {
        let root = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
        let state = root.path().join("state");
        let cache = root.path().join("cache");
        let first = context(root.path(), &state, &cache);
        let second = context(root.path(), &state, &cache);
        let first = NativeDeploymentManager::from_ctx(&first).unwrap();
        let second = NativeDeploymentManager::from_ctx(&second).unwrap();
        let (a, b) = futures::join!(first.open(), second.open());
        assert!(
            a.is_ok() || b.is_ok(),
            "one initializer must acquire the binding lock"
        );
        let identity = open_fixture(&context(root.path(), &state, &cache))
            .await
            .key()
            .clone();
        for opened in [a, b].into_iter().flatten() {
            assert_eq!(opened.key(), &identity);
        }
        let (a, b) = futures::join!(first.open(), second.open());
        assert_eq!(a.unwrap().key(), &identity);
        assert_eq!(b.unwrap().key(), &identity);
    });
}

#[test]
fn migration_rejects_legacy_enrollment_with_a_different_identity() {
    crate::pool::block_on(async {
        let root = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
        let state = root.path().join("state");
        let cache = root.path().join("cache");
        let registry = root.path().join("registry");
        std::fs::create_dir(&state).unwrap();
        std::fs::create_dir(&registry).unwrap();
        let ctx = context(root.path(), &state, &cache);
        let configured = FileHostRegistry::new(&ctx, NativeFs::new(&registry).unwrap())
            .local_identity(&ctx)
            .await
            .unwrap();
        let legacy = FileHostRegistry::new(&ctx, NativeFs::new(&state).unwrap())
            .local_identity(&ctx)
            .await
            .unwrap();
        assert_ne!(configured, legacy);
        let old_file = state.join("sandbox-hosts/local.toml");
        let old_record = std::fs::read(&old_file).unwrap();

        let manager = NativeDeploymentManager::from_ctx(&ctx).unwrap();
        let error = manager
            .migration()
            .await
            .err()
            .expect("reject the legacy enrollment");
        assert!(error
            .to_string()
            .contains("saved enrollment identity differs"));
        assert!(manager.open().await.is_err());
        assert!(!root.path().join(ANCHOR).exists());
        assert!(!state.join(STATE_MARKER).exists());
        assert!(!cache.join(CACHE_MARKER).exists());
        assert_eq!(std::fs::read(old_file).unwrap(), old_record);
    });
}
