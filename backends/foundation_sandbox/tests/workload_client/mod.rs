//! Proves the transfer boundary with separate virtual filesystems.
//!
//! The [remote deployment guide](../../docs/guides/how-to-deploy-a-remote-workload.md)
//! describes the separate acceptance test that boots a real guest.

mod transport;

use std::sync::Arc;

use foundation_connectrpc::{Code, ConnectError};
use foundation_context::Ctx;
use foundation_errstacks::ErrorTrace;
use foundation_nativeapis::shared::vfs::{AsyncVfsFileSystem, MemoryFs};
use foundation_sandbox::native::workload::{
    DeployFiles, DeployInput, DeployRequest, deploy, prepare_upload,
};
use foundation_sandbox::native::workload_receive::stage_workload;
use foundation_sandbox::shared::guest_deploy::{
    GuestBundleTarget, WorkloadKind, WorkloadRequirements, WorkloadUpload,
};
use foundation_sandbox::shared::ids::DriverId;
use foundation_sandbox::shared::limits::{ArtifactLimits, SandboxLimits};
use foundation_sandbox::shared::spec::GuestArch;
use futures::StreamExt as _;
use sha2::{Digest as _, Sha256};

#[test]
fn guest_transfer_does_not_need_a_shared_filesystem() {
    crate::pool::block_on(async {
        let ctx = Ctx::host();
        ctx.store(foundation_core::env::system(&ctx).expect("create host effects"));
        let source = Arc::new(MemoryFs::new(ctx.clone()));
        let staging = Arc::new(MemoryFs::new(ctx.clone()));
        let execution_host = Arc::new(MemoryFs::new(ctx.clone()));
        source.mkdir_async("/client".into()).await.unwrap();
        let mut disk = vec![0x33; 4096];
        disk[1080..1082].copy_from_slice(&[0x53, 0xef]);
        let mut kernel = vec![0x55; 2048];
        kernel[..6].copy_from_slice(b"\x7fELF\x02\x01");
        kernel[18..20].copy_from_slice(&[62, 0]);
        source
            .write_file_async("/client/guest.ext4".into(), disk.clone())
            .await
            .unwrap();
        source
            .write_file_async("/client/vmlinux".into(), kernel.clone())
            .await
            .unwrap();
        source
            .write_file_async(
                "/client/Sandboxfile".into(),
                b"FROM image:ewe/alpine:3.22.8\nCMD [\"/bin/echo\",\"ready\"]\nEXPOSE 8080\n"
                    .to_vec(),
            )
            .await
            .unwrap();
        assert!(
            !execution_host
                .exists_async("/client/guest.ext4".into())
                .await
                .unwrap()
        );
        assert!(
            !execution_host
                .exists_async("/client/vmlinux".into())
                .await
                .unwrap()
        );

        let limits = SandboxLimits::default().with_chunk_bytes(128);
        check_public_deploy(
            &ctx,
            &source,
            &staging,
            &execution_host,
            &limits,
            (&disk, &kernel),
        )
        .await;
        let plan = prepare_upload(
            &ctx,
            DeployFiles {
                source,
                staging: Arc::clone(&staging),
            },
            DeployInput::Guest {
                disk: "client/guest.ext4".into(),
                kernel: "client/vmlinux".into(),
                recipe: Some("client/Sandboxfile".into()),
            },
            WorkloadRequirements {
                firecracker_launch:
                    foundation_sandbox::shared::spec::FirecrackerLaunch::HostDefault,
                expected_id: None,
                runtime: None,
                preset: None,
                name: "web".parse().unwrap(),
                kind: WorkloadKind::Guest {
                    target: GuestBundleTarget {
                        driver: DriverId::Firecracker,
                        arch: GuestArch::X86_64,
                    },
                },
            },
            limits.clone(),
        )
        .await
        .expect("package both files through the calling client's virtual filesystem");
        let begin = plan.metadata().clone();
        let claimed = begin.manifest.guest.as_ref().expect("guest manifest");
        assert_eq!(claimed.disk.sha256, format!("{:x}", Sha256::digest(&disk)));
        assert_eq!(
            claimed.kernel.sha256,
            format!("{:x}", Sha256::digest(&kernel))
        );

        check_staged_files(&ctx, &plan, &execution_host, &limits, (&disk, &kernel)).await;
        check_bad_uploads(&ctx, &plan, execution_host, &limits).await;
        plan.close()
            .await
            .expect("remove the client staging archive");
    });
}

