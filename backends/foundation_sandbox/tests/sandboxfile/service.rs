//! Verify service-owned builds across a disconnected control client.

use std::io::Write as _;

use futures::StreamExt as _;
use std::sync::Arc;
use std::time::Duration;

use flate2::{write::GzEncoder, Compression};
use foundation_context::Ctx;
use foundation_http::ShutdownSignal;
use foundation_sandbox::native::artifacts::sha256_hex;
use foundation_sandbox::native::connect::ConnectAddr;
use foundation_sandbox::native::serve::{bind_control, start_bound, ServeConfig};
use foundation_sandbox::shared::control::testing::{in_memory_connector, SlaveCall};
use foundation_sandbox::shared::control::{
    ManagerConfig, MemoryRecordStore, SandboxManager, SandboxProvider, SandboxRpcClient,
};
use foundation_sandbox::shared::driver::SandboxDriver;
use foundation_sandbox::shared::error::SandboxError;
use foundation_sandbox::shared::guest_deploy::{
    WorkloadBegin, WorkloadKind, WorkloadManifest, WorkloadRequirements,
};
use foundation_sandbox::shared::limits::SandboxLimits;
use foundation_sandbox::shared::listen::ListenAddress;
use foundation_sandbox::shared::rpc::image_build::{
    ImageBuildBegin, ImageBuildEvent, ImageBuildOperation, ImageBuildUpload,
};
use foundation_sandbox::shared::rpc::messages::{ExecEventKind, ExecSignalRequest};
use foundation_sandbox::shared::spec::{FirecrackerLaunch, GuestArch};
use foundation_sandbox::shared::Secret;

use super::support::{base_name, one_step, Harness};

