//! Integration tests for `NativeFsCasBackend` and `ObjectStoreCasBackend` with `CasEngine`.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use foundation_core::valtron::valtron_test;
use foundation_nativeapis::shared::vfs::durable::{MemoryObjectStore, ObjectStore};
use foundation_nativeapis::{NativeFsCasBackend, ObjectStoreCasBackend};
use foundation_storage_cas::{
    CasBlobBackend, CasConfig, CasEngine, CasError, CasStore, ChunkingStrategy, MemoryCasPinStore,
};

struct TempCasDir {
    path: PathBuf,
}

impl TempCasDir {
    fn new(label: &str) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "ewe_cas_{label}_{}_{}",
            std::process::id(),
            uuid::Uuid::new_v4()
        ));
        fs::create_dir_all(&dir).expect("create temp dir");
        Self { path: dir }
    }
}

impl Drop for TempCasDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn deterministic_payload(seed: u64, len: usize) -> Vec<u8> {
    let mut state = if seed == 0 { 1 } else { seed };
    let mut out = Vec::with_capacity(len);
    for _ in 0..len {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        out.push((state & 0xff) as u8);
    }
    out
}

#[valtron_test]
async fn native_fs_cas_backend_roundtrip_pin_and_gc() {
    let temp = TempCasDir::new("native_fs");
    let backend = NativeFsCasBackend::new(&temp.path);
    let pin_store = MemoryCasPinStore::new();
    let config = CasConfig::default().with_chunking(ChunkingStrategy::Fixed { chunk_size: 256 });
    let engine = CasEngine::new(backend, pin_store, config);

    let payload_keep = deterministic_payload(1, 1_100);
    let payload_drop = deterministic_payload(2, 900);

    let ref_keep = engine
        .put_bytes("application/octet-stream", &payload_keep, BTreeMap::new())
        .await
        .expect("put keep");
    let ref_drop = engine
        .put_bytes("application/octet-stream", &payload_drop, BTreeMap::new())
        .await
        .expect("put drop");

    engine
        .pin("pin-keep", ref_keep.manifest_digest, 1_000, BTreeMap::new())
        .await
        .expect("pin keep");

    let read_keep = engine
        .get_bytes(ref_keep.manifest_digest)
        .await
        .expect("read keep");
    assert_eq!(read_keep, payload_keep);

    // Sweep with zero grace period deletes unpinned drop object and keeps pinned object.
    let report = engine.sweep_unpinned(u64::MAX, 0).await.expect("sweep");
    assert!(report.deleted_manifests >= 1);
    assert!(report.deleted_blobs >= 1);
    assert!(report.reclaimed_bytes > 0);

    let still_keep = engine
        .get_bytes(ref_keep.manifest_digest)
        .await
        .expect("pinned must survive");
    assert_eq!(still_keep, payload_keep);

    let err = engine
        .get_manifest(ref_drop.manifest_digest)
        .await
        .expect_err("unpinned must be deleted");
    assert!(matches!(err, CasError::NotFound { .. }));
}

#[valtron_test]
async fn native_fs_cas_backend_rejects_unsafe_keys() {
    let temp = TempCasDir::new("native_fs_unsafe");
    let backend = NativeFsCasBackend::new(&temp.path);

    for unsafe_key in ["", "/leading/slash", "a/../b", "back\\slash", "nul\0byte"] {
        let err = backend
            .put(unsafe_key, b"data".to_vec())
            .await
            .expect_err("unsafe key must fail");
        assert!(matches!(err, CasError::InvalidConfig { .. }));
    }
}

#[valtron_test]
async fn object_store_cas_backend_roundtrip_and_unknown_timestamp_gc_policy() {
    let object_store = MemoryObjectStore::new();
    let backend = ObjectStoreCasBackend::with_prefix(object_store, "cas-root");
    let pin_store = MemoryCasPinStore::new();
    let config = CasConfig::default().with_chunking(ChunkingStrategy::FastCdc {
        min_size: 128,
        avg_size: 512,
        max_size: 2_048,
    });
    let engine = CasEngine::new(backend, pin_store, config);

    let payload_keep = deterministic_payload(10, 4_096);
    let payload_drop = deterministic_payload(20, 3_072);

    let ref_keep = engine
        .put_bytes("application/octet-stream", &payload_keep, BTreeMap::new())
        .await
        .expect("put keep");
    let ref_drop = engine
        .put_bytes("application/octet-stream", &payload_drop, BTreeMap::new())
        .await
        .expect("put drop");

    engine
        .pin("pin-obj", ref_keep.manifest_digest, 1_000, BTreeMap::new())
        .await
        .expect("pin");

    let roundtrip = engine
        .get_bytes(ref_keep.manifest_digest)
        .await
        .expect("get keep");
    assert_eq!(roundtrip, payload_keep);

    // MemoryObjectStore records last_modified_ms = 0 -> ObjectStoreCasBackend maps <= 0 to None.
    // With grace_period_ms > 0, created_at_ms == None objects must be preserved.
    let kept_report = engine
        .sweep_unpinned(100_000, 1_000)
        .await
        .expect("sweep positive grace");
    assert_eq!(kept_report.deleted_manifests, 0);
    assert_eq!(kept_report.deleted_blobs, 0);
    assert!(kept_report.skipped_grace_period >= 1);

    // With grace_period_ms == 0, unpinned objects without timestamps are deleted.
    let drop_report = engine
        .sweep_unpinned(100_000, 0)
        .await
        .expect("sweep zero grace");
    assert_eq!(drop_report.deleted_manifests, 1);
    assert!(drop_report.deleted_blobs >= 1);

    let still_keep = engine
        .get_bytes(ref_keep.manifest_digest)
        .await
        .expect("pinned must survive");
    assert_eq!(still_keep, payload_keep);

    let err = engine
        .get_manifest(ref_drop.manifest_digest)
        .await
        .expect_err("unpinned must be deleted");
    assert!(matches!(err, CasError::NotFound { .. }));
}

#[valtron_test]
async fn object_store_cas_backend_maps_zero_or_negative_timestamps_to_none() {
    let store = MemoryObjectStore::new();
    store
        .put("cas-ns/k1", b"hello".to_vec())
        .await
        .expect("put k1");
    let backend = ObjectStoreCasBackend::with_prefix(store, "cas-ns");
    let meta = backend.head("k1").await.expect("head").expect("exists");
    assert_eq!(meta.key, "k1");
    assert_eq!(meta.byte_length, 5);
    assert_eq!(meta.created_at_ms, None);

    let listed = backend.list_prefix("k").await.expect("list");
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].created_at_ms, None);
}
