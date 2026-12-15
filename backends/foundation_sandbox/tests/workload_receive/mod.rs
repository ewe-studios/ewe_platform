//! Verify an upload through separate client and host virtual filesystems.

#[cfg(all(
    unix,
    feature = "testing",
    any(feature = "libkrun", all(target_os = "linux", feature = "firecracker"))
))]
mod replacement;

use std::sync::Arc;
use std::time::Duration;

use flate2::{write::GzEncoder, Compression};
use foundation_context::Ctx;
use foundation_nativeapis::shared::vfs::{AsyncVfsDirectory, AsyncVfsFileSystem, MemoryFs};
use foundation_sandbox::native::artifacts::sha256_hex;
use foundation_sandbox::native::workload_receive::{stage_workload, DecodedUpload};
use foundation_sandbox::shared::error::SandboxError;
use foundation_sandbox::shared::guest_deploy::{
    GuestBundleMembers, GuestBundleTarget, WorkloadBegin, WorkloadKind, WorkloadManifest,
    WorkloadMember, WorkloadRequirements, WorkloadUpload,
};
use foundation_sandbox::shared::ids::DriverId;
use foundation_sandbox::shared::limits::{ArtifactLimits, SandboxLimits};
use foundation_sandbox::shared::spec::GuestArch;

pub(super) fn context() -> Ctx {
    crate::pool::pool();
    let ctx = Ctx::host();
    let env = foundation_core::env::system(&ctx).expect("test environment");
    ctx.store(env);
    ctx
}

fn image(arch: GuestArch) -> (Vec<u8>, Vec<u8>) {
    let mut disk = vec![0; 2048];
    disk[1080..1082].copy_from_slice(&[0x53, 0xef]);
    let mut kernel = vec![0; 64];
    match arch {
        GuestArch::X86_64 => {
            kernel[..6].copy_from_slice(b"\x7fELF\x02\x01");
            kernel[18..20].copy_from_slice(&[62, 0]);
        }
        GuestArch::Aarch64 => kernel[56..60].copy_from_slice(b"ARM\x64"),
    }
    (disk, kernel)
}

fn member(bytes: &[u8]) -> WorkloadMember {
    WorkloadMember {
        length: bytes.len() as u64,
        sha256: sha256_hex(bytes),
    }
}

fn make_bundle(
    arch: GuestArch,
    disk: &[u8],
    kernel: &[u8],
    expected: WorkloadMember,
) -> (WorkloadBegin, Vec<u8>) {
    let recipe = b"FROM image:ewe/alpine:3.22.8\n";
    let manifest = WorkloadManifest {
        sandboxfile_sha256: sha256_hex(recipe),
        startup: vec![],
        service_port: None,
        worker: None,
        guest: Some(GuestBundleMembers {
            disk: member(disk),
            kernel: expected,
            kernelfile_sha256: None,
            kernel_release: None,
        }),
    };
    let manifest_json = serde_json::to_vec(&manifest).expect("encode manifest");
    let mut tar = tar::Builder::new(GzEncoder::new(Vec::new(), Compression::fast()));
    for (name, data) in [
        ("guest.ext4", disk),
        ("vmlinux", kernel),
        ("Sandboxfile", recipe.as_slice()),
        ("manifest.json", manifest_json.as_slice()),
    ] {
        let mut header = tar::Header::new_gnu();
        header.set_size(data.len() as u64);
        header.set_mode(0o600);
        header.set_cksum();
        tar.append_data(&mut header, name, data)
            .expect("write archive member");
    }
    let bytes = tar
        .into_inner()
        .expect("finish tar")
        .finish()
        .expect("finish gzip");
    let begin = WorkloadBegin {
        requirements: WorkloadRequirements {
            firecracker_launch: foundation_sandbox::shared::spec::FirecrackerLaunch::HostDefault,
            expected_id: None,
            runtime: None,
            preset: None,
            name: "transfer-test".parse().expect("sandbox name"),
            kind: WorkloadKind::Guest {
                target: GuestBundleTarget {
                    driver: DriverId::Firecracker,
                    arch,
                },
            },
        },
        length: bytes.len() as u64,
        sha256: sha256_hex(&bytes),
        manifest,
    };
    (begin, bytes)
}

// The serve tests use this helper. A build without the serve tests skips it.
#[cfg(all(unix, feature = "testing"))]
pub(super) fn guest_upload() -> foundation_sandbox::shared::guest_deploy::WorkloadStream {
    let arch = GuestArch::host();
    let (disk, kernel) = image(arch);
    let (begin, bytes) = make_bundle(arch, &disk, &kernel, member(&kernel));
    Box::pin(futures::stream::iter([
        WorkloadUpload::Begin(begin),
        WorkloadUpload::Chunk(bytes),
    ]))
}

fn decoded(bytes: &[u8]) -> DecodedUpload<'static> {
    let chunks = bytes
        .chunks(71)
        .map(|part| Ok(WorkloadUpload::Chunk(part.to_vec())))
        .collect::<Vec<_>>();
    Box::pin(futures::stream::iter(chunks))
}

