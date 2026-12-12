//! The history archive (spec 83 feature 05, T26, and feature 08, K4).
//!
//! The tests prove five rules:
//! 1. The archive holds every session document, one JSON object per line,
//!    compressed with gzip inside an authenticated encrypted envelope.
//! 2. The upload finishes before the history is deleted.
//! 3. A failed upload deletes nothing (invariant I5).
//! 4. A missing sealer is a typed error and writes nothing.
//! 5. A rotated sealer cannot open an object that an older key sealed.

use std::io::Read;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use foundation_ai_agentrpc::core::archive::{
    archive_sealer_from_key, decode_archive_kek, ArchiveConfig, ArchiveSealer, HistoryArchive,
};
use foundation_ai_agentrpc::core::registry::Scope;
use foundation_ai_agentrpc::AgentRpcError;
use foundation_auth::keystore::{EnvelopeSealer, FakeKms, KeySealer};
use foundation_context::Ctx;
use foundation_db::traits::BlobStream;
use foundation_db::{
    BlobStore, DocumentStore, MemoryDocumentStore, MemoryStorage, StorageError, StorageResult,
};
use futures_lite::future::block_on;
use futures_lite::StreamExt as _;

const SESSION: &str = "session-0001";
const COLLECTION: &str = "session-0001";
const KEK_ID: &str = "kms-archive-key";

/// A host context with a fake key management service (KMS) and the archive
/// sealer that wraps it.
fn sealed_ctx() -> Ctx {
    sealed_ctx_with(KEK_ID, [0x5a; 32])
}

fn sealed_ctx_with(kek_id: &str, master: [u8; 32]) -> Ctx {
    let ctx = Ctx::host();
    let env = foundation_core::env::install(&ctx, foundation_core::env::system)
        .expect("the host effects");
    let sealer: Arc<dyn KeySealer> = Arc::new(EnvelopeSealer::new(
        kek_id,
        Arc::new(FakeKms::new(kek_id, master, env.entropy())),
        env,
    ));
    ctx.insert(Arc::new(ArchiveSealer::new(sealer)));
    ctx
}

/// A host context without a sealer.
fn bare_ctx() -> Ctx {
    Ctx::host()
}

/// Three records with a known content and a stable order.
fn documents() -> Arc<MemoryDocumentStore> {
    let store = Arc::new(MemoryDocumentStore::new());
    block_on(async {
        for index in 0..3_u32 {
            store
                .append(COLLECTION, serde_json::json!({ "n": index }))
                .await
                .unwrap();
        }
    });
    store
}

/// The original JSON lines, in the order that the archive writes them.
fn lines(store: &MemoryDocumentStore) -> Vec<String> {
    block_on(async {
        store
            .scan_documents_from(COLLECTION, "", 0)
            .await
            .unwrap()
            .into_iter()
            .map(|document| document.content)
            .collect()
    })
}

/// Decompress an archive body into its JSON lines.
fn gunzip(bytes: &[u8]) -> Vec<String> {
    let mut decoder = flate2::read::GzDecoder::new(bytes);
    let mut text = String::new();
    decoder.read_to_string(&mut text).unwrap();
    text.lines().map(str::to_string).collect()
}

/// Open an archive object and return its JSON lines.
fn open_lines(archive: &HistoryArchive, key: &str, stored: &[u8]) -> Result<Vec<String>, String> {
    let body: BlobStream = Box::pin(futures_lite::stream::iter([Ok(stored.to_vec())]));
    let mut opened = archive
        .open(key, body)
        .map_err(|error| error.current_context().to_string())?;
    let mut compressed = Vec::new();
    block_on(async {
        while let Some(chunk) = opened.next().await {
            compressed.extend_from_slice(&chunk.map_err(|error| error.to_string())?);
        }
        Ok::<(), String>(())
    })?;
    Ok(gunzip(&compressed))
}

fn archive_the_documents(archive: &HistoryArchive, documents: &Arc<MemoryDocumentStore>) -> String {
    block_on(archive.archive(
        Arc::clone(documents),
        COLLECTION,
        &Scope::Shared,
        "instance-one",
        SESSION,
        "model-a",
    ))
    .unwrap()
    .key
}

