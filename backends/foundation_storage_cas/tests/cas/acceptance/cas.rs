//! Executable specification for Story 15 Feature 01: Content-Addressable Storage (CAS).
//!
//! Structure:
//! - [`CasProtocol`] defines the typed domain boundary with no business assertions.
//! - [`MemoryCasDriver`] adapts [`CasEngine`], [`MemoryCasBackend`], and [`MemoryCasPinStore`].
//! - [`CasDsl`] owns aliases, defaults, step ordering, and all assertions.
//! - [`CasSpec`] runs all Story 15 CAS scenarios matching `01-content-addressable-storage.md`.

use core::future::Future;
use core::ops::{Deref, DerefMut};
use core::pin::Pin;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use ewe_specs::{scenario, specification, AsyncFixture};
use foundation_compact::crypto::Blake3Hasher;
use foundation_storage_cas::{
    CasConfig, CasDigest, CasDocumentRef, CasEngine, CasError, CasManifest, CasPin, CasPinStore,
    CasStore, ChunkingStrategy, GcReport, MemoryCasBackend, MemoryCasCounters, MemoryCasPinStore,
};

use super::valtron;
use crate::infra::{collect_stream, deterministic_bytes, irregular_slices, stream_from_slices};

type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

const DEFAULT_MEDIA_TYPE: &str = "application/octet-stream";

/// Protocol boundary for Content-Addressable Storage (CAS) acceptance scenarios.
trait CasProtocol: Send + Sync {
    fn configure(&mut self, config: CasConfig);
    fn config(&self) -> CasConfig;
    fn set_clock_ms(&self, now_ms: u64);
    fn counters(&self) -> MemoryCasCounters;
    fn reset_counters(&self);
    fn put_log(&self) -> Vec<String>;
    fn corrupt_key(&self, key: &str, bytes: Vec<u8>);
    fn insert_raw(&self, key: &str, bytes: Vec<u8>, created_at_ms: Option<u64>);
    fn set_entry_timestamp(&self, key: &str, created_at_ms: Option<u64>);

    fn put_bytes<'a>(
        &'a self,
        content_type: &'a str,
        bytes: &'a [u8],
        attributes: BTreeMap<String, String>,
    ) -> BoxFuture<'a, Result<CasDocumentRef, CasError>>;

    fn put_slices<'a>(
        &'a self,
        content_type: &'a str,
        slices: Vec<Vec<u8>>,
        attributes: BTreeMap<String, String>,
    ) -> BoxFuture<'a, Result<CasDocumentRef, CasError>>;

    fn get_manifest(
        &self,
        manifest_digest: CasDigest,
    ) -> BoxFuture<'_, Result<CasManifest, CasError>>;

    fn get_stream_bytes(
        &self,
        manifest_digest: CasDigest,
    ) -> BoxFuture<'_, Result<Vec<u8>, CasError>>;

    fn pin<'a>(
        &'a self,
        pin_id: &'a str,
        manifest_digest: CasDigest,
        created_at_ms: u64,
        metadata: BTreeMap<String, String>,
    ) -> BoxFuture<'a, Result<(), CasError>>;

    fn unpin<'a>(&'a self, pin_id: &'a str) -> BoxFuture<'a, Result<(), CasError>>;

    fn get_pin<'a>(&'a self, pin_id: &'a str) -> BoxFuture<'a, Result<Option<CasPin>, CasError>>;

    fn sweep_unpinned(
        &self,
        now_ms: u64,
        grace_period_ms: u64,
    ) -> BoxFuture<'_, Result<GcReport, CasError>>;
}

/// In-memory protocol driver backed by [`CasEngine`], [`MemoryCasBackend`], and [`MemoryCasPinStore`].
struct MemoryCasDriver {
    clock_ms: Arc<AtomicU64>,
    backend: MemoryCasBackend,
    pin_store: MemoryCasPinStore,
    engine: CasEngine<MemoryCasBackend, MemoryCasPinStore>,
}

