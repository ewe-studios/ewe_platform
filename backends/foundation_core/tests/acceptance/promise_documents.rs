// Tests build simulated clocks and signers on purpose.
#![allow(clippy::disallowed_methods)]
#![cfg(all(feature = "valtron", feature = "test-clock"))]

//! Executable specification for Story 2 Feature 01: Attached documents on promises.
//!
//! Structure:
//! - [`PromiseDocumentsProtocol`] defines the typed domain boundary with no business assertions.
//! - [`MemoryDocumentsDriver`] adapts [`MemoryPromiseStore`] and [`DurablePromises`] via [`PromiseFixture`].
//! - [`PromiseDocumentsDsl`] owns aliases, role defaults, step ordering, and all assertions.
//! - [`memory`] runs all 17 feature scenarios matching `01-attached-documents.md`.

#[path = "../infra/mod.rs"]
mod infra;

use crate::infra::fixtures::promise_fixture::PromiseFixture;
use crate::infra::helpers::promise_signer::TestActorSigner;
use core::future::Future;
use core::pin::Pin;
use ewe_specs::{AliasGenerator, CachedAlias};
use foundation_compact::crypto::{ActorPublicKey, ActorSigner, Blake3Hasher};
use foundation_compact::rng::SysRng;
use foundation_core::durable::promises::shared::{
    CanonicalSigningPayload, CreateOutcome, CreatePromiseRequest, CreateTaskRequest,
    DocumentMetadata, LockTaskRequest, MemoryPromiseStore, Promise, PromiseConfig, PromiseDocument,
    PromiseId, PromisePayload, PromiseStatus, PromiseStore, PromiseStoreError, ReleaseLockRequest,
    SettlePromiseRequest, SettleTaskRequest, SignedRequest, TaskStatus, UpdateDocumentRequest,
};
use std::collections::BTreeMap;
use std::sync::Arc;

static ALIAS_GENERATOR: AliasGenerator<SysRng> = AliasGenerator::with_rng(SysRng);

const DEFAULT_LEASE_MS: i64 = 10_000;
const DEFAULT_DEADLINE_OFFSET_MS: u64 = 60_000;
const DEFAULT_ACTION: &str = "process_document";
const DEFAULT_VERSION: &str = "1.0.0";

type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// Named actor roles available in attached-document scenarios.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ActorRole {
    Requester,
    WorkerA,
    WorkerB,
    UnrelatedCaller,
}

/// Protocol boundary for attached-document operations.
trait PromiseDocumentsProtocol: Send + Sync {
    fn now_ms(&self) -> u64;
    fn advance_ms(&self, delta_ms: u64);
    fn actor_public_key(&self, role: ActorRole) -> ActorPublicKey;

    fn create_promise(
        &self,
        actor: ActorRole,
        req: CreatePromiseRequest,
    ) -> BoxFuture<'_, Result<CreateOutcome, PromiseStoreError>>;

    fn create_task(
        &self,
        actor: ActorRole,
        req: CreateTaskRequest,
    ) -> BoxFuture<'_, Result<CreateOutcome, PromiseStoreError>>;

