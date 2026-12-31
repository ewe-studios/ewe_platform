//! Executable specification for Story 15 opt-in `PromiseDocument::Cas` attachments.
//!
//! Structure:
//! - [`CasDocumentsProtocol`] defines the typed domain boundary with no business assertions.
//! - [`MemoryCasDocumentsDriver`] adapts [`MemoryPromiseStore`] via [`PromiseFixture`].
//! - [`CasDocumentsDsl`] owns aliases, role defaults, step ordering, and all assertions.
//! - [`CasDocumentsSpec`] runs the Story 15 Step 3 scenarios.

use super::valtron;
use crate::infra::fixtures::promise_fixture::PromiseFixture;
use crate::infra::helpers::promise_signer::TestActorSigner;
use core::future::Future;
use core::ops::{Deref, DerefMut};
use core::pin::Pin;
use ewe_specs::{scenario, specification, AliasGenerator, AsyncFixture, CachedAlias};
use foundation_compact::crypto::{ActorPublicKey, ActorSigner, Blake3Hasher};
use foundation_compact::rng::SysRng;
use foundation_core::durable::promises::shared::{
    decode_stored_document, validate_and_normalize_document, AuditEventPage, AuditEventQuery,
    AuditEventType, CanonicalSigningPayload, CasDigest, CasDocumentRef, CreateOutcome,
    CreatePromiseRequest, DocumentMetadata, MemoryPromiseStore, Promise, PromiseConfig,
    PromiseDocument, PromiseId, PromisePayload, PromiseStore, PromiseStoreError, SignedRequest,
    UpdateDocumentRequest,
};
use std::collections::BTreeMap;
use std::sync::Arc;

static ALIAS_GENERATOR: AliasGenerator<SysRng> = AliasGenerator::with_rng(SysRng);

const DEFAULT_DEADLINE_OFFSET_MS: u64 = 60_000;
const DEFAULT_ACTION: &str = "process_cas_document";
const DEFAULT_VERSION: &str = "1.0.0";

type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ActorRole {
    Requester,
}

trait CasDocumentsProtocol: Send + Sync {
    fn now_ms(&self) -> u64;
    fn configure(&mut self, config: PromiseConfig);
    fn actor_public_key(&self, role: ActorRole) -> ActorPublicKey;

    fn create_promise(
        &self,
        actor: ActorRole,
        req: CreatePromiseRequest,
    ) -> BoxFuture<'_, Result<CreateOutcome, PromiseStoreError>>;

    fn get_by_id(&self, id: PromiseId)
        -> BoxFuture<'_, Result<Option<Promise>, PromiseStoreError>>;

    fn update_document(
        &self,
        actor: ActorRole,
        req: UpdateDocumentRequest,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>>;

    fn list_audit_events(
        &self,
        query: AuditEventQuery,
    ) -> BoxFuture<'_, Result<AuditEventPage, PromiseStoreError>>;
}

struct MemoryCasDocumentsDriver {
    fixture: PromiseFixture,
    store: Arc<MemoryPromiseStore>,
}

impl Default for MemoryCasDocumentsDriver {
    fn default() -> Self {
        Self::with_config(PromiseConfig::default())
    }
}

impl MemoryCasDocumentsDriver {
    fn with_config(config: PromiseConfig) -> Self {
        let fixture = PromiseFixture::with_config(config.clone());
        let store = Arc::new(MemoryPromiseStore::new(
            &fixture.ctx,
            fixture.verifier.clone(),
            config,
        ));
        Self { fixture, store }
    }

    fn signer(&self, role: ActorRole) -> &TestActorSigner {
        match role {
            ActorRole::Requester => &self.fixture.requester,
        }
    }

    fn sign<T: CanonicalSigningPayload>(&self, role: ActorRole, payload: T) -> SignedRequest<T> {
        SignedRequest::sign(self.signer(role), payload).expect("test signer must sign request")
    }
}

impl CasDocumentsProtocol for MemoryCasDocumentsDriver {
    fn now_ms(&self) -> u64 {
        self.fixture.now_ms()
    }