async fn check_staged_files(
    ctx: &Ctx,
    plan: &foundation_sandbox::native::workload::PreparedUpload<MemoryFs>,
    execution_host: &Arc<MemoryFs>,
    limits: &SandboxLimits,
    (disk, kernel): (&[u8], &[u8]),
) {
    let begin = plan.metadata();
    let claimed = begin.manifest.guest.as_ref().expect("guest manifest");
    let artifacts = ArtifactLimits::default();
    let frames = plan.frames(Arc::new(|_| {})).await.unwrap();
    let chunks = frames.skip(1).map(|frame| {
        frame.map_err(|error| ErrorTrace::new(ConnectError::new(Code::Internal, error.to_string())))
    });
    let received = stage_workload(
        ctx,
        Arc::clone(execution_host),
        begin,
        Box::pin(chunks),
        limits,
        &artifacts,
    )
    .await
    .expect("receive and verify the archive in the execution host's virtual filesystem");
    let (disk_path, kernel_path) = received.guest_files();
    for (path, expected, sha256) in [
        (disk_path, disk, &claimed.disk.sha256),
        (kernel_path, kernel, &claimed.kernel.sha256),
    ] {
        let bytes = execution_host.read_file_async(path).await.unwrap();
        assert_eq!(&format!("{:x}", Sha256::digest(&bytes)), sha256);
        assert_eq!(bytes, expected);
    }
}

async fn check_bad_uploads(
    ctx: &Ctx,
    plan: &foundation_sandbox::native::workload::PreparedUpload<MemoryFs>,
    execution_host: Arc<MemoryFs>,
    limits: &SandboxLimits,
) {
    let begin = plan.metadata();
    let artifacts = ArtifactLimits::default();
    let frames = plan.frames(Arc::new(|_| {})).await.unwrap();
    let changed = frames.skip(1).enumerate().map(|(index, frame)| {
        let mut frame = frame.expect("read a client chunk");
        if let (0, WorkloadUpload::Chunk(bytes)) = (index, &mut frame) {
            bytes[0] ^= 1;
        }
        Ok(frame)
    });
    assert!(
        stage_workload(
            ctx,
            Arc::clone(&execution_host),
            begin,
            Box::pin(changed),
            limits,
            &artifacts
        )
        .await
        .is_err(),
        "the receiver rejects changed bytes before activation"
    );

    let frames = plan.frames(Arc::new(|_| {})).await.unwrap();
    let partial = frames
        .skip(1)
        .take(1)
        .map(|frame| Ok(frame.expect("read a client chunk")));
    assert!(
        stage_workload(
            ctx,
            execution_host,
            begin,
            Box::pin(partial),
            limits,
            &artifacts
        )
        .await
        .is_err(),
        "a truncated upload cannot activate a workload"
    );
}

async fn check_public_deploy(
    ctx: &Ctx,
    source: &Arc<MemoryFs>,
    staging: &Arc<MemoryFs>,
    execution_host: &Arc<MemoryFs>,
    limits: &SandboxLimits,
    (disk, kernel): (&[u8], &[u8]),
) {
    for (arch, compatible) in [(GuestArch::X86_64, true), (GuestArch::Aarch64, false)] {
        let (client, receiver, registry) = transport::client(
            ctx,
            MemoryFs::new(ctx.clone()),
            Arc::clone(execution_host),
            limits,
            arch,
        );
        let name = "web"
            .parse::<foundation_sandbox::shared::ids::SlaveName>()
            .unwrap();
        let result = deploy(
            ctx,
            &client,
            DeployFiles {
                source: Arc::clone(source),
                staging: Arc::clone(staging),
            },
            DeployRequest {
                firecracker_launch:
                    foundation_sandbox::shared::spec::FirecrackerLaunch::HostDefault,
                host: None,
                name: name.clone(),
                input: DeployInput::Guest {
                    disk: "client/guest.ext4".into(),
                    kernel: "client/vmlinux".into(),
                    recipe: Some("client/Sandboxfile".into()),
                },
            },
            limits.clone(),
            Arc::new(|_| {}),
        )
        .await;
        let stored = receiver.digests.lock().unwrap().clone();
        let routes = registry.routes(&name).await.unwrap();
        if compatible {
            let result = result.expect("transfer to a compatible host");
            assert_eq!(routes.len(), 1);
            assert!(routes[0].host.is_local());
            assert_eq!(routes[0].id, result.id);
            assert_eq!(
                stored,
                Some([
                    format!("{:x}", Sha256::digest(disk)),
                    format!("{:x}", Sha256::digest(kernel)),
                ])
            );
        } else {
            assert!(result.is_err());
            assert_eq!(routes, []);
            assert!(stored.is_none());
        }
    }
}