impl Default for MemoryCasDriver {
    fn default() -> Self {
        let clock_ms = Arc::new(AtomicU64::new(1_000));
        let clock_reader = Arc::clone(&clock_ms);
        let backend =
            MemoryCasBackend::with_clock(move || Some(clock_reader.load(Ordering::SeqCst)));
        let pin_store = MemoryCasPinStore::new();
        let engine = CasEngine::new(backend.clone(), pin_store.clone(), CasConfig::default());
        Self {
            clock_ms,
            backend,
            pin_store,
            engine,
        }
    }
}

impl CasProtocol for MemoryCasDriver {
    fn configure(&mut self, config: CasConfig) {
        self.engine = CasEngine::new(self.backend.clone(), self.pin_store.clone(), config);
    }

    fn config(&self) -> CasConfig {
        self.engine.config().clone()
    }

    fn set_clock_ms(&self, now_ms: u64) {
        self.clock_ms.store(now_ms, Ordering::SeqCst);
    }

    fn counters(&self) -> MemoryCasCounters {
        self.backend.counters()
    }

    fn reset_counters(&self) {
        self.backend.reset_counters();
    }

    fn put_log(&self) -> Vec<String> {
        self.backend.put_log()
    }

    fn corrupt_key(&self, key: &str, bytes: Vec<u8>) {
        self.backend.corrupt_key(key, bytes);
    }

    fn insert_raw(&self, key: &str, bytes: Vec<u8>, created_at_ms: Option<u64>) {
        self.backend.insert_raw(key, bytes, created_at_ms);
    }

    fn set_entry_timestamp(&self, key: &str, created_at_ms: Option<u64>) {
        self.backend.set_entry_timestamp(key, created_at_ms);
    }

    fn put_bytes<'a>(
        &'a self,
        content_type: &'a str,
        bytes: &'a [u8],
        attributes: BTreeMap<String, String>,
    ) -> BoxFuture<'a, Result<CasDocumentRef, CasError>> {
        Box::pin(async move { self.engine.put_bytes(content_type, bytes, attributes).await })
    }

    fn put_slices<'a>(
        &'a self,
        content_type: &'a str,
        slices: Vec<Vec<u8>>,
        attributes: BTreeMap<String, String>,
    ) -> BoxFuture<'a, Result<CasDocumentRef, CasError>> {
        Box::pin(async move {
            let stream = stream_from_slices(slices);
            self.engine
                .put_stream(content_type, stream, attributes)
                .await
        })
    }

    fn get_manifest(
        &self,
        manifest_digest: CasDigest,
    ) -> BoxFuture<'_, Result<CasManifest, CasError>> {
        Box::pin(async move { self.engine.get_manifest(manifest_digest).await })
    }

    fn get_stream_bytes(
        &self,
        manifest_digest: CasDigest,
    ) -> BoxFuture<'_, Result<Vec<u8>, CasError>> {
        Box::pin(async move {
            let stream = self.engine.get_stream(manifest_digest).await?;
            collect_stream(stream).await
        })
    }

    fn pin<'a>(
        &'a self,
        pin_id: &'a str,
        manifest_digest: CasDigest,
        created_at_ms: u64,
        metadata: BTreeMap<String, String>,
    ) -> BoxFuture<'a, Result<(), CasError>> {
        Box::pin(async move {
            self.engine
                .pin(pin_id, manifest_digest, created_at_ms, metadata)
                .await
        })
    }

    fn unpin<'a>(&'a self, pin_id: &'a str) -> BoxFuture<'a, Result<(), CasError>> {
        Box::pin(async move { self.engine.unpin(pin_id).await })
    }

    fn get_pin<'a>(&'a self, pin_id: &'a str) -> BoxFuture<'a, Result<Option<CasPin>, CasError>> {
        Box::pin(async move { self.pin_store.get_pin(pin_id).await })
    }

    fn sweep_unpinned(
        &self,
        now_ms: u64,
        grace_period_ms: u64,
    ) -> BoxFuture<'_, Result<GcReport, CasError>> {
        Box::pin(async move { self.engine.sweep_unpinned(now_ms, grace_period_ms).await })
    }
}

/// Domain-Specific Language (DSL) owning scenario state and assertions for CAS.
struct CasDsl<'a, D: CasProtocol> {
    driver: &'a mut D,
    stored_refs: BTreeMap<String, CasDocumentRef>,
    stored_payloads: BTreeMap<String, Vec<u8>>,
    loaded_manifests: BTreeMap<String, CasManifest>,
    last_read_bytes: Option<Vec<u8>>,
    last_error: Option<CasError>,
    last_report: Option<GcReport>,
    last_counters: Option<MemoryCasCounters>,
    last_put_log: Vec<String>,
    config_results: Vec<Result<(), CasError>>,
}

