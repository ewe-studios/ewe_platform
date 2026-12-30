//! Executable specification for Story 2 Feature 01: Attached documents on promises.
//!
//! Structure:
//! - [`PromiseDocumentsProtocol`] defines the typed domain boundary with no business assertions.
//! - [`MemoryDocumentsDriver`] adapts [`MemoryPromiseStore`] via [`PromiseFixture`].
//! - [`PromiseDocumentsDsl`] owns aliases, role defaults, step ordering, and all assertions.
//! - [`PromiseDocumentsSpec`] runs all 17 feature scenarios matching `01-attached-documents.md`.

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
    fn configure(&mut self, config: PromiseConfig);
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

impl Default for MemoryDocumentsDriver {
    fn default() -> Self {
        Self::new()
    }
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
    promises: BTreeMap<String, Promise>,
    outcomes: BTreeMap<String, CreateOutcome>,
    signed_update: Option<SignedRequest<UpdateDocumentRequest>>,
    last_error: Option<PromiseStoreError>,
    saved_errors: BTreeMap<String, PromiseStoreError>,
    saved_fences: BTreeMap<String, u64>,
    saved_documents: BTreeMap<String, PromiseDocument>,
    invalid_doc_outcomes: Vec<(
        String,
        bool,
        String,
        PromiseStoreError,
        String,
        PromiseStoreError,
    )>,
}

