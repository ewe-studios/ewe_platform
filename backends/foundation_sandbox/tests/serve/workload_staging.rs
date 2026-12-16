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

/// See [Deploy a workload to a named host](../../docs/guides/how-to-deploy-a-remote-workload.md).
#[test]
fn native_receipt_status_is_read_only_across_stop_and_listener_restart() {
    use foundation_sandbox::native::storage::NativeDeploymentStore;
    use foundation_sandbox::shared::guest_deploy::WorkloadStatus;
    use foundation_sandbox::shared::Secret;
    use foundation_storage::DeploymentStore as _;

    let _serial = crate::control::support::serial();
    super::with_watchdog(|| {
        let ctx = super::ctx(1740);
        let root = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
        ctx.store(SandboxHost::native(HostConfig {
            state_dir: root.path().join("state"),
            cache_dir: root.path().join("cache"),
            registry_dir: root.path().join("registry"),
            ..HostConfig::default()
        }));
        ctx.store(native_host_file_system().unwrap());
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
        let start =
            |ctx: &Ctx,
             socket: &SocketPath,
             token: Option<Secret>,
             limits: foundation_sandbox::shared::limits::SandboxLimits| {
                let shutdown = Arc::new(ShutdownSignal::new());
                let bound = bind_control(
                    &ListenAddress::Unix {
                        path: socket.0.clone(),
                    },
                    Arc::clone(&shutdown),
                    &ServeConfig::default(),
                )
                .unwrap();
                let client = SandboxRpcClient::connect(
                    ctx.clone(),
                    ConnectAddr::Unix(socket.0.clone()),
                    limits.clone(),
                )
                .unwrap();
                let client = if let Some(token) = &token {
                    client.with_token(token.clone())
                } else {
                    client
                };
                let done = start_bound(ctx.clone(), manager.clone(), bound, token, limits).unwrap();
                (client, shutdown, done)
            };
        let socket = SocketPath::new("receipt-status");
        let reopened_socket = SocketPath::new("receipt-reopen");
        crate::pool::block_on(async {
            crate::native_storage::bind_fixture(&ctx).await;
            let limits = super::client_limits();
            let (client, shutdown, done) = start(&ctx, &socket, None, limits.clone());
            let history = root.path().join("state/records/workload-receipts-v1");
            assert!(client
                .workload_status(WorkloadReceipt { id: "0".repeat(32) })
                .await
                .is_err());
            assert!(!history.exists());
            let (upload, _) = input("receipt-active").await;
            let receipt = client.workload_stage(upload, None).await.unwrap();
            assert_eq!(
                client.workload_status(receipt.clone()).await.unwrap(),
                WorkloadStatus::Pending
            );
            assert_eq!(driver.launch_calls(), 0);
            let result = activation(&client, receipt.clone()).await.unwrap();
            assert_eq!(
                client.workload_status(receipt.clone()).await.unwrap(),
                WorkloadStatus::Ready(result.clone())
            );
            assert!(activation(&client, receipt.clone()).await.is_err());
            client.stop(result.id.clone()).await.unwrap();
            assert_eq!(
                client.workload_status(receipt.clone()).await.unwrap(),
                WorkloadStatus::Inactive(result.clone())
            );
            let (upload, _) = input("receipt-unclaimed").await;
            let unclaimed = client.workload_stage(upload, None).await.unwrap();
            driver.set_launch_error(SandboxError::HostNotConfigured);
            let (upload, _) = input("receipt-failed").await;
            let failed = client.workload_stage(upload, None).await.unwrap();
            assert!(activation(&client, failed.clone()).await.is_err());
            assert_eq!(
                client.workload_status(failed.clone()).await.unwrap(),
                WorkloadStatus::Failed
            );
            let launches = driver.launch_calls();
            assert_eq!(launches, 2);
            drop(client);
            shutdown.turn_on();
            done.await.unwrap();

            // Simulate interruption after the selection commits and before the
            // terminal observer writes its result. Keep the receipt and candidate records.
            let final_record =
                history.join(format!("{}-final.toml", sha256_hex(receipt.id.as_bytes())));
            std::fs::remove_file(final_record).unwrap();
            let fresh = ctx.fork();
            crate::native_storage::bind_fixture(&fresh).await;
            let (client, shutdown, done) = start(&fresh, &reopened_socket, None, limits.clone());
            for _ in 0..2 {
                assert_eq!(
                    client.workload_status(receipt.clone()).await.unwrap(),
                    WorkloadStatus::Inactive(result.clone())
                );
            }
            assert!(activation(&client, receipt.clone()).await.is_err());
            assert!(NativeDeploymentStore::from_ctx(&fresh)
                .unwrap()
                .repository()
                .reserve_workload_receipt(&receipt.id)
                .await
                .is_err());
            assert_eq!(
                client.workload_status(unclaimed.clone()).await.unwrap(),
                WorkloadStatus::Expired
            );
            assert!(activation(&client, unclaimed.clone()).await.is_err());
            assert!(NativeDeploymentStore::from_ctx(&fresh)
                .unwrap()
                .repository()
                .reserve_workload_receipt(&unclaimed.id)
                .await
                .is_err());
            let foreign_socket = SocketPath::new("receipt-foreign");
            let (foreign, foreign_shutdown, foreign_done) = start(
                &fresh,
                &foreign_socket,
                Some(Secret::new("different-owner")),
                limits.clone(),
            );
            assert!(foreign.list().await.is_ok());
            assert!(foreign.workload_status(receipt).await.is_err());
            drop(foreign);
            foreign_shutdown.turn_on();
            foreign_done.await.unwrap();
            assert_eq!(
                client.workload_status(failed.clone()).await.unwrap(),
                WorkloadStatus::Failed
            );
            assert!(activation(&client, failed.clone()).await.is_err());
            assert!(NativeDeploymentStore::from_ctx(&fresh)
                .unwrap()
                .repository()
                .reserve_workload_receipt(&failed.id)
                .await
                .is_err());
            let expiry_socket = SocketPath::new("receipt-expiry");
            let expiry = Duration::from_millis(250);
            let (expiring, expiry_shutdown, expiry_done) = start(
                &fresh,
                &expiry_socket,
                None,
                limits.with_upload_idle_timeout(expiry),
            );
            let (upload, _) = input("receipt-expired").await;
            let expired = expiring.workload_stage(upload, None).await.unwrap();
            fresh
                .timer()
                .sleep_until(fresh.clone(), fresh.clock().now() + expiry)
                .await;
            assert_eq!(
                expiring.workload_status(expired.clone()).await.unwrap(),
                WorkloadStatus::Expired
            );
            assert!(activation(&expiring, expired.clone()).await.is_err());
            assert!(NativeDeploymentStore::from_ctx(&fresh)
                .unwrap()
                .repository()
                .reserve_workload_receipt(&expired.id)
                .await
                .is_err());
            drop(expiring);
            expiry_shutdown.turn_on();
            expiry_done.await.unwrap();
            assert_eq!(driver.launch_calls(), launches);
            drop(client);
            shutdown.turn_on();
            done.await.unwrap();
        });
    });
}

