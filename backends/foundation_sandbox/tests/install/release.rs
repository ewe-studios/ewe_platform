use std::path::{Path, PathBuf};

use flate2::{write::GzEncoder, Compression};
use foundation_context::Ctx;
use foundation_sandbox::native::artifacts::{
    kernelfile::{KernelDriver, KernelProfile},
    release::ReleaseSource,
    sha256_hex, ArtifactStore,
};
use foundation_sandbox::native::images::ImageStore;
use foundation_sandbox::shared::host::{HostConfig, SandboxHost};
use foundation_sandbox::shared::ids::SandboxId;
use foundation_sandbox::shared::images::ImageManifest;
use foundation_sandbox::shared::release_catalog::{
    CATALOG_FILE, CATALOG_SUMS, RELEASE_FIRECRACKER_KERNEL_NAME, RELEASE_GUEST_NAME,
    RELEASE_LIBKRUN_KERNEL_NAME, VERIFIED_CATALOG_DIRECTORY,
};
use foundation_sandbox::shared::spec::{GuestArch, ImageRef};
use foundation_sandbox_release::preset::{
    PresetArtifact, PresetArtifacts, PresetEntry, PresetTarget, AGENT_RPC_BASE,
};
use foundation_sandbox_release::{
    kernel_archive, Catalog, GuestArch as ReleaseArch, GuestAsset, KernelAsset,
    KernelDriver as ReleaseDriver, GUEST_ARCHITECTURES, KERNEL_DRIVERS, NAMESPACED_CATALOG_VERSION,
    RELEASE_GUESTS,
};
use std::collections::BTreeMap;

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
        state_dir: directory.0.join("state"),
        registry_dir: directory.0.join("registry"),
        ..HostConfig::default()
    });
    ctx.store(host.clone());
    ctx.store(
        foundation_sandbox::native::host::native_host_file_system()
            .expect("open fixture filesystem"),
    );
    let store = crate::pool::block_on(ArtifactStore::for_host(ctx.clone()))
        .expect("open the verified artifact store");
    let source = ReleaseSource::Staged(catalog);
    let drivers = [KernelDriver::Firecracker];
    let install = || store.install_release(&source, Some("agent_sandbox-v99.0.0"), &drivers);
    let images =
        crate::pool::block_on(ImageStore::open(ctx)).expect("open the verified image store");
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
    assert!(crate::pool::block_on(store.named_kernel(
        "ewe/linux-kernel:../6.1.155",
        KernelDriver::Firecracker,
        GuestArch::host()
    ))
    .is_err());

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
        full_capabilities, ScriptedSlave, SimDriver,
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

#[cfg(feature = "testing")]
mod embedded_catalog {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::Arc;
    use std::thread;
    use std::time::Duration;

    const TAG: &str = "agent_sandbox-v99.0.0";

    struct Server {
        address: std::net::SocketAddr,
        requests: Arc<AtomicUsize>,
        stop: Arc<AtomicBool>,
        handle: Option<thread::JoinHandle<()>>,
    }

    impl Server {
        fn start(directory: PathBuf, tag: &str) -> Self {
            let listener = TcpListener::bind("127.0.0.1:0").expect("bind the release server");
            listener
                .set_nonblocking(true)
                .expect("set the listener non-blocking");
            let address = listener.local_addr().expect("read the server address");
            let stop = Arc::new(AtomicBool::new(false));
            let requests = Arc::new(AtomicUsize::new(0));
            let running = Arc::clone(&stop);
            let received = Arc::clone(&requests);
            let prefix = format!("/{tag}/");
            let handle = thread::spawn(move || {
                while !running.load(Ordering::SeqCst) {
                    match listener.accept() {
                        Ok((mut stream, _)) => {
                            // Keep the accept loop nonblocking and read each request in blocking mode.
                            stream
                                .set_nonblocking(false)
                                .expect("set the accepted release stream to blocking mode");
                            received.fetch_add(1, Ordering::SeqCst);
                            let mut request = [0u8; 2048];
                            let Ok(read) = stream.read(&mut request) else {
                                continue;
                            };
                            let text = String::from_utf8_lossy(&request[..read]);
                            let path = text.split_whitespace().nth(1).unwrap_or("/");
                            let body = if path.starts_with(&prefix) {
                                let name = path.rsplit('/').next().unwrap_or_default();
                                std::fs::read(directory.join(name)).unwrap_or_default()
                            } else {
                                Vec::new()
                            };
                            let status = if body.is_empty() {
                                "404 Not Found"
                            } else {
                                "200 OK"
                            };
                            let head = format!(
                                "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                                body.len()
                            );
                            let _ = stream.write_all(head.as_bytes());
                            let _ = stream.write_all(&body);
                            let _ = stream.flush();
                        }
                        Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                            thread::sleep(Duration::from_millis(2));
                        }
                        Err(_) => break,
                    }
                }
            });
            Self {
                address,
                requests,
                stop,
                handle: Some(handle),
            }
        }

