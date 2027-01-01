//! Format directory-backed images and check their capacity and free space.

use std::fs::{self, File};
use std::io::{Read as _, Seek as _, SeekFrom};
use std::os::unix::fs::symlink;

use foundation_context::Ctx;
use foundation_sandbox::native::images::ImageStore;
use foundation_sandbox::shared::error::SandboxError;
use foundation_sandbox::shared::host::{HostConfig, SandboxHost};
use foundation_sandbox::shared::limits::ImageLimits;

use super::support::{inject_files, TempDir};

const MIB: u64 = 1024 * 1024;

fn directory_store(directory: &TempDir, limits: ImageLimits) -> ImageStore {
    let ctx = Ctx::host();
    ctx.store(foundation_core::env::system(&ctx).expect("the native test effects"));
    inject_files(&ctx, directory);
    ImageStore::new(
        ctx,
        SandboxHost::native(HostConfig {
            cache_dir: directory.path().join("cache"),
            image_limits: limits,
            ..HostConfig::default()
        }),
    )
}

/// See the [image guide](../../docs/guides/local/how-to-import-a-sandbox-image.md).
#[test]
fn automatic_directory_extent_leaves_free_blocks_and_inodes() {
    let dir = TempDir::new("automatic-directory-capacity");
    let reserve = 16 * MIB;
    let limits = ImageLimits::default()
        .with_auto_reserve_bytes(reserve)
        .with_default_size_mib(64);
    let store = directory_store(&dir, limits);
    let source = dir.path().join("source");
    fs::create_dir(&source).unwrap();
    for number in 0..1024 {
        fs::write(source.join(format!("small-{number}")), b"content").unwrap();
    }
    fs::write(source.join("payload"), vec![0xa5; 3 * 1024 * 1024]).unwrap();
    let external = dir.path().join("external");
    fs::create_dir(&external).unwrap();
    File::create(external.join("large.bin"))
        .unwrap()
        .set_len(128 * MIB)
        .unwrap();
    symlink("../external", source.join("external-link")).unwrap();

    let image = crate::pool::block_on(store.create_from_directory(&source, 0, None)).unwrap();
    let (disk, manifest) = crate::pool::block_on(store.resolve(&image)).unwrap();
    assert!(manifest.rootfs_size < 64 * MIB);
    let reader = ext4_view::Ext4::load_from_path(&disk).unwrap();
    let link = reader.read_link("/external-link").unwrap();
    assert_eq!(link.as_ref(), b"../external");

    let mut disk = File::open(disk).unwrap();
    let mut superblock = [0; 28];
    disk.seek(SeekFrom::Start(1024)).unwrap();
    disk.read_exact(&mut superblock).unwrap();
    let word = |offset| u32::from_le_bytes(superblock[offset..offset + 4].try_into().unwrap());
    let block_bytes = 1024_u64 << word(24);
    let free_bytes = u64::from(word(12)) * block_bytes;
    let free_inodes = word(16);
    assert!(
        free_bytes >= reserve,
        "the formatted disk leaves {free_bytes} free bytes"
    );
    assert!(free_inodes > 0, "the image has additional free inodes");
    eprintln!(
        "Directory disk capacity {} bytes; {free_bytes} free bytes; {free_inodes} free inodes",
        manifest.rootfs_size
    );
}

/// See the [image guide](../../docs/guides/local/how-to-import-a-sandbox-image.md).
#[test]
fn directory_ceiling_does_not_change_explicit_or_blank_capacity() {
    let dir = TempDir::new("directory-capacity-limit");
    let store = directory_store(
        &dir,
        ImageLimits::default()
            .with_default_size_mib(16)
            .with_auto_reserve_bytes(8 * MIB),
    );
    let source = dir.path().join("source");
    fs::create_dir(&source).unwrap();
    fs::write(source.join("file"), b"example").unwrap();
    let image = crate::pool::block_on(store.create_from_directory(&source, 24, None)).unwrap();
    let (_, manifest) = crate::pool::block_on(store.resolve(&image)).unwrap();
    assert_eq!(manifest.rootfs_size, 24 * MIB);
    let blank = crate::pool::block_on(store.create_blank(0)).unwrap();
    assert_eq!(fs::metadata(blank).unwrap().len(), 16 * MIB);

    let link = dir.path().join("source-link");
    symlink(&source, &link).unwrap();
    let error = crate::pool::block_on(store.create_from_directory(&link, 0, None)).unwrap_err();
    assert!(matches!(
        error.current_context(),
        SandboxError::InvalidSpec { .. }
    ));

    File::create(source.join("oversized"))
        .unwrap()
        .set_len(32 * MIB)
        .unwrap();
    let error = crate::pool::block_on(store.create_from_directory(&source, 0, None)).unwrap_err();
    assert!(matches!(
        error.current_context(),
        SandboxError::InvalidSpec { field, .. } if field == "image disk size"
    ));
}
