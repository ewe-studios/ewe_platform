//! Core Content-Addressable Storage (CAS) engine implementing [`CasStore`].

use core::pin::Pin;
use core::task::{Context, Poll};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

use foundation_compact::crypto::{Blake3Hasher, Blake3StreamHasher};
use foundation_storage::cas::{
    validate_key_prefix, CasBlobBackend, CasByteStream, CasChunkMeta, CasConfig, CasDigest,
    CasDocumentRef, CasError, CasFuture, CasManifest, CasPinStore, CasStore, ChunkingStrategy,
    GcReport,
};
use futures_core::Stream;

use crate::chunker::{FastCdcChunker, FixedChunker};

const MANIFEST_VERSION_V1: u16 = 1;
const PUT_BYTES_SLICE_SIZE: usize = 64 * 1024;

/// Standalone CAS engine pairing a [`CasBlobBackend`] with a [`CasPinStore`].
#[derive(Clone, Debug)]
pub struct CasEngine<B, P> {
    backend: B,
    pin_store: P,
    config: CasConfig,
}

impl<B, P> CasEngine<B, P> {
    /// Creates a new [`CasEngine`] with the given backend, pin store, and configuration.
    #[must_use]
    pub const fn new(backend: B, pin_store: P, config: CasConfig) -> Self {
        Self {
            backend,
            pin_store,
            config,
        }
    }

    /// Returns the active [`CasConfig`].
    #[must_use]
    pub const fn config(&self) -> &CasConfig {
        &self.config
    }

    /// Borrows the underlying blob backend.
    #[must_use]
    pub const fn backend(&self) -> &B {
        &self.backend
    }

    /// Borrows the underlying pin store.
    #[must_use]
    pub const fn pin_store(&self) -> &P {
        &self.pin_store
    }
}

enum ActiveChunker {
    Fixed(FixedChunker),
    FastCdc(FastCdcChunker),
}

impl ActiveChunker {
    fn from_strategy(strategy: ChunkingStrategy) -> Self {
        match strategy {
            ChunkingStrategy::Fixed { chunk_size } => Self::Fixed(FixedChunker::new(chunk_size)),
            ChunkingStrategy::FastCdc {
                min_size,
                avg_size,
                max_size,
            } => Self::FastCdc(FastCdcChunker::new(min_size, avg_size, max_size)),
        }
    }

    fn push(&mut self, data: &[u8]) -> Vec<Vec<u8>> {
        match self {
            Self::Fixed(chunker) => chunker.push(data),
            Self::FastCdc(chunker) => chunker.push(data),
        }
    }

    fn finish(&mut self) -> Option<Vec<u8>> {
        match self {
            Self::Fixed(chunker) => chunker.finish(),
            Self::FastCdc(chunker) => chunker.finish(),
        }
    }
}

struct SliceStream<'a> {
    remaining: &'a [u8],
    slice_size: usize,
}

impl Stream for SliceStream<'_> {
    type Item = Result<Vec<u8>, CasError>;

    fn poll_next(mut self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        if self.remaining.is_empty() {
            return Poll::Ready(None);
        }
        let take = self.slice_size.min(self.remaining.len());
        let chunk = self.remaining[..take].to_vec();
        self.remaining = &self.remaining[take..];
        Poll::Ready(Some(Ok(chunk)))
    }
}

struct VerifiedChunkStream<'a, B> {
    backend: &'a B,
    key_prefix: String,
    verify_on_read: bool,
    root_digest: CasDigest,
    chunks: VecDeque<CasChunkMeta>,
    root_hasher: Blake3StreamHasher,
    in_flight: Option<CasFuture<'a, Vec<u8>>>,
    finished: bool,
}