        fn root(&self) -> String {
            format!("http://{}", self.address)
        }

        fn requests(&self) -> usize {
            self.requests.load(Ordering::SeqCst)
        }
    }

    impl Drop for Server {
        fn drop(&mut self) {
            self.stop.store(true, Ordering::SeqCst);
            if let Some(handle) = self.handle.take() {
                let _ = handle.join();
            }
        }
    }

    fn fixture() -> (Directory, Vec<u8>, SandboxHost, Ctx) {
        let ctx = Ctx::host();
        // WHY: The release download waits on the timer and reads entropy.
        // WHAT: install the host effect bundle that the download path needs.
        foundation_core::env::install(&ctx, foundation_core::env::system)
            .expect("install the fixture effects");
        let directory = Directory(
            std::env::temp_dir().join(format!("ewe-embedded-{}", SandboxId::generate(&ctx))),
        );
        std::fs::create_dir(&directory.0).expect("create the embedded fixture directory");
        let (catalog, _) = release_fixture(&directory.0, b"embedded kernel", "6.1.155");
        let bytes = std::fs::read(catalog).expect("read the embedded catalog");
        let host = SandboxHost::native(HostConfig {
            cache_dir: directory.0.join("cache"),
            state_dir: directory.0.join("state"),
            registry_dir: directory.0.join("registry"),
            ..HostConfig::default()
        });
        ctx.store(host.clone());
        ctx.store(
            foundation_sandbox::native::host::native_host_file_system()
                .expect("open fixture filesystem"),
        );
        (directory, bytes, host, ctx)
    }

    #[test]
    fn embedded_catalog_caches_and_installs_the_matching_archives() {
        let (directory, bytes, host, ctx) = fixture();
        let images = crate::pool::block_on(ImageStore::open(ctx.clone()))
            .expect("open the verified image store");
        crate::pool::block_on(images.initialize()).expect("the image store opens");
        let server = Server::start(directory.0.clone(), TAG);
        let store = crate::pool::block_on(ArtifactStore::for_host(ctx))
            .expect("open the verified artifact store")
            .with_release_root(server.root());
        let source = ReleaseSource::EmbeddedCatalog {
            tag: TAG.into(),
            bytes: bytes.clone(),
        };
        assert!(
            crate::pool::block_on(
                store.cache_release_catalog(&source, Some("agent_sandbox-v0.0.1"))
            )
            .is_err(),
            "a wrong expected tag must fail before the cache"
        );
        let invalid = ReleaseSource::EmbeddedCatalog {
            tag: TAG.into(),
            bytes: b"not a release catalog".to_vec(),
        };
        assert!(
            crate::pool::block_on(store.cache_release_catalog(&invalid, Some(TAG))).is_err(),
            "invalid embedded bytes must fail"
        );
        crate::pool::block_on(store.cache_release_catalog(&source, Some(TAG)))
            .expect("cache the embedded catalog");
        let cached = std::fs::read(
            host.config
                .cache_dir
                .join("verified-release/sandbox-release-catalog.json"),
        )
        .expect("read the cached catalog");
        assert_eq!(cached, bytes);
        assert!(
            crate::pool::block_on(store.install_release(
                &source,
                Some("agent_sandbox-v0.0.1"),
                &[KernelDriver::Firecracker],
            ))
            .is_err(),
            "a wrong expected tag must fail before any download"
        );
        assert_eq!(
            server.requests(),
            0,
            "a rejected tag must not reach the archive server"
        );
        crate::pool::block_on(store.install_release(
            &source,
            Some(TAG),
            &[KernelDriver::Firecracker],
        ))
        .expect("install the embedded release");
        assert!(
            server.requests() >= 2,
            "the guest and kernel archives must come from the release server"
        );
        let kernel = crate::pool::block_on(store.named_kernel(
            RELEASE_FIRECRACKER_KERNEL_NAME,
            KernelDriver::Firecracker,
            GuestArch::host(),
        ))
        .expect("read the named kernel")
        .expect("the kernel name is present")
        .0;
        assert_eq!(
            std::fs::read(kernel).expect("read the installed kernel"),
            b"embedded kernel"
        );
        assert!(
            crate::pool::block_on(
                store.release_catalog(Some("agent_sandbox-v0.0.1"), Some(bytes.as_slice()))
            )
            .is_err(),
            "a wrong expected tag must fail"
        );
    }

    #[test]
    fn embedded_catalog_rejects_a_corrupted_archive() {
        let (directory, bytes, _host, ctx) = fixture();
        let images = crate::pool::block_on(ImageStore::open(ctx.clone()))
            .expect("open the verified image store");
        crate::pool::block_on(images.initialize()).expect("the image store opens");
        let server = Server::start(directory.0.clone(), TAG);
        let store = crate::pool::block_on(ArtifactStore::for_host(ctx))
            .expect("open the verified artifact store")
            .with_release_root(server.root());
        let guest = format!("linux-build-{TAG}-{}.tar.gz", GuestArch::host().as_str());
        std::fs::write(directory.0.join(guest), b"corrupted").expect("corrupt the guest archive");
        let source = ReleaseSource::EmbeddedCatalog {
            tag: TAG.into(),
            bytes,
        };
        assert!(
            crate::pool::block_on(store.install_release(
                &source,
                Some(TAG),
                &[KernelDriver::Firecracker],
            ))
            .is_err(),
            "a corrupted archive must fail"
        );
    }

    #[test]
    fn release_catalog_uses_embedded_bytes_before_the_first_installation() {
        let (_directory, bytes, _host, ctx) = fixture();
        let store = crate::pool::block_on(ArtifactStore::for_host(ctx))
            .expect("open the verified artifact store");
        let catalog =
            crate::pool::block_on(store.release_catalog(Some(TAG), Some(bytes.as_slice())))
                .expect("read the embedded catalog");
        assert_eq!(catalog.release_tag, TAG);
        assert!(
            crate::pool::block_on(
                store.release_catalog(Some("agent_sandbox-v0.0.1"), Some(bytes.as_slice()))
            )
            .is_err(),
            "a wrong expected tag must fail"
        );
        assert!(
            crate::pool::block_on(store.release_catalog(Some(TAG), None)).is_err(),
            "a missing catalog must fail"
        );
        let text = String::from_utf8(bytes.clone()).expect("the catalog is text");
        let changed = text.replace(TAG, "agent_sandbox-v98.0.0").into_bytes();
        assert!(
            crate::pool::block_on(store.release_catalog(Some(TAG), Some(changed.as_slice())))
                .is_err(),
            "the catalog release tag must match the expected tag"
        );
        let source = ReleaseSource::EmbeddedCatalog {
            tag: TAG.into(),
            bytes: bytes.clone(),
        };
        crate::pool::block_on(store.cache_release_catalog(&source, Some(TAG)))
            .expect("cache the embedded catalog");
        let installed =
            crate::pool::block_on(store.release_catalog(Some(TAG), Some(b"not used".as_slice())))
                .expect("the installed catalog wins");
        assert_eq!(installed.release_tag, TAG);
    }
}