impl<'a, D: CasProtocol> CasDsl<'a, D> {
    fn new(driver: &'a mut D) -> Self {
        Self {
            driver,
            stored_refs: BTreeMap::new(),
            stored_payloads: BTreeMap::new(),
            loaded_manifests: BTreeMap::new(),
            last_read_bytes: None,
            last_error: None,
            last_report: None,
            last_counters: None,
            last_put_log: Vec::new(),
            config_results: Vec::new(),
        }
    }

    fn given_store_with_fixed_chunking(&mut self, chunk_size: usize) {
        let config = CasConfig::default().with_chunking(ChunkingStrategy::Fixed { chunk_size });
        self.driver.configure(config);
    }

    fn given_store_with_fastcdc_chunking(
        &mut self,
        min_size: usize,
        avg_size: usize,
        max_size: usize,
    ) {
        let config = CasConfig::default().with_chunking(ChunkingStrategy::FastCdc {
            min_size,
            avg_size,
            max_size,
        });
        self.driver.configure(config);
    }

    fn given_default_store(&mut self) {
        self.driver.configure(CasConfig::default());
    }

    fn given_store_with_max_object_bytes(&mut self, max_object_bytes: u64) {
        let config = CasConfig::default()
            .with_chunking(ChunkingStrategy::Fixed { chunk_size: 256 })
            .with_max_object_bytes(max_object_bytes);
        self.driver.configure(config);
    }

    fn given_store_with_max_manifest_bytes(&mut self, max_manifest_bytes: usize) {
        let config = CasConfig::default()
            .with_chunking(ChunkingStrategy::Fixed { chunk_size: 256 })
            .with_max_manifest_bytes(max_manifest_bytes);
        self.driver.configure(config);
    }

    async fn given_stored_object(&mut self, alias: &str, seed: u64, len: usize, at_ms: u64) {
        self.driver.set_clock_ms(at_ms);
        let payload = deterministic_bytes(seed, len);
        let doc_ref = self
            .driver
            .put_bytes(DEFAULT_MEDIA_TYPE, &payload, BTreeMap::new())
            .await
            .expect("store fixture object");
        let manifest = self
            .driver
            .get_manifest(doc_ref.manifest_digest)
            .await
            .expect("load fixture manifest");
        self.stored_payloads.insert(alias.to_string(), payload);
        self.stored_refs.insert(alias.to_string(), doc_ref);
        self.loaded_manifests.insert(alias.to_string(), manifest);
    }

    async fn and_pin_object(&mut self, pin_id: &str, alias: &str, created_at_ms: u64) {
        let doc_ref = self.stored_refs.get(alias).expect("stored object alias");
        self.driver
            .pin(
                pin_id,
                doc_ref.manifest_digest,
                created_at_ms,
                BTreeMap::new(),
            )
            .await
            .expect("pin fixture object");
    }

    fn and_clear_object_timestamps(&self, alias: &str) {
        let prefix = self.driver.config().key_prefix;
        let doc_ref = self.stored_refs.get(alias).expect("stored object alias");
        let manifest_key = doc_ref
            .manifest_digest
            .manifest_key(&prefix)
            .expect("manifest key");
        self.driver.set_entry_timestamp(&manifest_key, None);
        if let Some(manifest) = self.loaded_manifests.get(alias) {
            for chunk in &manifest.chunks {
                let blob_key = chunk.digest.blob_key(&prefix).expect("blob key");
                self.driver.set_entry_timestamp(&blob_key, None);
            }
        }
    }

    async fn when_streaming_payload(&mut self, alias: &str, slices: Vec<Vec<u8>>) {
        let full: Vec<u8> = slices.iter().flat_map(|s| s.iter().copied()).collect();
        self.driver.reset_counters();
        match self
            .driver
            .put_slices(DEFAULT_MEDIA_TYPE, slices, BTreeMap::new())
            .await
        {
            Ok(doc_ref) => {
                self.last_counters = Some(self.driver.counters());
                self.last_put_log = self.driver.put_log();
                self.stored_payloads.insert(alias.to_string(), full);
                self.stored_refs.insert(alias.to_string(), doc_ref);
                self.last_error = None;
            }
            Err(err) => {
                self.last_error = Some(err);
            }
        }
    }

