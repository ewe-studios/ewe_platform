//! Local filesystem Content-Addressable Storage (CAS) example in `foundation_storage_cas`.
//!
//! Run this example with:
//!
//! ```sh
//! cargo run -p foundation_storage_cas --example cas_local_store
//! ```
//!
//! This example shows five capabilities on a real local directory via `NativeFsCasBackend`:
//! - Fixed-size chunking (`ChunkingStrategy::Fixed`) with streaming verified read-back.
//! - Fast Content-Defined Chunking (`ChunkingStrategy::FastCdc`) with cross-document deduplication.
//! - Retention pinning (`pin` / `unpin`) and mark-and-sweep Garbage Collection (`sweep_unpinned`).
//! - Read-time BLAKE3 integrity verification that catches corrupted blob bytes (`CasError::DigestMismatch`).
//! - Clean temporary directory cleanup on exit.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use foundation_compact::time::unix_millis;
use foundation_core::valtron::{valtron, Ctx};
use foundation_nativeapis::NativeFsCasBackend;
use foundation_storage_cas::{
    CasConfig, CasEngine, CasError, CasStore, ChunkingStrategy, MemoryCasPinStore,
};
use tempfile::TempDir;

/// Counts regular files recursively under `dir`.
fn count_files(dir: &Path) -> std::io::Result<usize> {
    if !dir.exists() {
        return Ok(0);
    }
    let mut count = 0;
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            count += count_files(&path)?;
        } else if path.is_file() {
            count += 1;
        }
    }
    Ok(count)
}

/// Builds a deterministic synthetic payload of `len` bytes.
fn make_payload(len: usize, seed: u8) -> Vec<u8> {
    let mut out = Vec::with_capacity(len);
    let mut state: u32 = u32::from(seed).wrapping_mul(2_654_435_761) | 1;
    for _ in 0..len {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        out.push((state >> 24) as u8);
    }
    out
}

/// Drains a verified `CasByteStream` chunk by chunk into a byte buffer.
async fn read_verified_stream<B, P>(
    cas: &CasEngine<B, P>,
    manifest_digest: foundation_storage_cas::CasDigest,
) -> Result<Vec<u8>, CasError>
where
    B: foundation_storage_cas::CasBlobBackend,
    P: foundation_storage_cas::CasPinStore,
{
    let mut stream = cas.get_stream(manifest_digest).await?;
    let mut collected = Vec::new();
    while let Some(chunk) = core::future::poll_fn(|cx| stream.as_mut().poll_next(cx)).await {
        collected.extend_from_slice(&chunk?);
    }
    Ok(collected)
}

