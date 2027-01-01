//! The image store laws of section 7 (feature 12): commit, tags, snapshots and
//! the work-file sweep. Every test uses real files.

use std::io::{Seek, SeekFrom, Write};
use std::os::unix::fs::MetadataExt as _;

use foundation_sandbox::shared::spec::{GuestArch, ImageRef};

use super::support;

/// See the [native storage guide](../../docs/guides/local/how-to-migrate-native-storage.md).
#[cfg(feature = "artifacts")]
#[test]
fn image_and_artifact_caches_require_the_configured_native_pair() {
    use foundation_sandbox::native::{artifacts::ArtifactStore, images::ImageStore};

    let dir = support::TempDir::new("bound-cache");
    let host = support::host(
        &dir,
        foundation_sandbox::shared::limits::ImageLimits::default(),
    );
    let ctx = crate::control::support::ctx(93).0;
    support::inject_files(&ctx, &dir);
    ctx.store(host.clone());
    let store = crate::pool::block_on(ImageStore::open(ctx.clone()))
        .expect("bind the empty native storage pair");
    crate::pool::block_on(store.initialize()).expect("initialize the bound cache");

    let artifact = crate::pool::block_on(ArtifactStore::for_host(ctx.clone()))
        .expect("select the same bound cache");
    assert_eq!(
        artifact.cache_dir(),
        host.config.cache_dir.canonicalize().unwrap()
    );
    assert!(artifact.cache_dir().join("images/store").is_dir());

    let mut foreign = host;
    let foreign_cache = dir.path().join("foreign-cache");
    std::fs::create_dir(&foreign_cache).expect("create the unbound alternate cache");
    std::fs::write(foreign_cache.join("receipt"), b"preserve").unwrap();
    let image_root = artifact.cache_dir().join("images/store");
    std::fs::remove_dir(&image_root).expect("remove the empty image directory");
    std::os::unix::fs::symlink(&foreign_cache, &image_root)
        .expect("substitute the image directory");
    assert!(crate::pool::block_on(store.list()).is_err());
    std::sync::Arc::make_mut(&mut foreign.config).cache_dir = foreign_cache.clone();
    let reopened = ctx.fork();
    reopened.store(foreign);
    assert!(crate::pool::block_on(ImageStore::open(reopened.clone())).is_err());
    assert!(crate::pool::block_on(ArtifactStore::for_host(reopened)).is_err());
    assert_eq!(
        std::fs::read(foreign_cache.join("receipt")).unwrap(),
        b"preserve"
    );
    assert!(!foreign_cache.join("images").exists());
}

#[test]
fn manifest_roundtrip() {
    let manifest = support::manifest(GuestArch::host());
    let json = serde_json::to_vec(&manifest).expect("the manifest encodes");
    let decoded: foundation_sandbox::shared::images::ImageManifest =
        serde_json::from_slice(&json).expect("the manifest decodes");
    assert_eq!(decoded, manifest);
}

#[test]
fn commit_is_atomic() {
    let (store, dir, _ctx) = support::store("atomic");
    let work = dir.path().join("work.ext4");
    std::fs::write(&work, b"image-bytes").expect("the work file is written");
    let reference = crate::pool::block_on(store.commit(
        work,
        support::manifest(GuestArch::host()),
        Some("tool"),
    ))
    .expect("the commit succeeds");
    let ImageRef::Tag(tag) = &reference else {
        panic!("a commit with a tag returns the tag");
    };
    assert_eq!(tag, "tool");
    let store_root = dir.path().join("cache/images/store");
    let entries: Vec<_> = std::fs::read_dir(&store_root)
        .expect("the store exists")
        .map(|entry| entry.expect("an entry").file_name())
        .collect();
    assert_eq!(entries.len(), 1, "one committed image");
    let name = entries[0].to_string_lossy();
    assert_eq!(name.len(), 32, "the directory is the 32-character key");
    assert!(!name.contains(".tmp-"), "no temporary directory stays");
    let image = store_root.join(name.as_ref());
    assert!(image.join("rootfs.ext4").exists());
    assert!(image.join("manifest.json").exists());
    let manifest: foundation_sandbox::shared::images::ImageManifest =
        serde_json::from_slice(&std::fs::read(image.join("manifest.json")).expect("the manifest"))
            .expect("the manifest parses");
    assert_eq!(manifest.key, name.as_ref());
    assert_eq!(manifest.rootfs_size, 11);
    assert_eq!(manifest.rootfs_sha256.len(), 64);
}