const PRESET_TAG: &str = "agent_sandbox-v99.0.0";

fn preset_disk(driver: ReleaseDriver) -> Vec<u8> {
    let mut disk = vec![0u8; 2048];
    disk.fill(match driver {
        ReleaseDriver::Firecracker => 0x11,
        ReleaseDriver::Libkrun => 0x22,
    });
    disk[1080..1082].copy_from_slice(&[0x53, 0xef]);
    disk
}

fn write_guest_archive(
    directory: &Path,
    arch: ReleaseArch,
    disk: &[u8],
    file: &str,
) -> (String, String) {
    let hash = sha256_hex(disk);
    let manifest = ImageManifest::new(String::new(), arch, hash.clone(), disk.len() as u64);
    let manifest = serde_json::to_vec(&manifest).expect("encode the guest record");
    let sums = format!("{hash}  guest.ext4\n");
    let digest = archive(
        &directory.join(file),
        &[
            ("guest.ext4", disk),
            ("guest.json", &manifest),
            ("guest.sha256", sums.as_bytes()),
        ],
    );
    (file.to_owned(), digest)
}

fn write_kernel_archive(
    directory: &Path,
    tag: &str,
    arch: ReleaseArch,
    driver: ReleaseDriver,
) -> (String, String) {
    let file = kernel_archive(tag, driver, arch);
    let kernel = match driver {
        ReleaseDriver::Firecracker => b"firecracker kernel".as_slice(),
        ReleaseDriver::Libkrun => b"libkrun kernel".as_slice(),
    };
    let config = b"fixture config";
    let profile = match (driver, arch) {
        (ReleaseDriver::Firecracker, ReleaseArch::X86_64) => KernelProfile::FirecrackerX86_64,
        (ReleaseDriver::Firecracker, ReleaseArch::Aarch64) => KernelProfile::FirecrackerAarch64,
        (ReleaseDriver::Libkrun, ReleaseArch::X86_64) => KernelProfile::LibkrunX86_64,
        (ReleaseDriver::Libkrun, ReleaseArch::Aarch64) => KernelProfile::LibkrunAarch64,
    };
    let binary = match arch {
        ReleaseArch::X86_64 => "vmlinux",
        ReleaseArch::Aarch64 => "Image",
    };
    let record = serde_json::to_vec(&serde_json::json!({
        "inputs": {
            "source_url": "https://example.invalid/linux.tar.xz",
            "source_version": driver.release_name().split(':').nth(1).unwrap_or("fixture"),
            "source_sha256": "0".repeat(64),
            "profile_revision": "fixture",
            "profile_sha256": "0".repeat(64),
            "fragments": [],
        },
        "arch": arch,
        "profile": profile,
        "config_sha256": sha256_hex(config),
        "kernel_sha256": sha256_hex(kernel),
        "release": "fixture",
        "compiler": "fixture",
    }))
    .expect("encode the kernel record");
    let digest = archive(
        &directory.join(&file),
        &[
            (binary, kernel),
            ("build.json", &record),
            ("resolved.config", config),
        ],
    );
    (file, digest)
}

