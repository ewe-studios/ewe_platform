//! Verify injected staging through the native control listener and RPC client.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use foundation_context::Ctx;
use foundation_http::ShutdownSignal;
use foundation_nativeapis::native::vfs::NativeFs;
use foundation_nativeapis::shared::vfs::{
    AsyncVfsDirectory as _, AsyncVfsFileSystem as _, MemoryFs,
};
use foundation_sandbox::native::artifacts::sha256_hex;
use foundation_sandbox::native::host::native_host_file_system;
use foundation_sandbox::native::serve::start_bound;
use foundation_sandbox::native::workload_receive::NativeWorkloads;
use foundation_sandbox::shared::control::testing::{in_memory_connector, ScriptedSlave, SimDriver};
use foundation_sandbox::shared::control::{
    ManagerConfig, MemoryRecordStore, SandboxManager, SandboxProvider, SandboxRpcClient,
};
use foundation_sandbox::shared::error::{SandboxError, SandboxResult};
use foundation_sandbox::shared::guest_deploy::{
    GuestBundleMembers, WorkloadActivationEvent, WorkloadReceipt, WorkloadResult, WorkloadStream,
    WorkloadUpload,
};
use foundation_sandbox::shared::host::{HostConfig, SandboxHost};
use foundation_sandbox::shared::ids::{DriverId, SandboxId};
use foundation_sandbox::shared::limits::ArtifactLimits;
use foundation_sandbox::shared::listen::ListenAddress;
use foundation_sandbox::shared::spec::RootFs;
use futures::StreamExt as _;

use super::{bind_control, ConnectAddr, ServeConfig, SocketPath};

#[test]
fn native_listener_stages_in_injected_memory_and_materializes_only_for_the_driver() {
    let _serial = crate::control::support::serial();
    super::with_watchdog(|| {
        let ctx = super::ctx(1739);
        let root = FixtureDirectory(std::env::temp_dir().join(format!(
            "ewe-injected-staging-{}",
            SandboxId::generate(&ctx)
        )));
        let native = root.0.join("cache");
        std::fs::create_dir_all(&native).unwrap();
        ctx.store(SandboxHost::native(HostConfig {
            state_dir: root.0.clone(),
            cache_dir: native.clone(),
            registry_dir: root.0.join("registry"),
            ..HostConfig::default()
        }));
        ctx.store(native_host_file_system().unwrap());
        let memory = Arc::new(MemoryFs::new(ctx.clone()));
        ctx.store(
            NativeWorkloads::new(NativeFs::new(&native).unwrap(), ArtifactLimits::default())
                .with_staging(Arc::clone(&memory)),
        );

        let slave = Arc::new(ScriptedSlave::new());
        let driver = Arc::new(SimDriver::new(DriverId::Firecracker));
        slave.with_shutdown_exit(driver.substrate());
        let manager = Arc::new(SandboxManager::new(
            ctx.clone(),
            vec![driver.clone()],
            in_memory_connector(slave),
            Arc::new(MemoryRecordStore::default()),
            ManagerConfig::default(),
        ));
        let socket = SocketPath::new("injected-workload");
        let shutdown = Arc::new(ShutdownSignal::new());
        let bound = bind_control(
            &ListenAddress::Unix {
                path: socket.0.clone(),
            },
            Arc::clone(&shutdown),
            &ServeConfig::default(),
        )
        .unwrap();
        let limits = super::client_limits();
        let client = SandboxRpcClient::connect(
            ctx.clone(),
            ConnectAddr::Unix(socket.0.clone()),
            limits.clone(),
        )
        .unwrap();
        crate::pool::block_on(crate::native_storage::bind_fixture(&ctx));
        let done = start_bound(ctx.clone(), manager, bound, None, limits).unwrap();
        crate::pool::block_on(async {
            exercise_staging(&ctx, &client, &driver, &memory, &native).await;
            drop(client);
            shutdown.turn_on();
            done.await.unwrap();
        });
    });
}

