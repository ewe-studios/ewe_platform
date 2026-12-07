use std::path::PathBuf;

use foundation_sandbox::native::artifacts::kernelfile::Kernelfile;

const URL: &str = "https://example.test/linux-source.tar.xz";
const SHA: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

#[test]
fn parses_checked_source_and_ordered_fragments() {
    let recipe = Kernelfile::parse(
        "FROM linux:6.1.155\nPROFILE firecracker/x86_64\nCONFIG ./first.config\nCONFIG second.config\n",
    )
    .expect("checked recipe");
    assert_eq!(recipe.source_version.as_deref(), Some("6.1.155"));
    assert_eq!(recipe.source_sha256.as_deref().map(str::len), Some(64));
    assert_eq!(
        recipe.fragments,
        vec![
            (3, PathBuf::from("./first.config")),
            (4, PathBuf::from("second.config")),
        ]
    );
}

#[test]
fn parses_literal_address_with_optional_checksum() {
    let plain = Kernelfile::parse(&format!("FROM \"{URL}\"\nPROFILE firecracker/x86_64\n"))
        .expect("literal source");
    assert_eq!(plain.source_url, URL);
    assert!(plain.source_sha256.is_none());
    assert!(plain.source_version.is_none());

    let checked = Kernelfile::parse(&format!(
        "FROM \"{URL}\" WITH_SHA {}\nPROFILE firecracker/x86_64\n",
        SHA.to_ascii_uppercase()
    ))
    .expect("literal source with checksum");
    assert_eq!(checked.source_url, URL);
    assert_eq!(checked.source_sha256.as_deref(), Some(SHA));
}

#[test]
fn rejects_invalid_recipe_at_its_line() {
    for invalid in [
        format!("FROM \"{URL}\" WITH_SHA short"),
        format!("FROM \"{URL}\" WITH_SHA {}", "g".repeat(64)),
        format!("FROM \"{URL}\" WITH_SHA {SHA} extra"),
        format!("FROM {URL}"),
        "FROM \"https://example.test/linux-$linux_version.tar.xz\"".into(),
        "FROM \"http://example.test/linux-source.tar.xz\"".into(),
    ] {
        let error = Kernelfile::parse(&format!("# comment\n{invalid}\nPROFILE firecracker/x86_64"))
            .expect_err("invalid recipe");
        assert!(error.to_string().contains("line 2"), "{invalid}: {error}");
    }
}

#[test]
fn named_kernel_rejects_changed_cache_data() {
    use foundation_sandbox::native::artifacts::{sha256_hex, ArtifactLimits};
    use foundation_sandbox::shared::error::SandboxError;
    use foundation_sandbox::shared::spec::GuestArch;

    use super::support::{block_on, store};

    let (store, directory) = store("named-kernel", ArtifactLimits::default());
    let cache = directory.path().join("cache/kernel-build");
    let bytes = b"verified kernel data";
    let record = serde_json::to_vec(&serde_json::json!({
        "inputs": {
            "source_url": URL,
            "source_version": "6.1.155",
            "source_sha256": SHA,
            "profile_revision": "fixture-profile",
            "profile_sha256": SHA,
            "fragments": [],
        },
        "arch": GuestArch::X86_64,
        "config_sha256": SHA,
        "kernel_sha256": sha256_hex(bytes),
        "release": "6.1.155",
        "compiler": "fixture-compiler",
    }))
    .expect("kernel record");
    let key = sha256_hex(&record);
    let entry = cache.join("entries").join(&key);
    std::fs::create_dir_all(&entry).expect("entry directory");
    std::fs::create_dir_all(cache.join("tags")).expect("tag directory");
    std::fs::write(cache.join("tags/packet-capture"), key).expect("kernel tag");
    std::fs::write(entry.join("build.json"), record).expect("kernel record");
    let kernel = entry.join("vmlinux");
    std::fs::write(&kernel, bytes).expect("kernel payload");
    let resolved = block_on(store.firecracker_kernel_named("packet-capture", GuestArch::X86_64))
        .expect("verified named kernel");
    assert_eq!(resolved, kernel);
    std::fs::write(&kernel, b"changed kernel data").expect("changed payload");
    let error = block_on(store.firecracker_kernel_named("packet-capture", GuestArch::X86_64))
        .expect_err("changed data cannot boot");
    assert!(matches!(
        error.current_context(),
        SandboxError::ArtifactHashMismatch { .. }
    ));
}

#[test]
fn explicit_kernel_overrides_named_image_kernel() {
    use foundation_sandbox::shared::images::{apply_manifest, ImageManifest};
    use foundation_sandbox::shared::spec::{GuestArch, KernelSource, RootFs, SandboxSpec};

    let kernel = PathBuf::from("/custom/vmlinux");
    let rootfs = PathBuf::from("/image/rootfs.ext4");
    let mut manifest = ImageManifest::new(String::new(), GuestArch::X86_64, SHA.into(), 4096);
    manifest.kernel = Some("packet-capture".into());
    let mut spec = SandboxSpec::new(RootFs::Ext4Image(rootfs.clone()));
    assert_eq!(
        apply_manifest(&spec, rootfs.clone(), &manifest).kernel,
        Some(KernelSource::Named("packet-capture".into()))
    );
    spec.kernel = Some(KernelSource::Path(kernel.clone()));
    assert_eq!(
        apply_manifest(&spec, rootfs, &manifest).kernel,
        Some(KernelSource::Path(kernel))
    );
}