/// [Build an image on the sandbox control host](../../docs/guides/how-to-build-images-on-a-sandbox-host.md).
#[test]
#[allow(clippy::too_many_lines, reason = "One live listener lifecycle covers admission through restart")]
fn service_owned_image_build_reconnects_and_denies_the_foreign_caller() {
    let _serial = crate::control::support::serial();
    let harness = Harness::new("service-owned-build");
    harness.ctx.store(harness.host.clone());
    crate::pool::block_on(crate::native_storage::bind_fixture(&harness.ctx));
    harness.base(&base_name());
    harness.slave.with_gated_exec(
        vec![ExecEventKind::Started { pid: 7 }],
        ExecEventKind::Exit {
            code: Some(0),
            signal: None,
        },
    );
    let ctx = harness.ctx.clone();
    let provider = Arc::new(SandboxManager::new(
        ctx.clone(),
        vec![Arc::clone(&harness.driver) as Arc<dyn SandboxDriver>],
        in_memory_connector(Arc::clone(&harness.slave)),
        Arc::new(MemoryRecordStore::new()),
        ManagerConfig::default(),
    ));
    let socket = std::env::temp_dir().join(format!("ewe-img-{}.sock", std::process::id()));
    let owner_shutdown = Arc::new(ShutdownSignal::new());
    let owner_bound = bind_control(
        &ListenAddress::Unix {
            path: socket.clone(),
        },
        Arc::clone(&owner_shutdown),
        &ServeConfig::default(),
    )
    .unwrap();
    let foreign_shutdown = Arc::new(ShutdownSignal::new());
    let foreign_bound = bind_control(
        &ListenAddress::Tcp {
            addr: "127.0.0.1:0".parse().unwrap(),
        },
        Arc::clone(&foreign_shutdown),
        &ServeConfig::default(),
    )
    .unwrap();
    let foreign_addr = foreign_bound.local_addr().unwrap();
    let limits = SandboxLimits::default();
    let foreign_token = Secret::from_bearer(Some("Bearer other-fixture-owner")).unwrap();
    let owner_done = start_bound(
        ctx.clone(),
        provider.clone(),
        owner_bound,
        None,
        limits.clone(),
    )
    .unwrap();
    let foreign_done = start_bound(
        ctx.clone(),
        provider.clone(),
        foreign_bound,
        Some(foreign_token.clone()),
        limits.clone(),
    )
    .unwrap();
    let owner_client = || {
        SandboxRpcClient::connect(
            ctx.clone(),
            ConnectAddr::Unix(socket.clone()),
            limits.clone(),
        )
        .unwrap()
    };
    let foreign = SandboxRpcClient::connect(
        ctx.clone(),
        ConnectAddr::Tcp {
            host: foreign_addr.ip().to_string(),
            port: foreign_addr.port(),
        },
        limits.clone(),
    )
    .unwrap()
    .with_token(foreign_token);
    let operation = ImageBuildOperation {
        id: "ae".repeat(16),
    };
    crate::pool::block_on(async {
        let owner = owner_client();
        let malformed = ImageBuildOperation {
            id: "ab".repeat(16),
        };
        assert!(owner
            .submit_image_build(
                upload(&malformed, &one_step("RUN malformed")).skip(1),
                Some(5),
            )
            .await
            .is_err());
        assert_eq!(
            read_error(&owner, malformed).await,
            foundation_connectrpc::Code::NotFound
        );
        let incomplete = ImageBuildOperation {
            id: "bf".repeat(16),
        };
        assert!(owner
            .submit_image_build(
                upload(&incomplete, &one_step("RUN incomplete")).take(1),
                Some(5),
            )
            .await
            .is_err());
        assert_eq!(
            read_error(&owner, incomplete).await,
            foundation_connectrpc::Code::NotFound
        );
        let accepted = owner
            .submit_image_build(
                upload(&operation, &one_step("RUN release")),
                Some(5),
            )
            .await
            .unwrap();
        assert_eq!(accepted, operation);
        let mut progress = owner
            .read_image_build(operation.clone(), Some(Duration::from_secs(5)))
            .await
            .unwrap();
        assert_eq!(
            progress.receive().await.unwrap(),
            Some(ImageBuildEvent::Running)
        );
        drop(progress);
        drop(owner);

        assert!(matches!(
            read_error(&foreign, operation.clone()).await,
            foundation_connectrpc::Code::PermissionDenied
                | foundation_connectrpc::Code::Unauthenticated
        ));
        assert!(matches!(
            foreign
                .cancel_image_build(operation.clone())
                .await
                .unwrap_err()
                .current_context(),
            SandboxError::Unauthorized
        ));
        assert!(matches!(
            foreign
                .submit_image_build(upload(&operation, &one_step("RUN release")), Some(5))
                .await
                .unwrap_err()
                .current_context(),
            SandboxError::Unauthorized
        ));
        let owner = owner_client();
        let duplicate = owner
            .submit_image_build(
                upload(&operation, &one_step("RUN release")),
                Some(5),
            )
            .await
            .unwrap();
        assert_eq!(duplicate, operation);
        assert!(matches!(
            owner
                .submit_image_build(
                    upload(&operation, &one_step("RUN changed")),
                    Some(5)
                )
                .await
                .unwrap_err()
                .current_context(),
            SandboxError::InvalidSpec { .. }
        ));
        let exec_id = wait_for_exec(&harness).await;
        let sandboxes = provider.list().await.unwrap();
        assert_eq!(sandboxes.len(), 1);
        let handle = provider
            .get(sandboxes[0].id.parse().unwrap())
            .await
            .unwrap();
        handle
            .calls()
            .exec_signal(ExecSignalRequest { exec_id, signal: 0 })
            .await
            .unwrap();
        let result = read_completed(&owner, &operation).await;
        assert!(matches!(result, ImageBuildEvent::Ready { .. }));
        assert_eq!(read_completed(&owner_client(), &operation).await, result);
        assert_eq!(harness.driver.launch_calls(), 1);
        let cancellation = ImageBuildOperation {
            id: "ca".repeat(16),
        };
        harness.slave.with_gated_exec(
            vec![ExecEventKind::Started { pid: 8 }],
            ExecEventKind::Exit {
                code: Some(0),
                signal: None,
            },
        );
        owner
            .submit_image_build(
                upload(&cancellation, &one_step("RUN cancel")),
                Some(5),
            )
            .await
            .unwrap();
        assert_eq!(
            owner
                .cancel_image_build(cancellation.clone())
                .await
                .unwrap(),
            ImageBuildEvent::Cancelled
        );
        assert_eq!(
            read_completed(&owner, &cancellation).await,
            ImageBuildEvent::Cancelled
        );
        assert!(
            std::fs::read_dir(&harness.cache).unwrap().all(|entry| {
                !entry
                    .unwrap()
                    .file_name()
                    .to_string_lossy()
                    .starts_with("image-build-")
            }),
            "the accepted operations release their extracted workspace"
        );
        owner_shutdown.turn_on();
        foreign_shutdown.turn_on();
        owner_done.await.unwrap();
        foreign_done.await.unwrap();
        let restarted = Arc::new(ShutdownSignal::new());
        let bound = bind_control(
            &ListenAddress::Unix {
                path: socket.clone(),
            },
            Arc::clone(&restarted),
            &ServeConfig::default(),
        )
        .unwrap();
        let restart_ctx = ctx.fork();
        restart_ctx.store(
            foundation_sandbox::native::images::build::ImageBuildServiceLimits::default()
                .with_execution(Duration::ZERO),
        );
        let done = start_bound(restart_ctx, provider.clone(), bound, None, limits.clone()).unwrap();
        let owner = owner_client();
        assert_eq!(read_completed(&owner, &operation).await, result);
        let timed = ImageBuildOperation {
            id: "de".repeat(16),
        };
        harness.slave.with_gated_exec(
            vec![ExecEventKind::Started { pid: 9 }],
            ExecEventKind::Exit {
                code: Some(0),
                signal: None,
            },
        );
        owner
            .submit_image_build(
                upload(&timed, &one_step("RUN time-limit")),
                Some(5),
            )
            .await
            .unwrap();
        assert_eq!(
            read_completed(&owner, &timed).await,
            ImageBuildEvent::TimedOut
        );
        restarted.turn_on();
        done.await.unwrap();
    });
}

