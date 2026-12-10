use std::path::{Path, PathBuf};

use flate2::{Compression, write::GzEncoder};
use foundation_context::Ctx;
use foundation_sandbox::native::artifacts::{
    ArtifactStore,
    kernelfile::{KernelDriver, KernelProfile},
    release::ReleaseSource,
    sha256_hex,
};
use foundation_sandbox::native::images::ImageStore;
use foundation_sandbox::shared::host::{HostConfig, SandboxHost};
use foundation_sandbox::shared::ids::SandboxId;
use foundation_sandbox::shared::images::ImageManifest;
use foundation_sandbox::shared::release_catalog::{
    RELEASE_FIRECRACKER_KERNEL_NAME, RELEASE_GUEST_NAME, RELEASE_LIBKRUN_KERNEL_NAME,
};
use foundation_sandbox::shared::spec::{GuestArch, ImageRef};

struct Directory(PathBuf);

impl Drop for Directory {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).expect("remove the release fixture directory");
    }
}

fn archive(path: &Path, files: &[(&str, &[u8])]) -> String {
    let writer = GzEncoder::new(Vec::new(), Compression::fast());
    let mut tar = tar::Builder::new(writer);
    for &(name, contents) in files {
        let mut header = tar::Header::new_gnu();
        header.set_mode(0o644);
        header.set_size(u64::try_from(contents.len()).expect("content size"));
        tar.append_data(&mut header, name, contents)
            .expect("write the archive member");
    }
    let bytes = tar
        .into_inner()
        .expect("finish the archive")
        .finish()
        .expect("finish gzip");
    std::fs::write(path, &bytes).expect("write the archive");
    sha256_hex(&bytes)
}

fn release_fixture(path: &Path, kernel: &[u8], source_version: &str) -> (PathBuf, PathBuf) {
    let tag = "agent_sandbox-v99.0.0";
    let arch = GuestArch::host();
    let guest_file = format!("linux-build-{tag}-{}.tar.gz", arch.as_str());
    let kernel_file = format!("build-kernel-{tag}-firecracker-{}.tar.gz", arch.as_str());
    let mut disk = vec![0u8; 2048];
    disk[1080..1082].copy_from_slice(&[0x53, 0xef]);
    let hash = sha256_hex(&disk);
    let manifest = ImageManifest::new(String::new(), arch, hash.clone(), 2048);
    let manifest = serde_json::to_vec(&manifest).expect("encode the guest build record");
    let guest_sums = format!("{hash}  guest.ext4\n");
    let guest_hash = archive(
        &path.join(&guest_file),
        &[
            ("guest.ext4", &disk),
            ("guest.json", &manifest),
            ("guest.sha256", guest_sums.as_bytes()),
        ],
    );

    let config = b"fixture config";
    let (profile, binary) = match arch {
        GuestArch::X86_64 => (KernelProfile::FirecrackerX86_64, "vmlinux"),
        GuestArch::Aarch64 => (KernelProfile::FirecrackerAarch64, "Image"),
    };
    let record = serde_json::to_vec(&serde_json::json!({
        "inputs": {
            "source_url": "https://example.invalid/linux.tar.xz",
            "source_version": source_version,
            "source_sha256": "0".repeat(64),
            "profile_revision": "fixture",
            "profile_sha256": "0".repeat(64),
            "fragments": [],
        },
        "arch": arch,
        "profile": profile,
        "config_sha256": sha256_hex(config),
        "kernel_sha256": sha256_hex(kernel),
        "release": "6.1.155",
        "compiler": "fixture",
    }))
    .expect("encode the kernel build record");
    let archive_path = path.join(&kernel_file);
    let kernel_hash = archive(
        &archive_path,
        &[
            (binary, kernel),
            ("build.json", &record),
            ("resolved.config", config),
        ],
    );
    let catalog = serde_json::to_vec(&serde_json::json!({
        "version": 2,
        "release_tag": tag,
        "guests": [{"name": RELEASE_GUEST_NAME, "arch": arch, "file": guest_file, "sha256": guest_hash}],
        "kernels": [{"name": RELEASE_FIRECRACKER_KERNEL_NAME, "driver": "firecracker", "arch": arch, "file": kernel_file, "sha256": kernel_hash}],
    })).expect("encode the release catalog");
    let catalog_path = path.join("sandbox-release-catalog.json");
    std::fs::write(&catalog_path, &catalog).expect("write the release catalog");
    std::fs::write(
        path.join("sandbox-release-catalog.json.sha256"),
        format!("{}  sandbox-release-catalog.json\n", sha256_hex(&catalog)),
    )
    .expect("write the catalog checksum");
    (catalog_path, archive_path)
}

