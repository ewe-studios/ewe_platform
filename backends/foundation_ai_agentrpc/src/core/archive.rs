//! The history archive of a destroyed instance (spec 83 feature 05, T26, and
//! feature 08, K4).
//!
//! WHY: owner decision 5 says `DestroyInstance` archives the session history to
//! the object store before it deletes the Durable Object storage. A failed
//! archive keeps the history; no history is lost. Owner decision 3 says no
//! record leaves the process in clear text, so every archive object is an
//! authenticated encrypted envelope (feature 08, K4).
//!
//! WHAT: [`ArchiveConfig`] (the limits), [`ArchiveSealer`] (the typed `Ctx`
//! entry), [`ArchiveReport`] (what one archive produced), [`ArchiveMetadata`]
//! (the facts that the object store records), [`ArchiveHeader`] (the object
//! envelope) and [`HistoryArchive`] (the uploader and reader).
//!
//! HOW: [`HistoryArchive::archive`] reads the session documents in pages, writes
//! one JSON object per line, compresses the lines with gzip and seals each
//! compressed part with the injected [`KeySealer`]. One part is one sealed
//! envelope. No step holds the whole history in memory: a part holds at most
//! `part_size` compressed bytes plus one document. The sealer comes from the
//! host context, never from a global key. A missing sealer is
//! [`AgentRpcError::ArchiveSealerMissing`]; the archive never writes plain
//! records.
//!
//! The caller uploads first and destroys second. A failed upload returns an
//! error and the caller keeps the storage.

use std::io::Write;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use base64::engine::general_purpose::{STANDARD, STANDARD_NO_PAD, URL_SAFE, URL_SAFE_NO_PAD};
use base64::Engine as _;
use flate2::write::GzEncoder;
use flate2::Compression;
use foundation_auth::keystore::{KekSealer, KeySealer, SealedBlob};
use foundation_compact::time::unix_millis;
use foundation_context::env::Env;
use foundation_context::Ctx;
use foundation_db::traits::BlobStream;
use foundation_db::{BlobStore, DocumentStore, StorageError};
use foundation_errstacks::ErrorTrace;
use futures::StreamExt as _;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::core::registry::Scope;
use crate::error::{AgentRpcError, AgentRpcResult};

/// Default part size: 8 mebibytes (MiB). It is above the 5 MiB minimum part
/// size of the Cloudflare R2 multipart upload, and it is the default part size
/// of the Amazon Web Services (AWS) command-line tool.
pub const DEFAULT_PART_SIZE: usize = 8 * 1024 * 1024;

/// Default page size: 256 documents. A page is one read of the session
/// document store.
pub const DEFAULT_PAGE_SIZE: usize = 256;

/// Default largest archive header: 4 kibibytes (KiB). The header holds the
/// format version and the key identifier (ID) only. The default leaves room
/// for a long key ID.
pub const DEFAULT_MAX_HEADER_BYTES: usize = 4 * 1024;

/// Default largest sealed chunk that the reader accepts: 16 MiB. One sealed
/// chunk holds the base64 form of one `part_size` part plus its envelope; the
/// default is two times [`DEFAULT_PART_SIZE`], which leaves room for the
/// authenticated envelope.
pub const DEFAULT_MAX_SEALED_CHUNK_BYTES: usize = 16 * 1024 * 1024;

/// The magic bytes at the start of every archive object. The last byte is the
/// envelope format version.
const ARCHIVE_MAGIC: &[u8] = b"EWEARCHIVE\x01";

/// The format version of the sealed archive envelope.
const ARCHIVE_FORMAT_VERSION: u32 = 1;

/// The typed [`Ctx`] entry that holds the key sealer of the history archive.
///
/// [`KeySealer`] is a trait object, and [`Ctx`] keys on a sized type. The host
/// wraps the sealer in this type before it inserts it. The archive reads it
/// with `ctx.get::<ArchiveSealer>()` and never falls back to a global key.
#[derive(Clone)]
pub struct ArchiveSealer(Arc<dyn KeySealer>);