    async fn when_prepending_prefix_and_storing(
        &mut self,
        source_alias: &str,
        target_alias: &str,
        prefix_bytes: &[u8],
    ) {
        let original = self
            .stored_payloads
            .get(source_alias)
            .expect("source payload")
            .clone();
        let mut edited = Vec::with_capacity(prefix_bytes.len() + original.len());
        edited.extend_from_slice(prefix_bytes);
        edited.extend_from_slice(&original);
        self.when_streaming_payload(target_alias, vec![edited])
            .await;
    }

    async fn and_read_object_stream(&mut self, alias: &str) {
        let doc_ref = self.stored_refs.get(alias).expect("stored object alias");
        match self.driver.get_stream_bytes(doc_ref.manifest_digest).await {
            Ok(bytes) => {
                self.last_read_bytes = Some(bytes);
                self.last_error = None;
            }
            Err(err) => {
                self.last_read_bytes = None;
                self.last_error = Some(err);
            }
        }
    }

    async fn and_load_manifest(&mut self, alias: &str) {
        let doc_ref = self.stored_refs.get(alias).expect("stored object alias");
        match self.driver.get_manifest(doc_ref.manifest_digest).await {
            Ok(manifest) => {
                self.loaded_manifests.insert(alias.to_string(), manifest);
                self.last_error = None;
            }
            Err(err) => {
                self.last_error = Some(err);
            }
        }
    }

    fn when_corrupting_first_chunk(&self, alias: &str) {
        let prefix = self.driver.config().key_prefix;
        let manifest = self.loaded_manifests.get(alias).expect("loaded manifest");
        let first_chunk = manifest.chunks.first().expect("at least one chunk");
        let blob_key = first_chunk.digest.blob_key(&prefix).expect("blob key");
        let corrupted = vec![0xff; usize::try_from(first_chunk.byte_length).unwrap_or(1)];
        self.driver.corrupt_key(&blob_key, corrupted);
    }

    fn when_corrupting_manifest(&self, alias: &str) {
        let prefix = self.driver.config().key_prefix;
        let doc_ref = self.stored_refs.get(alias).expect("stored object alias");
        let manifest_key = doc_ref
            .manifest_digest
            .manifest_key(&prefix)
            .expect("manifest key");
        self.driver.corrupt_key(
            &manifest_key,
            b"{\"version\":1,\"corrupted\":true}".to_vec(),
        );
    }

    async fn when_loading_oversized_manifest(&mut self, size_bytes: usize) {
        let digest = CasDigest::from_bytes(Blake3Hasher::hash_bytes(b"oversized-manifest"));
        let prefix = self.driver.config().key_prefix;
        let manifest_key = digest.manifest_key(&prefix).expect("manifest key");
        self.driver
            .insert_raw(&manifest_key, vec![b'x'; size_bytes], Some(1_000));
        match self.driver.get_manifest(digest).await {
            Ok(_) => self.last_error = None,
            Err(err) => self.last_error = Some(err),
        }
    }

    async fn when_validating_invalid_configs(&mut self) {
        let invalid_configs = vec![
            CasConfig::default().with_chunking(ChunkingStrategy::Fixed { chunk_size: 0 }),
            CasConfig::default().with_chunking(ChunkingStrategy::FastCdc {
                min_size: 32,
                avg_size: 64,
                max_size: 128,
            }),
            CasConfig::default().with_key_prefix("../escape"),
        ];
        self.config_results.clear();
        for cfg in invalid_configs {
            self.config_results.push(cfg.validate());
            self.driver.configure(cfg);
            let write_res = self
                .driver
                .put_bytes(DEFAULT_MEDIA_TYPE, b"probe", BTreeMap::new())
                .await
                .map(|_| ());
            self.config_results.push(write_res);
        }
    }