impl<B: CasBlobBackend> Stream for VerifiedChunkStream<'_, B> {
    type Item = Result<Vec<u8>, CasError>;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let this = self.get_mut();
        if this.finished {
            return Poll::Ready(None);
        }

        if this.in_flight.is_none() {
            let Some(chunk_meta) = this.chunks.pop_front() else {
                this.finished = true;
                if this.verify_on_read {
                    let actual = CasDigest::from_bytes(this.root_hasher.finalize());
                    if actual != this.root_digest {
                        return Poll::Ready(Some(Err(CasError::DigestMismatch {
                            expected: this.root_digest,
                            actual,
                        })));
                    }
                }
                return Poll::Ready(None);
            };

            let blob_key = match chunk_meta.digest.blob_key(&this.key_prefix) {
                Ok(key) => key,
                Err(err) => {
                    this.finished = true;
                    return Poll::Ready(Some(Err(err)));
                }
            };

            let backend = this.backend;
            let verify_on_read = this.verify_on_read;
            this.in_flight = Some(Box::pin(async move {
                fetch_verified_chunk(backend, blob_key, chunk_meta, verify_on_read).await
            }));
        }

        let fut = this
            .in_flight
            .as_mut()
            .expect("in_flight future must exist");
        match fut.as_mut().poll(cx) {
            Poll::Pending => Poll::Pending,
            Poll::Ready(Ok(bytes)) => {
                this.in_flight = None;
                if this.verify_on_read {
                    this.root_hasher.update(&bytes);
                }
                if this.chunks.is_empty() {
                    this.finished = true;
                    if this.verify_on_read {
                        let actual = CasDigest::from_bytes(this.root_hasher.finalize());
                        if actual != this.root_digest {
                            return Poll::Ready(Some(Err(CasError::DigestMismatch {
                                expected: this.root_digest,
                                actual,
                            })));
                        }
                    }
                }
                Poll::Ready(Some(Ok(bytes)))
            }
            Poll::Ready(Err(err)) => {
                this.in_flight = None;
                this.finished = true;
                Poll::Ready(Some(Err(err)))
            }
        }
    }
}

async fn fetch_verified_chunk<B: CasBlobBackend>(
    backend: &B,
    blob_key: String,
    chunk_meta: CasChunkMeta,
    verify_on_read: bool,
) -> Result<Vec<u8>, CasError> {
    let bytes = backend.get(&blob_key).await?;
    let actual_len = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
    if actual_len != chunk_meta.byte_length {
        return Err(CasError::InvalidManifest {
            reason: format!(
                "chunk {} length mismatch: expected {}, got {actual_len}",
                chunk_meta.digest, chunk_meta.byte_length
            ),
        });
    }
    if verify_on_read {
        let actual = CasDigest::from_bytes(Blake3Hasher::hash_bytes(&bytes));
        if actual != chunk_meta.digest {
            return Err(CasError::DigestMismatch {
                expected: chunk_meta.digest,
                actual,
            });
        }
    }
    Ok(bytes)
}

fn validate_content_type(content_type: &str) -> Result<(), CasError> {
    if content_type.is_empty() || content_type.chars().any(char::is_control) {
        return Err(CasError::InvalidConfig {
            reason: "content_type must be non-empty without control characters".to_string(),
        });
    }
    Ok(())
}

fn validate_manifest_content_type(content_type: &str) -> Result<(), CasError> {
    if content_type.is_empty() || content_type.chars().any(char::is_control) {
        return Err(CasError::InvalidManifest {
            reason: "manifest content_type must be non-empty without control characters"
                .to_string(),
        });
    }
    Ok(())
}

fn digest_from_sharded_key(key: &str) -> Option<CasDigest> {
    let hex_part = key.rsplit('/').next()?;
    CasDigest::parse(&format!("blake3:{hex_part}")).ok()
}

async fn next_stream_item(stream: &mut CasByteStream<'_>) -> Option<Result<Vec<u8>, CasError>> {
    core::future::poll_fn(|cx| stream.as_mut().poll_next(cx)).await
}

