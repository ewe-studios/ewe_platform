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

#[cfg(target_arch = "x86_64")]
#[test]
fn build_api_preserves_existing_tag_and_lock_on_checksum_conflict() {
    use foundation_sandbox::native::artifacts::kernelfile::KernelBuildOptions;
    use foundation_sandbox::native::artifacts::ArtifactLimits;
    use foundation_sandbox::shared::error::SandboxError;
    use foundation_sandbox::shared::host::{HostConfig, SandboxHost};

    use super::support::{block_on, store};

    let (store, directory) = store("kernel-lock", ArtifactLimits::default());
    let host = SandboxHost::native(HostConfig {
        cache_dir: store.cache_dir().to_path_buf(),
        ..HostConfig::default()
    });
    let file = directory.path().join("Kernelfile");
    std::fs::write(
        &file,
        format!(
            "FROM \"{URL}\" WITH_SHA {}\nPROFILE firecracker/x86_64\n",
            "0".repeat(64)
        ),
    )
    .expect("recipe");
    let lock = file.with_extension("lock");
    let prior = serde_json::to_vec(&serde_json::json!({
        "source_url": URL,
        "source_version": "6.1.155",
        "source_sha256": SHA,
        "profile_revision": "7db02adc28eaeb5f54a0d4a8c312e7e9954070b6",
        "profile_sha256": "391d8d498f89e56b391be5ea4a7501ebc44e6d094331ecaabdefed1da6b28a96",
        "fragments": [],
    }))
    .expect("prior lock");
    std::fs::write(&lock, &prior).expect("locked inputs");
    let tags = store.cache_dir().join("kernel-build/tags");
    std::fs::create_dir_all(&tags).expect("tags");
    let tag = tags.join("packet-capture");
    std::fs::write(&tag, SHA).expect("previous tag");
    let options = KernelBuildOptions {
        file,
        tag: "packet-capture".into(),
        path: String::new(),
        jobs: 1,
    };
    let error = block_on(store.build_kernel(&options, &host))
        .expect_err("the supplied checksum conflicts with the prior lock");
    assert!(matches!(
        error.current_context(),
        SandboxError::ArtifactHashMismatch { expected, actual }
        if expected == SHA && actual == &"0".repeat(64)
    ));
    assert_eq!(std::fs::read(lock).expect("preserved lock"), prior);
    assert_eq!(std::fs::read_to_string(tag).expect("preserved tag"), SHA);
}

#[test]
fn parses_target_neutral_and_target_specific_profiles() {
    use foundation_sandbox::native::artifacts::kernelfile::KernelDriver;
    use foundation_sandbox::shared::spec::GuestArch;

    let portable =
        Kernelfile::parse("FROM linux:6.1.155\nPROFILE firecracker").expect("portable profile");
    assert_eq!(portable.driver, KernelDriver::Firecracker);
    assert_eq!(portable.fixed_arch, None);

    let arm =
        Kernelfile::parse("FROM linux:6.12.62\nPROFILE libkrun/aarch64").expect("Arm64 profile");
    assert_eq!(arm.driver, KernelDriver::Libkrun);
    assert_eq!(arm.fixed_arch, Some(GuestArch::Aarch64));
    assert_eq!(arm.source_version.as_deref(), Some("6.12.62"));
}

#[cfg(target_os = "linux")]
#[test]
fn portable_api_rejects_fixed_profile_for_both_targets_before_publication() {
    use foundation_sandbox::native::artifacts::kernelfile::{
        KernelTargets, PortableKernelBuildOptions,
    };
    use foundation_sandbox::native::artifacts::ArtifactLimits;
    use foundation_sandbox::shared::host::{HostConfig, SandboxHost};

    use super::support::{block_on, store};

    let (store, directory) = store("kernel-wrong-target", ArtifactLimits::default());
    let host = SandboxHost::native(HostConfig {
        cache_dir: store.cache_dir().to_path_buf(),
        ..HostConfig::default()
    });
    let file = directory.path().join("Kernelfile");
    std::fs::write(&file, "FROM linux:6.1.155\nPROFILE firecracker/x86_64").expect("recipe");
    let output_dir = directory.path().join("builds");
    let previous = output_dir.join("amd64/vmlinux");
    std::fs::create_dir_all(previous.parent().expect("output parent")).expect("previous output");
    std::fs::write(&previous, b"existing kernel").expect("previous kernel");

    let options = PortableKernelBuildOptions {
        file: file.clone(),
        targets: KernelTargets::All,
        output_dir,
        tag: None,
        path: String::new(),
        jobs: 1,
    };
    let error = block_on(store.build_portable_kernels(&options, &host))
        .expect_err("fixed profile cannot build both targets");
    assert!(error.to_string().contains("arm64"), "{error}");
    assert!(!file.with_extension("lock").exists());
    assert!(!options.output_dir.join("arm64").exists());
    assert_eq!(
        std::fs::read(&previous).expect("previous kernel"),
        b"existing kernel"
    );
}