impl ArchiveSealer {
    /// Wrap the sealer that the host built from its own key source.
    #[must_use]
    pub fn new(sealer: Arc<dyn KeySealer>) -> Self {
        Self(sealer)
    }

    /// The wrapped sealer.
    #[must_use]
    pub fn sealer(&self) -> &Arc<dyn KeySealer> {
        &self.0
    }
}

impl std::fmt::Debug for ArchiveSealer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("ArchiveSealer")
            .field(&self.0.kek_id())
            .finish()
    }
}

/// The default Worker secret that holds the archive key encryption key (KEK).
pub const DEFAULT_ARCHIVE_KEK_SECRET: &str = "AGENT_RPC_ARCHIVE_KEK";

/// The Worker var that names the archive KEK for rotation.
///
/// When it is absent the secret name is the identifier, so changing the secret
/// name also changes the identifier.
pub const ARCHIVE_KEK_ID_VAR: &str = "AGENT_RPC_ARCHIVE_KEK_ID";

/// Decode a 32-byte archive KEK from hex or base64.
///
/// The Worker secret can hold 64 hexadecimal characters, or base64 in the
/// standard or URL-safe alphabet, with or without padding. `None` means the
/// text is not a 32-byte key.
#[must_use]
pub fn decode_archive_kek(text: &str) -> Option<[u8; 32]> {
    let text = text.trim();
    if let Some(key) = decode_hex_key(text) {
        return Some(key);
    }
    for engine in [&STANDARD, &STANDARD_NO_PAD, &URL_SAFE, &URL_SAFE_NO_PAD] {
        if let Ok(bytes) = engine.decode(text) {
            if let Ok(key) = <[u8; 32]>::try_from(bytes.as_slice()) {
                return Some(key);
            }
        }
    }
    None
}

/// Decode 64 hexadecimal characters into a 32-byte key.
fn decode_hex_key(text: &str) -> Option<[u8; 32]> {
    if text.len() != 64 {
        return None;
    }
    let mut key = [0u8; 32];
    for (index, byte) in key.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&text[index * 2..index * 2 + 2], 16).ok()?;
    }
    Some(key)
}

/// Build the archive sealer for a Worker host from a key and its identifier.
#[must_use]
pub fn archive_sealer_from_key(kek_id: &str, key: [u8; 32], env: Env) -> ArchiveSealer {
    ArchiveSealer::new(Arc::new(KekSealer::new(kek_id, key, env)))
}

/// The limits of the history archive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchiveConfig {
    /// Archive a destroyed instance. Default `true`: owner decision 5. A host
    /// that has no archive binding sets this to `false`.
    pub enabled: bool,
    /// Largest part of the compressed archive stream. Default
    /// [`DEFAULT_PART_SIZE`]. One part becomes one sealed chunk.
    pub part_size: usize,
    /// Documents read in one page. Default [`DEFAULT_PAGE_SIZE`].
    pub page_size: usize,
    /// Largest archive header that the reader accepts. Default
    /// [`DEFAULT_MAX_HEADER_BYTES`].
    pub max_header_bytes: usize,
    /// Largest sealed chunk that the reader accepts. Default
    /// [`DEFAULT_MAX_SEALED_CHUNK_BYTES`]. It must hold the base64 form of one
    /// `part_size` part, so raise both together.
    pub max_sealed_chunk_bytes: usize,
}

impl ArchiveConfig {
    /// Turn the archive on or off.
    #[must_use]
    pub fn with_enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Set the part size, in bytes. A value of zero becomes one byte.
    #[must_use]
    pub fn with_part_size(mut self, part_size: usize) -> Self {
        self.part_size = part_size.max(1);
        self
    }

    /// Set the document page size. A value of zero becomes one.
    #[must_use]
    pub fn with_page_size(mut self, page_size: usize) -> Self {
        self.page_size = page_size.max(1);
        self
    }

    /// Set the largest header, in bytes. A value of zero becomes one.
    #[must_use]
    pub fn with_max_header_bytes(mut self, bytes: usize) -> Self {
        self.max_header_bytes = bytes.max(1);
        self
    }

