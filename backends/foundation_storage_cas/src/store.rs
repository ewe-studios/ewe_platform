//! Core Content-Addressable Storage (CAS) engine implementing [`CasStore`].

use std::collections::BTreeMap;

use foundation_storage::cas::{
    CasBlobBackend, CasByteStream, CasConfig, CasDigest, CasDocumentRef, CasFuture, CasManifest,
    CasPinStore, CasStore, GcReport,
};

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
        let _ = (&self.backend, &self.config, content_type, bytes, attributes);
        todo!("Story 15 Step 2")
    }

    fn put_stream<'a>(
        &'a self,
        content_type: &'a str,
        stream: CasByteStream<'a>,
        attributes: BTreeMap<String, String>,
    ) -> CasFuture<'a, CasDocumentRef> {
        let _ = (
            &self.backend,
            &self.config,
            content_type,
            stream,
            attributes,
        );
        todo!("Story 15 Step 2")
    }

    fn get_manifest(&self, manifest_digest: CasDigest) -> CasFuture<'_, CasManifest> {
        let _ = (&self.backend, &self.config, manifest_digest);
        todo!("Story 15 Step 2")
    }

    fn get_bytes(&self, manifest_digest: CasDigest) -> CasFuture<'_, Vec<u8>> {
        let _ = (&self.backend, &self.config, manifest_digest);
        todo!("Story 15 Step 2")
    }

    fn get_stream(&self, manifest_digest: CasDigest) -> CasFuture<'_, CasByteStream<'_>> {
        let _ = (&self.backend, &self.config, manifest_digest);
        todo!("Story 15 Step 2")
    }

    fn pin<'a>(
        &'a self,
        pin_id: &'a str,
        manifest_digest: CasDigest,
        created_at_ms: u64,
        metadata: BTreeMap<String, String>,
    ) -> CasFuture<'a, ()> {
        let _ = (
            &self.pin_store,
            pin_id,
            manifest_digest,
            created_at_ms,
            metadata,
        );
        todo!("Story 15 Step 2")
    }

    fn unpin<'a>(&'a self, pin_id: &'a str) -> CasFuture<'a, ()> {
        let _ = (&self.pin_store, pin_id);
        todo!("Story 15 Step 2")
    }

    fn sweep_unpinned(&self, now_ms: u64, grace_period_ms: u64) -> CasFuture<'_, GcReport> {
        let _ = (
            &self.backend,
            &self.pin_store,
            &self.config,
            now_ms,
            grace_period_ms,
        );
        todo!("Story 15 Step 2")
    }
}
