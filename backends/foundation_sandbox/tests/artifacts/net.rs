//! The network tests of the pinned artifacts.
//!
//! The tests download the pinned files and check their hashes.
//! Optional runs check the network first. Required runs report download errors.

use std::{
    io::{self, Read},
    path::PathBuf,
};

use foundation_sandbox::native::artifacts::manifest::{alpine_minirootfs, firecracker_ci_rootfs};
use foundation_sandbox::native::artifacts::{ArtifactLimits, ArtifactSpec, ArtifactStore};
use foundation_sandbox::shared::spec::GuestArch;
use sha2::{Digest, Sha256};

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

/// Get a pinned file and check its bytes, including when the store reuses it.
fn verified_file(store: &ArtifactStore, spec: &ArtifactSpec, size: u64) -> io::Result<PathBuf> {
    let path = support::block_on(store.ensure(spec)).map_err(io::Error::other)?;
    let file = std::fs::File::open(&path)?;
    let mut hash = Sha256::new();
    let count = io::copy(&mut file.take(size.saturating_add(1)), &mut hash)?;
    if count != size || format!("{:x}", hash.finalize()) != spec.sha256 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "cached fixture bytes differ from the pin",
        ));
    }
    Ok(path)
}

#[test]
fn shared_firecracker_fixture_checks_a_reused_file() {
    let body = b"hsqs fixture";
    let server = TestServer::start(move |_| Reply::ok(body));
    let spec = ArtifactSpec {
        name: "shared-rootfs-fixture".into(),
        url: server.url("/fixture"),
        sha256: foundation_sandbox::native::artifacts::sha256_hex(body),
        kind: foundation_sandbox::native::artifacts::ArtifactKind::File,
    };
    let size = u64::try_from(body.len()).unwrap();
    let directory = support::TempDir::new("shared-rootfs-cache");
    let first = ArtifactStore::new(support::ctx(71), directory.path().to_path_buf());
    let path = verified_file(&first, &spec, size).unwrap();
    let next = ArtifactStore::new(support::ctx(72), directory.path().to_path_buf());
    assert_eq!(verified_file(&next, &spec, size).unwrap(), path);
    assert_eq!(server.requests(), 1);

    std::fs::write(path, b"hsqs altered").unwrap();
    assert_eq!(
        verified_file(&next, &spec, size).unwrap_err().kind(),
        io::ErrorKind::InvalidData
    );
    assert_eq!(server.requests(), 1);
}

#[test]
fn ci_rootfs_real() {
    let artifact = firecracker_ci_rootfs(GuestArch::host());
    let required = network_required();
    let cache = (!required)
        .then(|| std::env::var_os("EWE_SANDBOX_TEST_ROOTFS_CACHE"))
        .flatten();
    let _temporary;
    let store = if let Some(cache) = cache {
        let cache = std::fs::canonicalize(cache).expect("open the private fixture cache");
        assert!(cache.is_dir(), "the fixture cache must be a directory");
        ArtifactStore::new(support::ctx(u64::from(std::process::id())), cache)
    } else {
        if !required && !support::network_fast_enough(artifact.url, 1024 * 1024) {
            eprintln!("skipping ci_rootfs_real: the network is not available or too slow");
            return;
        }
        let (store, directory) = real_store("ci-rootfs-real");
        _temporary = directory;
        store
    };
    let path = verified_file(&store, &artifact.spec(), artifact.size)
        .expect("the real squashfs image matches the pin");
    let mut file = std::fs::File::open(&path).expect("the image is there");
    let mut magic = [0u8; 4];
    file.read_exact(&mut magic)
        .expect("the image has four bytes");
    assert_eq!(&magic, b"hsqs", "the image is not a squashfs image");
}