    async fn when_pinning(&mut self, pin_id: &str, alias: &str, created_at_ms: u64) {
        let doc_ref = self.stored_refs.get(alias).expect("stored object alias");
        match self
            .driver
            .pin(
                pin_id,
                doc_ref.manifest_digest,
                created_at_ms,
                BTreeMap::new(),
            )
            .await
        {
            Ok(()) => self.last_error = None,
            Err(err) => self.last_error = Some(err),
        }
    }

    async fn when_unpinning(&mut self, pin_id: &str) {
        match self.driver.unpin(pin_id).await {
            Ok(()) => self.last_error = None,
            Err(err) => self.last_error = Some(err),
        }
    }

    async fn when_running_gc(&mut self, now_ms: u64, grace_period_ms: u64) {
        match self.driver.sweep_unpinned(now_ms, grace_period_ms).await {
            Ok(report) => {
                self.last_report = Some(report);
                self.last_error = None;
            }
            Err(err) => {
                self.last_report = None;
                self.last_error = Some(err);
            }
        }
    }

    fn then_read_bytes_match_payload(&self, alias: &str) {
        assert_eq!(self.last_error, None);
        let expected = self.stored_payloads.get(alias).expect("stored payload");
        let actual = self.last_read_bytes.as_ref().expect("read bytes");
        assert_eq!(actual, expected);
    }

    fn and_manifest_chunks_are_contiguous(&self, alias: &str) {
        let manifest = self.loaded_manifests.get(alias).expect("loaded manifest");
        let mut expected_offset = 0_u64;
        for chunk in &manifest.chunks {
            assert_eq!(chunk.offset, expected_offset);
            assert!(chunk.byte_length > 0);
            expected_offset += chunk.byte_length;
        }
        assert_eq!(expected_offset, manifest.total_bytes);
    }

    fn then_manifests_and_boundaries_match(&self, first_alias: &str, second_alias: &str) {
        let first_ref = self.stored_refs.get(first_alias).expect("first ref");
        let second_ref = self.stored_refs.get(second_alias).expect("second ref");
        assert_eq!(first_ref.manifest_digest, second_ref.manifest_digest);
        assert_eq!(first_ref.content_digest, second_ref.content_digest);
        let first_manifest = self
            .loaded_manifests
            .get(first_alias)
            .expect("first manifest");
        let second_manifest = self
            .loaded_manifests
            .get(second_alias)
            .expect("second manifest");
        assert_eq!(first_manifest.chunks, second_manifest.chunks);
    }

    fn then_empty_object_skipped_head_many(&self, alias: &str) {
        let counters = self.last_counters.expect("counters");
        assert_eq!(counters.heads, 0, "0-byte payload must skip head_many");
        let doc_ref = self.stored_refs.get(alias).expect("empty ref");
        assert_eq!(doc_ref.total_bytes, 0);
        assert_eq!(doc_ref.chunk_count, 0);
        assert_eq!(
            doc_ref.content_digest,
            CasDigest::from_bytes(Blake3Hasher::hash_bytes(b""))
        );
    }

    fn then_deduplication_skipped_unchanged_tail_chunks(&self, edited_alias: &str) {
        let counters = self.last_counters.expect("counters");
        assert!(
            counters.heads >= 1,
            "expected head_many deduplication check"
        );
        let edited_manifest = self
            .loaded_manifests
            .get(edited_alias)
            .expect("edited manifest");
        let full_puts = u64::try_from(edited_manifest.chunks.len() + 1).unwrap_or(u64::MAX);
        assert!(
            counters.puts < full_puts,
            "expected fewer puts ({}) than full upload ({full_puts})",
            counters.puts
        );
    }

    fn then_all_chunks_were_written_before_manifest(&self, alias: &str) {
        let prefix = self.driver.config().key_prefix;
        let doc_ref = self.stored_refs.get(alias).expect("stored ref");
        let manifest_key = doc_ref
            .manifest_digest
            .manifest_key(&prefix)
            .expect("manifest key");
        assert!(
            self.last_put_log.len() >= 2,
            "expected at least one chunk put plus manifest put"
        );
        assert_eq!(
            self.last_put_log.last().map(String::as_str),
            Some(manifest_key.as_str()),
            "manifest must be written last after all chunks"
        );
        for key in &self.last_put_log[..self.last_put_log.len() - 1] {
            assert!(
                key.contains("/blobs/") || key.starts_with("cas/v1/blobs/"),
                "expected blob key before manifest, got {key}"
            );
        }
    }

