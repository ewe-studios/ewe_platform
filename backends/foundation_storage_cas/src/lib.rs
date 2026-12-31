//! Standalone Content-Addressable Storage (CAS) engine.
//!
//! Provides streaming fixed-size and Fast Content-Defined Chunking (`FastCDC`),
//! deduplicating bottom-up writes, read-time BLAKE3 verification, retention pins,
//! and mark-and-sweep Garbage Collection (GC).

pub mod chunker;
pub mod memory;
pub mod store;

pub use chunker::{FastCdcChunker, FixedChunker};
pub use foundation_storage::cas::{
    validate_key_prefix, CasBlobBackend, CasByteStream, CasChunkMeta, CasConfig, CasDigest,
    CasDocumentRef, CasError, CasFuture, CasManifest, CasObjectMeta, CasPin, CasPinStore, CasStore,
    ChunkingStrategy, GcReport,
};
pub use memory::{MemoryCasBackend, MemoryCasCounters, MemoryCasPinStore};
pub use store::CasEngine;