#[test]
fn commit_same_key_keeps_first() {
    let (store, dir, _ctx) = support::store("same-key");
    // The store work directory exists only after the first commit. Use the real
    // one that `ImageStore::new` made.
    let work = dir.path().join("cache/images/work/first.ext4");
    std::fs::write(&work, b"same-bytes").expect("the first work file");
    let first =
        crate::pool::block_on(store.commit(work, support::manifest(GuestArch::host()), None))
            .expect("the first commit");
    assert_eq!(
        first,
        ImageRef::Key("7ad5509fac1a1be4a59ae87959468840".to_string()),
        "the direct commit uses the first half of the disk SHA-256"
    );
    let work = dir.path().join("cache/images/work/second.ext4");
    std::fs::write(&work, b"same-bytes").expect("the second work file");
    let second_path = work.clone();
    let second =
        crate::pool::block_on(store.commit(work, support::manifest(GuestArch::host()), None))
            .expect("the second commit");
    assert_eq!(first, second, "the same bytes give the same reference");
    assert!(!second_path.exists(), "the second work file is removed");
    let (path, _manifest) = crate::pool::block_on(store.resolve(&first)).expect("resolves");
    assert_eq!(std::fs::read(path).expect("the image"), b"same-bytes");
}

#[test]
fn tag_points_to_key() {
    let (store, dir, _ctx) = support::store("tag");
    let work = dir.path().join("cache/images/work/tool.ext4");
    std::fs::write(&work, b"tool-image").expect("the work file");
    let reference = crate::pool::block_on(store.commit(
        work,
        support::manifest(GuestArch::host()),
        Some("tool"),
    ))
    .expect("the commit");
    let ImageRef::Tag(tag) = reference else {
        panic!("the commit returns the tag");
    };
    let tag_body = std::fs::read(dir.path().join("cache/images/tags").join(&tag))
        .expect("the tag file exists");
    let key = String::from_utf8(tag_body).expect("the key is text");
    assert_eq!(key.len(), 32);
    let (path, manifest) =
        crate::pool::block_on(store.resolve(&ImageRef::Tag(tag))).expect("the tag resolves");
    assert_eq!(manifest.key, key);
    assert_eq!(
        path.file_name().and_then(std::ffi::OsStr::to_str),
        Some("rootfs.ext4")
    );
}

#[test]
fn remove_removes_tag() {
    let (store, dir, _ctx) = support::store("remove");
    let work = dir.path().join("cache/images/work/tool.ext4");
    std::fs::write(&work, b"tool-image").expect("the work file");
    let ImageRef::Tag(tag) = crate::pool::block_on(store.commit(
        work,
        support::manifest(GuestArch::host()),
        Some("tool"),
    ))
    .expect("the commit") else {
        panic!("the commit returns the tag");
    };
    crate::pool::block_on(store.remove(&ImageRef::Tag(tag.clone()))).expect("the remove");
    assert!(!dir.path().join("cache/images/tags").join(&tag).exists());
    assert!(crate::pool::block_on(store.resolve(&ImageRef::Tag(tag))).is_err());
}

#[test]
fn work_files_expire() {
    let dir = support::TempDir::new("expire");
    let (ctx, clock) = crate::control::support::ctx(92);
    support::inject_files(&ctx, &dir);
    let store = foundation_sandbox::native::images::ImageStore::new(
        ctx.clone(),
        support::host(&dir, support::tiny_age()),
    );
    crate::pool::block_on(store.initialize()).expect("the image cache opens");
    let old = dir.path().join("cache/images/work/aaaaaaaaaaaaaaaa.ext4");
    std::fs::write(&old, b"old").expect("the old work file");
    let file = std::fs::File::open(&old).expect("the old work file opens");
    let epoch = foundation_compact::SystemTime::UNIX_EPOCH;
    file.set_times(
        std::fs::FileTimes::new()
            .set_modified(epoch)
            .set_accessed(epoch),
    )
    .expect("the old time is set");
    let unrelated = dir.path().join("cache/images/work/operator-notes.ext4");
    std::fs::write(&unrelated, b"operator notes").expect("the unrelated file");
    std::fs::File::open(&unrelated)
        .expect("the unrelated file opens")
        .set_times(std::fs::FileTimes::new().set_modified(epoch))
        .expect("the unrelated file is old");
    let fresh = dir.path().join("cache/images/work/bbbbbbbbbbbbbbbb.ext4");
    std::fs::write(&fresh, b"fresh").expect("the fresh work file");
    clock.advance_wall(std::time::Duration::from_secs(2));
    let reopened = foundation_sandbox::native::images::ImageStore::new(
        ctx,
        support::host(&dir, support::tiny_age()),
    );
    crate::pool::block_on(reopened.initialize()).expect("the image cache reopens");
    assert!(!old.exists(), "the old work file is removed");
    assert!(fresh.exists(), "the fresh work file stays");
    assert!(unrelated.exists(), "the unrelated file stays");
}