    /// Set the largest sealed chunk, in bytes. A value of zero becomes one.
    #[must_use]
    pub fn with_max_sealed_chunk_bytes(mut self, bytes: usize) -> Self {
        self.max_sealed_chunk_bytes = bytes.max(1);
        self
    }
}

impl Default for ArchiveConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            part_size: DEFAULT_PART_SIZE,
            page_size: DEFAULT_PAGE_SIZE,
            max_header_bytes: DEFAULT_MAX_HEADER_BYTES,
            max_sealed_chunk_bytes: DEFAULT_MAX_SEALED_CHUNK_BYTES,
        }
    }
}

/// The header of one archive object.
///
/// It names the key encryption key (KEK) that seals every chunk, so a reader
/// selects the matching sealer before it reads a chunk. A rotated sealer names
/// a new KEK and cannot open an object that an older KEK sealed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchiveHeader {
    /// Envelope format version, [`ARCHIVE_FORMAT_VERSION`].
    pub v: u32,
    /// The identifier of the KEK that sealed the object.
    pub kek_id: String,
}

/// The facts that the archive records beside the object.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchiveMetadata {
    /// The instance name.
    pub instance: String,
    /// The scope key of the instance (a hash for `PerOwner`).
    pub scope: String,
    /// The session identifier.
    pub session_id: String,
    /// The model of the instance.
    pub model: String,
    /// The number of JSON lines in the archive.
    pub record_count: u64,
    /// Lowercase SHA-256 hex of the uncompressed JSON lines.
    pub sha256: String,
    /// The identifier of the KEK that sealed the object.
    pub kek_id: String,
}

/// What one archive produced.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchiveReport {
    /// The object key.
    pub key: String,
    /// The recorded facts.
    pub metadata: ArchiveMetadata,
}

/// The uploader and reader of one instance's history.
pub struct HistoryArchive {
    store: Arc<dyn BlobStore>,
    config: ArchiveConfig,
    clock: Arc<dyn foundation_context::Clock>,
    /// The sealer from the host context. `None` means the host injected none,
    /// and every archive call answers [`AgentRpcError::ArchiveSealerMissing`].
    sealer: Option<Arc<dyn KeySealer>>,
}

impl std::fmt::Debug for HistoryArchive {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HistoryArchive")
            .field("config", &self.config)
            .field(
                "kek_id",
                &self.sealer.as_ref().map(|sealer| sealer.kek_id()),
            )
            .finish_non_exhaustive()
    }
}

impl HistoryArchive {
    /// An archive into `store`, with the client clock and the key sealer of
    /// `ctx`.
    ///
    /// The sealer is read once, from `ctx.get::<ArchiveSealer>()`. A host that
    /// enables the archive must insert one.
    #[must_use]
    pub fn new(store: Arc<dyn BlobStore>, config: ArchiveConfig, ctx: &Ctx) -> Self {
        let sealer = ctx
            .get::<ArchiveSealer>()
            .map(|entry| Arc::clone(entry.sealer()));
        Self {
            store,
            config,
            clock: ctx.clock(),
            sealer,
        }
    }

    /// The configuration.
    #[must_use]
    pub fn config(&self) -> &ArchiveConfig {
        &self.config
    }

    /// The key identifier (ID) of the injected sealer, if the host injected one.
    #[must_use]
    pub fn kek_id(&self) -> Option<&str> {
        self.sealer.as_ref().map(|sealer| sealer.kek_id())
    }

    /// The object key of one instance at one time.
    ///
    /// It is `archives/<scope key>/<instance>/<destroyed at, UTC>.jsonl.gz`.
    #[must_use]
    pub fn object_key(&self, scope: &Scope, instance: &str) -> String {
        format!(
            "archives/{}/{}/{}.jsonl.gz",
            scope.as_key(),
            instance,
            self.destroyed_at()
        )
    }