async fn flush_chunk_batch<B: CasBlobBackend>(
    backend: &B,
    pending: &mut Vec<(String, Vec<u8>)>,
) -> Result<(), CasError> {
    if pending.is_empty() {
        return Ok(());
    }

    let mut deduped: Vec<(String, Vec<u8>)> = Vec::with_capacity(pending.len());
    let mut seen: BTreeSet<String> = BTreeSet::new();
    for (key, bytes) in pending.drain(..) {
        if seen.insert(key.clone()) {
            deduped.push((key, bytes));
        }
    }

    let keys: Vec<String> = deduped.iter().map(|(key, _)| key.clone()).collect();
    let presence = backend.head_many(&keys).await?;
    if presence.len() != deduped.len() {
        return Err(CasError::Backend {
            message: format!(
                "head_many returned {} flags for {} keys",
                presence.len(),
                deduped.len()
            ),
        });
    }

    for ((key, bytes), exists) in deduped.into_iter().zip(presence) {
        if !exists {
            backend.put(&key, bytes).await?;
        }
    }

    Ok(())
}

fn is_grace_protected(created_at_ms: Option<u64>, now_ms: u64, grace_period_ms: u64) -> bool {
    if grace_period_ms == 0 {
        return false;
    }
    match created_at_ms {
        None => true,
        Some(ts) => now_ms.saturating_sub(ts) < grace_period_ms,
    }
}

struct ChunkWriteState<'a> {
    config: &'a CasConfig,
    max_chunks: usize,
    next_offset: u64,
    chunks_meta: Vec<CasChunkMeta>,
    pending: Vec<(String, Vec<u8>)>,
}

impl<'a> ChunkWriteState<'a> {
    fn new(config: &'a CasConfig) -> Self {
        Self {
            config,
            max_chunks: usize::try_from(config.max_manifest_chunks).unwrap_or(usize::MAX),
            next_offset: 0,
            chunks_meta: Vec::new(),
            pending: Vec::new(),
        }
    }

    async fn record_chunk<B: CasBlobBackend>(
        &mut self,
        backend: &B,
        chunk: Vec<u8>,
        flush_if_full: bool,
    ) -> Result<(), CasError> {
        if chunk.len() > self.config.max_chunk_bytes {
            return Err(CasError::LimitExceeded {
                reason: format!(
                    "chunk length {} exceeds max_chunk_bytes {}",
                    chunk.len(),
                    self.config.max_chunk_bytes
                ),
            });
        }
        if self.chunks_meta.len() >= self.max_chunks {
            return Err(CasError::LimitExceeded {
                reason: format!(
                    "chunk count exceeds max_manifest_chunks {}",
                    self.config.max_manifest_chunks
                ),
            });
        }
        let chunk_len = u64::try_from(chunk.len()).map_err(|_| CasError::LimitExceeded {
            reason: "chunk length overflows u64".to_string(),
        })?;
        let digest = CasDigest::from_bytes(Blake3Hasher::hash_bytes(&chunk));
        let blob_key = digest.blob_key(&self.config.key_prefix)?;
        self.chunks_meta.push(CasChunkMeta {
            digest,
            byte_length: chunk_len,
            offset: self.next_offset,
        });
        self.next_offset =
            self.next_offset
                .checked_add(chunk_len)
                .ok_or_else(|| CasError::LimitExceeded {
                    reason: "chunk offset overflows u64".to_string(),
                })?;
        self.pending.push((blob_key, chunk));
        if flush_if_full && self.pending.len() >= self.config.head_batch_size {
            flush_chunk_batch(backend, &mut self.pending).await?;
        }
        Ok(())
    }
}