#[test]
fn release_install_registers_runtime_names_and_keeps_the_last_verified_assets() {
    let ctx = Ctx::host();
    let directory =
        Directory(std::env::temp_dir().join(format!("ewe-release-{}", SandboxId::generate(&ctx))));
    std::fs::create_dir(&directory.0).expect("create the release fixture directory");
    let (catalog, kernel_archive) = release_fixture(&directory.0, b"fixture kernel", "6.1.155");
    let host = SandboxHost::native(HostConfig {
        cache_dir: directory.0.join("cache"),
        ..HostConfig::default()
    });
    ctx.store(host.clone());
    ctx.store(
        foundation_sandbox::native::host::native_host_file_system()
            .expect("open fixture filesystem"),
    );
    let store = ArtifactStore::new(ctx.clone(), host.config.cache_dir.clone());
    let source = ReleaseSource::Staged(catalog);
    let drivers = [KernelDriver::Firecracker];
    let install = || store.install_release(&source, Some("agent_sandbox-v99.0.0"), &drivers);
    let images = ImageStore::new(ctx, host);
    crate::pool::block_on(images.initialize()).expect("the image store opens");
    let image = ImageRef::Tag(RELEASE_GUEST_NAME.into());
    let local_tag = directory.0.join("cache/images/tags/alpine=3.22.8");
    std::fs::write(&local_tag, b"0123456789abcdef0123456789abcdef")
        .expect("write an old local tag");
    assert!(
        !crate::pool::block_on(images.has(&image)),
        "a local tag cannot supply the release name"
    );
    let resolve_kernel = || {
        crate::pool::block_on(store.named_kernel(
            RELEASE_FIRECRACKER_KERNEL_NAME,
            KernelDriver::Firecracker,
            GuestArch::host(),
        ))
        .expect("read the named kernel")
        .expect("the kernel name is present")
        .0
    };

    crate::pool::block_on(install()).expect("install the staged release");
    let installed_catalog = || {
        crate::pool::block_on(store.installed_release_catalog(Some("agent_sandbox-v99.0.0")))
            .expect("read the verified installed catalog")
    };
    let catalog = installed_catalog();
    let disk = crate::pool::block_on(images.resolve(&image))
        .expect("resolve the named guest")
        .0;
    let kernel = resolve_kernel();
    assert_eq!(
        std::fs::read(&kernel).expect("read the installed kernel"),
        b"fixture kernel"
    );
    assert_eq!(
        std::fs::read(&local_tag).expect("keep the old local tag"),
        b"0123456789abcdef0123456789abcdef"
    );
    for (name, driver) in [
        (RELEASE_LIBKRUN_KERNEL_NAME, KernelDriver::Firecracker),
        (RELEASE_FIRECRACKER_KERNEL_NAME, KernelDriver::Libkrun),
    ] {
        assert!(
            crate::pool::block_on(store.named_kernel(name, driver, GuestArch::host()))
                .expect("look up an incompatible kernel")
                .is_none()
        );
    }
    assert!(
        crate::pool::block_on(store.named_kernel(
            "ewe/linux-kernel:../6.1.155",
            KernelDriver::Firecracker,
            GuestArch::host()
        ))
        .is_err()
    );

    crate::pool::block_on(install()).expect("reuse the verified release");
    assert_eq!(resolve_kernel(), kernel);
    #[cfg(feature = "testing")]
    verify_named_create(&images, &disk);

    release_fixture(&directory.0, b"wrong kernel version", "6.12.62");
    crate::pool::block_on(install()).expect_err("refuse mismatched kernel provenance");
    assert_eq!(resolve_kernel(), kernel);

    release_fixture(&directory.0, b"new kernel", "6.1.155");
    std::fs::write(kernel_archive, b"corrupted download").expect("corrupt the upgrade archive");
    crate::pool::block_on(install()).expect_err("refuse the corrupted upgrade");
    assert_eq!(installed_catalog().release_tag, catalog.release_tag);
    assert_eq!(
        installed_catalog().kernels[0].sha256,
        catalog.kernels[0].sha256
    );
    assert_eq!(resolve_kernel(), kernel);
    assert_eq!(
        crate::pool::block_on(images.resolve(&image))
            .expect("keep the guest")
            .0,
        disk
    );
}

#[cfg(feature = "testing")]
fn verify_named_create(images: &ImageStore, disk: &Path) {
    use foundation_sandbox::shared::control::testing::{
        ScriptedSlave, SimDriver, full_capabilities,
    };
    use foundation_sandbox::shared::control::{ManagerConfig, MemoryRecordStore, SandboxProvider};
    use foundation_sandbox::shared::driver::HostReport;
    use foundation_sandbox::shared::ids::DriverId;
    use foundation_sandbox::shared::spec::{KernelSource, RootFs, SandboxSpec};
    use std::sync::Arc;

    let support = crate::control::support::serial();
    let (ctx, _) = crate::control::support::ctx(149);
    let incompatible = Arc::new(SimDriver::with_report(HostReport {
        driver: DriverId::Docker,
        usable: true,
        checks: Vec::new(),
        capabilities: foundation_sandbox::shared::driver::Capabilities {
            rootfs_ext4: false,
            ..full_capabilities()
        },
    }));
    let compatible = Arc::new(SimDriver::new(DriverId::Firecracker));
    let manager = crate::control::support::manager(
        ctx,
        vec![incompatible.clone(), compatible.clone()],
        Arc::new(ScriptedSlave::new()),
        ManagerConfig::default(),
        Arc::new(MemoryRecordStore::new()),
    )
    .with_image_resolver(Arc::new(images.clone()));
    let mut spec = SandboxSpec::new(RootFs::ContainerImage(RELEASE_GUEST_NAME.into()));
    spec.kernel = Some(KernelSource::Named(RELEASE_FIRECRACKER_KERNEL_NAME.into()));
    let sandbox = crate::control::support::block_on(manager.create(spec))
        .expect("create from the installed image tag");
    assert_eq!(sandbox.info().driver, DriverId::Firecracker);
    assert_eq!(incompatible.launch_calls(), 0);
    let launched = compatible
        .launch_spec()
        .expect("the selected driver launched");
    assert_eq!(launched.rootfs, RootFs::Ext4Image(disk.to_owned()));
    assert_eq!(
        launched.kernel,
        Some(KernelSource::Named(RELEASE_FIRECRACKER_KERNEL_NAME.into()))
    );
    drop(support);
}