/// See [Deploy a workload to a named host](../../docs/guides/how-to-deploy-a-remote-workload.md).
#[test]
fn replacing_program_in_same_sandbox_keeps_receipt_status_specific_to_program() {
    use foundation_sandbox::shared::spec::GuestArch;

    let _serial = crate::control::support::serial();
    super::with_watchdog(|| {
        let ctx = super::ctx(2578);
        let root = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
        ctx.store(SandboxHost::native(HostConfig {
            state_dir: root.path().join("state"),
            cache_dir: root.path().join("cache"),
            registry_dir: root.path().join("registry"),
            ..HostConfig::default()
        }));
        ctx.store(native_host_file_system().unwrap());
        let slave = Arc::new(ScriptedSlave::new());
        slave.with_info_arch(GuestArch::host());
        let driver = SimDriver::new(DriverId::Firecracker);
        slave.with_shutdown_exit(driver.substrate());
        let manager = super::manager(&ctx, driver, Arc::clone(&slave));
        let socket = SocketPath::new("receipt-program");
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
        crate::pool::block_on(async {
            crate::native_storage::bind_fixture(&ctx).await;
            let done = start_bound(ctx.clone(), manager, bound, None, limits).unwrap();
            check_program_receipt_status(&client, &slave).await;
            drop(client);
            shutdown.turn_on();
            done.await.unwrap();
        });
    });
}