async fn exercise_staging(
    ctx: &Ctx,
    client: &SandboxRpcClient,
    driver: &SimDriver,
    memory: &MemoryFs,
    native: &Path,
) {
    let (mut upload, _) = input("interrupted").await;
    let begin = upload.next().await.unwrap();
    let Some(WorkloadUpload::Chunk(mut bytes)) = upload.next().await else {
        panic!("send part of the archive before interruption");
    };
    bytes.truncate(bytes.len() / 2);
    let interrupted = futures::stream::iter([begin, WorkloadUpload::Chunk(bytes)]);
    assert!(client
        .workload_stage(Box::pin(interrupted), None)
        .await
        .is_err());
    wait_for_cleanup(ctx, memory, native, 0).await;
    let (upload, members) = input("delivered").await;
    let receipt = client.workload_stage(upload, None).await.unwrap();
    let staged = entry_names(memory).await;
    assert_eq!(staged.len(), 1);
    assert_eq!(native_staging_count(native), 0);
    assert_eq!(driver.launch_calls(), 0);
    let prefix = &staged[0];
    for (name, expected) in [("guest.ext4", &members.disk), ("vmlinux", &members.kernel)] {
        let bytes = memory
            .read_file_async(format!("/{prefix}/{name}"))
            .await
            .unwrap();
        assert_eq!(sha256_hex(&bytes), expected.sha256);
    }

    let result = activation(client, receipt).await.unwrap();
    let spec = driver.launch_spec().unwrap();
    let RootFs::Ext4Image(disk) = spec.rootfs else {
        panic!("use the verified native guest disk");
    };
    // The native filesystem resolves the macOS temporary directory link.
    let cache = native.canonicalize().expect("resolve the native cache");
    assert!(disk.starts_with(cache));
    assert_eq!(
        sha256_hex(&std::fs::read(&disk).unwrap()),
        members.disk.sha256
    );
    assert_eq!(
        sha256_hex(&std::fs::read(disk.with_file_name("vmlinux")).unwrap()),
        members.kernel.sha256
    );
    client.stop(result.id).await.unwrap();
    wait_for_cleanup(ctx, memory, native, 1).await;

    driver.set_launch_error(SandboxError::HostNotConfigured);
    let (upload, _) = input("failed-launch").await;
    let receipt = client.workload_stage(upload, None).await.unwrap();
    let launches = driver.launch_calls();
    assert!(activation(client, receipt).await.is_err());
    assert!(
        driver.launch_calls() > launches,
        "materialization succeeds before the driver fails"
    );
    wait_for_cleanup(ctx, memory, native, 1).await;
    assert!(client.list().await.unwrap().is_empty());
}

async fn input(name: &str) -> (WorkloadStream, GuestBundleMembers) {
    let mut upload = crate::workload_receive::guest_upload();
    let Some(WorkloadUpload::Begin(mut begin)) = upload.next().await else {
        panic!("send the verification header first");
    };
    begin.requirements.name = name.parse().unwrap();
    let members = begin.manifest.guest.clone().unwrap();
    (
        Box::pin(futures::stream::iter([WorkloadUpload::Begin(begin)]).chain(upload)),
        members,
    )
}

async fn activation(
    client: &SandboxRpcClient,
    receipt: WorkloadReceipt,
) -> SandboxResult<WorkloadResult> {
    let mut stream = client.workload_activate(receipt, None).await?;
    while let Some(event) = stream.next().await {
        if let WorkloadActivationEvent::Ready(result) = event? {
            return Ok(result);
        }
    }
    Err(SandboxError::StreamLost.into())
}

fn native_staging_count(native: &Path) -> usize {
    native
        .read_dir()
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .filter(|name| name != ".native-storage-cache.toml" && name != ".native-storage.lock")
        .count()
}

async fn entry_names(memory: &MemoryFs) -> Vec<String> {
    memory
        .open_directory_async("/".to_owned())
        .await
        .unwrap()
        .list_async()
        .await
        .unwrap()
        .into_iter()
        .map(|entry| entry.name)
        .collect()
}

async fn wait_for_cleanup(ctx: &Ctx, memory: &MemoryFs, native: &Path, native_count: usize) {
    let clock = ctx.clock();
    let until = clock.now() + Duration::from_secs(2);
    loop {
        if entry_names(memory).await.is_empty() && native_staging_count(native) == native_count {
            return;
        }
        assert!(
            clock.now() < until,
            "the partial transfer or failed activation retains files"
        );
        ctx.timer()
            .sleep_until(ctx.clone(), clock.now() + Duration::from_millis(10))
            .await;
    }
}

struct FixtureDirectory(PathBuf);

impl Drop for FixtureDirectory {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
