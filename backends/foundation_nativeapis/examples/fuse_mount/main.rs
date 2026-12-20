//! Prepare a virtual file system for Filesystem in Userspace (FUSE) on Linux.
//! This example builds the mount configuration and leaves the file system unmounted.

#[cfg(not(target_os = "linux"))]
fn main() -> std::io::Result<()> {
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "The fuse_mount example requires Linux with FUSE support.",
    ))
}

#[cfg(target_os = "linux")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use foundation_nativeapis::native::vfs::fuse::{FuseMount, FuseMountOptions};
    use foundation_nativeapis::shared::vfs::{
        memory_delta::MemoryDelta, memory_fs::MemoryFs, overlay_fs::OverlayFileSystem, SyncFs,
    };
    use foundation_nativeapis::VfsFileSystem;

    let ctx = foundation_context::Ctx::host();
    let base = MemoryFs::new(ctx.clone());
    base.write_file("/hello.txt", b"Hello from FUSE!\n")?;
    base.write_file("/readme.md", b"This is a FUSE-mounted MemoryFs.\n")?;
    base.mkdir_all("/src")?;
    base.write_file("/src/main.rs", b"fn main() { println!(\"Hello\"); }")?;

    let overlay = OverlayFileSystem::new(base, MemoryDelta::new(ctx.clone()));
    let fuse = FuseMount::new(SyncFs::new(overlay), FuseMountOptions::default(), ctx);
    let mount_point = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "/tmp/vfs-fuse".to_string());
    std::fs::create_dir_all(&mount_point)?;
    println!("Prepared {fuse:?} for {mount_point}. The file system remains unmounted.");
    Ok(())
}