#[test]
fn project_upload_uses_paths_relative_to_the_selected_root() {
    crate::pool::block_on(async {
        let ctx = Ctx::host();
        ctx.store(foundation_core::env::system(&ctx).expect("create host effects"));
        let source = Arc::new(MemoryFs::new(ctx.clone()));
        let receiver = Arc::new(MemoryFs::new(ctx.clone()));
        source.mkdir_async("/src".into()).await.unwrap();
        source
            .write_file_async("/src/program".into(), b"example".to_vec())
            .await
            .unwrap();
        source
            .write_file_async(
                "/Sandboxfile".into(),
                b"FROM image:ewe/alpine:3.22.8\nCMD [\"/bin/sh\",\"src/program\"]\n".to_vec(),
            )
            .await
            .unwrap();
        let limits = SandboxLimits::default();
        let plan = prepare_upload(
            &ctx,
            DeployFiles {
                source,
                staging: Arc::new(MemoryFs::new(ctx.clone())),
            },
            DeployInput::ProjectOrArchive(std::path::PathBuf::new()),
            WorkloadRequirements {
                firecracker_launch:
                    foundation_sandbox::shared::spec::FirecrackerLaunch::HostDefault,
                expected_id: None,
                runtime: None,
                preset: None,
                name: "project".parse().unwrap(),
                kind: WorkloadKind::Program {
                    arch: GuestArch::X86_64,
                },
            },
            limits.clone(),
        )
        .await
        .expect("package a program directory at the virtual filesystem root");
        assert_eq!(plan.metadata().manifest.startup, ["/bin/sh", "src/program"]);
        assert!(plan.metadata().manifest.guest.is_none());
        let frames = plan.frames(Arc::new(|_| {})).await.unwrap();
        let chunks = frames.skip(1).map(|frame| Ok(frame.unwrap()));
        stage_workload(
            &ctx,
            receiver,
            plan.metadata(),
            Box::pin(chunks),
            &limits,
            &ArtifactLimits::default(),
        )
        .await
        .expect("the execution host accepts relative paths and nested directories");
        plan.close().await.unwrap();
    });
}

#[test]
fn program_project_keeps_sources_and_skips_guest_exports() {
    crate::pool::block_on(async {
        let ctx = Ctx::host();
        ctx.store(foundation_core::env::system(&ctx).expect("create host effects"));
        let source = Arc::new(MemoryFs::new(ctx.clone()));
        let staging = Arc::new(MemoryFs::new(ctx.clone()));
        for name in ["complete", "marked-partial", "authored"] {
            source.mkdir_async(format!("/{name}")).await.unwrap();
            source.mkdir_async(format!("/{name}/builds")).await.unwrap();
            source
                .write_file_async(
                    format!("/{name}/Sandboxfile"),
                    b"FROM alpine:3.22.8\nCMD [\"/bin/echo\",\"ready\"]\n".to_vec(),
                )
                .await
                .unwrap();
            source
                .write_file_async(
                    format!("/{name}/builds/main.py"),
                    b"print('ready')\n".to_vec(),
                )
                .await
                .unwrap();
            source
                .write_file_async(
                    format!("/{name}/builds/guest.ext4"),
                    b"example disk".to_vec(),
                )
                .await
                .unwrap();
        }

        let hash = format!("{:x}", Sha256::digest(b"example disk"));
        let record = foundation_sandbox::shared::images::ImageManifest::new(
            "a".repeat(32),
            GuestArch::X86_64,
            hash.clone(),
            12,
        );
        source
            .write_file_async(
                "/complete/builds/guest.json".into(),
                serde_json::to_vec(&record).unwrap(),
            )
            .await
            .unwrap();
        source
            .write_file_async(
                "/complete/builds/guest.sha256".into(),
                format!("{hash}  guest.ext4\n").into_bytes(),
            )
            .await
            .unwrap();
        source
            .write_file_async("/marked-partial/builds/.guest-export.guard".into(), vec![])
            .await
            .unwrap();

        for (name, authored_disk) in [
            ("complete", false),
            ("marked-partial", false),
            ("authored", true),
        ] {
            let paths = program_archive_paths(&ctx, &source, &staging, name).await;
            let mut expected = vec!["Sandboxfile", "builds", "builds/main.py"];
            if authored_disk {
                expected.insert(2, "builds/guest.ext4");
            }
            assert_eq!(paths, expected, "archive for {name}");
        }
    });
}

