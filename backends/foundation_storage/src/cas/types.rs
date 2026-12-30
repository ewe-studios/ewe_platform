//! Data models for Content-Addressable Storage (CAS) manifests, references, pins, and reports.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::cas::CasDigest;

/// Chunk-splitting strategy used when storing a byte stream.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ChunkingStrategy {
    /// Splits input streams into fixed-size chunks.
    Fixed { chunk_size: usize },
    /// Splits input streams using Fast Content-Defined Chunking (`FastCDC`).
    FastCdc {
        min_size: usize,
        avg_size: usize,
        max_size: usize,
    },
}

/// Metadata entry for one chunk inside a [`CasManifest`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CasChunkMeta {
    /// BLAKE3 digest of the raw chunk bytes.
    pub digest: CasDigest,
    /// Exact byte length of this chunk.
    pub byte_length: u64,
    /// Logical byte offset of this chunk in the full object.
    pub offset: u64,
}

/// Immutable directory describing one chunked CAS object.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CasManifest {
    /// Manifest format version (version 1).
    pub version: u16,
    /// BLAKE3 digest of the full logical byte stream.
    pub root_digest: CasDigest,
    /// Total logical byte length of the object.
    pub total_bytes: u64,
    /// Multipurpose Internet Mail Extensions (MIME) media type.
    pub content_type: String,
    /// Chunking strategy used to split this object.
    pub chunking: ChunkingStrategy,
    /// Ordered list of chunk metadata entries.
    pub chunks: Vec<CasChunkMeta>,
    /// Deterministic caller-supplied key-value attributes.
    #[serde(default)]
    pub attributes: BTreeMap<String, String>,
}

/// Compact immutable pointer to one stored CAS object.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CasDocumentRef {
    /// BLAKE3 digest of the canonical [`CasManifest`] JSON bytes.
    pub manifest_digest: CasDigest,
    /// BLAKE3 digest of the full logical bytes (`root_digest`).
    pub content_digest: CasDigest,
    /// Total logical byte length of the object.
    pub total_bytes: u64,
    /// Number of chunks referenced by the manifest.
    pub chunk_count: u32,
    /// Multipurpose Internet Mail Extensions (MIME) media type.
    pub content_type: String,
    /// Optional logical CAS namespace or key prefix.
    #[serde(default)]
    pub namespace: Option<String>,
    /// Deterministic caller-supplied key-value attributes.
    #[serde(default)]
    pub attributes: BTreeMap<String, String>,
}

/// Backend metadata summary for one stored key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CasObjectMeta {
    /// Backend-relative storage key with `/` separators.
    pub key: String,
    /// Stored object byte length (`0` when the backend cannot report size cheaply).
    pub byte_length: u64,
    /// Creation or modification timestamp in Unix milliseconds, if known.
    pub created_at_ms: Option<u64>,
}

/// Named retention pin binding one pin identifier to one manifest digest.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CasPin {
    /// Unique caller-supplied pin identifier.
    pub pin_id: String,
    /// Digest of the pinned [`CasManifest`].
    pub manifest_digest: CasDigest,
    /// Pin creation timestamp in Unix milliseconds.
    pub created_at_ms: u64,
    /// Optional caller-supplied pin metadata.
    #[serde(default)]
    pub metadata: BTreeMap<String, String>,
}

/// Summary counters returned by one Garbage Collection (GC) sweep.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GcReport {
    /// Total blob objects scanned during the sweep.
    pub scanned_blobs: u64,
    /// Total manifest objects scanned during the sweep.
    pub scanned_manifests: u64,
    /// Total unreferenced blob objects deleted.
    pub deleted_blobs: u64,
    /// Total unpinned expired manifest objects deleted.
    pub deleted_manifests: u64,
    /// Total unpinned objects preserved because of the grace period or missing timestamp.
    pub skipped_grace_period: u64,
    /// Total bytes reclaimed across deleted manifests and blobs.
    pub reclaimed_bytes: u64,
}