    fn get_by_name<'a>(
        &'a self,
        unique_name: &'a str,
    ) -> BoxFuture<'a, Result<Option<Promise>, PromiseStoreError>>;

    fn get_by_id(&self, id: PromiseId)
        -> BoxFuture<'_, Result<Option<Promise>, PromiseStoreError>>;

    fn lock_task(
        &self,
        actor: ActorRole,
        req: LockTaskRequest,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>>;

    fn release_lock(
        &self,
        actor: ActorRole,
        req: ReleaseLockRequest,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>>;

    fn settle_promise(
        &self,
        actor: ActorRole,
        req: SettlePromiseRequest,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>>;

    fn settle_task(
        &self,
        actor: ActorRole,
        req: SettleTaskRequest,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>>;

    fn sign_update_document(
        &self,
        actor: ActorRole,
        req: UpdateDocumentRequest,
    ) -> SignedRequest<UpdateDocumentRequest>;

    fn update_document_signed(
        &self,
        signed: SignedRequest<UpdateDocumentRequest>,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>>;

    fn update_document_forged(
        &self,
        claimed_actor: ActorRole,
        actual_signer: ActorRole,
        req: UpdateDocumentRequest,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>>;
}

/// Protocol driver wired to [`MemoryPromiseStore`] via [`PromiseFixture`].
struct MemoryDocumentsDriver {
    fixture: PromiseFixture,
    store: Arc<MemoryPromiseStore>,
}

impl MemoryDocumentsDriver {
    fn new() -> Self {
        Self::with_config(PromiseConfig::default())
    }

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
            ActorRole::WorkerA => &self.fixture.worker_a,
            ActorRole::WorkerB => &self.fixture.worker_b,
            ActorRole::UnrelatedCaller => &self.fixture.unrelated_caller,
        }
    }

    fn sign<T: CanonicalSigningPayload>(&self, role: ActorRole, payload: T) -> SignedRequest<T> {
        SignedRequest::sign(self.signer(role), payload).expect("test signer must sign request")
    }

    fn forge<T: CanonicalSigningPayload>(
        &self,
        claimed_actor: ActorRole,
        actual_signer: ActorRole,
        payload: T,
    ) -> SignedRequest<T> {
        let bytes = payload.signing_bytes();
        let signature = self
            .signer(actual_signer)
            .sign(&bytes)
            .expect("test signer must sign bytes");
        SignedRequest {
            actor: self.actor_public_key(claimed_actor),
            payload,
            signature,
        }
    }
}

impl PromiseDocumentsProtocol for MemoryDocumentsDriver {
    fn now_ms(&self) -> u64 {
        self.fixture.now_ms()
    }

    fn advance_ms(&self, delta_ms: u64) {
        self.fixture.advance_ms(delta_ms);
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

    fn create_task(
        &self,
        actor: ActorRole,
        req: CreateTaskRequest,
    ) -> BoxFuture<'_, Result<CreateOutcome, PromiseStoreError>> {
        let signed = self.sign(actor, req);
        Box::pin(async move { self.store.create_task(signed).await })
    }

    fn get_by_name<'a>(
        &'a self,
        unique_name: &'a str,
    ) -> BoxFuture<'a, Result<Option<Promise>, PromiseStoreError>> {
        Box::pin(async move { self.store.get_by_name(unique_name).await })
    }

    fn get_by_id(
        &self,
        id: PromiseId,
    ) -> BoxFuture<'_, Result<Option<Promise>, PromiseStoreError>> {
        Box::pin(async move { self.store.get_by_id(id).await })
    }

    fn lock_task(
        &self,
        actor: ActorRole,
        req: LockTaskRequest,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>> {
        let signed = self.sign(actor, req);
        Box::pin(async move { self.store.lock_task(signed).await })
    }

    fn release_lock(
        &self,
        actor: ActorRole,
        req: ReleaseLockRequest,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>> {
        let signed = self.sign(actor, req);
        Box::pin(async move { self.store.release_lock(signed).await })
    }

    fn settle_promise(
        &self,
        actor: ActorRole,
        req: SettlePromiseRequest,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>> {
        let signed = self.sign(actor, req);
        Box::pin(async move { self.store.settle_promise(signed).await })
    }

    fn settle_task(
        &self,
        actor: ActorRole,
        req: SettleTaskRequest,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>> {
        let signed = self.sign(actor, req);
        Box::pin(async move { self.store.settle_task(signed).await })
    }

    fn sign_update_document(
        &self,
        actor: ActorRole,
        req: UpdateDocumentRequest,
    ) -> SignedRequest<UpdateDocumentRequest> {
        self.sign(actor, req)
    }

    fn update_document_signed(
        &self,
        signed: SignedRequest<UpdateDocumentRequest>,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>> {
        Box::pin(async move { self.store.update_document(signed).await })
    }

    fn update_document_forged(
        &self,
        claimed_actor: ActorRole,
        actual_signer: ActorRole,
        req: UpdateDocumentRequest,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>> {
        let forged = self.forge(claimed_actor, actual_signer, req);
        Box::pin(async move { self.store.update_document(forged).await })
    }
}

/// Domain-specific language (DSL) for attached-document acceptance scenarios.
struct PromiseDocumentsDsl<'a, D: PromiseDocumentsProtocol> {
    driver: &'a mut D,
    aliases: CachedAlias<SysRng>,
}

impl<'a, D: PromiseDocumentsProtocol> PromiseDocumentsDsl<'a, D> {
    fn new(driver: &'a mut D) -> Self {
        Self {
            driver,
            aliases: CachedAlias::with_generator(ALIAS_GENERATOR.clone()),
        }
    }

    fn root_alias(&self, key: &str) -> String {
        self.aliases
            .identity(key)
            .name()
            .replace(['.', ':', ' '], "_")
    }

    fn future_deadline(&self) -> u64 {
        self.driver.now_ms() + DEFAULT_DEADLINE_OFFSET_MS
    }

    fn inline_doc(blob: &[u8], content_type: &str) -> PromiseDocument {
        PromiseDocument::Inline {
            blob: blob.to_vec(),
            metadata: DocumentMetadata {
                content_type: content_type.to_owned(),
                byte_length: u64::try_from(blob.len()).unwrap_or(u64::MAX),
                content_hash: None,
                storage_uri: None,
                attributes: BTreeMap::new(),
            },
        }
    }

    fn external_doc(uri: &str, content_type: &str, byte_length: u64) -> PromiseDocument {
        PromiseDocument::External(DocumentMetadata {
            content_type: content_type.to_owned(),
            byte_length,
            content_hash: None,
            storage_uri: Some(uri.to_owned()),
            attributes: BTreeMap::new(),
        })
    }

    fn root_promise_req(
        name: &str,
        deadline: Option<u64>,
        document: PromiseDocument,
    ) -> CreatePromiseRequest {
        CreatePromiseRequest {
            unique_name: name.to_owned(),
            root_scope: name.to_owned(),
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: DEFAULT_ACTION.to_owned(),
            version: Some(DEFAULT_VERSION.to_owned()),
            data: PromisePayload::binary(b"payload"),
            metadata: BTreeMap::new(),
            deadline,
            document,
        }
    }

    fn root_task_req(
        name: &str,
        deadline: Option<u64>,
        document: PromiseDocument,
    ) -> CreateTaskRequest {
        CreateTaskRequest {
            unique_name: name.to_owned(),
            root_scope: name.to_owned(),
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: DEFAULT_ACTION.to_owned(),
            version: DEFAULT_VERSION.to_owned(),
            data: PromisePayload::binary(b"payload"),
            metadata: BTreeMap::new(),
            deadline,
            document,
        }
    }

    async fn then_nothing_stored_for(&self, unique_name: &str) {
        let by_name = self
            .driver
            .get_by_name(unique_name)
            .await
            .expect("get_by_name must succeed");
        assert!(by_name.is_none(), "no record may exist for {unique_name}");
        let by_id = self
            .driver
            .get_by_id(PromiseId::from_unique_name(unique_name))
            .await
            .expect("get_by_id must succeed");
        assert!(
            by_id.is_none(),
            "no record may exist by id for {unique_name}"
        );
    }
}

mod memory {
    use super::*;
    use foundation_core::valtron::valtron_test;

    // -------------------------------------------------------------------------
    // Rule 1: Promises default to no document and support Inline and External
    // documents at creation (Scenarios 1..=8)
    // -------------------------------------------------------------------------

    #[valtron_test]
    async fn creating_a_promise_without_a_document_stores_none_at_document_version_zero() {
        let mut driver = MemoryDocumentsDriver::new();
        let dsl = PromiseDocumentsDsl::new(&mut driver);
        let deadline = dsl.future_deadline();

        let p_name = dsl.root_alias("no_doc_promise");
        let created_p = dsl
            .driver
            .create_promise(
                ActorRole::Requester,
                PromiseDocumentsDsl::<MemoryDocumentsDriver>::root_promise_req(
                    &p_name,
                    Some(deadline),
                    PromiseDocument::None,
                ),
            )
            .await
            .expect("taskless promise without document must create");
        assert!(created_p.is_created());
        assert_eq!(created_p.promise().document, PromiseDocument::None);
        assert_eq!(created_p.promise().document_version, 0);

        let t_name = dsl.root_alias("no_doc_task");
        let created_t = dsl
            .driver
            .create_task(
                ActorRole::Requester,
                PromiseDocumentsDsl::<MemoryDocumentsDriver>::root_task_req(
                    &t_name,
                    Some(deadline),
                    PromiseDocument::None,
                ),
            )
            .await
            .expect("task without document must create");
        assert!(created_t.is_created());
        assert_eq!(created_t.promise().document, PromiseDocument::None);
        assert_eq!(created_t.promise().document_version, 0);
    }

    #[valtron_test]
    async fn creating_a_promise_with_an_inline_document_auto_computes_blake3_content_hash() {
        let mut driver = MemoryDocumentsDriver::new();
        let dsl = PromiseDocumentsDsl::new(&mut driver);
        let deadline = dsl.future_deadline();
        let name = dsl.root_alias("inline_auto_hash");
        let bytes = br#"{"order":42}"#;
        let expected_hash = Blake3Hasher::hash_bytes(bytes);

        let mut attrs = BTreeMap::new();
        attrs.insert("source".to_owned(), "checkout".to_owned());
        let doc = PromiseDocument::Inline {
            blob: bytes.to_vec(),
            metadata: DocumentMetadata {
                content_type: "application/json".to_owned(),
                byte_length: u64::try_from(bytes.len()).unwrap_or(u64::MAX),
                content_hash: None,
                storage_uri: None,
                attributes: attrs.clone(),
            },
        };

        let outcome = dsl
            .driver
            .create_promise(
                ActorRole::Requester,
                PromiseDocumentsDsl::<MemoryDocumentsDriver>::root_promise_req(
                    &name,
                    Some(deadline),
                    doc,
                ),
            )
            .await
            .expect("inline document creation must succeed");
        assert!(outcome.is_created());
        let promise = outcome.into_promise();
        assert_eq!(promise.document_version, 0);
        assert_eq!(
            promise.document,
            PromiseDocument::Inline {
                blob: bytes.to_vec(),
                metadata: DocumentMetadata {
                    content_type: "application/json".to_owned(),
                    byte_length: u64::try_from(bytes.len()).unwrap_or(u64::MAX),
                    content_hash: Some(expected_hash),
                    storage_uri: None,
                    attributes: attrs,
                },
            }
        );
    }

    #[valtron_test]
    async fn creating_a_promise_with_a_zero_byte_inline_document_succeeds() {
        let mut driver = MemoryDocumentsDriver::new();
        let dsl = PromiseDocumentsDsl::new(&mut driver);
        let deadline = dsl.future_deadline();
        let name = dsl.root_alias("inline_empty");
        let empty_hash = Blake3Hasher::hash_bytes(b"");

        let outcome = dsl
            .driver
            .create_promise(
                ActorRole::Requester,
                PromiseDocumentsDsl::<MemoryDocumentsDriver>::root_promise_req(
                    &name,
                    Some(deadline),
                    PromiseDocumentsDsl::<MemoryDocumentsDriver>::inline_doc(
                        b"",
                        "application/octet-stream",
                    ),
                ),
            )
            .await
            .expect("zero-byte inline document must succeed");
        let promise = outcome.into_promise();
        assert_eq!(promise.document_version, 0);
        match promise.document {
            PromiseDocument::Inline { blob, metadata } => {
                assert_eq!(blob, [] as [u8; 0]);
                assert_eq!(metadata.byte_length, 0);
                assert_eq!(metadata.content_hash, Some(empty_hash));
            }
            other => panic!("expected Inline document, got {other:?}"),
        }
    }

    #[valtron_test]
    async fn creating_a_promise_with_an_inline_document_verifies_caller_supplied_content_hash() {
        let mut driver = MemoryDocumentsDriver::new();
        let dsl = PromiseDocumentsDsl::new(&mut driver);
        let deadline = dsl.future_deadline();
        let bad_name = dsl.root_alias("inline_bad_hash");
        let bytes = b"hello world";

        let bad_doc = PromiseDocument::Inline {
            blob: bytes.to_vec(),
            metadata: DocumentMetadata {
                content_type: "text/plain".to_owned(),
                byte_length: u64::try_from(bytes.len()).unwrap_or(u64::MAX),
                content_hash: Some([0xAA; 32]),
                storage_uri: None,
                attributes: BTreeMap::new(),
            },
        };

        let err = dsl
            .driver
            .create_promise(
                ActorRole::Requester,
                PromiseDocumentsDsl::<MemoryDocumentsDriver>::root_promise_req(
                    &bad_name,
                    Some(deadline),
                    bad_doc,
                ),
            )
            .await
            .expect_err("mismatched content_hash must fail");
        assert!(
            matches!(err, PromiseStoreError::InvalidDocument { .. }),
            "expected InvalidDocument, got {err:?}"
        );
        dsl.then_nothing_stored_for(&bad_name).await;

        let good_name = dsl.root_alias("inline_good_hash");
        let good_hash = Blake3Hasher::hash_bytes(bytes);
        let good_doc = PromiseDocument::Inline {
            blob: bytes.to_vec(),
            metadata: DocumentMetadata {
                content_type: "text/plain".to_owned(),
                byte_length: u64::try_from(bytes.len()).unwrap_or(u64::MAX),
                content_hash: Some(good_hash),
                storage_uri: None,
                attributes: BTreeMap::new(),
            },
        };
        let created = dsl
            .driver
            .create_promise(
                ActorRole::Requester,
                PromiseDocumentsDsl::<MemoryDocumentsDriver>::root_promise_req(
                    &good_name,
                    Some(deadline),
                    good_doc.clone(),
                ),
            )
            .await
            .expect("matching content_hash must succeed");
        assert_eq!(created.promise().document, good_doc);
    }

    #[valtron_test]
    async fn creating_a_promise_with_an_external_document_requires_nonempty_storage_uri_and_stores_no_blob(
    ) {
        let mut driver = MemoryDocumentsDriver::new();
        let dsl = PromiseDocumentsDsl::new(&mut driver);
        let deadline = dsl.future_deadline();
        let name = dsl.root_alias("external_doc");

        let mut attrs = BTreeMap::new();
        attrs.insert("bucket".to_owned(), "artifacts".to_owned());
        let expected_meta = DocumentMetadata {
            content_type: "application/pdf".to_owned(),
            byte_length: 204_800,
            content_hash: Some(Blake3Hasher::hash_bytes(b"external-object")),
            storage_uri: Some("cas://blake3/deadbeef".to_owned()),
            attributes: attrs,
        };
        let doc = PromiseDocument::External(expected_meta.clone());

        let outcome = dsl
            .driver
            .create_promise(
                ActorRole::Requester,
                PromiseDocumentsDsl::<MemoryDocumentsDriver>::root_promise_req(
                    &name,
                    Some(deadline),
                    doc.clone(),
                ),
            )
            .await
            .expect("external document creation must succeed");
        let promise = outcome.into_promise();
        assert_eq!(promise.document_version, 0);
        assert_eq!(promise.document, PromiseDocument::External(expected_meta));
    }

    #[valtron_test]
    async fn invalid_inline_or_external_metadata_fails_atomically_at_creation() {
        let config = PromiseConfig::default()
            .with_max_document_blob_bytes(32)
            .with_max_document_metadata_bytes(128);
        let mut driver = MemoryDocumentsDriver::with_config(config);
        let dsl = PromiseDocumentsDsl::new(&mut driver);
        let deadline = dsl.future_deadline();

        let mut huge_attrs = BTreeMap::new();
        huge_attrs.insert("oversized".to_owned(), "x".repeat(256));

        let invalid_cases: Vec<(&str, PromiseDocument, bool)> = vec![
            (
                "inline_with_uri",
                PromiseDocument::Inline {
                    blob: b"abc".to_vec(),
                    metadata: DocumentMetadata {
                        content_type: "text/plain".to_owned(),
                        byte_length: 3,
                        content_hash: None,
                        storage_uri: Some("cas://should-not-exist".to_owned()),
                        attributes: BTreeMap::new(),
                    },
                },
                false,
            ),
            (
                "inline_wrong_length",
                PromiseDocument::Inline {
                    blob: b"abc".to_vec(),
                    metadata: DocumentMetadata {
                        content_type: "text/plain".to_owned(),
                        byte_length: 99,
                        content_hash: None,
                        storage_uri: None,
                        attributes: BTreeMap::new(),
                    },
                },
                false,
            ),
            (
                "inline_empty_ct",
                PromiseDocumentsDsl::<MemoryDocumentsDriver>::inline_doc(b"abc", ""),
                false,
            ),
            (
                "inline_whitespace_ct",
                PromiseDocumentsDsl::<MemoryDocumentsDriver>::inline_doc(b"abc", "   \t "),
                false,
            ),
            (
                "inline_ctrl_ct",
                PromiseDocumentsDsl::<MemoryDocumentsDriver>::inline_doc(b"abc", "text/plain\n"),
                false,
            ),
            (
                "inline_blob_too_large",
                PromiseDocumentsDsl::<MemoryDocumentsDriver>::inline_doc(&[b'a'; 64], "text/plain"),
                true,
            ),
            (
                "external_missing_uri",
                PromiseDocument::External(DocumentMetadata {
                    content_type: "text/plain".to_owned(),
                    byte_length: 10,
                    content_hash: None,
                    storage_uri: None,
                    attributes: BTreeMap::new(),
                }),
                false,
            ),
            (
                "external_whitespace_uri",
                PromiseDocumentsDsl::<MemoryDocumentsDriver>::external_doc("   ", "text/plain", 10),
                false,
            ),
            (
                "external_ctrl_uri",
                PromiseDocumentsDsl::<MemoryDocumentsDriver>::external_doc(
                    "cas://bad\r\nuri",
                    "text/plain",
                    10,
                ),
                false,
            ),
            (
                "external_meta_too_large",
                PromiseDocument::External(DocumentMetadata {
                    content_type: "text/plain".to_owned(),
                    byte_length: 10,
                    content_hash: None,
                    storage_uri: Some("cas://ok".to_owned()),
                    attributes: huge_attrs,
                }),
                true,
            ),
        ];

        for (label, doc, is_size_limit) in invalid_cases {
            let p_name = dsl.root_alias(&format!("bad_p_{label}"));
            let p_err = dsl
                .driver
                .create_promise(
                    ActorRole::Requester,
                    PromiseDocumentsDsl::<MemoryDocumentsDriver>::root_promise_req(
                        &p_name,
                        Some(deadline),
                        doc.clone(),
                    ),
                )
                .await
                .expect_err("invalid document on promise must fail");
            if is_size_limit {
                assert!(
                    matches!(
                        p_err,
                        PromiseStoreError::InvalidDocument { .. }
                            | PromiseStoreError::LimitExceeded
                    ),
                    "case {label} promise expected document/limit error, got {p_err:?}"
                );
            } else {
                assert!(
                    matches!(p_err, PromiseStoreError::InvalidDocument { .. }),
                    "case {label} promise expected InvalidDocument, got {p_err:?}"
                );
            }
            dsl.then_nothing_stored_for(&p_name).await;

            let t_name = dsl.root_alias(&format!("bad_t_{label}"));
            let t_err = dsl
                .driver
                .create_task(
                    ActorRole::Requester,
                    PromiseDocumentsDsl::<MemoryDocumentsDriver>::root_task_req(
                        &t_name,
                        Some(deadline),
                        doc,
                    ),
                )
                .await
                .expect_err("invalid document on task must fail");
            if is_size_limit {
                assert!(
                    matches!(
                        t_err,
                        PromiseStoreError::InvalidDocument { .. }
                            | PromiseStoreError::LimitExceeded
                    ),
                    "case {label} task expected document/limit error, got {t_err:?}"
                );
            } else {
                assert!(
                    matches!(t_err, PromiseStoreError::InvalidDocument { .. }),
                    "case {label} task expected InvalidDocument, got {t_err:?}"
                );
            }
            dsl.then_nothing_stored_for(&t_name).await;
        }
    }

    #[valtron_test]
    async fn creating_a_past_deadline_taskless_promise_with_a_valid_document_persists_it_in_resolved_state(
    ) {
        let mut driver = MemoryDocumentsDriver::new();
        driver.advance_ms(5_000);
        let dsl = PromiseDocumentsDsl::new(&mut driver);
        let past_deadline = dsl.driver.now_ms() - 1;
        let name = dsl.root_alias("past_deadline_doc");
        let bytes = b"already-done";
        let expected_hash = Blake3Hasher::hash_bytes(bytes);

        let created = dsl
            .driver
            .create_promise(
                ActorRole::Requester,
                PromiseDocumentsDsl::<MemoryDocumentsDriver>::root_promise_req(
                    &name,
                    Some(past_deadline),
                    PromiseDocumentsDsl::<MemoryDocumentsDriver>::inline_doc(bytes, "text/plain"),
                ),
            )
            .await
            .expect("past-deadline taskless promise must succeed in Resolved state");
        let promise = created.into_promise();
        assert_eq!(promise.status, PromiseStatus::Resolved);
        assert_eq!(promise.document_version, 0);
        match &promise.document {
            PromiseDocument::Inline { blob, metadata } => {
                assert_eq!(blob, bytes);
                assert_eq!(metadata.content_hash, Some(expected_hash));
            }
            other => panic!("expected Inline document, got {other:?}"),
        }

        // Settled promise rejects later document updates with AlreadySettled.
        let signed = dsl.driver.sign_update_document(
            ActorRole::Requester,
            UpdateDocumentRequest {
                promise_id: promise.id,
                expected_fence: None,
                expected_document_version: 0,
                document: PromiseDocument::None,
            },
        );
        let err = dsl
            .driver
            .update_document_signed(signed)
            .await
            .expect_err("settled promise must reject document updates");
        assert_eq!(err, PromiseStoreError::AlreadySettled(Box::new(promise)));
    }

    #[valtron_test]
    async fn duplicate_create_ignores_document_differences_and_returns_existing_with_current_document_unchanged(
    ) {
        let mut driver = MemoryDocumentsDriver::new();
        let dsl = PromiseDocumentsDsl::new(&mut driver);
        let deadline = dsl.future_deadline();
        let name = dsl.root_alias("dup_create_doc");

        let initial_doc =
            PromiseDocumentsDsl::<MemoryDocumentsDriver>::inline_doc(b"v1-doc", "text/plain");
        let first = dsl
            .driver
            .create_promise(
                ActorRole::Requester,
                PromiseDocumentsDsl::<MemoryDocumentsDriver>::root_promise_req(
                    &name,
                    Some(deadline),
                    initial_doc,
                ),
            )
            .await
            .expect("first create must succeed");
        assert!(first.is_created());
        let stored_promise = first.into_promise();

        let different_doc = PromiseDocumentsDsl::<MemoryDocumentsDriver>::external_doc(
            "cas://other",
            "application/octet-stream",
            999,
        );
        let replay = dsl
            .driver
            .create_promise(
                ActorRole::UnrelatedCaller,
                PromiseDocumentsDsl::<MemoryDocumentsDriver>::root_promise_req(
                    &name,
                    Some(deadline),
                    different_doc,
                ),
            )
            .await
            .expect("duplicate create with different document must return Existing");
        assert!(replay.is_existing());
        assert_eq!(replay.promise(), &stored_promise);
    }

    // -------------------------------------------------------------------------
    // Rule 2: Document updates enforce actor authority, task lock fencing,
    // replay protection, deadline, and immutability (Scenarios 9..=17)
    // -------------------------------------------------------------------------

    #[valtron_test]
    async fn recorded_requester_updates_and_clears_the_document_on_a_pending_taskless_promise() {
        let mut driver = MemoryDocumentsDriver::new();
        let dsl = PromiseDocumentsDsl::new(&mut driver);
        let deadline = dsl.future_deadline();
        let name = dsl.root_alias("taskless_update_chain");

        let promise = dsl
            .driver
            .create_promise(
                ActorRole::Requester,
                PromiseDocumentsDsl::<MemoryDocumentsDriver>::root_promise_req(
                    &name,
                    Some(deadline),
                    PromiseDocument::None,
                ),
            )
            .await
            .expect("create")
            .into_promise();
        assert_eq!(promise.document_version, 0);

        // Version 0 -> 1 (Inline).
        let inline = PromiseDocumentsDsl::<MemoryDocumentsDriver>::inline_doc(
            b"step-1",
            "application/octet-stream",
        );
        let v1_req = dsl.driver.sign_update_document(
            ActorRole::Requester,
            UpdateDocumentRequest {
                promise_id: promise.id,
                expected_fence: None,
                expected_document_version: 0,
                document: inline,
            },
        );
        let v1 = dsl
            .driver
            .update_document_signed(v1_req)
            .await
            .expect("v0 -> v1 Inline update must succeed");
        assert_eq!(v1.document_version, 1);
        match &v1.document {
            PromiseDocument::Inline { blob, metadata } => {
                assert_eq!(blob, b"step-1");
                assert_eq!(
                    metadata.content_hash,
                    Some(Blake3Hasher::hash_bytes(b"step-1"))
                );
            }
            other => panic!("expected Inline document at v1, got {other:?}"),
        }

        // Version 1 -> 2 (External).
        let external = PromiseDocumentsDsl::<MemoryDocumentsDriver>::external_doc(
            "cas://step-2",
            "application/json",
            512,
        );
        let v2_req = dsl.driver.sign_update_document(
            ActorRole::Requester,
            UpdateDocumentRequest {
                promise_id: promise.id,
                expected_fence: None,
                expected_document_version: 1,
                document: external.clone(),
            },
        );
        let v2 = dsl
            .driver
            .update_document_signed(v2_req)
            .await
            .expect("v1 -> v2 External update must succeed");
        assert_eq!(v2.document_version, 2);
        assert_eq!(v2.document, external);

        // Version 2 -> 3 (None).
        let v3_req = dsl.driver.sign_update_document(
            ActorRole::Requester,
            UpdateDocumentRequest {
                promise_id: promise.id,
                expected_fence: None,
                expected_document_version: 2,
                document: PromiseDocument::None,
            },
        );
        let v3 = dsl
            .driver
            .update_document_signed(v3_req)
            .await
            .expect("v2 -> v3 None clear must succeed");
        assert_eq!(v3.document_version, 3);
        assert_eq!(v3.document, PromiseDocument::None);
    }

    #[valtron_test]
    async fn replaying_an_older_signed_update_document_request_fails_on_document_version_mismatch()
    {
        let mut driver = MemoryDocumentsDriver::new();
        let dsl = PromiseDocumentsDsl::new(&mut driver);
        let deadline = dsl.future_deadline();
        let name = dsl.root_alias("replay_doc_version");

        let promise = dsl
            .driver
            .create_promise(
                ActorRole::Requester,
                PromiseDocumentsDsl::<MemoryDocumentsDriver>::root_promise_req(
                    &name,
                    Some(deadline),
                    PromiseDocument::None,
                ),
            )
            .await
            .expect("create")
            .into_promise();

        let signed_v0 = dsl.driver.sign_update_document(
            ActorRole::Requester,
            UpdateDocumentRequest {
                promise_id: promise.id,
                expected_fence: None,
                expected_document_version: 0,
                document: PromiseDocumentsDsl::<MemoryDocumentsDriver>::inline_doc(
                    b"first",
                    "text/plain",
                ),
            },
        );

        let updated = dsl
            .driver
            .update_document_signed(signed_v0.clone())
            .await
            .expect("first update must succeed");
        assert_eq!(updated.document_version, 1);

        let err = dsl
            .driver
            .update_document_signed(signed_v0)
            .await
            .expect_err("replayed signed request with stale version must fail");
        assert_eq!(
            err,
            PromiseStoreError::DocumentVersionConflict {
                expected: 0,
                actual: 1,
            }
        );

        let current = dsl
            .driver
            .get_by_id(promise.id)
            .await
            .expect("get_by_id")
            .expect("promise exists");
        assert_eq!(current, updated);
    }

    #[valtron_test]
    async fn non_requester_cannot_update_the_document_on_a_taskless_promise_or_trigger_deadline_expiry(
    ) {
        let mut driver = MemoryDocumentsDriver::new();
        let dsl = PromiseDocumentsDsl::new(&mut driver);
        let deadline = dsl.driver.now_ms() + 1_000;
        let name = dsl.root_alias("unauth_taskless_past_deadline");

        let created = dsl
            .driver
            .create_promise(
                ActorRole::Requester,
                PromiseDocumentsDsl::<MemoryDocumentsDriver>::root_promise_req(
                    &name,
                    Some(deadline),
                    PromiseDocument::None,
                ),
            )
            .await
            .expect("create")
            .into_promise();

        // Advance past deadline before unauthorized caller attempts update.
        dsl.driver.advance_ms(2_000);

        let signed = dsl.driver.sign_update_document(
            ActorRole::UnrelatedCaller,
            UpdateDocumentRequest {
                promise_id: created.id,
                expected_fence: None,
                expected_document_version: 0,
                document: PromiseDocumentsDsl::<MemoryDocumentsDriver>::inline_doc(
                    b"intruder",
                    "text/plain",
                ),
            },
        );
        let err = dsl
            .driver
            .update_document_signed(signed)
            .await
            .expect_err("non-requester must be rejected");
        assert_eq!(err, PromiseStoreError::NotOwner);

        // Unauthorized caller must not have triggered deadline expiry or mutated document.
        let current = dsl
            .driver
            .get_by_id(created.id)
            .await
            .expect("get_by_id")
            .expect("promise exists");
        assert_eq!(current.status, PromiseStatus::Pending);
        assert_eq!(current.document, PromiseDocument::None);
        assert_eq!(current.document_version, 0);
    }

    #[valtron_test]
    async fn owning_locked_worker_updates_the_document_on_a_task_backed_promise_without_changing_task_fence(
    ) {
        let mut driver = MemoryDocumentsDriver::new();
        let dsl = PromiseDocumentsDsl::new(&mut driver);
        let deadline = dsl.future_deadline();
        let name = dsl.root_alias("locked_worker_doc");

        let created = dsl
            .driver
            .create_task(
                ActorRole::Requester,
                PromiseDocumentsDsl::<MemoryDocumentsDriver>::root_task_req(
                    &name,
                    Some(deadline),
                    PromiseDocument::None,
                ),
            )
            .await
            .expect("create task")
            .into_promise();

        let locked = dsl
            .driver
            .lock_task(
                ActorRole::WorkerA,
                LockTaskRequest {
                    promise_id: created.id,
                    lease_duration_ms: DEFAULT_LEASE_MS,
                },
            )
            .await
            .expect("lock task");
        let locked_task = locked.task.as_ref().expect("task").clone();
        assert_eq!(locked_task.fence, 1);
        assert_eq!(locked_task.status, TaskStatus::Locked);

        let signed = dsl.driver.sign_update_document(
            ActorRole::WorkerA,
            UpdateDocumentRequest {
                promise_id: created.id,
                expected_fence: Some(1),
                expected_document_version: 0,
                document: PromiseDocumentsDsl::<MemoryDocumentsDriver>::inline_doc(
                    b"worker-output",
                    "text/plain",
                ),
            },
        );
        let updated = dsl
            .driver
            .update_document_signed(signed)
            .await
            .expect("owning locked worker must update document");
        assert_eq!(updated.document_version, 1);
        assert_eq!(updated.task.as_ref().expect("task"), &locked_task);
        match &updated.document {
            PromiseDocument::Inline { blob, .. } => assert_eq!(blob, b"worker-output"),
            other => panic!("expected Inline document, got {other:?}"),
        }
    }

    #[valtron_test]
    async fn owning_worker_can_update_the_document_while_the_parent_task_is_blocked_with_an_unexpired_lock(
    ) {
        let mut driver = MemoryDocumentsDriver::new();
        let dsl = PromiseDocumentsDsl::new(&mut driver);
        let deadline = dsl.future_deadline();
        let parent_name = dsl.root_alias("blocked_parent_doc");

        let parent = dsl
            .driver
            .create_task(
                ActorRole::Requester,
                PromiseDocumentsDsl::<MemoryDocumentsDriver>::root_task_req(
                    &parent_name,
                    Some(deadline),
                    PromiseDocument::None,
                ),
            )
            .await
            .expect("create parent task")
            .into_promise();

        let locked = dsl
            .driver
            .lock_task(
                ActorRole::WorkerA,
                LockTaskRequest {
                    promise_id: parent.id,
                    lease_duration_ms: DEFAULT_LEASE_MS,
                },
            )
            .await
            .expect("lock parent task");
        let fence = locked.task.as_ref().expect("task").fence;
        assert_eq!(fence, 1);

        // Create a non-detached child so parent enters Blocked while keeping WorkerA's lock.
        dsl.driver
            .create_promise(
                ActorRole::WorkerA,
                CreatePromiseRequest {
                    unique_name: format!("{parent_name}.child"),
                    root_scope: parent.root_scope.clone(),
                    parent: Some(parent.id),
                    parent_fence: Some(fence),
                    detached: false,
                    action_name: DEFAULT_ACTION.to_owned(),
                    version: Some(DEFAULT_VERSION.to_owned()),
                    data: PromisePayload::binary(b"child"),
                    metadata: BTreeMap::new(),
                    deadline: Some(deadline),
                    document: PromiseDocument::None,
                },
            )
            .await
            .expect("create child promise");

        let blocked_before = dsl
            .driver
            .get_by_id(parent.id)
            .await
            .expect("get parent")
            .expect("parent exists");
        assert_eq!(
            blocked_before.task.as_ref().expect("task").status,
            TaskStatus::Blocked
        );

        let signed = dsl.driver.sign_update_document(
            ActorRole::WorkerA,
            UpdateDocumentRequest {
                promise_id: parent.id,
                expected_fence: Some(fence),
                expected_document_version: 0,
                document: PromiseDocumentsDsl::<MemoryDocumentsDriver>::external_doc(
                    "cas://checkpoint-1",
                    "application/json",
                    256,
                ),
            },
        );
        let updated = dsl
            .driver
            .update_document_signed(signed)
            .await
            .expect("owning worker must update document while parent is Blocked");
        assert_eq!(updated.document_version, 1);
        let task = updated.task.as_ref().expect("task");
        assert_eq!(task.status, TaskStatus::Blocked);
        assert_eq!(task.fence, fence);
        assert_eq!(
            task.locked_by.as_ref(),
            Some(&dsl.driver.actor_public_key(ActorRole::WorkerA))
        );
    }

    #[valtron_test]
    async fn stale_fence_wrong_worker_missing_expected_fence_expired_lease_or_requester_cannot_update_a_task_backed_promise_document(
    ) {
        let mut driver = MemoryDocumentsDriver::new();
        let dsl = PromiseDocumentsDsl::new(&mut driver);
        let deadline = dsl.future_deadline();
        let name = dsl.root_alias("task_doc_guards");

        let created = dsl
            .driver
            .create_task(
                ActorRole::Requester,
                PromiseDocumentsDsl::<MemoryDocumentsDriver>::root_task_req(
                    &name,
                    Some(deadline),
                    PromiseDocument::None,
                ),
            )
            .await
            .expect("create task")
            .into_promise();

        // Lock (fence 1), release (fence 2), lock again (fence 3).
        let l1 = dsl
            .driver
            .lock_task(
                ActorRole::WorkerA,
                LockTaskRequest {
                    promise_id: created.id,
                    lease_duration_ms: DEFAULT_LEASE_MS,
                },
            )
            .await
            .expect("lock 1");
        let f1 = l1.task.as_ref().expect("task").fence;
        dsl.driver
            .release_lock(
                ActorRole::WorkerA,
                ReleaseLockRequest {
                    promise_id: created.id,
                    fence: f1,
                },
            )
            .await
            .expect("release 1");
        let l2 = dsl
            .driver
            .lock_task(
                ActorRole::WorkerA,
                LockTaskRequest {
                    promise_id: created.id,
                    lease_duration_ms: DEFAULT_LEASE_MS,
                },
            )
            .await
            .expect("lock 2");
        let current_fence = l2.task.as_ref().expect("task").fence;
        assert!(current_fence > f1);

        let candidate_doc =
            PromiseDocumentsDsl::<MemoryDocumentsDriver>::inline_doc(b"nope", "text/plain");

        // 1. Wrong worker (WorkerB).
        let err_wrong_worker = dsl
            .driver
            .update_document_signed(dsl.driver.sign_update_document(
                ActorRole::WorkerB,
                UpdateDocumentRequest {
                    promise_id: created.id,
                    expected_fence: Some(current_fence),
                    expected_document_version: 0,
                    document: candidate_doc.clone(),
                },
            ))
            .await
            .expect_err("wrong worker must fail");
        assert_eq!(err_wrong_worker, PromiseStoreError::NotOwner);

        // 2. Stale WorkerA with old fence.
        let err_stale_fence = dsl
            .driver
            .update_document_signed(dsl.driver.sign_update_document(
                ActorRole::WorkerA,
                UpdateDocumentRequest {
                    promise_id: created.id,
                    expected_fence: Some(f1),
                    expected_document_version: 0,
                    document: candidate_doc.clone(),
                },
            ))
            .await
            .expect_err("stale fence must fail");
        assert_eq!(err_stale_fence, PromiseStoreError::FenceMismatch);

        // 3. WorkerA with expected_fence = None.
        let err_missing_fence = dsl
            .driver
            .update_document_signed(dsl.driver.sign_update_document(
                ActorRole::WorkerA,
                UpdateDocumentRequest {
                    promise_id: created.id,
                    expected_fence: None,
                    expected_document_version: 0,
                    document: candidate_doc.clone(),
                },
            ))
            .await
            .expect_err("missing expected_fence on task-backed promise must fail");
        assert!(
            matches!(
                err_missing_fence,
                PromiseStoreError::FenceMismatch | PromiseStoreError::NotOwner
            ),
            "expected FenceMismatch or NotOwner, got {err_missing_fence:?}"
        );

        // 4. Original Requester cannot update a task-backed promise document.
        let err_requester = dsl
            .driver
            .update_document_signed(dsl.driver.sign_update_document(
                ActorRole::Requester,
                UpdateDocumentRequest {
                    promise_id: created.id,
                    expected_fence: Some(current_fence),
                    expected_document_version: 0,
                    document: candidate_doc.clone(),
                },
            ))
            .await
            .expect_err("requester must not update task-backed promise document");
        assert_eq!(err_requester, PromiseStoreError::NotOwner);

        // 5. Expired-lease WorkerA.
        dsl.driver
            .advance_ms(u64::try_from(DEFAULT_LEASE_MS).unwrap_or(10_000) + 1);
        let err_expired = dsl
            .driver
            .update_document_signed(dsl.driver.sign_update_document(
                ActorRole::WorkerA,
                UpdateDocumentRequest {
                    promise_id: created.id,
                    expected_fence: Some(current_fence),
                    expected_document_version: 0,
                    document: candidate_doc,
                },
            ))
            .await
            .expect_err("expired-lease worker must fail");
        assert_eq!(err_expired, PromiseStoreError::LeaseExpired);

        let current = dsl
            .driver
            .get_by_id(created.id)
            .await
            .expect("get_by_id")
            .expect("promise exists");
        assert_eq!(current.document, PromiseDocument::None);
        assert_eq!(current.document_version, 0);
    }

    #[valtron_test]
    async fn updating_a_document_after_deadline_by_an_authorized_actor_triggers_timeout_and_rejects_the_update(
    ) {
        let mut driver = MemoryDocumentsDriver::new();
        let dsl = PromiseDocumentsDsl::new(&mut driver);
        let deadline = dsl.driver.now_ms() + 5_000;

        let p_name = dsl.root_alias("deadline_taskless_doc");
        let taskless = dsl
            .driver
            .create_promise(
                ActorRole::Requester,
                PromiseDocumentsDsl::<MemoryDocumentsDriver>::root_promise_req(
                    &p_name,
                    Some(deadline),
                    PromiseDocument::None,
                ),
            )
            .await
            .expect("create taskless")
            .into_promise();

        let t_name = dsl.root_alias("deadline_task_doc");
        let task_promise = dsl
            .driver
            .create_task(
                ActorRole::Requester,
                PromiseDocumentsDsl::<MemoryDocumentsDriver>::root_task_req(
                    &t_name,
                    Some(deadline),
                    PromiseDocument::None,
                ),
            )
            .await
            .expect("create task")
            .into_promise();
        let locked = dsl
            .driver
            .lock_task(
                ActorRole::WorkerA,
                LockTaskRequest {
                    promise_id: task_promise.id,
                    lease_duration_ms: 10_000,
                },
            )
            .await
            .expect("lock task");
        let fence = locked.task.as_ref().expect("task").fence;

        // Advance server clock past deadline.
        dsl.driver.advance_ms(5_000);

        let err_p = dsl
            .driver
            .update_document_signed(dsl.driver.sign_update_document(
                ActorRole::Requester,
                UpdateDocumentRequest {
                    promise_id: taskless.id,
                    expected_fence: None,
                    expected_document_version: 0,
                    document: PromiseDocumentsDsl::<MemoryDocumentsDriver>::inline_doc(
                        b"late",
                        "text/plain",
                    ),
                },
            ))
            .await
            .expect_err("authorized update after deadline must time out");
        assert_eq!(err_p, PromiseStoreError::DeadlineExpired);
        let stored_p = dsl
            .driver
            .get_by_id(taskless.id)
            .await
            .expect("get")
            .expect("exists");
        assert_eq!(stored_p.status, PromiseStatus::RejectedTimeout);
        assert_eq!(stored_p.document, PromiseDocument::None);
        assert_eq!(stored_p.document_version, 0);

        let err_t = dsl
            .driver
            .update_document_signed(dsl.driver.sign_update_document(
                ActorRole::WorkerA,
                UpdateDocumentRequest {
                    promise_id: task_promise.id,
                    expected_fence: Some(fence),
                    expected_document_version: 0,
                    document: PromiseDocumentsDsl::<MemoryDocumentsDriver>::inline_doc(
                        b"late",
                        "text/plain",
                    ),
                },
            ))
            .await
            .expect_err("authorized task update after deadline must time out");
        assert_eq!(err_t, PromiseStoreError::DeadlineExpired);
        let stored_t = dsl
            .driver
            .get_by_id(task_promise.id)
            .await
            .expect("get")
            .expect("exists");
        assert_eq!(stored_t.status, PromiseStatus::RejectedTimeout);
        assert_eq!(
            stored_t.task.as_ref().expect("task").status,
            TaskStatus::Expired
        );
        assert_eq!(stored_t.document, PromiseDocument::None);
        assert_eq!(stored_t.document_version, 0);
    }

    #[valtron_test]
    async fn settled_promise_past_deadline_returns_already_settled_with_existing_promise_instead_of_timing_out(
    ) {
        let mut driver = MemoryDocumentsDriver::new();
        let dsl = PromiseDocumentsDsl::new(&mut driver);
        let deadline = dsl.driver.now_ms() + 5_000;

        // Taskless settled promise past deadline.
        let p_name = dsl.root_alias("settled_past_deadline_p");
        let p = dsl
            .driver
            .create_promise(
                ActorRole::Requester,
                PromiseDocumentsDsl::<MemoryDocumentsDriver>::root_promise_req(
                    &p_name,
                    Some(deadline),
                    PromiseDocumentsDsl::<MemoryDocumentsDriver>::inline_doc(
                        b"final-doc",
                        "text/plain",
                    ),
                ),
            )
            .await
            .expect("create")
            .into_promise();
        let settled_p = dsl
            .driver
            .settle_promise(
                ActorRole::Requester,
                SettlePromiseRequest {
                    promise_id: p.id,
                    version: DEFAULT_VERSION.to_owned(),
                    status: PromiseStatus::Resolved,
                    result: Some(PromisePayload::binary(b"ok")),
                },
            )
            .await
            .expect("settle promise");

        // Task-backed settled promise past deadline.
        let t_name = dsl.root_alias("settled_past_deadline_t");
        let t = dsl
            .driver
            .create_task(
                ActorRole::Requester,
                PromiseDocumentsDsl::<MemoryDocumentsDriver>::root_task_req(
                    &t_name,
                    Some(deadline),
                    PromiseDocumentsDsl::<MemoryDocumentsDriver>::inline_doc(
                        b"task-final-doc",
                        "text/plain",
                    ),
                ),
            )
            .await
            .expect("create task")
            .into_promise();
        let locked = dsl
            .driver
            .lock_task(
                ActorRole::WorkerA,
                LockTaskRequest {
                    promise_id: t.id,
                    lease_duration_ms: DEFAULT_LEASE_MS,
                },
            )
            .await
            .expect("lock");
        let fence = locked.task.as_ref().expect("task").fence;
        let settled_t = dsl
            .driver
            .settle_task(
                ActorRole::WorkerA,
                SettleTaskRequest {
                    promise_id: t.id,
                    fence,
                    version: DEFAULT_VERSION.to_owned(),
                    status: TaskStatus::Fulfilled,
                    result: Some(PromisePayload::binary(b"done")),
                },
            )
            .await
            .expect("settle task");

        // Advance past deadline.
        dsl.driver.advance_ms(10_000);

        let err_p = dsl
            .driver
            .update_document_signed(dsl.driver.sign_update_document(
                ActorRole::Requester,
                UpdateDocumentRequest {
                    promise_id: p.id,
                    expected_fence: None,
                    expected_document_version: 0,
                    document: PromiseDocument::None,
                },
            ))
            .await
            .expect_err("settled taskless promise must return AlreadySettled");
        assert_eq!(
            err_p,
            PromiseStoreError::AlreadySettled(Box::new(settled_p))
        );

        let err_t = dsl
            .driver
            .update_document_signed(dsl.driver.sign_update_document(
                ActorRole::WorkerA,
                UpdateDocumentRequest {
                    promise_id: t.id,
                    expected_fence: Some(fence),
                    expected_document_version: 0,
                    document: PromiseDocument::None,
                },
            ))
            .await
            .expect_err("settled task promise must return AlreadySettled");
        assert_eq!(
            err_t,
            PromiseStoreError::AlreadySettled(Box::new(settled_t))
        );
    }

    #[valtron_test]
    async fn invalid_signature_on_update_document_fails_before_any_state_check() {
        let mut driver = MemoryDocumentsDriver::new();
        let dsl = PromiseDocumentsDsl::new(&mut driver);
        let deadline = dsl.future_deadline();
        let name = dsl.root_alias("forged_update_doc");

        let created = dsl
            .driver
            .create_promise(
                ActorRole::Requester,
                PromiseDocumentsDsl::<MemoryDocumentsDriver>::root_promise_req(
                    &name,
                    Some(deadline),
                    PromiseDocument::None,
                ),
            )
            .await
            .expect("create")
            .into_promise();

        let err = dsl
            .driver
            .update_document_forged(
                ActorRole::Requester,
                ActorRole::WorkerB,
                UpdateDocumentRequest {
                    promise_id: created.id,
                    expected_fence: None,
                    expected_document_version: 0,
                    document: PromiseDocumentsDsl::<MemoryDocumentsDriver>::inline_doc(
                        b"forged",
                        "text/plain",
                    ),
                },
            )
            .await
            .expect_err("forged signature must fail before any state check");
        assert_eq!(err, PromiseStoreError::InvalidSignature);

        let current = dsl
            .driver
            .get_by_id(created.id)
            .await
            .expect("get_by_id")
            .expect("promise exists");
        assert_eq!(current, created);
    }
}