#[test]
fn snapshot_equal_bytes() {
    let (store, dir, _ctx) = support::store("snapshot");
    let source = dir.path().join("source.ext4");
    std::fs::write(&source, b"snapshot-body").expect("the source");
    let copy = crate::pool::block_on(store.snapshot(&source)).expect("the snapshot");
    assert_eq!(
        std::fs::read(&source).expect("the source"),
        std::fs::read(&copy).expect("the copy")
    );
}

#[test]
fn snapshot_keeps_holes() {
    let (store, dir, _ctx) = support::store("holes");
    let source = dir.path().join("source.ext4");
    let size = 4 * 1024 * 1024_u64;
    let mut file = std::fs::File::create(&source).expect("the source");
    file.set_len(size).expect("the length");
    file.seek(SeekFrom::Start(3 * 1024 * 1024))
        .expect("the seek");
    file.write_all(b"island").expect("the island");
    file.flush().expect("the flush");
    drop(file);
    let copy = crate::pool::block_on(store.snapshot(&source)).expect("the snapshot");
    let source_meta = std::fs::metadata(&source).expect("the source metadata");
    let copy_meta = std::fs::metadata(&copy).expect("the copy metadata");
    assert_eq!(source_meta.len(), copy_meta.len());
    let source_blocks = source_meta.blocks();
    let copy_blocks = copy_meta.blocks();
    assert!(
        copy_blocks <= source_blocks + 2048,
        "the copy keeps the holes: source {source_blocks} blocks, copy {copy_blocks} blocks"
    );
    let at = |path: &std::path::Path| {
        use std::io::{Read, Seek};
        let mut file = std::fs::File::open(path).expect("the file opens");
        file.seek(SeekFrom::Start(3 * 1024 * 1024))
            .expect("the seek");
        let mut buffer = [0_u8; 6];
        file.read_exact(&mut buffer).expect("the island reads");
        buffer
    };
    assert_eq!(at(&source), at(&copy));
}

/// A virtual file system copy preserves sparse image contents and allocation.
#[test]
fn sparse_copy_keeps_holes() {
    let (_store, dir, _ctx) = support::store("sparse");
    let source = dir.path().join("source.ext4");
    let size = 4 * 1024 * 1024_u64;
    let mut file = std::fs::File::create(&source).expect("the source");
    file.set_len(size).expect("the length");
    file.seek(SeekFrom::Start(3 * 1024 * 1024))
        .expect("the seek");
    file.write_all(b"island").expect("the island");
    file.flush().expect("the flush");
    drop(file);
    let copy = dir.path().join("copy.ext4");
    let files = foundation_nativeapis::native::vfs::NativeFs::for_host(dir.path()).unwrap();
    crate::pool::block_on(files.clone_path_async(source.clone(), copy.clone()))
        .expect("copy the sparse image");
    let source_blocks = std::fs::metadata(&source)
        .expect("the source metadata")
        .blocks();
    let copy_blocks = std::fs::metadata(&copy)
        .expect("the copy metadata")
        .blocks();
    assert!(
        copy_blocks <= source_blocks + 2048,
        "the sparse copy keeps the holes: source {source_blocks} blocks, copy {copy_blocks} blocks"
    );
    assert_eq!(
        std::fs::read(&source).expect("the source"),
        std::fs::read(&copy).expect("the copy")
    );
}