    fn configure(&mut self, config: PromiseConfig) {
        self.fixture = PromiseFixture::with_config(config.clone());
        self.store = Arc::new(MemoryPromiseStore::new(
            &self.fixture.ctx,
            self.fixture.verifier.clone(),
            config,
        ));
    }

    fn actor_public_key(&self, role: ActorRole) -> ActorPublicKey {
        self.signer(role).public_key().clone()
    }

    fn create_promise(
        &self,
        actor: ActorRole,
        req: CreatePromiseRequest,
    ) -> BoxFuture<'_, Result<CreateOutcome, PromiseStoreError>> {
        let signed = self.sign(actor, req);
        Box::pin(async move { self.store.create_promise(signed).await })
    }

    fn get_by_id(
        &self,
        id: PromiseId,
    ) -> BoxFuture<'_, Result<Option<Promise>, PromiseStoreError>> {
        Box::pin(async move { self.store.get_by_id(id).await })
    }

    fn update_document(
        &self,
        actor: ActorRole,
        req: UpdateDocumentRequest,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>> {
        let signed = self.sign(actor, req);
        Box::pin(async move { self.store.update_document(signed).await })
    }

    fn list_audit_events(
        &self,
        query: AuditEventQuery,
    ) -> BoxFuture<'_, Result<AuditEventPage, PromiseStoreError>> {
        Box::pin(async move { self.store.list_audit_events(query).await })
    }
}

struct CasDocumentsDsl<D: CasDocumentsProtocol> {
    driver: D,
    names: CachedAlias<SysRng>,
    created_promise: Option<Promise>,
    reloaded_promise: Option<Promise>,
    updated_promise: Option<Promise>,
    last_error: Option<PromiseStoreError>,
    audit_page: Option<AuditEventPage>,
    expected_cas_ref: Option<CasDocumentRef>,
    updated_cas_ref: Option<CasDocumentRef>,
}

impl<D: CasDocumentsProtocol + Default> Default for CasDocumentsDsl<D> {
    fn default() -> Self {
        Self {
            driver: D::default(),
            names: CachedAlias::with_generator(ALIAS_GENERATOR.clone()),
            created_promise: None,
            reloaded_promise: None,
            updated_promise: None,
            last_error: None,
            audit_page: None,
            expected_cas_ref: None,
            updated_cas_ref: None,
        }
    }
}

impl<D: CasDocumentsProtocol> CasDocumentsDsl<D> {
    fn resolve_name(&self, alias: &str) -> String {
        let identity = self.names.identity(alias);
        let raw = identity.name();
        let mut sanitized = String::with_capacity(raw.len());
        for ch in raw.chars() {
            if ch.is_ascii_alphanumeric() {
                sanitized.push(ch.to_ascii_lowercase());
            } else {
                sanitized.push('-');
            }
        }
        if sanitized.is_empty() {
            String::from("casdoc")
        } else {
            sanitized
        }
    }

    fn sample_cas_ref(
        manifest_seed: &[u8],
        content_seed: &[u8],
        total_bytes: u64,
        chunk_count: u32,
        namespace: Option<&str>,
    ) -> CasDocumentRef {
        let mut attributes = BTreeMap::new();
        attributes.insert(String::from("codec"), String::from("fastcdc"));
        CasDocumentRef {
            manifest_digest: CasDigest::from_bytes(Blake3Hasher::hash_bytes(manifest_seed)),
            content_digest: CasDigest::from_bytes(Blake3Hasher::hash_bytes(content_seed)),
            total_bytes,
            chunk_count,
            content_type: String::from("application/octet-stream"),
            namespace: namespace.map(str::to_owned),
            attributes,
        }
    }

    fn create_request(&self, name: String, document: PromiseDocument) -> CreatePromiseRequest {
        CreatePromiseRequest {
            unique_name: name.clone(),
            root_scope: name,
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: String::from(DEFAULT_ACTION),
            version: Some(String::from(DEFAULT_VERSION)),
            data: PromisePayload::text("cas-input"),
            metadata: BTreeMap::new(),
            start_at: None,
            deadline: Some(self.driver.now_ms() + DEFAULT_DEADLINE_OFFSET_MS),
            document,
            quarantine_policy: None,
            ancestry_group_id: None,
            awaiting_trigger: false,
            scope: None,
        }
    }