    /// The destruction time, as an International Organization for
    /// Standardization (ISO) 8601 time in Coordinated Universal Time (UTC).
    fn destroyed_at(&self) -> String {
        let millis = unix_millis(self.clock.wall_now());
        chrono::DateTime::from_timestamp_millis(millis).map_or_else(
            || millis.to_string(),
            |time| time.format("%Y-%m-%dT%H:%M:%SZ").to_string(),
        )
    }

    /// Read the session history and upload it as one sealed object.
    ///
    /// The upload finishes before this call returns. The caller destroys the
    /// storage only after it returns `Ok`.
    ///
    /// # Errors
    /// [`AgentRpcError::ArchiveSealerMissing`] when the host injected no
    /// sealer; the archive never writes plain records. [`AgentRpcError::Storage`]
    /// when a read, a seal or the upload fails. The object is then absent or
    /// incomplete, and the history is unchanged.
    pub async fn archive<D>(
        &self,
        documents: Arc<D>,
        collection: &str,
        scope: &Scope,
        instance: &str,
        session_id: &str,
        model: &str,
    ) -> AgentRpcResult<ArchiveReport>
    where
        D: DocumentStore + 'static,
    {
        let sealer = self
            .sealer
            .as_ref()
            .map(Arc::clone)
            .ok_or_else(archive_sealer_missing)?;
        let kek_id = sealer.kek_id().to_string();
        let key = self.object_key(scope, instance);
        let state = ArchiveState::new(
            documents,
            collection.to_string(),
            &self.config,
            sealer,
            key.clone(),
        );
        let result = Arc::clone(&state.stats);
        let stream = state.into_stream();
        self.store
            .put_blob_stream(&key, None, stream)
            .await
            .map_err(|error| storage_error(&error))?;

        let count = result.record_count.load(Ordering::Acquire);
        let sha256 = result.sha256.lock().map_or_default(|hex| hex.clone());
        Ok(ArchiveReport {
            key,
            metadata: ArchiveMetadata {
                instance: instance.to_string(),
                scope: scope.as_key().to_string(),
                session_id: session_id.to_string(),
                model: model.to_string(),
                record_count: count,
                sha256,
                kek_id,
            },
        })
    }

    /// Open one sealed archive object.
    ///
    /// The returned stream yields the decrypted gzip bytes, one chunk at a
    /// time. Concatenate the chunks and decompress them to read the JSON
    /// lines. Use the key identifier (ID) in [`ArchiveMetadata::kek_id`] or
    /// [`ArchiveHeader::kek_id`] to select the sealer that sealed the object.
    ///
    /// # Errors
    /// [`AgentRpcError::ArchiveSealerMissing`] when the host injected no
    /// sealer. The stream answers [`StorageError`] for a bad header, a chunk
    /// over `max_sealed_chunk_bytes`, a changed key ID or a failed unseal.
    pub fn open(&self, key: &str, body: BlobStream) -> AgentRpcResult<BlobStream> {
        let sealer = self
            .sealer
            .as_ref()
            .map(Arc::clone)
            .ok_or_else(archive_sealer_missing)?;
        let state = OpenState {
            body,
            sealer,
            key: key.to_string(),
            buffer: Vec::new(),
            header_done: false,
            done: false,
            index: 0,
            max_header_bytes: self.config.max_header_bytes,
            max_sealed_chunk_bytes: self.config.max_sealed_chunk_bytes,
        };
        Ok(Box::pin(futures::stream::unfold(state, open_next)))
    }
}

fn archive_sealer_missing() -> ErrorTrace<AgentRpcError> {
    AgentRpcError::ArchiveSealerMissing.into()
}

fn storage_error(error: &StorageError) -> ErrorTrace<AgentRpcError> {
    AgentRpcError::Storage(error.to_string()).into()
}

/// The associated data that binds one sealed chunk to its object and position.
///
/// The key bytes, a zero separator and the big-endian chunk index. A chunk
/// cannot move to another object or another position.
fn chunk_aad(key: &str, index: u64) -> Vec<u8> {
    let mut aad = Vec::with_capacity(key.len() + 1 + 8);
    aad.extend_from_slice(key.as_bytes());
    aad.push(0);
    aad.extend_from_slice(&index.to_be_bytes());
    aad
}