impl<'a, D: PromiseDocumentsProtocol> PromiseDocumentsDsl<'a, D> {
    fn new(driver: &'a mut D) -> Self {
        Self {
            driver,
            aliases: CachedAlias::with_generator(ALIAS_GENERATOR.clone()),
            promises: BTreeMap::new(),
            outcomes: BTreeMap::new(),
            signed_update: None,
            last_error: None,
            saved_errors: BTreeMap::new(),
            saved_fences: BTreeMap::new(),
            saved_documents: BTreeMap::new(),
            invalid_doc_outcomes: Vec::new(),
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

    fn stored(&self, label: &str) -> &Promise {
        self.promises
            .get(label)
            .unwrap_or_else(|| panic!("expected stored promise `{label}`"))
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
            start_at: None,
            deadline,
            document,
            quarantine_policy: None,
            ancestry_group_id: None,
            awaiting_trigger: false,
            scope: None,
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
            start_at: None,
            deadline,
            document,
            retry_policy: None,
            quarantine_policy: None,
            ancestry_group_id: None,
            awaiting_trigger: false,
            scope: None,
        }
    }

    // -------------------------------------------------------------------------
    // Given steps
    // -------------------------------------------------------------------------

    fn given_the_durable_store_is_ready(&mut self) {
        assert!(self.driver.now_ms() > 0 || self.driver.now_ms() == 0);
    }

    fn given_store_with_small_document_limits(&mut self, max_blob: usize, max_meta: usize) {
        let config = PromiseConfig::default()
            .with_max_document_blob_bytes(max_blob)
            .with_max_document_metadata_bytes(max_meta);
        self.driver.configure(config);
    }

    fn given_clock_advanced_by(&mut self, delta_ms: u64) {
        self.driver.advance_ms(delta_ms);
    }

    async fn given_a_pending_taskless_promise_without_document(
        &mut self,
        label: &str,
        deadline_offset_ms: u64,
    ) {
        let name = self.root_alias(label);
        let deadline = self.driver.now_ms() + deadline_offset_ms;
        let promise = self
            .driver
            .create_promise(
                ActorRole::Requester,
                Self::root_promise_req(&name, Some(deadline), PromiseDocument::None),
            )
            .await
            .expect("create taskless promise")
            .into_promise();
        assert_eq!(promise.document_version, 0);
        self.promises.insert(label.to_owned(), promise);
    }

    async fn given_a_pending_taskless_promise_with_inline_document(
        &mut self,
        label: &str,
        blob: &[u8],
        content_type: &str,
    ) {
        let name = self.root_alias(label);
        let deadline = self.future_deadline();
        let outcome = self
            .driver
            .create_promise(
                ActorRole::Requester,
                Self::root_promise_req(&name, Some(deadline), Self::inline_doc(blob, content_type)),
            )
            .await
            .expect("first create must succeed");
        assert!(outcome.is_created());
        self.promises
            .insert(label.to_owned(), outcome.into_promise());
    }

    async fn given_a_locked_task_without_document(
        &mut self,
        label: &str,
        worker: ActorRole,
        deadline_offset_ms: u64,
    ) {
        let name = self.root_alias(label);
        let deadline = self.driver.now_ms() + deadline_offset_ms;
        let created = self
            .driver
            .create_task(
                ActorRole::Requester,
                Self::root_task_req(&name, Some(deadline), PromiseDocument::None),
            )
            .await
            .expect("create task")
            .into_promise();
        let locked = self
            .driver
            .lock_task(
                worker,
                LockTaskRequest {
                    promise_id: created.id,
                    lease_duration_ms: DEFAULT_LEASE_MS,
                },
            )
            .await
            .expect("lock task");
        let fence = locked.task.as_ref().expect("task").fence;
        self.saved_fences.insert(label.to_owned(), fence);
        self.promises.insert(label.to_owned(), locked);
    }

    async fn given_a_blocked_parent_task_with_live_lock(&mut self, parent_label: &str) {
        self.given_a_locked_task_without_document(
            parent_label,
            ActorRole::WorkerA,
            DEFAULT_DEADLINE_OFFSET_MS,
        )
        .await;
        let parent = self.stored(parent_label).clone();
        let fence = *self.saved_fences.get(parent_label).expect("parent fence");
        assert_eq!(fence, 1);
        let deadline = self.future_deadline();

        self.driver
            .create_promise(
                ActorRole::WorkerA,
                CreatePromiseRequest {
                    unique_name: format!("{}.child", parent.unique_name),
                    root_scope: parent.root_scope.clone(),
                    parent: Some(parent.id),
                    parent_fence: Some(fence),
                    detached: false,
                    action_name: DEFAULT_ACTION.to_owned(),
                    version: Some(DEFAULT_VERSION.to_owned()),
                    data: PromisePayload::binary(b"child"),
                    metadata: BTreeMap::new(),
                    start_at: None,
                    deadline: Some(deadline),
                    document: PromiseDocument::None,
                    quarantine_policy: None,
                    ancestry_group_id: None,
                    awaiting_trigger: false,
                    scope: None,
                },
            )
            .await
            .expect("create child promise");

        let blocked = self
            .driver
            .get_by_id(parent.id)
            .await
            .expect("get parent")
            .expect("parent exists");
        assert_eq!(
            blocked.task.as_ref().expect("task").status,
            TaskStatus::Blocked
        );
        self.promises.insert(parent_label.to_owned(), blocked);
    }

    async fn given_a_relocked_task_with_stale_and_current_fences(&mut self, label: &str) {
        self.given_a_locked_task_without_document(
            label,
            ActorRole::WorkerA,
            DEFAULT_DEADLINE_OFFSET_MS,
        )
        .await;
        let id = self.stored(label).id;
        let f1 = *self.saved_fences.get(label).expect("first fence");
        self.saved_fences.insert("stale".to_owned(), f1);

        self.driver
            .release_lock(
                ActorRole::WorkerA,
                ReleaseLockRequest {
                    promise_id: id,
                    fence: f1,
                },
            )
            .await
            .expect("release 1");

        let l2 = self
            .driver
            .lock_task(
                ActorRole::WorkerA,
                LockTaskRequest {
                    promise_id: id,
                    lease_duration_ms: DEFAULT_LEASE_MS,
                },
            )
            .await
            .expect("lock 2");
        let current_fence = l2.task.as_ref().expect("task").fence;
        assert!(current_fence > f1);
        self.saved_fences
            .insert("current".to_owned(), current_fence);
        self.promises.insert(label.to_owned(), l2);
    }

    async fn given_settled_taskless_and_task_promises_with_documents(&mut self) {
        let deadline = self.driver.now_ms() + 5_000;

        let p_name = self.root_alias("settled_past_deadline_p");
        let p = self
            .driver
            .create_promise(
                ActorRole::Requester,
                Self::root_promise_req(
                    &p_name,
                    Some(deadline),
                    Self::inline_doc(b"final-doc", "text/plain"),
                ),
            )
            .await
            .expect("create")
            .into_promise();
        let settled_p = self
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
        self.promises.insert("settled_p".to_owned(), settled_p);

        let t_name = self.root_alias("settled_past_deadline_t");
        let t = self
            .driver
            .create_task(
                ActorRole::Requester,
                Self::root_task_req(
                    &t_name,
                    Some(deadline),
                    Self::inline_doc(b"task-final-doc", "text/plain"),
                ),
            )
            .await
            .expect("create task")
            .into_promise();
        let locked = self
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
        self.saved_fences.insert("settled_t".to_owned(), fence);
        let settled_t = self
            .driver
            .settle_task(
                ActorRole::WorkerA,
                SettleTaskRequest {
                    promise_id: t.id,
                    fence,
                    version: DEFAULT_VERSION.to_owned(),
                    status: TaskStatus::Fulfilled,
                    result: Some(PromisePayload::binary(b"done")),
                    retryable: false,
                },
            )
            .await
            .expect("settle task");
        self.promises.insert("settled_t".to_owned(), settled_t);
    }

    // -------------------------------------------------------------------------
    // When steps
    // -------------------------------------------------------------------------

    async fn when_creating_promise_and_task_without_documents(&mut self) {
        let deadline = self.future_deadline();
        let p_name = self.root_alias("no_doc_promise");
        let created_p = self
            .driver
            .create_promise(
                ActorRole::Requester,
                Self::root_promise_req(&p_name, Some(deadline), PromiseDocument::None),
            )
            .await
            .expect("taskless promise without document must create");
        self.outcomes.insert("p".to_owned(), created_p);

        let t_name = self.root_alias("no_doc_task");
        let created_t = self
            .driver
            .create_task(
                ActorRole::Requester,
                Self::root_task_req(&t_name, Some(deadline), PromiseDocument::None),
            )
            .await
            .expect("task without document must create");
        self.outcomes.insert("t".to_owned(), created_t);
    }

    async fn when_creating_promise_with_inline_json_without_hash(&mut self) {
        let deadline = self.future_deadline();
        let name = self.root_alias("inline_auto_hash");
        let bytes = br#"{"order":42}"#;
        let mut attrs = BTreeMap::new();
        attrs.insert("source".to_owned(), "checkout".to_owned());
        let doc = PromiseDocument::Inline {
            blob: bytes.to_vec(),
            metadata: DocumentMetadata {
                content_type: "application/json".to_owned(),
                byte_length: u64::try_from(bytes.len()).unwrap_or(u64::MAX),
                content_hash: None,
                storage_uri: None,
                attributes: attrs,
            },
        };
        let outcome = self
            .driver
            .create_promise(
                ActorRole::Requester,
                Self::root_promise_req(&name, Some(deadline), doc),
            )
            .await
            .expect("inline document creation must succeed");
        self.outcomes.insert("inline".to_owned(), outcome);
    }

    async fn when_creating_promise_with_empty_inline_document(&mut self) {
        let deadline = self.future_deadline();
        let name = self.root_alias("inline_empty");
        let outcome = self
            .driver
            .create_promise(
                ActorRole::Requester,
                Self::root_promise_req(
                    &name,
                    Some(deadline),
                    Self::inline_doc(b"", "application/octet-stream"),
                ),
            )
            .await
            .expect("zero-byte inline document must succeed");
        self.outcomes.insert("empty_inline".to_owned(), outcome);
    }

    async fn when_creating_inline_promises_with_mismatched_and_matching_hashes(&mut self) {
        let deadline = self.future_deadline();
        let bad_name = self.root_alias("inline_bad_hash");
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
        let err = self
            .driver
            .create_promise(
                ActorRole::Requester,
                Self::root_promise_req(&bad_name, Some(deadline), bad_doc),
            )
            .await
            .expect_err("mismatched content_hash must fail");
        assert!(
            matches!(err, PromiseStoreError::InvalidDocument { .. }),
            "expected InvalidDocument, got {err:?}"
        );
        self.then_nothing_stored_for(&bad_name).await;

        let good_name = self.root_alias("inline_good_hash");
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
        let created = self
            .driver
            .create_promise(
                ActorRole::Requester,
                Self::root_promise_req(&good_name, Some(deadline), good_doc.clone()),
            )
            .await
            .expect("matching content_hash must succeed");
        self.saved_documents.insert("good_doc".to_owned(), good_doc);
        self.outcomes.insert("good_hash".to_owned(), created);
    }

    async fn when_creating_promise_with_external_document(&mut self) {
        let deadline = self.future_deadline();
        let name = self.root_alias("external_doc");
        let mut attrs = BTreeMap::new();
        attrs.insert("bucket".to_owned(), "artifacts".to_owned());
        let expected_meta = DocumentMetadata {
            content_type: "application/pdf".to_owned(),
            byte_length: 204_800,
            content_hash: Some(Blake3Hasher::hash_bytes(b"external-object")),
            storage_uri: Some("cas://blake3/deadbeef".to_owned()),
            attributes: attrs,
        };
        let doc = PromiseDocument::External(expected_meta);
        let outcome = self
            .driver
            .create_promise(
                ActorRole::Requester,
                Self::root_promise_req(&name, Some(deadline), doc.clone()),
            )
            .await
            .expect("external document creation must succeed");
        self.saved_documents.insert("external".to_owned(), doc);
        self.outcomes.insert("external".to_owned(), outcome);
    }

    async fn when_creating_past_deadline_promise_with_inline_document(&mut self) {
        let past_deadline = self.driver.now_ms() - 1;
        let name = self.root_alias("past_deadline_doc");
        let bytes = b"already-done";
        let created = self
            .driver
            .create_promise(
                ActorRole::Requester,
                Self::root_promise_req(
                    &name,
                    Some(past_deadline),
                    Self::inline_doc(bytes, "text/plain"),
                ),
            )
            .await
            .expect("past-deadline taskless promise must succeed in Resolved state")
            .into_promise();
        self.promises.insert("past".to_owned(), created);
    }

    async fn when_another_caller_replays_create_with_different_document(&mut self, label: &str) {
        let stored = self.stored(label).clone();
        let deadline = self.future_deadline();
        let different_doc = Self::external_doc("cas://other", "application/octet-stream", 999);
        let replay = self
            .driver
            .create_promise(
                ActorRole::UnrelatedCaller,
                Self::root_promise_req(&stored.unique_name, Some(deadline), different_doc),
            )
            .await
            .expect("duplicate create with different document must return Existing");
        self.outcomes.insert("replay".to_owned(), replay);
    }

    async fn when_requester_updates_document_through_inline_external_and_none(
        &mut self,
        label: &str,
    ) {
        let id = self.stored(label).id;

        let v1_req = self.driver.sign_update_document(
            ActorRole::Requester,
            UpdateDocumentRequest {
                promise_id: id,
                expected_fence: None,
                expected_document_version: 0,
                document: Self::inline_doc(b"step-1", "application/octet-stream"),
            },
        );
        let v1 = self
            .driver
            .update_document_signed(v1_req)
            .await
            .expect("v0 -> v1 Inline update must succeed");
        self.promises.insert("v1".to_owned(), v1);

        let external = Self::external_doc("cas://step-2", "application/json", 512);
        self.saved_documents
            .insert("v2_external".to_owned(), external.clone());
        let v2_req = self.driver.sign_update_document(
            ActorRole::Requester,
            UpdateDocumentRequest {
                promise_id: id,
                expected_fence: None,
                expected_document_version: 1,
                document: external,
            },
        );
        let v2 = self
            .driver
            .update_document_signed(v2_req)
            .await
            .expect("v1 -> v2 External update must succeed");
        self.promises.insert("v2".to_owned(), v2);

        let v3_req = self.driver.sign_update_document(
            ActorRole::Requester,
            UpdateDocumentRequest {
                promise_id: id,
                expected_fence: None,
                expected_document_version: 2,
                document: PromiseDocument::None,
            },
        );
        let v3 = self
            .driver
            .update_document_signed(v3_req)
            .await
            .expect("v2 -> v3 None clear must succeed");
        self.promises.insert("v3".to_owned(), v3);
    }

    async fn when_requester_applies_and_replays_signed_v0_update(&mut self, label: &str) {
        let id = self.stored(label).id;
        let signed_v0 = self.driver.sign_update_document(
            ActorRole::Requester,
            UpdateDocumentRequest {
                promise_id: id,
                expected_fence: None,
                expected_document_version: 0,
                document: Self::inline_doc(b"first", "text/plain"),
            },
        );
        let updated = self
            .driver
            .update_document_signed(signed_v0.clone())
            .await
            .expect("first update must succeed");
        self.promises.insert("updated".to_owned(), updated);
        self.signed_update = Some(signed_v0.clone());

        let err = self
            .driver
            .update_document_signed(signed_v0)
            .await
            .expect_err("replayed signed request with stale version must fail");
        self.last_error = Some(err);
    }

    async fn when_unrelated_caller_attempts_update_after_deadline(&mut self, label: &str) {
        let id = self.stored(label).id;
        self.driver.advance_ms(2_000);
        let signed = self.driver.sign_update_document(
            ActorRole::UnrelatedCaller,
            UpdateDocumentRequest {
                promise_id: id,
                expected_fence: None,
                expected_document_version: 0,
                document: Self::inline_doc(b"intruder", "text/plain"),
            },
        );
        let err = self
            .driver
            .update_document_signed(signed)
            .await
            .expect_err("non-requester must be rejected");
        self.last_error = Some(err);
    }

    async fn when_owning_worker_updates_task_document_inline(&mut self, label: &str) {
        let id = self.stored(label).id;
        let fence = *self.saved_fences.get(label).expect("fence");
        let signed = self.driver.sign_update_document(
            ActorRole::WorkerA,
            UpdateDocumentRequest {
                promise_id: id,
                expected_fence: Some(fence),
                expected_document_version: 0,
                document: Self::inline_doc(b"worker-output", "text/plain"),
            },
        );
        let updated = self
            .driver
            .update_document_signed(signed)
            .await
            .expect("owning locked worker must update document");
        self.promises.insert("updated".to_owned(), updated);
    }

    async fn when_owning_worker_updates_blocked_parent_document_external(&mut self, label: &str) {
        let id = self.stored(label).id;
        let fence = *self.saved_fences.get(label).expect("fence");
        let signed = self.driver.sign_update_document(
            ActorRole::WorkerA,
            UpdateDocumentRequest {
                promise_id: id,
                expected_fence: Some(fence),
                expected_document_version: 0,
                document: Self::external_doc("cas://checkpoint-1", "application/json", 256),
            },
        );
        let updated = self
            .driver
            .update_document_signed(signed)
            .await
            .expect("owning worker must update document while parent is Blocked");
        self.promises.insert("updated".to_owned(), updated);
    }

    async fn when_unauthorized_and_stale_actors_attempt_task_document_updates(
        &mut self,
        label: &str,
    ) {
        let id = self.stored(label).id;
        let stale_fence = *self.saved_fences.get("stale").expect("stale fence");
        let current_fence = *self.saved_fences.get("current").expect("current fence");
        let candidate = Self::inline_doc(b"nope", "text/plain");

        let err_wrong_worker = self
            .driver
            .update_document_signed(self.driver.sign_update_document(
                ActorRole::WorkerB,
                UpdateDocumentRequest {
                    promise_id: id,
                    expected_fence: Some(current_fence),
                    expected_document_version: 0,
                    document: candidate.clone(),
                },
            ))
            .await
            .expect_err("wrong worker must fail");
        self.saved_errors
            .insert("wrong_worker".to_owned(), err_wrong_worker);

        let err_stale_fence = self
            .driver
            .update_document_signed(self.driver.sign_update_document(
                ActorRole::WorkerA,
                UpdateDocumentRequest {
                    promise_id: id,
                    expected_fence: Some(stale_fence),
                    expected_document_version: 0,
                    document: candidate.clone(),
                },
            ))
            .await
            .expect_err("stale fence must fail");
        self.saved_errors
            .insert("stale_fence".to_owned(), err_stale_fence);

        let err_missing_fence = self
            .driver
            .update_document_signed(self.driver.sign_update_document(
                ActorRole::WorkerA,
                UpdateDocumentRequest {
                    promise_id: id,
                    expected_fence: None,
                    expected_document_version: 0,
                    document: candidate.clone(),
                },
            ))
            .await
            .expect_err("missing expected_fence on task-backed promise must fail");
        self.saved_errors
            .insert("missing_fence".to_owned(), err_missing_fence);

        let err_requester = self
            .driver
            .update_document_signed(self.driver.sign_update_document(
                ActorRole::Requester,
                UpdateDocumentRequest {
                    promise_id: id,
                    expected_fence: Some(current_fence),
                    expected_document_version: 0,
                    document: candidate.clone(),
                },
            ))
            .await
            .expect_err("requester must not update task-backed promise document");
        self.saved_errors
            .insert("requester".to_owned(), err_requester);

        self.driver
            .advance_ms(u64::try_from(DEFAULT_LEASE_MS).unwrap_or(10_000) + 1);
        let err_expired = self
            .driver
            .update_document_signed(self.driver.sign_update_document(
                ActorRole::WorkerA,
                UpdateDocumentRequest {
                    promise_id: id,
                    expected_fence: Some(current_fence),
                    expected_document_version: 0,
                    document: candidate,
                },
            ))
            .await
            .expect_err("expired-lease worker must fail");
        self.saved_errors.insert("expired".to_owned(), err_expired);
    }

    async fn when_authorized_actors_update_overdue_taskless_and_task_promises(&mut self) {
        self.driver.advance_ms(5_000);
        let taskless_id = self.stored("overdue_p").id;
        let task_id = self.stored("overdue_t").id;
        let fence = *self.saved_fences.get("overdue_t").expect("fence");

        let err_p = self
            .driver
            .update_document_signed(self.driver.sign_update_document(
                ActorRole::Requester,
                UpdateDocumentRequest {
                    promise_id: taskless_id,
                    expected_fence: None,
                    expected_document_version: 0,
                    document: Self::inline_doc(b"late", "text/plain"),
                },
            ))
            .await
            .expect_err("authorized update after deadline must time out");
        self.saved_errors.insert("overdue_p".to_owned(), err_p);

        let err_t = self
            .driver
            .update_document_signed(self.driver.sign_update_document(
                ActorRole::WorkerA,
                UpdateDocumentRequest {
                    promise_id: task_id,
                    expected_fence: Some(fence),
                    expected_document_version: 0,
                    document: Self::inline_doc(b"late", "text/plain"),
                },
            ))
            .await
            .expect_err("authorized task update after deadline must time out");
        self.saved_errors.insert("overdue_t".to_owned(), err_t);
    }

    async fn when_updating_settled_promises_past_deadline(&mut self) {
        self.driver.advance_ms(10_000);
        let p_id = self.stored("settled_p").id;
        let t_id = self.stored("settled_t").id;
        let fence = *self.saved_fences.get("settled_t").expect("fence");

        let err_p = self
            .driver
            .update_document_signed(self.driver.sign_update_document(
                ActorRole::Requester,
                UpdateDocumentRequest {
                    promise_id: p_id,
                    expected_fence: None,
                    expected_document_version: 0,
                    document: PromiseDocument::None,
                },
            ))
            .await
            .expect_err("settled taskless promise must return AlreadySettled");
        self.saved_errors.insert("settled_p".to_owned(), err_p);

        let err_t = self
            .driver
            .update_document_signed(self.driver.sign_update_document(
                ActorRole::WorkerA,
                UpdateDocumentRequest {
                    promise_id: t_id,
                    expected_fence: Some(fence),
                    expected_document_version: 0,
                    document: PromiseDocument::None,
                },
            ))
            .await
            .expect_err("settled task promise must return AlreadySettled");
        self.saved_errors.insert("settled_t".to_owned(), err_t);
    }

    async fn when_forged_actor_attempts_update_document(&mut self, label: &str) {
        let id = self.stored(label).id;
        let err = self
            .driver
            .update_document_forged(
                ActorRole::Requester,
                ActorRole::WorkerB,
                UpdateDocumentRequest {
                    promise_id: id,
                    expected_fence: None,
                    expected_document_version: 0,
                    document: Self::inline_doc(b"forged", "text/plain"),
                },
            )
            .await
            .expect_err("forged signature must fail before any state check");
        self.last_error = Some(err);
    }

    // -------------------------------------------------------------------------
    // Then steps
    // -------------------------------------------------------------------------

    fn then_both_have_none_document_at_version_zero(&self) {
        let created_p = self.outcomes.get("p").expect("p");
        assert!(created_p.is_created());
        assert_eq!(created_p.promise().document, PromiseDocument::None);
        assert_eq!(created_p.promise().document_version, 0);

        let created_t = self.outcomes.get("t").expect("t");
        assert!(created_t.is_created());
        assert_eq!(created_t.promise().document, PromiseDocument::None);
        assert_eq!(created_t.promise().document_version, 0);
    }

    fn then_inline_json_document_has_computed_blake3_hash(&self) {
        let outcome = self.outcomes.get("inline").expect("inline");
        assert!(outcome.is_created());
        let promise = outcome.promise();
        let bytes = br#"{"order":42}"#;
        let expected_hash = Blake3Hasher::hash_bytes(bytes);
        let mut attrs = BTreeMap::new();
        attrs.insert("source".to_owned(), "checkout".to_owned());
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

    fn then_empty_inline_document_has_zero_length_and_empty_hash(&self) {
        let promise = self.outcomes.get("empty_inline").expect("empty").promise();
        let empty_hash = Blake3Hasher::hash_bytes(b"");
        assert_eq!(promise.document_version, 0);
        match &promise.document {
            PromiseDocument::Inline { blob, metadata } => {
                assert_eq!(blob.as_slice(), [] as [u8; 0]);
                assert_eq!(metadata.byte_length, 0);
                assert_eq!(metadata.content_hash, Some(empty_hash));
            }
            other => panic!("expected Inline document, got {other:?}"),
        }
    }

    fn then_matching_inline_hash_creation_preserved_document(&self) {
        let created = self.outcomes.get("good_hash").expect("good_hash");
        let good_doc = self.saved_documents.get("good_doc").expect("good_doc");
        assert_eq!(&created.promise().document, good_doc);
    }

    fn then_external_document_stored_metadata_at_version_zero(&self) {
        let outcome = self.outcomes.get("external").expect("external");
        let expected = self.saved_documents.get("external").expect("external doc");
        assert_eq!(outcome.promise().document_version, 0);
        assert_eq!(&outcome.promise().document, expected);
    }

    fn invalid_document_cases() -> Vec<(&'static str, PromiseDocument, bool)> {
        let mut huge_attrs = BTreeMap::new();
        huge_attrs.insert("oversized".to_owned(), "x".repeat(256));

        vec![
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
            ("inline_empty_ct", Self::inline_doc(b"abc", ""), false),
            (
                "inline_whitespace_ct",
                Self::inline_doc(b"abc", "   \t "),
                false,
            ),
            (
                "inline_ctrl_ct",
                Self::inline_doc(b"abc", "text/plain\n"),
                false,
            ),
            (
                "inline_blob_too_large",
                Self::inline_doc(&[b'a'; 64], "text/plain"),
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
                Self::external_doc("   ", "text/plain", 10),
                false,
            ),
            (
                "external_ctrl_uri",
                Self::external_doc("cas://bad\r\nuri", "text/plain", 10),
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
        ]
    }

    async fn when_submitting_all_invalid_document_cases_for_promises_and_tasks(&mut self) {
        self.invalid_doc_outcomes.clear();
        let deadline = self.future_deadline();
        for (label, doc, is_size_limit) in Self::invalid_document_cases() {
            let p_name = self.root_alias(&format!("bad_p_{label}"));
            let p_err = self
                .driver
                .create_promise(
                    ActorRole::Requester,
                    Self::root_promise_req(&p_name, Some(deadline), doc.clone()),
                )
                .await
                .expect_err("invalid document on promise must fail");
            let t_name = self.root_alias(&format!("bad_t_{label}"));
            let t_err = self
                .driver
                .create_task(
                    ActorRole::Requester,
                    Self::root_task_req(&t_name, Some(deadline), doc),
                )
                .await
                .expect_err("invalid document on task must fail");
            self.invalid_doc_outcomes.push((
                label.to_owned(),
                is_size_limit,
                p_name,
                p_err,
                t_name,
                t_err,
            ));
        }
    }

    async fn then_all_invalid_document_cases_fail_atomically_for_promises_and_tasks(&self) {
        assert_ne!(self.invalid_doc_outcomes.len(), 0);
        for (label, is_size_limit, p_name, p_err, t_name, t_err) in &self.invalid_doc_outcomes {
            if *is_size_limit {
                assert!(
                    matches!(
                        p_err,
                        PromiseStoreError::InvalidDocument { .. }
                            | PromiseStoreError::LimitExceeded
                    ),
                    "case {label} promise expected document/limit error, got {p_err:?}"
                );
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
                    matches!(p_err, PromiseStoreError::InvalidDocument { .. }),
                    "case {label} promise expected InvalidDocument, got {p_err:?}"
                );
                assert!(
                    matches!(t_err, PromiseStoreError::InvalidDocument { .. }),
                    "case {label} task expected InvalidDocument, got {t_err:?}"
                );
            }
            self.then_nothing_stored_for(p_name).await;
            self.then_nothing_stored_for(t_name).await;
        }
    }

    async fn then_past_deadline_promise_is_resolved_with_immutable_document(&self) {
        let promise = self.stored("past").clone();
        let bytes = b"already-done";
        let expected_hash = Blake3Hasher::hash_bytes(bytes);
        assert_eq!(promise.status, PromiseStatus::Resolved);
        assert_eq!(promise.document_version, 0);
        match &promise.document {
            PromiseDocument::Inline { blob, metadata } => {
                assert_eq!(blob, bytes);
                assert_eq!(metadata.content_hash, Some(expected_hash));
            }
            other => panic!("expected Inline document, got {other:?}"),
        }

        let signed = self.driver.sign_update_document(
            ActorRole::Requester,
            UpdateDocumentRequest {
                promise_id: promise.id,
                expected_fence: None,
                expected_document_version: 0,
                document: PromiseDocument::None,
            },
        );
        let err = self
            .driver
            .update_document_signed(signed)
            .await
            .expect_err("settled promise must reject document updates");
        assert_eq!(err, PromiseStoreError::AlreadySettled(Box::new(promise)));
    }

    fn then_duplicate_create_returned_existing_with_original_document(&self, label: &str) {
        let stored = self.stored(label);
        let replay = self.outcomes.get("replay").expect("replay");
        assert!(replay.is_existing());
        assert_eq!(replay.promise(), stored);
    }

    fn then_document_transitioned_through_versions_one_two_and_three(&self) {
        let v1 = self.stored("v1");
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

        let v2 = self.stored("v2");
        assert_eq!(v2.document_version, 2);
        assert_eq!(
            &v2.document,
            self.saved_documents.get("v2_external").expect("v2 doc")
        );

        let v3 = self.stored("v3");
        assert_eq!(v3.document_version, 3);
        assert_eq!(v3.document, PromiseDocument::None);
    }

    async fn then_replayed_update_failed_with_version_conflict_leaving_v1_intact(&self) {
        let updated = self.stored("updated");
        assert_eq!(updated.document_version, 1);
        assert_eq!(
            self.last_error,
            Some(PromiseStoreError::DocumentVersionConflict {
                expected: 0,
                actual: 1,
            })
        );
        let current = self
            .driver
            .get_by_id(updated.id)
            .await
            .expect("get_by_id")
            .expect("promise exists");
        assert_eq!(&current, updated);
    }

    async fn then_non_requester_failed_with_not_owner_and_did_not_expire_promise(
        &self,
        label: &str,
    ) {
        assert_eq!(self.last_error, Some(PromiseStoreError::NotOwner));
        let current = self
            .driver
            .get_by_id(self.stored(label).id)
            .await
            .expect("get_by_id")
            .expect("promise exists");
        assert_eq!(current.status, PromiseStatus::Pending);
        assert_eq!(current.document, PromiseDocument::None);
        assert_eq!(current.document_version, 0);
    }

    fn then_locked_worker_update_incremented_document_version_without_changing_task(
        &self,
        label: &str,
    ) {
        let locked_task = self.stored(label).task.as_ref().expect("task");
        let updated = self.stored("updated");
        assert_eq!(updated.document_version, 1);
        assert_eq!(updated.task.as_ref().expect("task"), locked_task);
        match &updated.document {
            PromiseDocument::Inline { blob, .. } => assert_eq!(blob, b"worker-output"),
            other => panic!("expected Inline document, got {other:?}"),
        }
    }

    fn then_blocked_parent_update_preserved_blocked_status_fence_and_owner(&self, label: &str) {
        let fence = *self.saved_fences.get(label).expect("fence");
        let updated = self.stored("updated");
        assert_eq!(updated.document_version, 1);
        let task = updated.task.as_ref().expect("task");
        assert_eq!(task.status, TaskStatus::Blocked);
        assert_eq!(task.fence, fence);
        assert_eq!(
            task.locked_by.as_ref(),
            Some(&self.driver.actor_public_key(ActorRole::WorkerA))
        );
    }

    async fn then_all_unauthorized_and_stale_task_document_updates_failed_unchanged(
        &self,
        label: &str,
    ) {
        assert_eq!(
            self.saved_errors.get("wrong_worker"),
            Some(&PromiseStoreError::NotOwner)
        );
        assert_eq!(
            self.saved_errors.get("stale_fence"),
            Some(&PromiseStoreError::FenceMismatch)
        );
        assert!(
            matches!(
                self.saved_errors.get("missing_fence"),
                Some(PromiseStoreError::FenceMismatch | PromiseStoreError::NotOwner)
            ),
            "expected FenceMismatch or NotOwner, got {:?}",
            self.saved_errors.get("missing_fence")
        );
        assert_eq!(
            self.saved_errors.get("requester"),
            Some(&PromiseStoreError::NotOwner)
        );
        assert_eq!(
            self.saved_errors.get("expired"),
            Some(&PromiseStoreError::LeaseExpired)
        );

        let current = self
            .driver
            .get_by_id(self.stored(label).id)
            .await
            .expect("get_by_id")
            .expect("promise exists");
        assert_eq!(current.document, PromiseDocument::None);
        assert_eq!(current.document_version, 0);
    }

    async fn then_both_overdue_promises_timed_out_without_mutating_documents(&self) {
        assert_eq!(
            self.saved_errors.get("overdue_p"),
            Some(&PromiseStoreError::DeadlineExpired)
        );
        let stored_p = self
            .driver
            .get_by_id(self.stored("overdue_p").id)
            .await
            .expect("get")
            .expect("exists");
        assert_eq!(stored_p.status, PromiseStatus::RejectedTimeout);
        assert_eq!(stored_p.document, PromiseDocument::None);
        assert_eq!(stored_p.document_version, 0);

        assert_eq!(
            self.saved_errors.get("overdue_t"),
            Some(&PromiseStoreError::DeadlineExpired)
        );
        let stored_t = self
            .driver
            .get_by_id(self.stored("overdue_t").id)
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

    fn then_both_settled_promises_returned_already_settled(&self) {
        let settled_p = self.stored("settled_p").clone();
        let settled_t = self.stored("settled_t").clone();
        assert_eq!(
            self.saved_errors.get("settled_p"),
            Some(&PromiseStoreError::AlreadySettled(Box::new(settled_p)))
        );
        assert_eq!(
            self.saved_errors.get("settled_t"),
            Some(&PromiseStoreError::AlreadySettled(Box::new(settled_t)))
        );
    }

    async fn then_forged_update_failed_with_invalid_signature_and_left_promise_unchanged(
        &self,
        label: &str,
    ) {
        assert_eq!(self.last_error, Some(PromiseStoreError::InvalidSignature));
        let created = self.stored(label);
        let current = self
            .driver
            .get_by_id(created.id)
            .await
            .expect("get_by_id")
            .expect("promise exists");
        assert_eq!(&current, created);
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

/// Async fixture owning one attached-documents protocol driver instance.
struct DocumentsFixture<D> {
    driver: D,
}

impl<D: Default + PromiseDocumentsProtocol> AsyncFixture for DocumentsFixture<D> {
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

/// Executable specification for Story 2 Feature 01: Attached documents on promises.
struct PromiseDocumentsSpec<'a, D: PromiseDocumentsProtocol> {
    dsl: PromiseDocumentsDsl<'a, D>,
}

impl<'a, D: PromiseDocumentsProtocol> Deref for PromiseDocumentsSpec<'a, D> {
    type Target = PromiseDocumentsDsl<'a, D>;

    fn deref(&self) -> &Self::Target {
        &self.dsl
    }
}

impl<D: PromiseDocumentsProtocol> DerefMut for PromiseDocumentsSpec<'_, D> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.dsl
    }
}

#[specification(tests = documents_cases, async_fixture)]
impl<'a, D> PromiseDocumentsSpec<'a, D>
where
    D: PromiseDocumentsProtocol,
{
    pub(crate) fn new(fixture: &'a mut DocumentsFixture<D>) -> Self {
        Self {
            dsl: PromiseDocumentsDsl::new(&mut fixture.driver),
        }
    }

    // -------------------------------------------------------------------------
    // Rule 1: Promises default to no document and support Inline and External
    // documents at creation (Scenarios 1..=8)
    // -------------------------------------------------------------------------

    #[scenario]
    #[valtron::test]
    pub async fn creating_a_promise_without_a_document_stores_none_at_document_version_zero(
        &mut self,
    ) {
        self.given_the_durable_store_is_ready();
        self.when_creating_promise_and_task_without_documents()
            .await;
        self.then_both_have_none_document_at_version_zero();
    }

    #[scenario]
    #[valtron::test]
    pub async fn creating_a_promise_with_an_inline_document_auto_computes_blake3_content_hash(
        &mut self,
    ) {
        self.given_the_durable_store_is_ready();
        self.when_creating_promise_with_inline_json_without_hash()
            .await;
        self.then_inline_json_document_has_computed_blake3_hash();
    }

    #[scenario]
    #[valtron::test]
    pub async fn creating_a_promise_with_a_zero_byte_inline_document_succeeds(&mut self) {
        self.given_the_durable_store_is_ready();
        self.when_creating_promise_with_empty_inline_document()
            .await;
        self.then_empty_inline_document_has_zero_length_and_empty_hash();
    }

    #[scenario]
    #[valtron::test]
    pub async fn creating_a_promise_with_an_inline_document_verifies_caller_supplied_content_hash(
        &mut self,
    ) {
        self.given_the_durable_store_is_ready();
        self.when_creating_inline_promises_with_mismatched_and_matching_hashes()
            .await;
        self.then_matching_inline_hash_creation_preserved_document();
    }

    #[scenario]
    #[valtron::test]
    pub async fn creating_a_promise_with_an_external_document_requires_nonempty_storage_uri_and_stores_no_blob(
        &mut self,
    ) {
        self.given_the_durable_store_is_ready();
        self.when_creating_promise_with_external_document().await;
        self.then_external_document_stored_metadata_at_version_zero();
    }

    #[scenario]
    #[valtron::test]
    pub async fn invalid_inline_or_external_metadata_fails_atomically_at_creation(&mut self) {
        self.given_store_with_small_document_limits(32, 128);
        self.when_submitting_all_invalid_document_cases_for_promises_and_tasks()
            .await;
        self.then_all_invalid_document_cases_fail_atomically_for_promises_and_tasks()
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn creating_a_past_deadline_taskless_promise_with_a_valid_document_persists_it_in_resolved_state(
        &mut self,
    ) {
        self.given_clock_advanced_by(5_000);
        self.when_creating_past_deadline_promise_with_inline_document()
            .await;
        self.then_past_deadline_promise_is_resolved_with_immutable_document()
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn duplicate_create_ignores_document_differences_and_returns_existing_with_current_document_unchanged(
        &mut self,
    ) {
        self.given_a_pending_taskless_promise_with_inline_document(
            "dup_create_doc",
            b"v1-doc",
            "text/plain",
        )
        .await;
        self.when_another_caller_replays_create_with_different_document("dup_create_doc")
            .await;
        self.then_duplicate_create_returned_existing_with_original_document("dup_create_doc");
    }

    // -------------------------------------------------------------------------
    // Rule 2: Document updates enforce actor authority, task lock fencing,
    // replay protection, deadline, and immutability (Scenarios 9..=17)
    // -------------------------------------------------------------------------

    #[scenario]
    #[valtron::test]
    pub async fn recorded_requester_updates_and_clears_the_document_on_a_pending_taskless_promise(
        &mut self,
    ) {
        self.given_a_pending_taskless_promise_without_document(
            "taskless_update_chain",
            DEFAULT_DEADLINE_OFFSET_MS,
        )
        .await;
        self.when_requester_updates_document_through_inline_external_and_none(
            "taskless_update_chain",
        )
        .await;
        self.then_document_transitioned_through_versions_one_two_and_three();
    }

    #[scenario]
    #[valtron::test]
    pub async fn replaying_an_older_signed_update_document_request_fails_on_document_version_mismatch(
        &mut self,
    ) {
        self.given_a_pending_taskless_promise_without_document(
            "replay_doc_version",
            DEFAULT_DEADLINE_OFFSET_MS,
        )
        .await;
        self.when_requester_applies_and_replays_signed_v0_update("replay_doc_version")
            .await;
        self.then_replayed_update_failed_with_version_conflict_leaving_v1_intact()
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn non_requester_cannot_update_the_document_on_a_taskless_promise_or_trigger_deadline_expiry(
        &mut self,
    ) {
        self.given_a_pending_taskless_promise_without_document(
            "unauth_taskless_past_deadline",
            1_000,
        )
        .await;
        self.when_unrelated_caller_attempts_update_after_deadline("unauth_taskless_past_deadline")
            .await;
        self.then_non_requester_failed_with_not_owner_and_did_not_expire_promise(
            "unauth_taskless_past_deadline",
        )
        .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn owning_locked_worker_updates_the_document_on_a_task_backed_promise_without_changing_task_fence(
        &mut self,
    ) {
        self.given_a_locked_task_without_document(
            "locked_worker_doc",
            ActorRole::WorkerA,
            DEFAULT_DEADLINE_OFFSET_MS,
        )
        .await;
        self.when_owning_worker_updates_task_document_inline("locked_worker_doc")
            .await;
        self.then_locked_worker_update_incremented_document_version_without_changing_task(
            "locked_worker_doc",
        );
    }

    #[scenario]
    #[valtron::test]
    pub async fn owning_worker_can_update_the_document_while_the_parent_task_is_blocked_with_an_unexpired_lock(
        &mut self,
    ) {
        self.given_a_blocked_parent_task_with_live_lock("blocked_parent_doc")
            .await;
        self.when_owning_worker_updates_blocked_parent_document_external("blocked_parent_doc")
            .await;
        self.then_blocked_parent_update_preserved_blocked_status_fence_and_owner(
            "blocked_parent_doc",
        );
    }

    #[scenario]
    #[valtron::test]
    pub async fn stale_fence_wrong_worker_missing_expected_fence_expired_lease_or_requester_cannot_update_a_task_backed_promise_document(
        &mut self,
    ) {
        self.given_a_relocked_task_with_stale_and_current_fences("task_doc_guards")
            .await;
        self.when_unauthorized_and_stale_actors_attempt_task_document_updates("task_doc_guards")
            .await;
        self.then_all_unauthorized_and_stale_task_document_updates_failed_unchanged(
            "task_doc_guards",
        )
        .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn updating_a_document_after_deadline_by_an_authorized_actor_triggers_timeout_and_rejects_the_update(
        &mut self,
    ) {
        self.given_a_pending_taskless_promise_without_document("overdue_p", 5_000)
            .await;
        self.given_a_locked_task_without_document("overdue_t", ActorRole::WorkerA, 5_000)
            .await;
        self.when_authorized_actors_update_overdue_taskless_and_task_promises()
            .await;
        self.then_both_overdue_promises_timed_out_without_mutating_documents()
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn settled_promise_past_deadline_returns_already_settled_with_existing_promise_instead_of_timing_out(
        &mut self,
    ) {
        self.given_settled_taskless_and_task_promises_with_documents()
            .await;
        self.when_updating_settled_promises_past_deadline().await;
        self.then_both_settled_promises_returned_already_settled();
    }

    #[scenario]
    #[valtron::test]
    pub async fn invalid_signature_on_update_document_fails_before_any_state_check(&mut self) {
        self.given_a_pending_taskless_promise_without_document(
            "forged_update_doc",
            DEFAULT_DEADLINE_OFFSET_MS,
        )
        .await;
        self.when_forged_actor_attempts_update_document("forged_update_doc")
            .await;
        self.then_forged_update_failed_with_invalid_signature_and_left_promise_unchanged(
            "forged_update_doc",
        )
        .await;
    }
}

type MemoryDocumentsFixture = DocumentsFixture<MemoryDocumentsDriver>;
documents_cases!(memory, MemoryDocumentsFixture);