fn upload(
    operation: &ImageBuildOperation,
    recipe: &str,
) -> impl futures::Stream<Item = ImageBuildUpload> + Send + 'static {
    let manifest = WorkloadManifest {
        sandboxfile_sha256: sha256_hex(recipe.as_bytes()),
        startup: Vec::new(),
        service_port: None,
        guest: None,
        worker: None,
    };
    let mut archive = tar::Builder::new(GzEncoder::new(Vec::new(), Compression::fast()));
    let manifest_bytes = serde_json::to_vec(&manifest).unwrap();
    for (name, bytes) in [
        ("Sandboxfile", recipe.as_bytes()),
        ("manifest.json", &manifest_bytes),
    ] {
        let mut header = tar::Header::new_ustar();
        header.set_size(bytes.len() as u64);
        header.set_mode(0o644);
        header.set_cksum();
        archive.append_data(&mut header, name, bytes).unwrap();
    }
    let mut encoder = archive.into_inner().unwrap();
    encoder.flush().unwrap();
    let bytes = encoder.finish().unwrap();
    let begin = ImageBuildBegin {
        operation: operation.clone(),
        context: WorkloadBegin {
            requirements: WorkloadRequirements {
                name: "accepted-image".parse().unwrap(),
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
            length: bytes.len() as u64,
        },
    };
    futures::stream::iter([
        ImageBuildUpload::Begin(begin),
        ImageBuildUpload::Chunk(bytes),
    ])
}

async fn wait_for_exec(harness: &Harness) -> String {
    let ctx = Ctx::host();
    // Bound the wait even if a failure prevents the service from starting the step.
    for _ in 0..250 {
        if let Some(id) = harness
            .slave
            .calls()
            .into_iter()
            .find_map(|call| match call {
                SlaveCall::Exec { exec_id, .. } => Some(exec_id),
                _ => None,
            })
        {
            return id;
        }
        foundation_context::timer::sleep_for(Duration::from_millis(20), &ctx).await;
    }
    panic!("the accepted image build did not start its command");
}

async fn read_completed(
    client: &SandboxRpcClient,
    operation: &ImageBuildOperation,
) -> ImageBuildEvent {
    let mut stream = client
        .read_image_build(operation.clone(), Some(Duration::from_secs(5)))
        .await
        .unwrap();
    while let Some(event) = stream.receive().await.unwrap() {
        if event != ImageBuildEvent::Running {
            return event;
        }
    }
    panic!("the service ended the stream without a build result");
}

async fn read_error(
    client: &SandboxRpcClient,
    operation: ImageBuildOperation,
) -> foundation_connectrpc::Code {
    match client
        .read_image_build(operation, Some(Duration::from_secs(5)))
        .await
    {
        Ok(mut stream) => stream.receive().await.unwrap_err().current_context().code(),
        Err(error) => error.current_context().to_connect(1024).code(),
    }
}