fn preset_image(name: &str) -> PresetArtifact {
    PresetArtifact {
        location: format!("docker.io/ewe/{name}@sha256:{}", "a".repeat(64)),
        sha256: "a".repeat(64),
    }
}

fn guest_preset_entry(
    directory: &Path,
    tag: &str,
    arch: ReleaseArch,
    driver: ReleaseDriver,
) -> PresetEntry {
    let label = match driver {
        ReleaseDriver::Firecracker => "firecracker",
        ReleaseDriver::Libkrun => "libkrun",
    };
    let (disk_file, disk_sha) = write_guest_archive(
        directory,
        arch,
        &preset_disk(driver),
        &format!("{label}-preset-{}.tar.gz", arch.as_str()),
    );
    let (kernel_file, kernel_sha) = write_kernel_archive(directory, tag, arch, driver);
    let artifacts = match driver {
        ReleaseDriver::Firecracker => PresetArtifacts::Firecracker {
            disk: PresetArtifact {
                location: disk_file,
                sha256: disk_sha,
            },
            kernel: PresetArtifact {
                location: kernel_file,
                sha256: kernel_sha,
            },
            driver: KernelDriver::Firecracker,
        },
        ReleaseDriver::Libkrun => PresetArtifacts::Libkrun {
            disk: PresetArtifact {
                location: disk_file,
                sha256: disk_sha,
            },
            kernel: PresetArtifact {
                location: kernel_file,
                sha256: kernel_sha,
            },
        },
    };
    PresetEntry {
        base: AGENT_RPC_BASE.into(),
        arch,
        artifacts,
        program: None,
    }
}

fn docker_preset_entry(arch: ReleaseArch) -> PresetEntry {
    PresetEntry {
        base: AGENT_RPC_BASE.into(),
        arch,
        artifacts: PresetArtifacts::Docker {
            image: preset_image("agent-rpc"),
        },
        program: None,
    }
}

fn cloudflare_worker_preset_entry(arch: ReleaseArch) -> PresetEntry {
    PresetEntry {
        base: AGENT_RPC_BASE.into(),
        arch,
        artifacts: PresetArtifacts::CloudflareWorker {
            modules: PresetArtifact {
                location: "worker-x86_64.tar.gz".into(),
                sha256: "b".repeat(64),
            },
            image: preset_image("agent-rpc-worker"),
        },
        program: None,
    }
}

