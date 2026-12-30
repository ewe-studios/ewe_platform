//! Async traits for Content-Addressable Storage (CAS) backends, pin stores, and the CAS store.

use core::future::Future;
use core::pin::Pin;
use std::collections::BTreeMap;

use futures_core::Stream;

use crate::cas::{
    CasDigest, CasDocumentRef, CasError, CasManifest, CasObjectMeta, CasPin, GcReport,
};

/// Boxed `Send` future returned by CAS trait methods.
pub type CasFuture<'a, T> = Pin<Box<dyn Future<Output = Result<T, CasError>> + Send + 'a>>;

/// Boxed `Send` byte stream used for streaming CAS reads and writes.
pub type CasByteStream<'a> = Pin<Box<dyn Stream<Item = Result<Vec<u8>, CasError>> + Send + 'a>>;

/// Raw key-value blob storage backend for immutable CAS chunks and manifests.
pub trait CasBlobBackend: Send + Sync {
    /// Stores `bytes` at `key` idempotently.
    fn put<'a>(&'a self, key: &'a str, bytes: Vec<u8>) -> CasFuture<'a, ()>;

    /// Reads raw bytes stored at `key`.
    fn get<'a>(&'a self, key: &'a str) -> CasFuture<'a, Vec<u8>>;

    /// Returns object metadata for `key` if present.
    fn head<'a>(&'a self, key: &'a str) -> CasFuture<'a, Option<CasObjectMeta>>;

    /// Checks existence for each key in `keys`, returning booleans in input order.
    fn head_many<'a>(&'a self, keys: &'a [String]) -> CasFuture<'a, Vec<bool>>;

    /// Deletes `key` if present, succeeding when `key` is already absent.
    fn delete<'a>(&'a self, key: &'a str) -> CasFuture<'a, ()>;

    /// Lists object metadata for all keys starting with `prefix`.
    fn list_prefix<'a>(&'a self, prefix: &'a str) -> CasFuture<'a, Vec<CasObjectMeta>>;
}

/// Retention pin registry binding unique pin identifiers to manifest digests.
pub trait CasPinStore: Send + Sync {
    /// Binds `pin_id` to `manifest_digest`.
    ///
    /// Succeeds unchanged if `pin_id` already points to `manifest_digest`.
    /// Fails with [`CasError::PinConflict`] if `pin_id` points to a different digest.
    fn pin<'a>(
        &'a self,
        pin_id: &'a str,
        manifest_digest: CasDigest,
        created_at_ms: u64,
        metadata: BTreeMap<String, String>,
    ) -> CasFuture<'a, ()>;

    /// Removes `pin_id` if present, succeeding when absent.
    fn unpin<'a>(&'a self, pin_id: &'a str) -> CasFuture<'a, ()>;

    /// Loads one pin record by `pin_id`.
    fn get_pin<'a>(&'a self, pin_id: &'a str) -> CasFuture<'a, Option<CasPin>>;

    /// Lists all active pin records ordered by `pin_id ASC`.
    fn list_pins(&self) -> CasFuture<'_, Vec<CasPin>>;

    /// Returns `true` when at least one active pin references `manifest_digest`.
    fn is_manifest_pinned(&self, manifest_digest: CasDigest) -> CasFuture<'_, bool>;
}

/// High-level Content-Addressable Storage (CAS) store interface.
pub trait CasStore: Send + Sync {
    /// Stores a byte slice and returns its compact [`CasDocumentRef`].
    fn put_bytes<'a>(
        &'a self,
        content_type: &'a str,
        bytes: &'a [u8],
        attributes: BTreeMap<String, String>,
    ) -> CasFuture<'a, CasDocumentRef>;

    /// Streams bytes into CAS, writes missing chunks before the manifest, and returns a [`CasDocumentRef`].
    fn put_stream<'a>(
        &'a self,
        content_type: &'a str,
        stream: CasByteStream<'a>,
        attributes: BTreeMap<String, String>,
    ) -> CasFuture<'a, CasDocumentRef>;

    /// Loads and validates a [`CasManifest`] by its `manifest_digest`.
    fn get_manifest(&self, manifest_digest: CasDigest) -> CasFuture<'_, CasManifest>;

    /// Reads and verifies all bytes for `manifest_digest`.
    fn get_bytes(&self, manifest_digest: CasDigest) -> CasFuture<'_, Vec<u8>>;

    /// Streams verified object bytes chunk by chunk for `manifest_digest`.
    fn get_stream(&self, manifest_digest: CasDigest) -> CasFuture<'_, CasByteStream<'_>>;

    /// Creates or confirms a retention pin for `manifest_digest`.
    fn pin<'a>(
        &'a self,
        pin_id: &'a str,
        manifest_digest: CasDigest,
        created_at_ms: u64,
        metadata: BTreeMap<String, String>,
    ) -> CasFuture<'a, ()>;

    /// Removes a retention pin by `pin_id`.
    fn unpin<'a>(&'a self, pin_id: &'a str) -> CasFuture<'a, ()>;

    /// Runs mark-and-sweep Garbage Collection (GC) at `now_ms` with `grace_period_ms`.
    fn sweep_unpinned(&self, now_ms: u64, grace_period_ms: u64) -> CasFuture<'_, GcReport>;
}