    fn given_default_store(&mut self) {
        self.driver.configure(PromiseConfig::default());
    }

    fn given_store_with_small_metadata_limit(&mut self, limit: usize) {
        self.driver
            .configure(PromiseConfig::default().with_max_document_metadata_bytes(limit));
    }

    async fn when_requester_attaches_valid_cas_document_and_reloads(&mut self) {
        let name = self.resolve_name("cas-valid");
        let cas_ref =
            Self::sample_cas_ref(b"manifest-v1", b"payload-v1", 524_288, 8, Some("uploads"));
        self.expected_cas_ref = Some(cas_ref.clone());
        let req = self.create_request(name, PromiseDocument::Cas(cas_ref));
        let outcome = self
            .driver
            .create_promise(ActorRole::Requester, req)
            .await
            .expect("valid CAS attachment must succeed");
        assert!(outcome.is_created());
        let promise = outcome.into_promise();
        let reloaded = self
            .driver
            .get_by_id(promise.id)
            .await
            .expect("get_by_id must succeed")
            .expect("promise must exist");
        self.created_promise = Some(promise);
        self.reloaded_promise = Some(reloaded);
    }

    fn then_reloaded_promise_preserves_cas_reference(&self) {
        let expected = self.expected_cas_ref.as_ref().expect("expected cas ref");
        let created = self.created_promise.as_ref().expect("created promise");
        let reloaded = self.reloaded_promise.as_ref().expect("reloaded promise");
        assert_eq!(created.document_version, 0);
        assert_eq!(created.document, PromiseDocument::Cas(expected.clone()));
        assert_eq!(reloaded.document, PromiseDocument::Cas(expected.clone()));
    }

    async fn when_requester_updates_document_to_cas_and_reads_audit(&mut self) {
        let name = self.resolve_name("cas-update");
        let initial_req = self.create_request(name, PromiseDocument::None);
        let created = self
            .driver
            .create_promise(ActorRole::Requester, initial_req)
            .await
            .expect("initial create must succeed")
            .into_promise();

        let cas_ref = Self::sample_cas_ref(b"manifest-v2", b"payload-v2", 0, 0, None);
        self.updated_cas_ref = Some(cas_ref.clone());
        let updated = self
            .driver
            .update_document(
                ActorRole::Requester,
                UpdateDocumentRequest {
                    promise_id: created.id,
                    expected_fence: None,
                    expected_document_version: 0,
                    document: PromiseDocument::Cas(cas_ref),
                },
            )
            .await
            .expect("updating document to CAS must succeed");

        let audit = self
            .driver
            .list_audit_events(AuditEventQuery {
                promise_id: Some(created.id),
                root_scope: None,
                after_seq: None,
                limit: Some(20),
            })
            .await
            .expect("list_audit_events must succeed");

        self.updated_promise = Some(updated);
        self.audit_page = Some(audit);
    }

    fn then_document_updated_audit_records_cas_content_digest_hex(&self) {
        let expected = self.updated_cas_ref.as_ref().expect("updated cas ref");
        let updated = self.updated_promise.as_ref().expect("updated promise");
        assert_eq!(updated.document_version, 1);
        assert_eq!(updated.document, PromiseDocument::Cas(expected.clone()));

        let audit = self.audit_page.as_ref().expect("audit page");
        let doc_event = audit
            .events
            .iter()
            .find(|event| event.event_type == AuditEventType::DocumentUpdated)
            .expect("DocumentUpdated audit event must exist");
        assert_eq!(
            doc_event.details["content_hash"].as_str(),
            Some(expected.content_digest.to_hex().as_str())
        );
    }

    async fn when_requester_attaches_inconsistent_cas_document(&mut self, cas_ref: CasDocumentRef) {
        let name = self.resolve_name("cas-invalid");
        let req = self.create_request(name, PromiseDocument::Cas(cas_ref));
        self.last_error = self
            .driver
            .create_promise(ActorRole::Requester, req)
            .await
            .err();
    }

    fn then_store_rejects_with_invalid_document(&self) {
        assert!(
            matches!(
                self.last_error,
                Some(PromiseStoreError::InvalidDocument { .. })
            ),
            "expected InvalidDocument, got {:?}",
            self.last_error
        );
    }

