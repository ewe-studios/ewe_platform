//! Shared Content-Addressable Storage (CAS) contracts, types, configuration, and errors.
//!
//! This module stays lightweight and backend-agnostic so both native and
//! WebAssembly (Wasm) crates can share CAS types without pulling storage drivers.

pub mod config;
pub mod digest;
pub mod error;
pub mod traits;
pub mod types;

pub use config::{validate_key_prefix, CasConfig};
pub use digest::CasDigest;
pub use error::CasError;
pub use traits::{CasBlobBackend, CasByteStream, CasFuture, CasPinStore, CasStore};
pub use types::{
    CasChunkMeta, CasDocumentRef, CasManifest, CasObjectMeta, CasPin, ChunkingStrategy, GcReport,
};