#[test]
fn archive_uploads_before_the_history_is_deleted() {
    let documents = documents();
    let blob = Arc::new(MemoryStorage::new());
    let archive = HistoryArchive::new(blob.clone(), ArchiveConfig::default(), &sealed_ctx());

    let report = block_on(archive.archive(
        Arc::clone(&documents),
        COLLECTION,
        &Scope::Shared,
        "instance-one",
        SESSION,
        "model-a",
    ))
    .unwrap();

    assert!(report.key.starts_with("archives/shared/instance-one/"));
    assert!(report.key.ends_with(".jsonl.gz"));
    assert_eq!(report.metadata.record_count, 3);
    assert_eq!(report.metadata.session_id, SESSION);
    assert_eq!(report.metadata.sha256.len(), 64);
    assert_eq!(report.metadata.kek_id, KEK_ID);

    let original = lines(&documents);
    let stored = block_on(blob.get_blob(&report.key)).unwrap().unwrap();
    assert_eq!(
        open_lines(&archive, &report.key, &stored).unwrap(),
        original
    );

    // Only now does the destroy delete the history. The object stays.
    block_on(documents.delete_all(COLLECTION)).unwrap();
    assert_eq!(block_on(documents.count(COLLECTION)).unwrap(), 0);
    let after = block_on(blob.get_blob(&report.key)).unwrap().unwrap();
    assert_eq!(open_lines(&archive, &report.key, &after).unwrap(), original);
}

#[test]
fn the_stored_object_is_not_a_plain_gzip_body() {
    let documents = documents();
    let blob = Arc::new(MemoryStorage::new());
    let archive = HistoryArchive::new(blob.clone(), ArchiveConfig::default(), &sealed_ctx());
    let key = archive_the_documents(&archive, &documents);

    let stored = block_on(blob.get_blob(&key)).unwrap().unwrap();
    assert!(
        stored.starts_with(b"EWEARCHIVE"),
        "the object starts with the archive magic"
    );
    assert!(
        stored
            .windows(KEK_ID.len())
            .any(|window| window == KEK_ID.as_bytes()),
        "the object header names the key identifier"
    );

    // The old format was a plain gzip body. The envelope is not one.
    let mut decoder = flate2::read::GzDecoder::new(&stored[..]);
    let mut plain = Vec::new();
    assert!(
        decoder.read_to_end(&mut plain).is_err(),
        "the uploaded object must not decompress as plain gzip"
    );
}

#[test]
fn a_missing_sealer_is_a_typed_error_and_writes_nothing() {
    let documents = documents();
    let blob = Arc::new(RecordingBlobStore::default());
    let archive = HistoryArchive::new(blob.clone(), ArchiveConfig::default(), &bare_ctx());

    let error = block_on(archive.archive(
        Arc::clone(&documents),
        COLLECTION,
        &Scope::Shared,
        "instance-one",
        SESSION,
        "model-a",
    ))
    .expect_err("a host with no sealer must not write an archive");
    assert_eq!(
        error.current_context(),
        &AgentRpcError::ArchiveSealerMissing,
        "a missing sealer is a typed error"
    );
    assert_eq!(blob.parts(), 0, "no stream part reaches the object store");
    assert!(
        blob.stored.lock().unwrap().is_none(),
        "the object store holds no object"
    );

    let body: BlobStream = Box::pin(futures_lite::stream::iter(
        Vec::<StorageResult<Vec<u8>>>::new(),
    ));
    let error = archive
        .open("archives/shared/instance-one/none.jsonl.gz", body)
        .err()
        .expect("a host with no sealer cannot open an archive");
    assert_eq!(
        error.current_context(),
        &AgentRpcError::ArchiveSealerMissing
    );
}