#[cfg(target_os = "linux")]
#[test]
fn portable_image_export_checks_the_disk_and_preserves_the_kernel() {
    use foundation_sandbox::native::images::ImageStore;
    use foundation_sandbox::shared::host::{HostConfig, SandboxHost};
    use foundation_sandbox::shared::limits::{ImageLimits, ImageVerification};

    let directory = support::TempDir::new("portable-export");
    let ctx = foundation_context::Ctx::host();
    let system = foundation_core::env::system(&ctx).expect("the native test effects");
    ctx.store(system);
    let host = SandboxHost::native(HostConfig {
        cache_dir: directory.path().join("cache"),
        image_limits: ImageLimits::default().with_verification(ImageVerification::Manual),
        ..HostConfig::default()
    });
    support::inject_files(&ctx, &directory);
    let store = ImageStore::new(ctx, host);
    let base = directory.path().join("base");
    std::fs::create_dir(&base).expect("base directory");
    std::fs::write(base.join("hello"), b"portable guest").expect("base content");
    let image = crate::pool::block_on(store.create_from_directory(&base, 16, None))
        .expect("real ext4 image");
    let (cached, expected) = crate::pool::block_on(store.resolve(&image)).expect("committed disk");
    let output = directory.path().join("builds");
    let kernel_dir = output.join("amd64");
    std::fs::create_dir_all(&kernel_dir).expect("kernel directory");
    let kernel = kernel_dir.join("vmlinux");
    std::fs::write(&kernel, b"independent kernel").expect("kernel sentinel");

    let record =
        crate::pool::block_on(store.export_portable(&image, &output)).expect("the export succeeds");
    assert_eq!(record, expected);
    assert_eq!(record.arch, GuestArch::host());
    assert_eq!(record.rootfs_size, 16 * 1024 * 1024);
    assert_eq!(
        std::fs::read(output.join("guest.ext4")).expect("the exported disk"),
        std::fs::read(&cached).expect("the cached disk")
    );
    let checksum = std::fs::read_to_string(output.join("guest.sha256")).expect("the checksums");
    assert_eq!(checksum, format!("{}  guest.ext4\n", record.rootfs_sha256));
    let manifest = std::fs::read(output.join("guest.json")).expect("the build record");
    assert_eq!(
        serde_json::from_slice::<foundation_sandbox::shared::images::ImageManifest>(&manifest)
            .expect("decoded record"),
        record
    );

    let mut corrupt = std::fs::OpenOptions::new()
        .write(true)
        .open(&cached)
        .expect("cached disk for corruption test");
    corrupt.seek(SeekFrom::End(-1)).expect("final byte");
    corrupt.write_all(&[0xff]).expect("corrupt the cached disk");
    let error = crate::pool::block_on(store.export_portable(&image, &output))
        .expect_err("the corrupt cached disk cannot replace the export");
    assert!(matches!(
        error.current_context(),
        foundation_sandbox::shared::error::SandboxError::ArtifactHashMismatch { .. }
    ));
    let output_disk = std::fs::read(output.join("guest.ext4")).expect("previous disk survives");
    assert_ne!(output_disk.last(), Some(&0xff));
    assert_eq!(
        std::fs::read(output.join("guest.json")).expect("previous record"),
        manifest
    );
    assert_eq!(
        std::fs::read(kernel).expect("kernel survives"),
        b"independent kernel"
    );
    assert_eq!(
        std::fs::read_to_string(output.join("guest.sha256")).expect("previous checksum"),
        checksum
    );
    for entry in std::fs::read_dir(output).expect("export directory") {
        let entry = entry.expect("export directory entry");
        assert!(
            !entry.file_name().to_string_lossy().contains(".tmp-"),
            "failed export must remove its staging files: {:?}",
            entry.file_name()
        );
    }
}