    fn then_failed_with_digest_mismatch(&self) {
        assert!(
            matches!(self.last_error, Some(CasError::DigestMismatch { .. })),
            "expected DigestMismatch, got {:?}",
            self.last_error
        );
    }

    fn then_failed_with_limit_exceeded(&self) {
        assert!(
            matches!(self.last_error, Some(CasError::LimitExceeded { .. })),
            "expected LimitExceeded, got {:?}",
            self.last_error
        );
    }

    fn then_all_invalid_configs_were_rejected(&self) {
        assert_eq!(self.config_results.len(), 6);
        for result in &self.config_results {
            assert!(
                matches!(result, Err(CasError::InvalidConfig { .. })),
                "expected InvalidConfig, got {result:?}"
            );
        }
    }

    async fn then_pin_succeeded_and_points_to(&self, pin_id: &str, alias: &str) {
        assert_eq!(self.last_error, None);
        let expected = self
            .stored_refs
            .get(alias)
            .expect("stored ref")
            .manifest_digest;
        let pin = self
            .driver
            .get_pin(pin_id)
            .await
            .expect("get_pin")
            .expect("pin exists");
        assert_eq!(pin.manifest_digest, expected);
    }

    async fn then_failed_with_pin_conflict_preserving(&self, pin_id: &str, original_alias: &str) {
        assert_eq!(
            self.last_error,
            Some(CasError::PinConflict {
                pin_id: pin_id.to_string()
            })
        );
        let expected = self
            .stored_refs
            .get(original_alias)
            .expect("original ref")
            .manifest_digest;
        let pin = self
            .driver
            .get_pin(pin_id)
            .await
            .expect("get_pin")
            .expect("pin preserved");
        assert_eq!(pin.manifest_digest, expected);
    }

    fn then_operation_succeeded(&self) {
        assert_eq!(self.last_error, None);
    }

    async fn then_object_is_readable(&self, alias: &str) {
        let doc_ref = self.stored_refs.get(alias).expect("stored ref");
        let expected = self.stored_payloads.get(alias).expect("stored payload");
        let bytes = self
            .driver
            .get_stream_bytes(doc_ref.manifest_digest)
            .await
            .expect("object must remain readable");
        assert_eq!(&bytes, expected);
    }

    async fn then_object_is_deleted(&self, alias: &str) {
        let doc_ref = self.stored_refs.get(alias).expect("stored ref");
        let err = self
            .driver
            .get_manifest(doc_ref.manifest_digest)
            .await
            .expect_err("object must be deleted");
        assert!(
            matches!(err, CasError::NotFound { .. }),
            "expected NotFound after sweep, got {err:?}"
        );
    }

    fn and_gc_report_records_reclaimed_and_grace_skips(&self, min_grace_skips: u64) {
        let report = self.last_report.expect("gc report");
        assert!(report.deleted_manifests >= 1);
        assert!(report.deleted_blobs >= 1);
        assert!(report.reclaimed_bytes > 0);
        assert!(
            report.skipped_grace_period >= min_grace_skips,
            "expected at least {min_grace_skips} grace skips, got {}",
            report.skipped_grace_period
        );
    }
}

struct CasFixture<D: CasProtocol> {
    driver: D,
}

impl<D: Default + CasProtocol> AsyncFixture for CasFixture<D> {
    type ProtocolDriver = D;

    fn setup() -> impl Future<Output = Self> {
        core::future::ready(Self {
            driver: D::default(),
        })
    }

    fn protocol_driver(&mut self) -> &mut D {
        &mut self.driver
    }

    fn shutdown(self) -> impl Future<Output = ()> {
        core::future::ready(())
    }
}

struct CasSpec<'a, D: CasProtocol> {
    dsl: CasDsl<'a, D>,
}

impl<'a, D: CasProtocol> Deref for CasSpec<'a, D> {
    type Target = CasDsl<'a, D>;

    fn deref(&self) -> &Self::Target {
        &self.dsl
    }
}

impl<D: CasProtocol> DerefMut for CasSpec<'_, D> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.dsl
    }
}