fn write_preset_catalog(directory: &Path, tag: &str) {
    let mut guests = Vec::new();
    let mut kernels = Vec::new();
    let mut presets: BTreeMap<PresetTarget, Vec<PresetEntry>> = BTreeMap::new();
    for arch in GUEST_ARCHITECTURES {
        for guest in RELEASE_GUESTS {
            let mut disk = vec![0u8; 2048];
            disk[1080..1082].copy_from_slice(&[0x53, 0xef]);
            let (file, sha256) =
                write_guest_archive(directory, arch, &disk, &guest.archive(tag, arch));
            guests.push(GuestAsset {
                name: Some(guest.name().to_owned()),
                arch,
                file,
                sha256,
            });
        }
        for driver in KERNEL_DRIVERS {
            let (file, sha256) = write_kernel_archive(directory, tag, arch, driver);
            kernels.push(KernelAsset {
                name: Some(driver.release_name().to_owned()),
                driver,
                arch,
                file,
                sha256,
            });
        }
        for driver in [ReleaseDriver::Firecracker, ReleaseDriver::Libkrun] {
            let entry = guest_preset_entry(directory, tag, arch, driver);
            presets
                .entry(entry.artifacts.platform())
                .or_default()
                .push(entry);
        }
        let entry = docker_preset_entry(arch);
        presets
            .entry(entry.artifacts.platform())
            .or_default()
            .push(entry);
        if arch == ReleaseArch::X86_64 {
            let entry = cloudflare_worker_preset_entry(arch);
            presets
                .entry(entry.artifacts.platform())
                .or_default()
                .push(entry);
        }
    }
    let catalog = Catalog {
        version: NAMESPACED_CATALOG_VERSION,
        release_tag: tag.to_owned(),
        guests,
        kernels,
        presets,
    };
    catalog
        .validate_complete(tag)
        .expect("the fixture catalog is complete");
    let bytes = serde_json::to_vec(&catalog).expect("encode the preset catalog");
    std::fs::write(directory.join("sandbox-release-catalog.json"), &bytes)
        .expect("write the preset catalog");
    std::fs::write(
        directory.join("sandbox-release-catalog.json.sha256"),
        format!("{}  sandbox-release-catalog.json\n", sha256_hex(&bytes)),
    )
    .expect("write the catalog checksum");
}

fn install_libkrun_fixture(ctx: &Ctx, directory: &Path, tag: &str) -> ImageStore {
    let host = SandboxHost::native(HostConfig {
        cache_dir: directory.join("cache"),
        state_dir: directory.join("state"),
        registry_dir: directory.join("registry"),
        ..HostConfig::default()
    });
    ctx.store(host.clone());
    ctx.store(
        foundation_sandbox::native::host::native_host_file_system()
            .expect("open fixture filesystem"),
    );
    let images = crate::pool::block_on(ImageStore::open(ctx.clone()))
        .expect("open the verified image store");
    crate::pool::block_on(images.initialize()).expect("the image store opens");
    let store = crate::pool::block_on(ArtifactStore::for_host(ctx.clone()))
        .expect("open the verified artifact store");
    crate::pool::block_on(store.install_release(
        &ReleaseSource::Staged(directory.join("sandbox-release-catalog.json")),
        Some(tag),
        &[KernelDriver::Libkrun],
    ))
    .expect("install the libkrun release");
    images
}

// WHY: The libkrun driver installs its own preset images.
// WHAT: A libkrun-only install stages the libkrun preset disk, not the Firecracker one.
#[test]
fn libkrun_only_install_stages_libkrun_preset_images() {
    let ctx = Ctx::host();
    let directory =
        Directory(std::env::temp_dir().join(format!("ewe-preset-{}", SandboxId::generate(&ctx))));
    std::fs::create_dir(&directory.0).expect("create the release fixture directory");
    write_preset_catalog(&directory.0, PRESET_TAG);
    let images = install_libkrun_fixture(&ctx, &directory.0, PRESET_TAG);

    let preset = crate::pool::block_on(images.resolve(&ImageRef::Tag(AGENT_RPC_BASE.into())))
        .expect("the libkrun preset image is staged")
        .0;
    let installed = std::fs::read(preset).expect("read the staged preset disk");
    assert_eq!(installed[0], 0x22, "only the libkrun preset is staged");
    assert_eq!(&installed[1080..1082], &[0x53, 0xef]);
}