    async fn then_stored_metadata_codec_enforces_kind_and_blob_rules(&self) {
        let _ = self
            .driver
            .get_by_id(PromiseId::from_unique_name("cas-codec-absent"))
            .await;
        let cas_ref =
            Self::sample_cas_ref(b"manifest-codec", b"payload-codec", 1024, 2, Some("ns"));
        let config = PromiseConfig::default();
        let (doc, blob, json) =
            validate_and_normalize_document(PromiseDocument::Cas(cas_ref.clone()), &config)
                .expect("valid CAS document must normalize");
        assert_eq!(doc, PromiseDocument::Cas(cas_ref.clone()));
        assert!(blob.is_none());
        let json_str = json.expect("CAS document must emit metadata JSON");

        let decoded = decode_stored_document(None, Some(json_str.clone()))
            .expect("CAS document metadata must decode");
        assert_eq!(decoded, PromiseDocument::Cas(cas_ref));

        let with_blob_err = decode_stored_document(Some(vec![1, 2, 3]), Some(json_str))
            .expect_err("CAS document with inline blob must fail");
        assert!(matches!(with_blob_err, PromiseStoreError::Storage(_)));

        let unknown_kind_err =
            decode_stored_document(None, Some(String::from(r#"{"kind":"future"}"#)))
                .expect_err("unknown document kind must fail");
        assert!(matches!(unknown_kind_err, PromiseStoreError::Storage(_)));

        let legacy_json = serde_json::json!({
            "content_type": "text/plain",
            "byte_length": 4,
            "content_hash": null,
            "storage_uri": "https://example.invalid/doc",
            "attributes": {}
        })
        .to_string();
        let legacy_decoded = decode_stored_document(None, Some(legacy_json))
            .expect("legacy metadata without kind must decode");
        assert_eq!(
            legacy_decoded,
            PromiseDocument::External(DocumentMetadata {
                content_type: String::from("text/plain"),
                byte_length: 4,
                content_hash: None,
                storage_uri: Some(String::from("https://example.invalid/doc")),
                attributes: BTreeMap::new(),
            })
        );
    }

    fn then_canonical_signing_payload_binds_all_cas_fields(&self) {
        let base_ref = Self::sample_cas_ref(b"m1", b"c1", 2048, 4, Some("ns-a"));
        let req_none = self.create_request(String::from("sign-test"), PromiseDocument::None);
        let req_cas = self.create_request(
            String::from("sign-test"),
            PromiseDocument::Cas(base_ref.clone()),
        );
        assert_ne!(req_none.signing_bytes(), req_cas.signing_bytes());

        let mut diff_manifest = base_ref.clone();
        diff_manifest.manifest_digest = CasDigest::from_bytes(Blake3Hasher::hash_bytes(b"m2"));
        assert_ne!(
            req_cas.signing_bytes(),
            self.create_request(
                String::from("sign-test"),
                PromiseDocument::Cas(diff_manifest)
            )
            .signing_bytes()
        );

        let mut diff_content = base_ref.clone();
        diff_content.content_digest = CasDigest::from_bytes(Blake3Hasher::hash_bytes(b"c2"));
        assert_ne!(
            req_cas.signing_bytes(),
            self.create_request(
                String::from("sign-test"),
                PromiseDocument::Cas(diff_content)
            )
            .signing_bytes()
        );

        let mut diff_chunks = base_ref.clone();
        diff_chunks.chunk_count = 5;
        assert_ne!(
            req_cas.signing_bytes(),
            self.create_request(String::from("sign-test"), PromiseDocument::Cas(diff_chunks))
                .signing_bytes()
        );

        let mut diff_ns = base_ref;
        diff_ns.namespace = Some(String::from("ns-b"));
        assert_ne!(
            req_cas.signing_bytes(),
            self.create_request(String::from("sign-test"), PromiseDocument::Cas(diff_ns))
                .signing_bytes()
        );

        let _ = self.driver.actor_public_key(ActorRole::Requester);
    }
}

struct MemoryCasDocumentsFixture {
    dsl: CasDocumentsDsl<MemoryCasDocumentsDriver>,
}

impl AsyncFixture for MemoryCasDocumentsFixture {
    type ProtocolDriver = CasDocumentsDsl<MemoryCasDocumentsDriver>;

    fn setup() -> impl Future<Output = Self> {
        core::future::ready(Self {
            dsl: CasDocumentsDsl::default(),
        })
    }

    fn protocol_driver(&mut self) -> &mut Self::ProtocolDriver {
        &mut self.dsl
    }

    fn shutdown(self) -> impl Future<Output = ()> {
        core::future::ready(())
    }
}

struct CasDocumentsSpec<'a, D: CasDocumentsProtocol> {
    dsl: &'a mut CasDocumentsDsl<D>,
}

impl<D: CasDocumentsProtocol> Deref for CasDocumentsSpec<'_, D> {
    type Target = CasDocumentsDsl<D>;

    fn deref(&self) -> &Self::Target {
        self.dsl
    }
}

impl<D: CasDocumentsProtocol> DerefMut for CasDocumentsSpec<'_, D> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.dsl
    }
}