/// The shared result of the stream, read by the caller after the upload.
struct ArchiveStats {
    record_count: AtomicU64,
    sha256: Mutex<String>,
}

struct ArchiveState<D> {
    documents: Arc<D>,
    collection: String,
    part_size: usize,
    page_size: usize,
    /// The last document that the archive wrote. The next read starts at it.
    after: Option<String>,
    page: Vec<foundation_db::Document>,
    index: usize,
    encoder: Option<GzEncoder<Vec<u8>>>,
    hasher: Sha256,
    finished: bool,
    stats: Arc<ArchiveStats>,
    sealer: Arc<dyn KeySealer>,
    key: String,
    /// The position of the next sealed chunk.
    chunk_index: u64,
    /// Whether the header went out with an earlier part.
    header_sent: bool,
}

impl<D: DocumentStore + 'static> ArchiveState<D> {
    fn new(
        documents: Arc<D>,
        collection: String,
        config: &ArchiveConfig,
        sealer: Arc<dyn KeySealer>,
        key: String,
    ) -> Self {
        Self {
            documents,
            collection,
            part_size: config.part_size.max(1),
            page_size: config.page_size.max(1),
            after: None,
            page: Vec::new(),
            index: 0,
            encoder: Some(GzEncoder::new(Vec::new(), Compression::default())),
            hasher: Sha256::new(),
            finished: false,
            stats: Arc::new(ArchiveStats {
                record_count: AtomicU64::new(0),
                sha256: Mutex::new(String::new()),
            }),
            sealer,
            key,
            chunk_index: 0,
            header_sent: false,
        }
    }

    /// Read the next page of session documents.
    ///
    /// The read starts at the last written document and includes it, so the
    /// first row is removed when it repeats. `page_size` new rows result.
    async fn load_page(&mut self) -> Result<bool, StorageError> {
        let from = self.after.clone().unwrap_or_default();
        let limit = if self.after.is_some() {
            self.page_size + 1
        } else {
            self.page_size
        };
        let mut page = self
            .documents
            .scan_documents_from(&self.collection, &from, limit)
            .await?;
        if self.after.is_some()
            && page
                .first()
                .is_some_and(|document| Some(document.id.as_str()) == self.after.as_deref())
        {
            page.remove(0);
        }
        if page.is_empty() {
            return Ok(false);
        }
        self.page = page;
        self.index = 0;
        Ok(true)
    }

    fn into_stream(self) -> BlobStream {
        let stream = futures::stream::unfold(self, |mut state| async move {
            if state.finished {
                return None;
            }
            let mut part: Vec<u8> = Vec::new();
            let mut end_of_history = false;
            while part.len() < state.part_size {
                if state.index >= state.page.len() {
                    match state.load_page().await {
                        Ok(true) => {}
                        Ok(false) => {
                            end_of_history = true;
                            break;
                        }
                        Err(error) => {
                            state.finished = true;
                            return Some((Err(error), state));
                        }
                    }
                }
                let document = state.page[state.index].clone();
                state.index += 1;
                state.after = Some(document.id.clone());
                let mut line = document.content.into_bytes();
                line.push(b'\n');
                state.hasher.update(&line);
                state.stats.record_count.fetch_add(1, Ordering::AcqRel);
                let encoder = state.encoder.as_mut()?;
                if let Err(error) = encoder.write_all(&line) {
                    state.finished = true;
                    return Some((
                        Err(StorageError::Backend(format!("gzip write failed: {error}"))),
                        state,
                    ));
                }
                // A gzip encoder holds its output in an internal buffer. Move
                // the bytes to the part before the next poll, so a part goes
                // out without waiting for the whole history.
                if let Err(error) = encoder.flush() {
                    state.finished = true;
                    return Some((
                        Err(StorageError::Backend(format!("gzip flush failed: {error}"))),
                        state,
                    ));
                }
                part.extend_from_slice(&std::mem::take(encoder.get_mut()));
            }

            if end_of_history {
                // End of the history: finish the gzip stream and record the
                // count and the SHA-256 of the lines.
                let encoder = state.encoder.take()?;
                match encoder.finish() {
                    Ok(tail) => part.extend_from_slice(&tail),
                    Err(error) => {
                        state.finished = true;
                        return Some((
                            Err(StorageError::Backend(format!(
                                "gzip finish failed: {error}"
                            ))),
                            state,
                        ));
                    }
                }
                state.finished = true;
                if let Ok(mut hex) = state.stats.sha256.lock() {
                    *hex = hex_encode(&state.hasher.finalize_reset());
                }
            }

            // Seal the part. One part is one authenticated envelope; the
            // plaintext never leaves the process.
            let frame = match seal_part(
                &state.sealer,
                &state.key,
                state.chunk_index,
                &mut state.header_sent,
                &part,
            )
            .await
            {
                Ok(frame) => frame,
                Err(error) => {
                    state.finished = true;
                    return Some((Err(error), state));
                }
            };
            state.chunk_index += 1;
            Some((Ok(frame), state))
        });
        Box::pin(stream)
    }
}