#[specification(tests = cas_cases, async_fixture)]
impl<'a, D> CasSpec<'a, D>
where
    D: CasProtocol,
{
    pub(crate) fn new(fixture: &'a mut CasFixture<D>) -> Self {
        Self {
            dsl: CasDsl::new(&mut fixture.driver),
        }
    }

    #[scenario]
    #[valtron::test]
    pub async fn fixed_size_streaming_write_and_verified_read_round_trip(&mut self) {
        self.given_store_with_fixed_chunking(512);
        let payload = deterministic_bytes(11, 1_900);
        self.when_streaming_payload("fixed_obj", irregular_slices(&payload))
            .await;
        self.and_load_manifest("fixed_obj").await;
        self.and_read_object_stream("fixed_obj").await;
        self.then_read_bytes_match_payload("fixed_obj");
        self.and_manifest_chunks_are_contiguous("fixed_obj");
    }

    #[scenario]
    #[valtron::test]
    pub async fn content_defined_chunking_is_invariant_to_input_stream_framing(&mut self) {
        self.given_store_with_fastcdc_chunking(256, 1_024, 4_096);
        let payload = deterministic_bytes(22, 12_000);
        self.when_streaming_payload("single_slice", vec![payload.clone()])
            .await;
        self.and_load_manifest("single_slice").await;
        self.when_streaming_payload("irregular_slices", irregular_slices(&payload))
            .await;
        self.and_load_manifest("irregular_slices").await;
        self.then_manifests_and_boundaries_match("single_slice", "irregular_slices");
    }

    #[scenario]
    #[valtron::test]
    pub async fn storing_an_empty_zero_byte_stream_succeeds_without_chunk_lookups(&mut self) {
        self.given_default_store();
        self.when_streaming_payload("empty_obj", vec![]).await;
        self.then_empty_object_skipped_head_many("empty_obj");
        self.and_read_object_stream("empty_obj").await;
        self.then_read_bytes_match_payload("empty_obj");
    }

    #[scenario]
    #[valtron::test]
    pub async fn prepending_bytes_to_an_existing_payload_uploads_only_the_changed_leading_chunk(
        &mut self,
    ) {
        self.given_store_with_fastcdc_chunking(256, 1_024, 4_096);
        self.given_stored_object("base_obj", 33, 16_384, 1_000)
            .await;
        self.when_prepending_prefix_and_storing("base_obj", "edited_obj", b"header-prefix-v2:")
            .await;
        self.and_load_manifest("edited_obj").await;
        self.then_deduplication_skipped_unchanged_tail_chunks("edited_obj");
        self.and_read_object_stream("edited_obj").await;
        self.then_read_bytes_match_payload("edited_obj");
    }

    #[scenario]
    #[valtron::test]
    pub async fn bottom_up_write_persists_all_chunks_before_manifest(&mut self) {
        self.given_store_with_fixed_chunking(256);
        let payload = deterministic_bytes(44, 1_000);
        self.when_streaming_payload("ordered_obj", vec![payload])
            .await;
        self.then_all_chunks_were_written_before_manifest("ordered_obj");
    }

    #[scenario]
    #[valtron::test]
    pub async fn reading_an_object_with_a_corrupted_chunk_fails_with_a_digest_mismatch(&mut self) {
        self.given_store_with_fixed_chunking(256);
        self.given_stored_object("chunk_corrupt", 55, 800, 1_000)
            .await;
        self.when_corrupting_first_chunk("chunk_corrupt");
        self.and_read_object_stream("chunk_corrupt").await;
        self.then_failed_with_digest_mismatch();
    }

    #[scenario]
    #[valtron::test]
    pub async fn loading_a_corrupted_manifest_fails_with_a_digest_mismatch(&mut self) {
        self.given_store_with_fixed_chunking(256);
        self.given_stored_object("manifest_corrupt", 66, 500, 1_000)
            .await;
        self.when_corrupting_manifest("manifest_corrupt");
        self.and_load_manifest("manifest_corrupt").await;
        self.then_failed_with_digest_mismatch();
    }

    #[scenario]
    #[valtron::test]
    pub async fn streaming_a_payload_larger_than_the_configured_object_size_limit_fails(&mut self) {
        self.given_store_with_max_object_bytes(512);
        let oversized = deterministic_bytes(77, 1_024);
        self.when_streaming_payload("too_large", vec![oversized])
            .await;
        self.then_failed_with_limit_exceeded();
    }

    #[scenario]
    #[valtron::test]
    pub async fn loading_an_oversized_manifest_fails_before_parsing(&mut self) {
        self.given_store_with_max_manifest_bytes(512);
        self.when_loading_oversized_manifest(1_024).await;
        self.then_failed_with_limit_exceeded();
    }

    #[scenario]
    #[valtron::test]
    pub async fn invalid_chunking_bounds_or_unsafe_key_prefixes_are_rejected(&mut self) {
        self.given_default_store();
        self.when_validating_invalid_configs().await;
        self.then_all_invalid_configs_were_rejected();
    }

    #[scenario]
    #[valtron::test]
    pub async fn re_pinning_the_same_pin_identifier_to_the_same_manifest_succeeds_unchanged(
        &mut self,
    ) {
        self.given_store_with_fixed_chunking(256);
        self.given_stored_object("obj_a", 81, 400, 1_000).await;
        self.and_pin_object("pin-alpha", "obj_a", 1_000).await;
        self.when_pinning("pin-alpha", "obj_a", 2_000).await;
        self.then_pin_succeeded_and_points_to("pin-alpha", "obj_a")
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn re_pinning_an_existing_pin_identifier_to_a_different_manifest_fails_as_a_conflict(
        &mut self,
    ) {
        self.given_store_with_fixed_chunking(256);
        self.given_stored_object("obj_a", 82, 400, 1_000).await;
        self.given_stored_object("obj_b", 83, 400, 1_000).await;
        self.and_pin_object("pin-conflict", "obj_a", 1_000).await;
        self.when_pinning("pin-conflict", "obj_b", 2_000).await;
        self.then_failed_with_pin_conflict_preserving("pin-conflict", "obj_a")
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn unpinning_an_absent_pin_identifier_succeeds_without_error(&mut self) {
        self.given_default_store();
        self.when_unpinning("pin-does-not-exist").await;
        self.then_operation_succeeded();
    }

    #[scenario]
    #[valtron::test]
    pub async fn sweep_preserves_pinned_objects_recent_objects_and_unknown_age_objects_under_a_positive_grace_period(
        &mut self,
    ) {
        self.given_store_with_fixed_chunking(256);
        self.given_stored_object("obj_a_pinned", 91, 400, 1_000)
            .await;
        self.and_pin_object("pin-keep", "obj_a_pinned", 1_000).await;
        self.given_stored_object("obj_b_expired", 92, 400, 1_000)
            .await;
        self.given_stored_object("obj_c_recent", 93, 400, 9_500)
            .await;
        self.given_stored_object("obj_d_unknown_age", 94, 400, 1_000)
            .await;
        self.and_clear_object_timestamps("obj_d_unknown_age");

        self.when_running_gc(10_000, 2_000).await;

        self.then_object_is_readable("obj_a_pinned").await;
        self.then_object_is_readable("obj_c_recent").await;
        self.then_object_is_readable("obj_d_unknown_age").await;
        self.then_object_is_deleted("obj_b_expired").await;
        self.and_gc_report_records_reclaimed_and_grace_skips(2);
    }

    #[scenario]
    #[valtron::test]
    pub async fn sweep_with_a_zero_grace_period_deletes_unpinned_objects_without_creation_timestamps(
        &mut self,
    ) {
        self.given_store_with_fixed_chunking(256);
        self.given_stored_object("obj_a_pinned", 95, 400, 1_000)
            .await;
        self.and_pin_object("pin-keep-zero", "obj_a_pinned", 1_000)
            .await;
        self.given_stored_object("obj_d_unknown_age", 96, 400, 1_000)
            .await;
        self.and_clear_object_timestamps("obj_d_unknown_age");

        self.when_running_gc(10_000, 0).await;

        self.then_object_is_readable("obj_a_pinned").await;
        self.then_object_is_deleted("obj_d_unknown_age").await;
    }
}

type MemoryCasFixture = CasFixture<MemoryCasDriver>;
cas_cases!(memory, MemoryCasFixture);