impl<B, P> CasStore for CasEngine<B, P>
where
    B: CasBlobBackend,
    P: CasPinStore,
{
    fn put_bytes<'a>(
        &'a self,
        content_type: &'a str,
        bytes: &'a [u8],
        attributes: BTreeMap<String, String>,
    ) -> CasFuture<'a, CasDocumentRef> {
        let slice_size = self.config.max_chunk_bytes.clamp(64, PUT_BYTES_SLICE_SIZE);
        let stream: CasByteStream<'a> = Box::pin(SliceStream {
            remaining: bytes,
            slice_size,
        });
        self.put_stream(content_type, stream, attributes)
    }

    fn put_stream<'a>(
        &'a self,
        content_type: &'a str,
        mut stream: CasByteStream<'a>,
        attributes: BTreeMap<String, String>,
    ) -> CasFuture<'a, CasDocumentRef> {
        Box::pin(async move {
            self.config.validate()?;
            validate_content_type(content_type)?;
            let trimmed_prefix = validate_key_prefix(&self.config.key_prefix)?;

            let mut chunker = ActiveChunker::from_strategy(self.config.chunking);
            let mut root_hasher = Blake3StreamHasher::new();
            let mut total_bytes: u64 = 0;
            let mut write_state = ChunkWriteState::new(&self.config);

            while let Some(item) = next_stream_item(&mut stream).await {
                let slice = item?;
                if slice.is_empty() {
                    continue;
                }
                let slice_len =
                    u64::try_from(slice.len()).map_err(|_| CasError::LimitExceeded {
                        reason: "stream slice length overflows u64".to_string(),
                    })?;
                total_bytes =
                    total_bytes
                        .checked_add(slice_len)
                        .ok_or_else(|| CasError::LimitExceeded {
                            reason: "object byte length overflows u64".to_string(),
                        })?;
                if total_bytes > self.config.max_object_bytes {
                    return Err(CasError::LimitExceeded {
                        reason: format!(
                            "object length {total_bytes} exceeds max_object_bytes {}",
                            self.config.max_object_bytes
                        ),
                    });
                }

                root_hasher.update(&slice);
                for chunk in chunker.push(&slice) {
                    write_state.record_chunk(&self.backend, chunk, true).await?;
                }
            }

            if let Some(final_chunk) = chunker.finish() {
                write_state
                    .record_chunk(&self.backend, final_chunk, false)
                    .await?;
            }

            // Flush any remaining chunks before persisting the manifest.
            // For 0-byte payloads, `pending` is empty so `head_many` is skipped.
            flush_chunk_batch(&self.backend, &mut write_state.pending).await?;

            let root_digest = CasDigest::from_bytes(root_hasher.finalize());
            let chunk_count = u32::try_from(write_state.chunks_meta.len()).map_err(|_| {
                CasError::LimitExceeded {
                    reason: "chunk count overflows u32".to_string(),
                }
            })?;

            let manifest = CasManifest {
                version: MANIFEST_VERSION_V1,
                root_digest,
                total_bytes,
                content_type: content_type.to_string(),
                chunking: self.config.chunking,
                chunks: write_state.chunks_meta,
                attributes: attributes.clone(),
            };

            let manifest_bytes =
                serde_json::to_vec(&manifest).map_err(|err| CasError::InvalidManifest {
                    reason: format!("failed to serialize manifest: {err}"),
                })?;
            if manifest_bytes.len() > self.config.max_manifest_bytes {
                return Err(CasError::LimitExceeded {
                    reason: format!(
                        "serialized manifest length {} exceeds max_manifest_bytes {}",
                        manifest_bytes.len(),
                        self.config.max_manifest_bytes
                    ),
                });
            }

            let manifest_digest = CasDigest::from_bytes(Blake3Hasher::hash_bytes(&manifest_bytes));
            let manifest_key = manifest_digest.manifest_key(&self.config.key_prefix)?;
            self.backend.put(&manifest_key, manifest_bytes).await?;

            Ok(CasDocumentRef {
                manifest_digest,
                content_digest: root_digest,
                total_bytes,
                chunk_count,
                content_type: content_type.to_string(),
                namespace: (!trimmed_prefix.is_empty()).then_some(trimmed_prefix),
                attributes,
            })
        })
    }

    fn get_manifest(&self, manifest_digest: CasDigest) -> CasFuture<'_, CasManifest> {
        Box::pin(async move {
            self.config.validate()?;
            let manifest_key = manifest_digest.manifest_key(&self.config.key_prefix)?;
            let raw = self.backend.get(&manifest_key).await?;

            if raw.len() > self.config.max_manifest_bytes {
                return Err(CasError::LimitExceeded {
                    reason: format!(
                        "manifest length {} exceeds max_manifest_bytes {}",
                        raw.len(),
                        self.config.max_manifest_bytes
                    ),
                });
            }

            if self.config.verify_on_read {
                let actual = CasDigest::from_bytes(Blake3Hasher::hash_bytes(&raw));
                if actual != manifest_digest {
                    return Err(CasError::DigestMismatch {
                        expected: manifest_digest,
                        actual,
                    });
                }
            }

            let manifest: CasManifest =
                serde_json::from_slice(&raw).map_err(|err| CasError::InvalidManifest {
                    reason: format!("failed to decode manifest JSON: {err}"),
                })?;

            if manifest.version != MANIFEST_VERSION_V1 {
                return Err(CasError::InvalidManifest {
                    reason: format!("unsupported manifest version {}", manifest.version),
                });
            }

            validate_manifest_content_type(&manifest.content_type)?;

            let max_chunks = usize::try_from(self.config.max_manifest_chunks).unwrap_or(usize::MAX);
            if manifest.chunks.len() > max_chunks {
                return Err(CasError::LimitExceeded {
                    reason: format!(
                        "manifest chunk count {} exceeds max_manifest_chunks {}",
                        manifest.chunks.len(),
                        self.config.max_manifest_chunks
                    ),
                });
            }

            if manifest.total_bytes > self.config.max_object_bytes {
                return Err(CasError::LimitExceeded {
                    reason: format!(
                        "manifest total_bytes {} exceeds max_object_bytes {}",
                        manifest.total_bytes, self.config.max_object_bytes
                    ),
                });
            }

            let max_chunk_bytes = u64::try_from(self.config.max_chunk_bytes).unwrap_or(u64::MAX);
            let mut expected_offset: u64 = 0;
            for chunk in &manifest.chunks {
                if chunk.byte_length == 0 {
                    return Err(CasError::InvalidManifest {
                        reason: "manifest chunk byte_length must be non-zero".to_string(),
                    });
                }
                if chunk.byte_length > max_chunk_bytes {
                    return Err(CasError::LimitExceeded {
                        reason: format!(
                            "manifest chunk byte_length {} exceeds max_chunk_bytes {}",
                            chunk.byte_length, self.config.max_chunk_bytes
                        ),
                    });
                }
                if chunk.offset != expected_offset {
                    return Err(CasError::InvalidManifest {
                        reason: format!(
                            "manifest chunk offset {} does not match expected {expected_offset}",
                            chunk.offset
                        ),
                    });
                }
                expected_offset =
                    expected_offset
                        .checked_add(chunk.byte_length)
                        .ok_or_else(|| CasError::InvalidManifest {
                            reason: "manifest chunk offsets overflow u64".to_string(),
                        })?;
            }

            if expected_offset != manifest.total_bytes {
                return Err(CasError::InvalidManifest {
                    reason: format!(
                        "manifest chunk byte sum {expected_offset} does not match total_bytes {}",
                        manifest.total_bytes
                    ),
                });
            }

            if manifest.total_bytes == 0 && self.config.verify_on_read {
                let empty_digest = CasDigest::from_bytes(Blake3Hasher::hash_bytes(b""));
                if manifest.root_digest != empty_digest {
                    return Err(CasError::DigestMismatch {
                        expected: manifest.root_digest,
                        actual: empty_digest,
                    });
                }
            }

            Ok(manifest)
        })
    }

    fn get_bytes(&self, manifest_digest: CasDigest) -> CasFuture<'_, Vec<u8>> {
        Box::pin(async move {
            let mut stream = self.get_stream(manifest_digest).await?;
            let mut out = Vec::new();
            while let Some(chunk) = next_stream_item(&mut stream).await {
                out.extend_from_slice(&chunk?);
            }
            Ok(out)
        })
    }

    fn get_stream(&self, manifest_digest: CasDigest) -> CasFuture<'_, CasByteStream<'_>> {
        Box::pin(async move {
            let manifest = self.get_manifest(manifest_digest).await?;
            let stream: CasByteStream<'_> = Box::pin(VerifiedChunkStream {
                backend: &self.backend,
                key_prefix: self.config.key_prefix.clone(),
                verify_on_read: self.config.verify_on_read,
                root_digest: manifest.root_digest,
                chunks: manifest.chunks.into(),
                root_hasher: Blake3StreamHasher::new(),
                in_flight: None,
                finished: false,
            });
            Ok(stream)
        })
    }

    fn pin<'a>(
        &'a self,
        pin_id: &'a str,
        manifest_digest: CasDigest,
        created_at_ms: u64,
        metadata: BTreeMap<String, String>,
    ) -> CasFuture<'a, ()> {
        self.pin_store
            .pin(pin_id, manifest_digest, created_at_ms, metadata)
    }

    fn unpin<'a>(&'a self, pin_id: &'a str) -> CasFuture<'a, ()> {
        self.pin_store.unpin(pin_id)
    }

    fn sweep_unpinned(&self, now_ms: u64, grace_period_ms: u64) -> CasFuture<'_, GcReport> {
        Box::pin(async move {
            self.config.validate()?;
            let manifests_prefix = self.config.manifests_prefix()?;
            let blobs_prefix = self.config.blobs_prefix()?;

            let pins = self.pin_store.list_pins().await?;
            let mut pinned_manifests: BTreeSet<CasDigest> =
                pins.into_iter().map(|pin| pin.manifest_digest).collect();

            let manifest_entries = self.backend.list_prefix(&manifests_prefix).await?;
            let mut report = GcReport {
                scanned_manifests: u64::try_from(manifest_entries.len()).unwrap_or(u64::MAX),
                ..GcReport::default()
            };

            let mut live_manifests: BTreeSet<CasDigest> = BTreeSet::new();
            live_manifests.append(&mut pinned_manifests);
            let mut expired_manifests = Vec::new();

            for entry in manifest_entries {
                let Some(digest) = digest_from_sharded_key(&entry.key) else {
                    continue;
                };
                if live_manifests.contains(&digest) {
                    continue;
                }
                if is_grace_protected(entry.created_at_ms, now_ms, grace_period_ms) {
                    report.skipped_grace_period += 1;
                    live_manifests.insert(digest);
                } else {
                    expired_manifests.push(entry);
                }
            }

            let mut live_blobs: BTreeSet<CasDigest> = BTreeSet::new();
            for manifest_digest in live_manifests {
                match self.get_manifest(manifest_digest).await {
                    Ok(manifest) => {
                        for chunk in manifest.chunks {
                            live_blobs.insert(chunk.digest);
                        }
                    }
                    Err(CasError::NotFound { .. }) => {}
                    Err(err) => return Err(err),
                }
            }

            for entry in expired_manifests {
                self.backend.delete(&entry.key).await?;
                report.deleted_manifests += 1;
                report.reclaimed_bytes = report.reclaimed_bytes.saturating_add(entry.byte_length);
            }

            let blob_entries = self.backend.list_prefix(&blobs_prefix).await?;
            report.scanned_blobs = u64::try_from(blob_entries.len()).unwrap_or(u64::MAX);

            for entry in blob_entries {
                let Some(digest) = digest_from_sharded_key(&entry.key) else {
                    continue;
                };
                if live_blobs.contains(&digest) {
                    continue;
                }
                if is_grace_protected(entry.created_at_ms, now_ms, grace_period_ms) {
                    report.skipped_grace_period += 1;
                    continue;
                }
                self.backend.delete(&entry.key).await?;
                report.deleted_blobs += 1;
                report.reclaimed_bytes = report.reclaimed_bytes.saturating_add(entry.byte_length);
            }

            Ok(report)
        })
    }
}
