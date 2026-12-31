//! Unit tests for `foundation_storage_cas` chunkers, manifest validation, and GC edge cases.

use std::collections::BTreeMap;

use foundation_compact::crypto::Blake3Hasher;
use foundation_core::valtron::valtron_test;
use foundation_storage_cas::{
    CasChunkMeta, CasConfig, CasDigest, CasEngine, CasError, CasManifest, CasStore,
    ChunkingStrategy, FastCdcChunker, FixedChunker, MemoryCasBackend, MemoryCasPinStore,
};

fn deterministic_data(seed: u64, len: usize) -> Vec<u8> {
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

#[test]
fn fixed_chunker_empty_input_emits_zero_chunks() {
    let mut chunker = FixedChunker::new(128);
    assert_eq!(chunker.push(&[]), Vec::<Vec<u8>>::new());
    assert_eq!(chunker.finish(), None);
}

#[test]
fn fixed_chunker_reconstructs_bytes_across_arbitrary_slices() {
    let data = deterministic_data(7, 1_000);
    let mut chunker = FixedChunker::new(256);
    let mut chunks = Vec::new();
    for slice in data.chunks(37) {
        chunks.extend(chunker.push(slice));
    }
    if let Some(last) = chunker.finish() {
        chunks.push(last);
    }
    assert_eq!(chunks.len(), 4);
    assert_eq!(chunks[0].len(), 256);
    assert_eq!(chunks[1].len(), 256);
    assert_eq!(chunks[2].len(), 256);
    assert_eq!(chunks[3].len(), 232);
    let rebuilt: Vec<u8> = chunks.into_iter().flatten().collect();
    assert_eq!(rebuilt, data);
}

#[test]
fn fastcdc_chunker_empty_input_emits_zero_chunks() {
    let mut chunker = FastCdcChunker::new(64, 256, 1_024);
    assert_eq!(chunker.push(&[]), Vec::<Vec<u8>>::new());
    assert_eq!(chunker.finish(), None);
}

#[test]
fn fastcdc_chunker_respects_bounds_and_framing_invariance() {
    let data = deterministic_data(99, 24_000);

    let mut whole = FastCdcChunker::new(256, 1_024, 4_096);
    let mut whole_chunks = whole.push(&data);
    if let Some(last) = whole.finish() {
        whole_chunks.push(last);
    }

    let mut streamed = FastCdcChunker::new(256, 1_024, 4_096);
    let mut streamed_chunks = Vec::new();
    for slice in data.chunks(19) {
        streamed_chunks.extend(streamed.push(slice));
    }
    if let Some(last) = streamed.finish() {
        streamed_chunks.push(last);
    }

    assert_eq!(whole_chunks, streamed_chunks);
    for (idx, chunk) in whole_chunks.iter().enumerate() {
        assert_ne!(chunk.len(), 0);
        assert!(chunk.len() <= 4_096);
        if idx + 1 < whole_chunks.len() {
            assert!(chunk.len() >= 256);
        }
    }
    let rebuilt: Vec<u8> = whole_chunks.into_iter().flatten().collect();
    assert_eq!(rebuilt, data);
}

#[valtron_test]
async fn zero_byte_manifest_with_wrong_root_digest_fails_verification() {
    let backend = MemoryCasBackend::new();
    let pins = MemoryCasPinStore::new();
    let config = CasConfig::default();
    let engine = CasEngine::new(backend.clone(), pins, config.clone());

    let wrong_root = CasDigest::from_bytes(Blake3Hasher::hash_bytes(b"not-empty"));
    let manifest = CasManifest {
        version: 1,
        root_digest: wrong_root,
        total_bytes: 0,
        content_type: "application/octet-stream".to_string(),
        chunking: config.chunking,
        chunks: Vec::new(),
        attributes: BTreeMap::new(),
    };
    let raw = serde_json::to_vec(&manifest).expect("serialize manifest");
    let manifest_digest = CasDigest::from_bytes(Blake3Hasher::hash_bytes(&raw));
    let manifest_key = manifest_digest.manifest_key("").expect("manifest key");
    backend.insert_raw(&manifest_key, raw, Some(100));

    let err = engine
        .get_manifest(manifest_digest)
        .await
        .expect_err("wrong zero-byte root_digest must fail");
    assert!(matches!(err, CasError::DigestMismatch { .. }));
}

#[valtron_test]
async fn manifest_with_zero_length_chunk_or_gap_is_rejected() {
    let backend = MemoryCasBackend::new();
    let pins = MemoryCasPinStore::new();
    let config = CasConfig::default().with_chunking(ChunkingStrategy::Fixed { chunk_size: 128 });
    let engine = CasEngine::new(backend.clone(), pins, config.clone());

    let zero_chunk_manifest = CasManifest {
        version: 1,
        root_digest: CasDigest::from_bytes(Blake3Hasher::hash_bytes(b"")),
        total_bytes: 0,
        content_type: "application/octet-stream".to_string(),
        chunking: config.chunking,
        chunks: vec![CasChunkMeta {
            digest: CasDigest::from_bytes(Blake3Hasher::hash_bytes(b"")),
            byte_length: 0,
            offset: 0,
        }],
        attributes: BTreeMap::new(),
    };
    let raw = serde_json::to_vec(&zero_chunk_manifest).expect("serialize");
    let digest = CasDigest::from_bytes(Blake3Hasher::hash_bytes(&raw));
    let key = digest.manifest_key("").expect("manifest key");
    backend.insert_raw(&key, raw, Some(100));

    let err = engine
        .get_manifest(digest)
        .await
        .expect_err("zero-length chunk must fail");
    assert!(matches!(err, CasError::InvalidManifest { .. }));
}

#[valtron_test]
async fn key_prefix_namespaces_storage_keys_and_document_ref() {
    let backend = MemoryCasBackend::new();
    let pins = MemoryCasPinStore::new();
    let config = CasConfig::default()
        .with_chunking(ChunkingStrategy::Fixed { chunk_size: 128 })
        .with_key_prefix("/tenant-a/cas-ns/");
    let engine = CasEngine::new(backend.clone(), pins, config);

    let payload = deterministic_data(5, 300);
    let doc_ref = engine
        .put_bytes("application/octet-stream", &payload, BTreeMap::new())
        .await
        .expect("put_bytes");
    assert_eq!(doc_ref.namespace.as_deref(), Some("tenant-a/cas-ns"));
    assert_eq!(doc_ref.total_bytes, 300);
    assert_eq!(doc_ref.chunk_count, 3);

    for key in backend.put_log() {
        assert!(key.starts_with("tenant-a/cas-ns/cas/v1/"));
    }
    let roundtrip = engine
        .get_bytes(doc_ref.manifest_digest)
        .await
        .expect("get_bytes");
    assert_eq!(roundtrip, payload);
}