#[test]
fn verification_policies_check_the_current_disk() {
    use foundation_sandbox::native::images::ImageStore;
    use foundation_sandbox::shared::error::SandboxError;
    use foundation_sandbox::shared::limits::{ImageLimits, ImageVerification};

    let (store, dir, ctx) = support::store("verification");
    let work = dir.path().join("verified.ext4");
    std::fs::write(&work, b"known bytes").expect("work disk");
    let image = crate::pool::block_on(store.commit(
        work,
        support::manifest(GuestArch::host()),
        Some("verified"),
    ))
    .expect("committed image");
    let (disk, _) = crate::pool::block_on(store.resolve(&image)).expect("first verification");
    assert_eq!(store.verification_reads(), 1);
    let receipt = disk.with_file_name(".verification-v1");
    let receipt_inode = || std::fs::metadata(&receipt).expect("receipt exists").ino();
    let first = receipt_inode();
    let reopened = ImageStore::new(ctx.clone(), support::host(&dir, ImageLimits::default()));
    for _ in 0..3 {
        crate::pool::block_on(reopened.resolve(&image)).expect("verified cache hit");
        assert_eq!(first, receipt_inode(), "cache hit does not write a receipt");
        assert_eq!(reopened.verification_reads(), 0);
    }

    let limits = ImageLimits::default().with_verification(ImageVerification::Always);
    let always = ImageStore::new(ctx.clone(), support::host(&dir, limits));
    crate::pool::block_on(always.resolve(&image)).expect("always verifies");
    assert_ne!(first, receipt_inode());
    let second = receipt_inode();
    crate::pool::block_on(always.resolve(&image)).expect("always verifies again");
    assert_ne!(second, receipt_inode());
    assert_eq!(always.verification_reads(), 2);

    std::fs::remove_file(&receipt).expect("remove receipt");
    crate::pool::block_on(reopened.resolve(&image)).expect("rebuild missing receipt");
    assert_eq!(reopened.verification_reads(), 1);
    let previous = std::fs::read(&receipt).expect("verified receipt");
    std::fs::write(&disk, b"other bytes").expect("same-size edit");
    let error = crate::pool::block_on(reopened.resolve(&image)).expect_err("edited disk rejected");
    assert!(matches!(
        error.current_context(),
        SandboxError::ArtifactHashMismatch { .. }
    ));
    assert_eq!(std::fs::read(&receipt).expect("receipt"), previous);

    assert_eq!(reopened.verification_reads(), 2);
    let error = crate::pool::block_on(always.resolve(&image)).expect_err("always rejects damage");
    assert!(matches!(
        error.current_context(),
        SandboxError::ArtifactHashMismatch { .. }
    ));
    assert_eq!(always.verification_reads(), 3);
    assert_eq!(std::fs::read(&receipt).expect("receipt"), previous);

    let limits = ImageLimits::default().with_verification(ImageVerification::Manual);
    let manual = ImageStore::new(ctx, support::host(&dir, limits));
    crate::pool::block_on(manual.resolve(&image)).expect("policy permits manual checking");
    crate::pool::block_on(manual.resolve(&image)).expect("manual skips each automatic check");
    assert_eq!(manual.verification_reads(), 0);
    assert!(crate::pool::block_on(manual.verify(&image)).is_err());
    assert_eq!(manual.verification_reads(), 1);
    std::fs::write(&disk, b"wrong size").expect("size change");
    assert!(crate::pool::block_on(reopened.resolve(&image)).is_err());
    assert_eq!(
        reopened.verification_reads(),
        2,
        "size mismatch needs no hash"
    );

    let replacement = disk.with_file_name("replacement");
    std::fs::write(&replacement, b"known bytes").expect("replacement disk");
    std::fs::rename(replacement, &disk).expect("replace image inode");
    crate::pool::block_on(reopened.resolve(&image)).expect("verify matching replacement");
    assert_eq!(reopened.verification_reads(), 3);
    assert_ne!(std::fs::read(&receipt).expect("receipt"), previous);
    crate::pool::block_on(manual.verify(&image)).expect("explicit verify on intact disk");
    assert_eq!(manual.verification_reads(), 2);
}

#[test]
fn verification_receipt_limit_is_configurable_and_rejects_oversized_receipts() {
    use foundation_sandbox::native::images::ImageStore;
    use foundation_sandbox::shared::limits::ImageLimits;

    let defaults = ImageLimits::default();
    assert_eq!(defaults.verification_receipt_max_bytes, 2 * 1024);

    let (store, dir, ctx) = support::store("verification-receipt-limit");
    let work = dir.path().join("verified.ext4");
    std::fs::write(&work, b"known bytes").expect("work disk");
    let image = crate::pool::block_on(store.commit(
        work,
        support::manifest(GuestArch::host()),
        Some("verified"),
    ))
    .expect("committed image");
    let (disk, _) = crate::pool::block_on(store.resolve(&image)).expect("first verification");
    let receipt = disk.with_file_name(".verification-v1");
    let valid_receipt = std::fs::read(&receipt).expect("receipt exists");
    let limit = valid_receipt.len() + 8;
    let limits = ImageLimits::default().with_verification_receipt_max_bytes(limit);
    assert_eq!(limits.verification_receipt_max_bytes, limit);

    let mut oversized_receipt = valid_receipt;
    oversized_receipt.resize(limit + 1, b' ');
    std::fs::write(&receipt, oversized_receipt).expect("oversized valid receipt");

    let verifier = ImageStore::new(ctx, support::host(&dir, limits));
    crate::pool::block_on(verifier.resolve(&image)).expect("disk is reverified");
    assert_eq!(verifier.verification_reads(), 1);
    assert!(
        std::fs::metadata(&receipt)
            .expect("replacement receipt")
            .len()
            <= limit as u64,
        "the replacement receipt fits the configured limit"
    );
}