#[test]
fn a_rotated_sealer_cannot_open_the_archive() {
    let documents = documents();
    let blob = Arc::new(MemoryStorage::new());
    let archive = HistoryArchive::new(blob.clone(), ArchiveConfig::default(), &sealed_ctx());
    let key = archive_the_documents(&archive, &documents);
    let stored = block_on(blob.get_blob(&key)).unwrap().unwrap();
    assert!(open_lines(&archive, &key, &stored).is_ok());

    // The new key has a new identifier. It must not open the old object.
    let rotated = HistoryArchive::new(
        blob.clone(),
        ArchiveConfig::default(),
        &sealed_ctx_with("kms-archive-key-2", [0x6b; 32]),
    );
    let error = open_lines(&rotated, &key, &stored)
        .expect_err("a rotated sealer must not open an object of the old key");
    assert!(
        error.contains("kms-archive-key-2") && error.contains(KEK_ID),
        "the error names both key identifiers: {error}"
    );
}

#[test]
fn a_failed_upload_deletes_nothing() {
    let documents = documents();
    let archive = HistoryArchive::new(
        Arc::new(FailingBlobStore),
        ArchiveConfig::default(),
        &sealed_ctx(),
    );

    let result = block_on(archive.archive(
        Arc::clone(&documents),
        COLLECTION,
        &Scope::Shared,
        "instance-one",
        SESSION,
        "model-a",
    ));
    assert!(result.is_err(), "the upload must fail");

    // I5: a failed upload deletes nothing.
    assert_eq!(block_on(documents.count(COLLECTION)).unwrap(), 3);
}

#[test]
fn the_archive_streams_in_parts() {
    let documents = Arc::new(MemoryDocumentStore::new());
    block_on(async {
        for index in 0..20_u32 {
            documents
                .append(
                    COLLECTION,
                    serde_json::json!({ "n": index, "text": "x".repeat(200) }),
                )
                .await
                .unwrap();
        }
    });

    let recorder = Arc::new(RecordingBlobStore::default());
    let archive = HistoryArchive::new(
        recorder.clone(),
        ArchiveConfig::default()
            .with_part_size(64)
            .with_page_size(1),
        &sealed_ctx(),
    );
    let report = block_on(archive.archive(
        Arc::clone(&documents),
        COLLECTION,
        &Scope::Shared,
        "instance-one",
        SESSION,
        "model-a",
    ))
    .unwrap();

    assert_eq!(report.metadata.record_count, 20);
    assert!(
        recorder.parts() > 1,
        "a small part size yields several sealed stream parts"
    );
    let stored = recorder.stored.lock().unwrap().clone().unwrap();
    assert_eq!(
        open_lines(&archive, &report.key, &stored).unwrap().len(),
        20
    );
}

#[test]
fn the_reader_rejects_a_chunk_over_its_limit() {
    let documents = documents();
    let blob = Arc::new(MemoryStorage::new());
    let ctx = sealed_ctx();
    let archive = HistoryArchive::new(blob.clone(), ArchiveConfig::default(), &ctx);
    let key = archive_the_documents(&archive, &documents);
    let stored = block_on(blob.get_blob(&key)).unwrap().unwrap();

    // The writer stores a chunk that the stricter reader must refuse.
    let strict = HistoryArchive::new(
        blob.clone(),
        ArchiveConfig::default().with_max_sealed_chunk_bytes(16),
        &ctx,
    );
    let error = open_lines(&strict, &key, &stored)
        .expect_err("a chunk over the configured limit must fail the read");
    assert!(
        error.contains("larger than the 16-byte limit"),
        "the error names the limit: {error}"
    );

    // The same rule bounds the header.
    let strict_header = HistoryArchive::new(
        blob.clone(),
        ArchiveConfig::default().with_max_header_bytes(4),
        &ctx,
    );
    let error = open_lines(&strict_header, &key, &stored)
        .expect_err("a header over the configured limit must fail the read");
    assert!(
        error.contains("header is longer than 4 bytes"),
        "the error names the header limit: {error}"
    );
}

#[test]
fn a_worker_kek_decodes_hex_and_base64() {
    use base64::Engine as _;

    let key = [0x11u8; 32];
    let hex: String = key.iter().fold(String::with_capacity(64), |mut out, byte| {
        use std::fmt::Write as _;
        let _ = write!(out, "{byte:02x}");
        out
    });
    assert_eq!(decode_archive_kek(&hex), Some(key), "64 hex characters");
    for engine in [
        &base64::engine::general_purpose::STANDARD,
        &base64::engine::general_purpose::STANDARD_NO_PAD,
        &base64::engine::general_purpose::URL_SAFE,
        &base64::engine::general_purpose::URL_SAFE_NO_PAD,
    ] {
        let encoded = engine.encode(key);
        assert_eq!(decode_archive_kek(&encoded), Some(key), "{encoded}");
    }
    assert_eq!(decode_archive_kek("not a key"), None);
    assert_eq!(decode_archive_kek(&"00".repeat(16)), None, "16 bytes");
}