/// Seal one compressed part and frame it for the object stream.
///
/// The first frame starts with the archive magic and the header, which names
/// the key identifier (KEK ID). Every frame then holds the big-endian length of
/// the sealed envelope and the envelope itself.
async fn seal_part(
    sealer: &Arc<dyn KeySealer>,
    key: &str,
    chunk_index: u64,
    header_sent: &mut bool,
    part: &[u8],
) -> Result<Vec<u8>, StorageError> {
    let aad = chunk_aad(key, chunk_index);
    let blob = sealer
        .seal(&aad, part)
        .await
        .map_err(|error| StorageError::Backend(format!("archive sealing failed: {error}")))?;
    let envelope = serde_json::to_vec(&blob).map_err(|error| {
        StorageError::Backend(format!("archive envelope encoding failed: {error}"))
    })?;
    let length = u32::try_from(envelope.len()).map_err(|_| {
        StorageError::Backend(format!(
            "a sealed archive chunk of {} bytes is too large",
            envelope.len()
        ))
    })?;

    let mut frame = Vec::with_capacity(envelope.len() + 4 + ARCHIVE_MAGIC.len() + 64);
    if !*header_sent {
        let header = ArchiveHeader {
            v: ARCHIVE_FORMAT_VERSION,
            kek_id: sealer.kek_id().to_string(),
        };
        let json = serde_json::to_vec(&header).map_err(|error| {
            StorageError::Backend(format!("archive header encoding failed: {error}"))
        })?;
        frame.extend_from_slice(ARCHIVE_MAGIC);
        frame.extend_from_slice(&json);
        frame.push(b'\n');
        *header_sent = true;
    }
    frame.extend_from_slice(&length.to_be_bytes());
    frame.extend_from_slice(&envelope);
    Ok(frame)
}

struct OpenState {
    body: BlobStream,
    sealer: Arc<dyn KeySealer>,
    key: String,
    buffer: Vec<u8>,
    header_done: bool,
    done: bool,
    index: u64,
    max_header_bytes: usize,
    max_sealed_chunk_bytes: usize,
}

/// Pull one chunk of the body into the buffer. `false` means the body ended.
async fn pull(state: &mut OpenState) -> Result<bool, StorageError> {
    match state.body.next().await {
        Some(Ok(chunk)) => {
            state.buffer.extend_from_slice(&chunk);
            Ok(true)
        }
        Some(Err(error)) => Err(error),
        None => Ok(false),
    }
}