// WHY: Preset resolution reads the verified catalog from the operator cache.
// WHAT: A completed release install writes the catalog and its checksum there.
#[test]
fn a_verified_install_caches_the_release_catalog() {
    let ctx = Ctx::host();
    let directory = Directory(
        std::env::temp_dir().join(format!("ewe-preset-cache-{}", SandboxId::generate(&ctx))),
    );
    std::fs::create_dir(&directory.0).expect("create the release fixture directory");
    write_preset_catalog(&directory.0, PRESET_TAG);
    let _images = install_libkrun_fixture(&ctx, &directory.0, PRESET_TAG);

    let verified = directory.0.join("cache").join(VERIFIED_CATALOG_DIRECTORY);
    let bytes = std::fs::read(verified.join(CATALOG_FILE))
        .expect("the installer caches the verified catalog");
    let sums = std::fs::read_to_string(verified.join(CATALOG_SUMS))
        .expect("the installer caches the catalog checksum");
    assert_eq!(sums, format!("{}  {CATALOG_FILE}\n", sha256_hex(&bytes)));
}

// WHY: The container driver installs no guest disk or kernel but still needs presets.
// WHAT: Caching the verified catalog alone writes the operator cache path.
#[test]
fn the_docker_install_caches_the_release_catalog() {
    let ctx = Ctx::host();
    let directory = Directory(
        std::env::temp_dir().join(format!("ewe-preset-docker-{}", SandboxId::generate(&ctx))),
    );
    std::fs::create_dir(&directory.0).expect("create the release fixture directory");
    write_preset_catalog(&directory.0, PRESET_TAG);
    let host = SandboxHost::native(HostConfig {
        cache_dir: directory.0.join("cache"),
        state_dir: directory.0.join("state"),
        registry_dir: directory.0.join("registry"),
        ..HostConfig::default()
    });
    ctx.store(host.clone());
    ctx.store(
        foundation_sandbox::native::host::native_host_file_system()
            .expect("open the fixture filesystem"),
    );
    let store = crate::pool::block_on(ArtifactStore::for_host(ctx.clone()))
        .expect("open the verified artifact store");
    crate::pool::block_on(store.cache_release_catalog(
        &ReleaseSource::Staged(directory.0.join(CATALOG_FILE)),
        Some(PRESET_TAG),
    ))
    .expect("the Docker install caches the verified catalog");

    let verified = directory.0.join("cache").join(VERIFIED_CATALOG_DIRECTORY);
    assert!(verified.join(CATALOG_FILE).is_file());
    assert!(verified.join(CATALOG_SUMS).is_file());
}

// See ../../docs/guides/release/how-to-install-staged-release-artifacts.md#check-local-readiness-with-the-preview-operator
#[test]
fn doctor_verifies_release_guests_presets_and_matching_kernel() {
    use foundation_sandbox::native::doctor::{diagnose, DoctorSelection};
    let ctx = Ctx::host();
    let directory = tempfile::tempdir().expect("create a private release fixture");
    write_preset_catalog(directory.path(), PRESET_TAG);
    let images = install_libkrun_fixture(&ctx, directory.path(), PRESET_TAG);
    let checks = || {
        crate::pool::block_on(diagnose(
            ctx.clone(),
            DoctorSelection::Libkrun,
            foundation_sandbox::shared::limits::SandboxLimits::default(),
        ))
        .remove(0)
        .checks
    };
    let initial = checks();
    for name in [
        RELEASE_GUEST_NAME,
        AGENT_RPC_BASE,
        RELEASE_LIBKRUN_KERNEL_NAME,
    ] {
        assert!(
            initial.iter().any(|c| c.ok && c.message == name),
            "{initial:?}"
        );
    }
    for name in [RELEASE_GUEST_NAME, AGENT_RPC_BASE] {
        let (disk, _) = crate::pool::block_on(images.resolve(&ImageRef::Tag(name.into())))
            .expect("resolve the disk");
        std::fs::remove_file(disk).expect("remove the selected guest disk");
    }
    let store = crate::pool::block_on(ArtifactStore::for_host(ctx.clone()))
        .expect("open the release store");
    let (kernel, _) = crate::pool::block_on(store.named_kernel(
        RELEASE_LIBKRUN_KERNEL_NAME,
        KernelDriver::Libkrun,
        GuestArch::host(),
    ))
    .expect("resolve the kernel")
    .expect("find the matching kernel");
    std::fs::remove_file(kernel).expect("remove the selected kernel");
    let missing = checks();
    for name in [
        RELEASE_GUEST_NAME,
        AGENT_RPC_BASE,
        RELEASE_LIBKRUN_KERNEL_NAME,
    ] {
        assert!(
            missing.iter().any(|c| !c.ok
                && c.message.contains(name)
                && c.message.contains("ewe_sandbox install")),
            "{missing:?}"
        );
    }
}