#[test]
fn a_worker_kek_sealer_writes_and_opens_an_archive() {
    let key = [0x22u8; 32];
    let ctx = Ctx::host();
    let env = foundation_core::env::install(&ctx, foundation_core::env::system)
        .expect("the host effects");
    ctx.insert(Arc::new(archive_sealer_from_key("worker-kek", key, env)));

    let documents = documents();
    let blob = Arc::new(MemoryStorage::new());
    let archive = HistoryArchive::new(blob.clone(), ArchiveConfig::default(), &ctx);
    let report = block_on(archive.archive(
        Arc::clone(&documents),
        COLLECTION,
        &Scope::Shared,
        "instance-one",
        SESSION,
        "model-a",
    ))
    .unwrap();
    assert_eq!(report.metadata.kek_id, "worker-kek");

    let stored = block_on(blob.get_blob(&report.key)).unwrap().unwrap();
    let mut decoder = flate2::read::GzDecoder::new(&stored[..]);
    let mut plain = Vec::new();
    assert!(
        decoder.read_to_end(&mut plain).is_err(),
        "the object is not a plain gzip body"
    );
    assert_eq!(
        open_lines(&archive, &report.key, &stored).unwrap(),
        lines(&documents)
    );
}

/// A blob store that refuses every write.
struct FailingBlobStore;

#[async_trait::async_trait]
impl BlobStore for FailingBlobStore {
    async fn put_blob(&self, _key: &str, _data: &[u8]) -> StorageResult<()> {
        Err(StorageError::Backend("the object store is down".into()))
    }

    async fn get_blob(&self, _key: &str) -> StorageResult<Option<Vec<u8>>> {
        Ok(None)
    }

    async fn delete_blob(&self, _key: &str) -> StorageResult<()> {
        Ok(())
    }

    async fn blob_exists(&self, _key: &str) -> StorageResult<bool> {
        Ok(false)
    }

    async fn put_blob_stream(
        &self,
        _key: &str,
        _length: Option<u64>,
        _chunks: BlobStream,
    ) -> StorageResult<()> {
        Err(StorageError::Backend("the object store is down".into()))
    }
}

/// A blob store that counts the stream parts and keeps the whole object.
#[derive(Default)]
struct RecordingBlobStore {
    parts: AtomicUsize,
    stored: Mutex<Option<Vec<u8>>>,
}

impl RecordingBlobStore {
    fn parts(&self) -> usize {
        self.parts.load(Ordering::Acquire)
    }
}

#[async_trait::async_trait]
impl BlobStore for RecordingBlobStore {
    async fn put_blob(&self, _key: &str, data: &[u8]) -> StorageResult<()> {
        *self.stored.lock().unwrap() = Some(data.to_vec());
        Ok(())
    }

    async fn get_blob(&self, _key: &str) -> StorageResult<Option<Vec<u8>>> {
        Ok(self.stored.lock().unwrap().clone())
    }

    async fn delete_blob(&self, _key: &str) -> StorageResult<()> {
        *self.stored.lock().unwrap() = None;
        Ok(())
    }

    async fn blob_exists(&self, _key: &str) -> StorageResult<bool> {
        Ok(self.stored.lock().unwrap().is_some())
    }

    async fn put_blob_stream(
        &self,
        key: &str,
        _length: Option<u64>,
        mut chunks: BlobStream,
    ) -> StorageResult<()> {
        let mut all = Vec::new();
        while let Some(chunk) = chunks.next().await {
            let chunk = chunk?;
            self.parts.fetch_add(1, Ordering::AcqRel);
            all.extend_from_slice(&chunk);
        }
        self.put_blob(key, &all).await
    }
}