#[allow(clippy::too_many_lines)]
async fn run() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let ctx = Ctx::host();
    let now_ms = u64::try_from(unix_millis(ctx.clock().wall_now())).unwrap_or(0);
    let temp_dir = TempDir::new()?;

    // 1. Store and stream back a document with Fixed chunking on NativeFsCasBackend.
    let fixed_dir = temp_dir.path().join("fixed-cas");
    let fixed_config = CasConfig {
        chunking: ChunkingStrategy::Fixed {
            chunk_size: 16 * 1024,
        },
        verify_on_read: true,
        ..CasConfig::default()
    };
    let fixed_cas = CasEngine::new(
        NativeFsCasBackend::new(&fixed_dir),
        MemoryCasPinStore::new(),
        fixed_config,
    );

    let archive_v1 = make_payload(40 * 1024, 7);
    let mut attrs = BTreeMap::new();
    attrs.insert(String::from("dataset"), String::from("telemetry-v1"));
    let fixed_ref = fixed_cas
        .put_bytes("application/octet-stream", &archive_v1, attrs)
        .await?;
    let streamed_v1 = read_verified_stream(&fixed_cas, fixed_ref.manifest_digest).await?;
    assert_eq!(streamed_v1, archive_v1);
    println!(
        "[1/5] Fixed CAS stored {} bytes in {} chunks (manifest={})",
        fixed_ref.total_bytes, fixed_ref.chunk_count, fixed_ref.manifest_digest
    );

    // 2. Store two overlapping documents with FastCDC to demonstrate deduplication.
    let cdc_dir = temp_dir.path().join("fastcdc-cas");
    let cdc_config = CasConfig {
        chunking: ChunkingStrategy::FastCdc {
            min_size: 4 * 1024,
            avg_size: 8 * 1024,
            max_size: 16 * 1024,
        },
        verify_on_read: true,
        ..CasConfig::default()
    };
    let cdc_cas = CasEngine::new(
        NativeFsCasBackend::new(&cdc_dir),
        MemoryCasPinStore::new(),
        cdc_config,
    );

    let shared_body = make_payload(96 * 1024, 19);
    let doc_a = shared_body.clone();
    let mut doc_b = b"header-inserted-at-front:".to_vec();
    doc_b.extend_from_slice(&shared_body);

    let ref_a = cdc_cas
        .put_bytes("application/octet-stream", &doc_a, BTreeMap::new())
        .await?;
    let blobs_after_a = count_files(&cdc_dir.join("blobs"))?;

    let ref_b = cdc_cas
        .put_bytes("application/octet-stream", &doc_b, BTreeMap::new())
        .await?;
    let blobs_after_b = count_files(&cdc_dir.join("blobs"))?;
    let total_logical_chunks = usize::try_from(ref_a.chunk_count + ref_b.chunk_count)?;
    assert!(
        blobs_after_b < total_logical_chunks,
        "FastCDC must deduplicate shared chunks across shifted documents"
    );
    println!(
        "[2/5] FastCDC deduplication: doc_a={} chunks, doc_b={} chunks, physical_blobs={} (after a: {})",
        ref_a.chunk_count, ref_b.chunk_count, blobs_after_b, blobs_after_a
    );

    // 3. Pin doc_a, leave doc_b unpinned, and run mark-and-sweep Garbage Collection (GC).
    cdc_cas
        .pin(
            "release-doc-a",
            ref_a.manifest_digest,
            now_ms,
            BTreeMap::new(),
        )
        .await?;
    let gc_report = cdc_cas.sweep_unpinned(now_ms, 0).await?;
    assert_eq!(gc_report.deleted_manifests, 1);
    assert!(gc_report.reclaimed_bytes > 0);

    let verified_a = read_verified_stream(&cdc_cas, ref_a.manifest_digest).await?;
    assert_eq!(verified_a, doc_a);
    let unpinned_err = cdc_cas
        .get_manifest(ref_b.manifest_digest)
        .await
        .expect_err("unpinned doc_b manifest must be reclaimed by GC");
    assert!(matches!(unpinned_err, CasError::NotFound { .. }));
    println!(
        "[3/5] GC sweep: deleted_manifests={} deleted_blobs={} reclaimed_bytes={}",
        gc_report.deleted_manifests, gc_report.deleted_blobs, gc_report.reclaimed_bytes
    );

    // 4. Verify read-time BLAKE3 integrity detection on a corrupted blob file.
    let manifest_a = cdc_cas.get_manifest(ref_a.manifest_digest).await?;
    let first_chunk = &manifest_a.chunks[0];
    let blob_rel = first_chunk.digest.blob_key(&cdc_cas.config().key_prefix)?;
    let blob_path = cdc_dir.join(&blob_rel);
    let mut corrupted = fs::read(&blob_path)?;
    corrupted[0] ^= 0xFF;
    fs::write(&blob_path, &corrupted)?;

    let verify_err = read_verified_stream(&cdc_cas, ref_a.manifest_digest)
        .await
        .expect_err("corrupted blob must fail BLAKE3 verification");
    assert!(matches!(verify_err, CasError::DigestMismatch { .. }));
    println!("[4/5] Read-time integrity verification caught corruption: {verify_err:?}");

    // 5. Unpin and let TempDir remove all local files cleanly.
    cdc_cas.unpin("release-doc-a").await?;
    println!(
        "[5/5] Unpinned 'release-doc-a'; cleaning up {}",
        temp_dir.path().display()
    );
    Ok(())
}

#[valtron]
async fn main() {
    if let Err(err) = Box::pin(run()).await {
        eprintln!("cas_local_store failed: {err}");
        std::process::exit(1);
    }
}