async fn program_archive_paths(
    ctx: &Ctx,
    source: &Arc<MemoryFs>,
    staging: &Arc<MemoryFs>,
    name: &str,
) -> Vec<String> {
    let plan = prepare_upload(
        ctx,
        DeployFiles {
            source: Arc::clone(source),
            staging: Arc::clone(staging),
        },
        DeployInput::ProjectOrArchive(name.into()),
        WorkloadRequirements {
            firecracker_launch: foundation_sandbox::shared::spec::FirecrackerLaunch::HostDefault,
            expected_id: None,
            runtime: None,
            preset: None,
            name: "web".parse().unwrap(),
            kind: WorkloadKind::Program {
                arch: GuestArch::X86_64,
            },
        },
        SandboxLimits::default(),
    )
    .await
    .expect("package the project");
    let mut frames = Box::pin(plan.frames(Arc::new(|_| {})).await.unwrap().skip(1));
    let mut compressed = Vec::new();
    while let Some(frame) = frames.next().await {
        let WorkloadUpload::Chunk(bytes) = frame.expect("get the archive chunk") else {
            panic!("expected only archive chunks after the header");
        };
        compressed.extend_from_slice(&bytes);
    }
    drop(frames);
    plan.close().await.expect("remove the staging archive");

    let reader = flate2::read::GzDecoder::new(compressed.as_slice());
    tar::Archive::new(reader)
        .entries()
        .unwrap()
        .map(|entry| entry.unwrap().path().unwrap().to_str().unwrap().to_owned())
        .collect()
}

#[test]
fn worker_deploys_through_a_host_without_guest_architecture() {
    use foundation_sandbox::native::workload::{PreparedWorkerUpload, WorkerBuild};
    use foundation_sandbox::shared::guest_deploy::WorkloadMember;
    use foundation_sandbox::shared::worker_workload::{WorkerWorkload, WorkerWorkloadModule};

    crate::pool::block_on(async {
        let ctx = Ctx::host();
        ctx.store(foundation_core::env::system(&ctx).unwrap());
        let source = Arc::new(MemoryFs::new(ctx.clone()));
        let staging = Arc::new(MemoryFs::new(ctx.clone()));
        source.mkdir_async("/client".into()).await.unwrap();
        let recipe = b"FROM Cloudflare/wrangler:4.170.0";
        source
            .write_file_async("/client/Sandboxfile".into(), recipe.to_vec())
            .await
            .unwrap();
        let limits = SandboxLimits::default();
        let (client, _, registry) = transport::client_with_arch(
            &ctx,
            MemoryFs::new(ctx.clone()),
            Arc::new(MemoryFs::new(ctx.clone())),
            &limits,
            None,
        );
        ctx.store(WorkerBuild::new(move |_ctx, project, target| {
            Box::pin(async move {
                assert_eq!(project, std::path::Path::new("/client"));
                let data = b"export default {};".to_vec();
                let archive = WorkloadMember {
                    length: data.len() as u64,
                    sha256: format!("{:x}", Sha256::digest(&data)),
                };
                let manifest = WorkerWorkload {
                    project: target.project,
                    name: target.name,
                    tool: target.tool,
                    source_sha256: "a".repeat(64),
                    sandboxfile_sha256: format!("{:x}", Sha256::digest(recipe)),
                    main_module: "index.js".into(),
                    modules: vec![WorkerWorkloadModule {
                        name: "index.js".into(),
                        content_type: "application/javascript+module".into(),
                        artifact: archive.clone(),
                    }],
                };
                Ok(PreparedWorkerUpload {
                    manifest,
                    archive,
                    bytes: Box::pin(futures::stream::iter([Ok(data)])),
                })
            })
        }));
        let name = "project-worker".parse().unwrap();
        let result = deploy(
            &ctx,
            &client,
            DeployFiles { source, staging },
            DeployRequest {
                host: None,
                name,
                input: DeployInput::ProjectOrArchive("/client".into()),
                firecracker_launch: foundation_sandbox::shared::spec::FirecrackerLaunch::default(),
            },
            limits,
            Arc::new(|_| {}),
        )
        .await
        .unwrap();
        assert_eq!(
            result.service_address.as_deref(),
            Some("https://worker.example.invalid")
        );
        let name = "project-worker".parse().unwrap();
        let routes = registry.routes(&name).await.unwrap();
        assert_eq!(routes.len(), 1);
        assert_eq!(routes[0].id, result.id);
    });
}