#[specification(tests = cas_documents_cases, async_fixture)]
impl<'a, D: CasDocumentsProtocol> CasDocumentsSpec<'a, D> {
    fn new(fixture: &'a mut impl AsyncFixture<ProtocolDriver = CasDocumentsDsl<D>>) -> Self {
        Self {
            dsl: fixture.protocol_driver(),
        }
    }

    #[scenario]
    #[valtron::test]
    pub async fn attaching_a_valid_cas_document_persists_and_reloads_unchanged(&mut self) {
        self.given_default_store();
        self.when_requester_attaches_valid_cas_document_and_reloads()
            .await;
        self.then_reloaded_promise_preserves_cas_reference();
    }

    #[scenario]
    #[valtron::test]
    pub async fn updating_document_to_cas_records_content_digest_hex_in_audit(&mut self) {
        self.given_default_store();
        self.when_requester_updates_document_to_cas_and_reads_audit()
            .await;
        self.then_document_updated_audit_records_cas_content_digest_hex();
    }

    #[scenario]
    #[valtron::test]
    pub async fn rejecting_zero_bytes_with_nonzero_chunk_count(&mut self) {
        self.given_default_store();
        let bad = CasDocumentsDsl::<D>::sample_cas_ref(b"m", b"c", 0, 1, None);
        self.when_requester_attaches_inconsistent_cas_document(bad)
            .await;
        self.then_store_rejects_with_invalid_document();
    }

    #[scenario]
    #[valtron::test]
    pub async fn rejecting_nonzero_bytes_with_zero_chunk_count(&mut self) {
        self.given_default_store();
        let bad = CasDocumentsDsl::<D>::sample_cas_ref(b"m", b"c", 128, 0, None);
        self.when_requester_attaches_inconsistent_cas_document(bad)
            .await;
        self.then_store_rejects_with_invalid_document();
    }

    #[scenario]
    #[valtron::test]
    pub async fn rejecting_empty_content_type_and_oversized_cas_metadata(&mut self) {
        self.given_default_store();
        let mut empty_ct = CasDocumentsDsl::<D>::sample_cas_ref(b"m", b"c", 64, 1, None);
        empty_ct.content_type = String::from("   ");
        self.when_requester_attaches_inconsistent_cas_document(empty_ct)
            .await;
        self.then_store_rejects_with_invalid_document();

        self.given_store_with_small_metadata_limit(64);
        let oversized = CasDocumentsDsl::<D>::sample_cas_ref(b"m", b"c", 64, 1, Some("uploads"));
        self.when_requester_attaches_inconsistent_cas_document(oversized)
            .await;
        self.then_store_rejects_with_invalid_document();
    }

    #[scenario]
    #[valtron::test]
    pub async fn stored_cas_metadata_codec_and_canonical_signing_enforce_invariants(&mut self) {
        self.given_default_store();
        self.then_stored_metadata_codec_enforces_kind_and_blob_rules()
            .await;
        self.then_canonical_signing_payload_binds_all_cas_fields();
    }
}

cas_documents_cases!(memory_cas_documents, MemoryCasDocumentsFixture);
