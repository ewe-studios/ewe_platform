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
