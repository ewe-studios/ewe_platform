use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use foundation_macros::valtron_test;
use foundation_nativeapis::native::vfs::NativeFs;
use foundation_sandbox::native::install::artifact::{
    activate_executable, firecracker_release, matches_executable,
};
use foundation_sandbox::native::install::{managed_firecracker, managed_guest};
use foundation_sandbox::shared::error::SandboxError;
use foundation_sandbox::shared::spec::GuestArch;
use sha2::{Digest, Sha256};

struct Directory(PathBuf);

impl Directory {
    fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let path = std::env::temp_dir().join(format!(
            "sandbox-install-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&path).expect("create an isolated installation directory");
        Self(path)
    }
}

impl Drop for Directory {
    fn drop(&mut self) {
        if let Err(error) = std::fs::remove_dir_all(&self.0) {
            eprintln!("remove test installation directory: {error}");
        }
    }
}

#[valtron_test]
async fn failed_update_keeps_previous_executable() {
    let directory = Directory::new();
    let stage = directory.0.join(".stage");
    let active = directory.0.join("installed");
    let files = NativeFs::for_host(&directory.0).unwrap();
    let original = b"original executable";
    let original_hash = format!("{:x}", Sha256::digest(original));

    std::fs::write(&stage, original).unwrap();
    activate_executable(&files, &stage, &active, &original_hash)
        .await
        .expect("activate the original executable");
    assert!(matches_executable(&files, &active, &original_hash)
        .await
        .unwrap());

    let valid_update = b"verified update";
    let update_hash = format!("{:x}", Sha256::digest(valid_update));
    std::fs::write(&stage, b"corrupt update").unwrap();
    let error = activate_executable(&files, &stage, &active, &update_hash)
        .await
        .expect_err("refuse a wrong digest");
    assert!(matches!(
        error.current_context(),
        SandboxError::ArtifactHashMismatch { .. }
    ));
    assert!(matches_executable(&files, &active, &original_hash)
        .await
        .unwrap());

    std::fs::remove_file(&stage).unwrap();
    std::os::unix::fs::symlink(&active, &stage).unwrap();
    assert!(activate_executable(&files, &stage, &active, &original_hash)
        .await
        .is_err());
    assert!(matches_executable(&files, &active, &original_hash)
        .await
        .unwrap());
    std::fs::remove_file(&stage).unwrap();

    std::fs::write(&stage, valid_update).unwrap();
    activate_executable(&files, &stage, &active, &update_hash)
        .await
        .expect("install a checked update");
    assert!(matches_executable(&files, &active, &update_hash)
        .await
        .unwrap());
}

#[test]
fn managed_paths_and_pins_follow_the_guest_processor() {
    let base = PathBuf::from("cache");
    assert_eq!(managed_firecracker(&base), base.join("tools/firecracker"));
    assert_eq!(
        managed_guest(&base, GuestArch::Aarch64),
        base.join("tools/guest/aarch64/ewe_sandbox_slave"),
    );
    assert_eq!(
        managed_guest(&base, GuestArch::X86_64),
        base.join("tools/guest/x86_64/ewe_sandbox_slave"),
    );
    let arm = firecracker_release(GuestArch::Aarch64);
    let x86 = firecracker_release(GuestArch::X86_64);
    assert_eq!(arm.version, x86.version);
    assert_ne!(arm.archive_sha256, x86.archive_sha256);
    assert_ne!(arm.executable_sha256, x86.executable_sha256);
}