async fn assert_clean(ctx: &Ctx, host: &impl AsyncVfsFileSystem, expected: &[&str]) {
    let root = host
        .open_directory_async("/".to_string())
        .await
        .expect("host root");
    for _ in 0..40 {
        let entries = root.list_async().await.expect("host directory entries");
        if entries.len() == expected.len()
            && entries
                .iter()
                .all(|entry| expected.contains(&entry.name.as_str()))
        {
            return;
        }
        ctx.timer()
            .sleep_until(ctx.clone(), ctx.clock().now() + Duration::from_millis(10))
            .await;
    }
    panic!("the host retains the upload staging directory");
}

/// Transfer a verified bundle from one store to another and measure unstaged bytes.
pub(super) async fn check_bounded_paired_upload<F: AsyncVfsFileSystem + 'static>(
    ctx: &Ctx,
    client: &F,
    host: Arc<F>,
) {
    use std::sync::atomic::{AtomicU64, Ordering};

    use foundation_nativeapis::shared::vfs::{AsyncVfsFile, OpenMode};

    const CHUNK_BYTES: usize = 32 * 1024;
    const SOURCE: &str = "/client.tar.gz";
    let arch = GuestArch::host();
    let (mut disk, kernel) = image(arch);
    // A repeatable nonzero pattern keeps the compressed upload larger than the bound.
    let mut sample = 0x1234_5678_u32;
    for _ in 0..(512 * 1024) {
        sample ^= sample << 13;
        sample ^= sample >> 17;
        sample ^= sample << 5;
        disk.extend_from_slice(&sample.to_le_bytes());
    }
    let (begin, bytes) = make_bundle(arch, &disk, &kernel, member(&kernel));
    let disk_bytes = disk.len() as u64;
    drop(disk);
    assert!(begin.length > 32 * CHUNK_BYTES as u64);
    let source = client.create_async(SOURCE.into(), 0o600).await.unwrap();
    assert_eq!(
        source.write_at_async(bytes, 0).await.unwrap() as u64,
        begin.length
    );
    assert_clean(ctx, host.as_ref(), &[".binding"]).await;

    let limits = SandboxLimits::default().with_chunk_bytes(CHUNK_BYTES);
    for (length, complete) in [(begin.length, true), (begin.length / 2, false)] {
        let peak = AtomicU64::new(0);
        let source_file = client
            .open_async(SOURCE.into(), OpenMode::Read)
            .await
            .unwrap();
        let source = &source_file;
        let peak_bytes = &peak;
        let receiver = host.as_ref();
        let input =
            futures::stream::unfold((0_u64, None::<String>), move |(sent, archive)| async move {
                let archive = match archive {
                    Some(archive) => archive,
                    None => {
                        let root = receiver.open_directory_async("/".into()).await.unwrap();
                        let stage = root
                            .list_async()
                            .await
                            .unwrap()
                            .into_iter()
                            .find(|entry| entry.name.starts_with("upload-"))
                            .expect("the receiver opens a private staging directory");
                        format!("/{}/archive.tar.gz", stage.name)
                    }
                };
                let staged = receiver.stat_async(archive.clone()).await.unwrap().size;
                assert_eq!(
                    staged, sent,
                    "the receiver writes each chunk before polling again"
                );
                if sent == length {
                    return None;
                }
                let next_size = (length - sent).min(CHUNK_BYTES as u64) as usize;
                let bytes = source.read_at_async(next_size, sent).await.unwrap();
                assert_eq!(bytes.len(), next_size);
                let end = sent + bytes.len() as u64;
                peak_bytes.fetch_max(end - staged, Ordering::Relaxed);
                Some((Ok(WorkloadUpload::Chunk(bytes)), (end, Some(archive))))
            });
        let staged = stage_workload(
            ctx,
            Arc::clone(&host),
            &begin,
            Box::pin(input),
            &limits,
            &ArtifactLimits::default(),
        )
        .await;
        if complete {
            let stage = staged.expect("the complete large upload is verified");
            let (disk, _) = stage.guest_files();
            assert_eq!(host.stat_async(disk).await.unwrap().size, disk_bytes);
            assert_eq!(
                host.stat_async(stage.archive()).await.unwrap().size,
                begin.length
            );
            drop(stage);
        } else {
            let Err(error) = staged else {
                panic!("the incomplete large upload must fail");
            };
            assert!(matches!(
                error.current_context(),
                SandboxError::InvalidSpec { .. }
            ));
            assert!(error.to_string().contains("before its declared length"));
        }
        assert_eq!(peak.load(Ordering::Relaxed), CHUNK_BYTES as u64);
        assert_clean(ctx, host.as_ref(), &[".binding"]).await;
    }
    client.remove_async(SOURCE.into()).await.unwrap();
    assert_clean(ctx, client, &[".binding"]).await;
}