/// Read and check the archive header. It stays in `state.buffer` until read.
async fn read_header(state: &mut OpenState) -> Result<ArchiveHeader, StorageError> {
    loop {
        if let Some(position) = state.buffer.iter().position(|byte| *byte == b'\n') {
            if position > state.max_header_bytes {
                return Err(StorageError::Backend(format!(
                    "the archive header is longer than {} bytes",
                    state.max_header_bytes
                )));
            }
            let line: Vec<u8> = state.buffer.drain(..=position).collect();
            let json = line
                .strip_suffix(b"\n")
                .and_then(|line| line.strip_prefix(ARCHIVE_MAGIC))
                .ok_or_else(|| {
                    StorageError::Backend("the object is not a sealed history archive".to_string())
                })?;
            let header: ArchiveHeader = serde_json::from_slice(json)
                .map_err(|error| StorageError::Backend(format!("archive header: {error}")))?;
            if header.v != ARCHIVE_FORMAT_VERSION {
                return Err(StorageError::Backend(format!(
                    "unsupported archive format version {}",
                    header.v
                )));
            }
            return Ok(header);
        }
        if state.buffer.len() > state.max_header_bytes {
            return Err(StorageError::Backend(format!(
                "the archive header is longer than {} bytes",
                state.max_header_bytes
            )));
        }
        if !pull(state).await? {
            return Err(StorageError::Backend(
                "the archive header is incomplete".to_string(),
            ));
        }
    }
}

/// Read and open one sealed chunk. `None` means the body ended cleanly.
async fn read_chunk(state: &mut OpenState) -> Result<Option<Vec<u8>>, StorageError> {
    while state.buffer.len() < 4 {
        if !pull(state).await? {
            return if state.buffer.is_empty() {
                Ok(None)
            } else {
                Err(StorageError::Backend(
                    "the archive ends inside a chunk length".to_string(),
                ))
            };
        }
    }
    let length = u32::from_be_bytes([
        state.buffer[0],
        state.buffer[1],
        state.buffer[2],
        state.buffer[3],
    ]) as usize;
    if length > state.max_sealed_chunk_bytes {
        return Err(StorageError::Backend(format!(
            "an archive chunk of {length} bytes is larger than the {}-byte limit",
            state.max_sealed_chunk_bytes
        )));
    }
    while state.buffer.len() < 4 + length {
        if !pull(state).await? {
            return Err(StorageError::Backend(
                "the archive ends inside a sealed chunk".to_string(),
            ));
        }
    }
    let frame: Vec<u8> = state.buffer.drain(..4 + length).collect();
    let sealed: SealedBlob = serde_json::from_slice(&frame[4..])
        .map_err(|error| StorageError::Backend(format!("archive chunk: {error}")))?;
    let aad = chunk_aad(&state.key, state.index);
    let plaintext = state.sealer.open(&aad, &sealed).await.map_err(|error| {
        StorageError::Backend(format!(
            "opening archive chunk {} with KEK {}: {error}",
            state.index, sealed.kek_id
        ))
    })?;
    state.index += 1;
    Ok(Some(plaintext.as_slice().to_vec()))
}

async fn open_next(mut state: OpenState) -> Option<(Result<Vec<u8>, StorageError>, OpenState)> {
    if state.done {
        return None;
    }
    if !state.header_done {
        match read_header(&mut state).await {
            Ok(header) => {
                let expected = state.sealer.kek_id().to_string();
                if header.kek_id != expected {
                    state.done = true;
                    return Some((
                        Err(StorageError::Backend(format!(
                            "the archive names KEK {} but this sealer is {expected}",
                            header.kek_id
                        ))),
                        state,
                    ));
                }
                state.header_done = true;
            }
            Err(error) => {
                state.done = true;
                return Some((Err(error), state));
            }
        }
    }
    match read_chunk(&mut state).await {
        Ok(Some(chunk)) => Some((Ok(chunk), state)),
        Ok(None) => {
            state.done = true;
            None
        }
        Err(error) => {
            state.done = true;
            Some((Err(error), state))
        }
    }
}

fn hex_encode(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    bytes.iter().fold(String::new(), |mut hex, byte| {
        let _ = write!(hex, "{byte:02x}");
        hex
    })
}

/// The archive as a plain report, for a host that records the object key only.
impl ArchiveReport {
    /// The object key.
    #[must_use]
    pub fn key(&self) -> &str {
        &self.key
    }
}
