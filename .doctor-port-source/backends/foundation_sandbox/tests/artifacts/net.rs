//! The network tests of the pinned artifacts.
//!
//! The tests download the pinned files and check their hashes.
//! Optional runs check the network first. Required runs report download errors.

use std::io::Read;

use foundation_sandbox::native::artifacts::manifest::{alpine_minirootfs, firecracker_ci_rootfs};
use foundation_sandbox::native::artifacts::{ArtifactLimits, ArtifactStore};
use foundation_sandbox::shared::spec::GuestArch;

use super::support::{self, Reply, TestServer};

/// A store for a real download.
fn real_store(tag: &str) -> (ArtifactStore, support::TempDir) {
    support::store(tag, ArtifactLimits::default())
}

/// A required test checks the real download without the optional speed probe.
fn network_required() -> bool {
    std::env::var("EWE_SANDBOX_E2E_REQUIRED").as_deref() == Ok("1")
}

#[test]
fn speed_probe_checks_the_response_head_before_the_body() {
    let server = TestServer::start(|path| match path {
        "/available" => Reply {
            status: 206,
            reason: "Partial Content",
            ..Reply::ok(b"prefix")
        },
        _ => Reply {
            status: 404,
            reason: "Not Found",
            ..Reply::ok(b"error message")
        },
    });
    assert!(support::network_fast_enough(&server.url("/available"), 6));
    assert!(!support::network_fast_enough(&server.url("/missing"), 6));
}

#[test]
fn alpine_dir_real() {
    let artifact = alpine_minirootfs(GuestArch::host());
    if !network_required() && !support::network_fast_enough(artifact.url, 256 * 1024) {
        eprintln!("skipping alpine_dir_real: the network is not available or too slow");
        return;
    }
    let (store, _directory) = real_store("alpine-real");
    let root = support::block_on(store.alpine_rootfs_dir(GuestArch::host()))
        .expect("the real Alpine archive unpacks");
    assert!(
        root.join("bin/busybox").exists(),
        "the tree has no bin/busybox at {}",
        root.display()
    );
}

#[test]
fn ci_rootfs_real() {
    let artifact = firecracker_ci_rootfs(GuestArch::host());
    if !network_required() && !support::network_fast_enough(artifact.url, 1024 * 1024) {
        eprintln!("skipping ci_rootfs_real: the network is not available or too slow");
        return;
    }
    let (store, _directory) = real_store("ci-rootfs-real");
    let path = support::block_on(store.firecracker_ci_rootfs(GuestArch::host()))
        .expect("the real squashfs image downloads");
    let mut file = std::fs::File::open(&path).expect("the image is there");
    let mut magic = [0u8; 4];
    file.read_exact(&mut magic)
        .expect("the image has four bytes");
    assert_eq!(&magic, b"hsqs", "the image is not a squashfs image");
}