async fn check_program_receipt_status(client: &SandboxRpcClient, slave: &ScriptedSlave) {
    use foundation_sandbox::shared::control::testing::SlaveCall;
    use foundation_sandbox::shared::guest_deploy::WorkloadStatus;
    use foundation_sandbox::shared::rpc::messages::ExecEventKind;

    let (upload, _) = input("program-receipt").await;
    let guest = client.workload_stage(upload, None).await.unwrap();
    let guest = activation(client, guest).await.unwrap();
    let mut programs = Vec::new();
    for value in ["first", "second"] {
        // Directory creation succeeds before the program start.
        slave.with_exec_events(vec![
            ExecEventKind::Started { pid: 1 },
            ExecEventKind::Exit {
                code: Some(0),
                signal: None,
            },
        ]);
        slave.with_gated_exec(
            vec![ExecEventKind::Started { pid: 2 }],
            ExecEventKind::Exit {
                code: None,
                signal: Some(15),
            },
        );
        let receipt = client
            .workload_stage(program_upload(value), None)
            .await
            .unwrap();
        let result = activation(client, receipt.clone()).await.unwrap();
        assert_eq!(result.id, guest.id);
        assert_eq!(
            client.workload_status(receipt.clone()).await.unwrap(),
            WorkloadStatus::Ready(result.clone())
        );
        programs.push((receipt, result));
    }
    let (older, first) = programs.remove(0);
    let (current, second) = programs.remove(0);
    assert_ne!(older, current);
    let exec_calls = || {
        slave
            .calls()
            .into_iter()
            .filter(|call| matches!(call, SlaveCall::Exec { .. }))
            .count()
    };
    let before = exec_calls();
    for _ in 0..2 {
        assert_eq!(
            client.workload_status(older.clone()).await.unwrap(),
            WorkloadStatus::Inactive(first.clone())
        );
        assert_eq!(
            client.workload_status(current.clone()).await.unwrap(),
            WorkloadStatus::Ready(second.clone())
        );
    }
    assert!(activation(client, older).await.is_err());
    assert_eq!(exec_calls(), before);
    client.stop(guest.id).await.unwrap();
}

fn program_upload(value: &str) -> WorkloadStream {
    use flate2::{write::GzEncoder, Compression};
    use foundation_sandbox::shared::guest_deploy::{
        WorkloadBegin, WorkloadKind, WorkloadManifest, WorkloadRequirements,
    };
    use foundation_sandbox::shared::spec::{FirecrackerLaunch, GuestArch};

    let recipe = format!("FROM image:ewe/alpine:3.22.8\nCMD [\"/bin/echo\",\"{value}\"]\n");
    let manifest = WorkloadManifest {
        sandboxfile_sha256: sha256_hex(recipe.as_bytes()),
        startup: vec!["/bin/echo".to_string(), value.to_string()],
        service_port: None,
        guest: None,
        worker: None,
    };
    let mut archive = tar::Builder::new(GzEncoder::new(Vec::new(), Compression::fast()));
    let encoded_manifest = serde_json::to_vec(&manifest).unwrap();
    for (name, body) in [
        ("Sandboxfile", recipe.as_bytes()),
        ("manifest.json", encoded_manifest.as_slice()),
    ] {
        let mut header = tar::Header::new_ustar();
        header.set_size(u64::try_from(body.len()).unwrap());
        header.set_mode(0o600);
        header.set_cksum();
        archive.append_data(&mut header, name, body).unwrap();
    }
    let bytes = archive.into_inner().unwrap().finish().unwrap();
    let begin = WorkloadBegin {
        requirements: WorkloadRequirements {
            name: "program-receipt".parse().unwrap(),
            kind: WorkloadKind::Program {
                arch: GuestArch::host(),
            },
            firecracker_launch: FirecrackerLaunch::HostDefault,
            expected_id: None,
            runtime: None,
            preset: None,
        },
        manifest,
        sha256: sha256_hex(&bytes),
        length: u64::try_from(bytes.len()).unwrap(),
    };
    Box::pin(futures::stream::iter([
        WorkloadUpload::Begin(begin),
        WorkloadUpload::Chunk(bytes),
    ]))
}