pub(super) async fn reject_over_limit_paired_upload<F: AsyncVfsFileSystem + 'static>(
    ctx: &Ctx,
    client: &F,
    host: Arc<F>,
) {
    use std::sync::atomic::{AtomicBool, Ordering};

    use foundation_nativeapis::shared::vfs::{AsyncVfsFile, OpenMode};

    const SOURCE: &str = "/client.tar.gz";
    let arch = GuestArch::host();
    let (disk, kernel) = image(arch);
    let (begin, bytes) = make_bundle(arch, &disk, &kernel, member(&kernel));
    client.write_file_async(SOURCE.into(), bytes).await.unwrap();
    assert_eq!(
        client.stat_async(SOURCE.into()).await.unwrap().size,
        begin.length
    );

    let source = client
        .open_async(SOURCE.into(), OpenMode::Read)
        .await
        .unwrap();
    let body_polled = AtomicBool::new(false);
    let input = futures::stream::once(async {
        body_polled.store(true, Ordering::Relaxed);
        let bytes = source
            .read_at_async(begin.length as usize, 0)
            .await
            .unwrap();
        Ok(WorkloadUpload::Chunk(bytes))
    });
    let limits = ArtifactLimits::default().with_max_download_bytes(begin.length - 1);
    let error = stage_workload(
        ctx,
        Arc::clone(&host),
        &begin,
        Box::pin(input),
        &SandboxLimits::default(),
        &limits,
    )
    .await
    .err()
    .expect("reject an archive larger than the configured limit");
    assert!(matches!(
        error.current_context(),
        SandboxError::InvalidSpec { .. }
    ));
    assert!(error
        .to_string()
        .contains("archive length is outside the configured limit"));
    assert!(!body_polled.load(Ordering::Relaxed));
    assert_clean(ctx, host.as_ref(), &[".binding", "retained"]).await;

    drop(source);
    client.remove_async(SOURCE.into()).await.unwrap();
    assert_clean(ctx, client, &[".binding", "retained"]).await;
}

#[test]
fn workload_receive_verifies_separate_virtual_filesystems() {
    let ctx = context();
    let client = MemoryFs::new(ctx.clone());
    let host = Arc::new(MemoryFs::new(ctx.clone()));
    let arch = GuestArch::X86_64;
    let (disk, kernel) = image(arch);
    let (begin, bytes) = make_bundle(arch, &disk, &kernel, member(&kernel));
    crate::pool::block_on(async {
        client
            .write_file_async("/only-client.tar.gz".to_string(), bytes)
            .await
            .expect("put source on client");
        host.write_file_async("/retained".to_string(), b"old deployment".to_vec())
            .await
            .expect("existing host file");
        assert!(host
            .read_file_async("/only-client.tar.gz".to_string())
            .await
            .is_err());
        let source = client
            .read_file_async("/only-client.tar.gz".to_string())
            .await
            .expect("client source");
        let stage = stage_workload(
            &ctx,
            Arc::clone(&host),
            &begin,
            decoded(&source),
            &SandboxLimits::default(),
            &ArtifactLimits::default(),
        )
        .await
        .expect("verify uploaded bundle");
        let (disk_path, kernel_path) = stage.guest_files();
        assert_eq!(
            host.read_file_async(disk_path)
                .await
                .expect("verified staged disk"),
            disk
        );
        assert_eq!(
            host.read_file_async(kernel_path)
                .await
                .expect("verified staged kernel"),
            kernel
        );
        drop(stage);
        assert_clean(&ctx, host.as_ref(), &["retained"]).await;
        assert_eq!(
            host.read_file_async("/retained".to_string())
                .await
                .expect("existing file"),
            b"old deployment"
        );
    });
}

#[test]
fn workload_receive_rejects_short_upload_and_changed_kernel() {
    let ctx = context();
    let host = Arc::new(MemoryFs::new(ctx.clone()));
    crate::pool::block_on(reject_damaged_uploads(&ctx, host, &["retained"]));
}

pub(super) async fn reject_damaged_uploads<F: AsyncVfsFileSystem + 'static>(
    ctx: &Ctx,
    host: Arc<F>,
    expected_files: &[&str],
) {
    let arch = GuestArch::X86_64;
    let (disk, kernel) = image(arch);
    let expected = WorkloadMember {
        length: kernel.len() as u64,
        sha256: sha256_hex(b"wrong checksum"),
    };
    let (begin, bytes) = make_bundle(arch, &disk, &kernel, expected);
    host.write_file_async("/retained".to_string(), b"old deployment".to_vec())
        .await
        .expect("existing host file");
    let limits = SandboxLimits::default();
    let artifacts = ArtifactLimits::default();
    let short = &bytes[..bytes.len() - 1];
    let result = stage_workload(
        ctx,
        Arc::clone(&host),
        &begin,
        decoded(short),
        &limits,
        &artifacts,
    )
    .await;
    assert!(matches!(
        result
            .err()
            .expect("truncated upload fails")
            .current_context(),
        SandboxError::InvalidSpec { .. }
    ));
    assert_clean(ctx, host.as_ref(), expected_files).await;
    let result = stage_workload(
        ctx,
        Arc::clone(&host),
        &begin,
        decoded(&bytes),
        &limits,
        &artifacts,
    )
    .await;
    assert!(matches!(
        result
            .err()
            .expect("modified kernel fails")
            .current_context(),
        SandboxError::ArtifactHashMismatch { .. }
    ));
    assert_clean(ctx, host.as_ref(), expected_files).await;
}
