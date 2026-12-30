//! Executable specification for Story 1 Feature 02: Intent-scoped naming and lineage.
//!
//! Structure:
//! - [`PromiseNamingProtocol`] defines the typed domain boundary with no business assertions.
//! - [`MemoryNamingDriver`] adapts [`MemoryPromiseStore`] and [`DurablePromises`] via [`PromiseFixture`].
//! - [`PromiseNamingDsl`] owns aliases, role defaults, step ordering, and all assertions.
//! - [`PromiseNamingSpec`] runs all 32 feature scenarios against [`MemoryNamingDriver`].

use super::valtron;
use crate::infra::fixtures::promise_fixture::PromiseFixture;
use crate::infra::helpers::promise_signer::TestActorSigner;
use core::future::Future;
use core::ops::{Deref, DerefMut};
use core::pin::Pin;
use ewe_specs::{scenario, specification, AliasGenerator, AsyncFixture, CachedAlias};
use foundation_compact::crypto::{ActorPublicKey, ActorSigner};
use foundation_compact::rng::SysRng;
use foundation_compact::uuid::UuidV8;
use foundation_core::durable::promises::shared::{
    CanonicalSigningPayload, CompactId, CreateOutcome, CreatePromiseRequest, CreateTaskRequest,
    IntentKey, LockTaskRequest, MemoryPromiseStore, NameLimits, NameSegment, Promise,
    PromiseConfig, PromiseDocument, PromiseHandle, PromiseId, PromiseName, PromisePayload,
    PromiseStatus, PromiseStore, PromiseStoreError, SettlePromiseRequest, SettleTaskRequest,
    SignedRequest, TaskId, TaskStatus,
};
use foundation_core::durable::promises::valtron::{BoundCreateOutcome, DurablePromises};
use std::collections::BTreeMap;
use std::sync::Arc;

static ALIAS_GENERATOR: AliasGenerator<SysRng> = AliasGenerator::with_rng(SysRng);

const DEFAULT_LEASE_MS: i64 = 10_000;
const DEFAULT_DEADLINE_OFFSET_MS: u64 = 60_000;
const DEFAULT_ACTION: &str = "process_order";
const DEFAULT_VERSION: &str = "1.0.0";

type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// Named actor roles available in naming and lineage scenarios.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ActorRole {
    Requester,
    WorkerA,
    WorkerB,
    UnrelatedCaller,
}

/// Sample domain context implementing [`IntentKey`] for acceptance scenarios.
#[derive(Clone, Debug, PartialEq, Eq)]
struct PaymentIntent {
    account: String,
    amount_cents: u64,
}

impl IntentKey for PaymentIntent {
    fn write_intent_bytes(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(b"payment:");
        out.extend_from_slice(self.account.as_bytes());
        out.push(b':');
        out.extend_from_slice(&self.amount_cents.to_be_bytes());
    }
}

/// Protocol boundary for intent-scoped naming and store lineage operations.
trait PromiseNamingProtocol: Send + Sync {
    fn now_ms(&self) -> u64;
    fn name_limits(&self) -> NameLimits;
    fn configure_limits(&mut self, limits: NameLimits);
    fn reopen_with_limits(&mut self, limits: NameLimits);
    fn actor_public_key(&self, role: ActorRole) -> ActorPublicKey;
    fn durable_promises(&self) -> DurablePromises<MemoryPromiseStore>;

    fn sign_create_promise(
        &self,
        actor: ActorRole,
        req: CreatePromiseRequest,
    ) -> SignedRequest<CreatePromiseRequest>;

    fn sign_create_task(
        &self,
        actor: ActorRole,
        req: CreateTaskRequest,
    ) -> SignedRequest<CreateTaskRequest>;

    fn sign_lock_task(
        &self,
        actor: ActorRole,
        req: LockTaskRequest,
    ) -> SignedRequest<LockTaskRequest>;

    fn sign_settle_promise(
        &self,
        actor: ActorRole,
        req: SettlePromiseRequest,
    ) -> SignedRequest<SettlePromiseRequest>;

    fn sign_settle_task(
        &self,
        actor: ActorRole,
        req: SettleTaskRequest,
    ) -> SignedRequest<SettleTaskRequest>;

    fn create_promise(
        &self,
        actor: ActorRole,
        req: CreatePromiseRequest,
    ) -> BoxFuture<'_, Result<CreateOutcome, PromiseStoreError>>;

    fn create_promise_forged(
        &self,
        claimed_actor: ActorRole,
        actual_signer: ActorRole,
        req: CreatePromiseRequest,
    ) -> BoxFuture<'_, Result<CreateOutcome, PromiseStoreError>>;

    fn create_task(
        &self,
        actor: ActorRole,
        req: CreateTaskRequest,
    ) -> BoxFuture<'_, Result<CreateOutcome, PromiseStoreError>>;

    fn create_task_forged(
        &self,
        claimed_actor: ActorRole,
        actual_signer: ActorRole,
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
}

/// Protocol driver wired to [`MemoryPromiseStore`] via [`PromiseFixture`].
struct MemoryNamingDriver {
    fixture: PromiseFixture,
    store: Arc<MemoryPromiseStore>,
}

impl Default for MemoryNamingDriver {
    fn default() -> Self {
        Self::new()
    }
}

impl MemoryNamingDriver {
    fn new() -> Self {
        let fixture = PromiseFixture::new();
        let store = Arc::new(MemoryPromiseStore::new(
            &fixture.ctx,
            fixture.verifier.clone(),
            PromiseConfig::default(),
        ));
        Self { fixture, store }
    }

    fn set_limits(&mut self, limits: NameLimits) {
        self.store = Arc::new(
            MemoryPromiseStore::with_name_limits(
                &self.fixture.ctx,
                self.fixture.verifier.clone(),
                PromiseConfig::default(),
                limits,
            )
            .expect("valid NameLimits for driver"),
        );
    }

    fn reopen_store_with_limits(&mut self, limits: NameLimits) {
        let reopened = self
            .store
            .clone_with_name_limits(limits)
            .expect("valid NameLimits for reopened store");
        self.store = Arc::new(reopened);
    }

    fn make_durable_promises(&self) -> DurablePromises<MemoryPromiseStore> {
        DurablePromises::new(Arc::clone(&self.store), self.fixture.ctx.fork())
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

impl PromiseNamingProtocol for MemoryNamingDriver {
    fn now_ms(&self) -> u64 {
        self.fixture.now_ms()
    }

    fn name_limits(&self) -> NameLimits {
        self.store.name_limits()
    }

    fn configure_limits(&mut self, limits: NameLimits) {
        self.set_limits(limits);
    }

    fn reopen_with_limits(&mut self, limits: NameLimits) {
        self.reopen_store_with_limits(limits);
    }

    fn actor_public_key(&self, role: ActorRole) -> ActorPublicKey {
        self.signer(role).public_key().clone()
    }

    fn durable_promises(&self) -> DurablePromises<MemoryPromiseStore> {
        self.make_durable_promises()
    }

    fn sign_create_promise(
        &self,
        actor: ActorRole,
        req: CreatePromiseRequest,
    ) -> SignedRequest<CreatePromiseRequest> {
        self.sign(actor, req)
    }

    fn sign_create_task(
        &self,
        actor: ActorRole,
        req: CreateTaskRequest,
    ) -> SignedRequest<CreateTaskRequest> {
        self.sign(actor, req)
    }

    fn sign_lock_task(
        &self,
        actor: ActorRole,
        req: LockTaskRequest,
    ) -> SignedRequest<LockTaskRequest> {
        self.sign(actor, req)
    }

    fn sign_settle_promise(
        &self,
        actor: ActorRole,
        req: SettlePromiseRequest,
    ) -> SignedRequest<SettlePromiseRequest> {
        self.sign(actor, req)
    }

    fn sign_settle_task(
        &self,
        actor: ActorRole,
        req: SettleTaskRequest,
    ) -> SignedRequest<SettleTaskRequest> {
        self.sign(actor, req)
    }

    fn create_promise(
        &self,
        actor: ActorRole,
        req: CreatePromiseRequest,
    ) -> BoxFuture<'_, Result<CreateOutcome, PromiseStoreError>> {
        let signed = self.sign(actor, req);
        Box::pin(async move { self.store.create_promise(signed).await })
    }

    fn create_promise_forged(
        &self,
        claimed_actor: ActorRole,
        actual_signer: ActorRole,
        req: CreatePromiseRequest,
    ) -> BoxFuture<'_, Result<CreateOutcome, PromiseStoreError>> {
        let forged = self.forge(claimed_actor, actual_signer, req);
        Box::pin(async move { self.store.create_promise(forged).await })
    }

    fn create_task(
        &self,
        actor: ActorRole,
        req: CreateTaskRequest,
    ) -> BoxFuture<'_, Result<CreateOutcome, PromiseStoreError>> {
        let signed = self.sign(actor, req);
        Box::pin(async move { self.store.create_task(signed).await })
    }

    fn create_task_forged(
        &self,
        claimed_actor: ActorRole,
        actual_signer: ActorRole,
        req: CreateTaskRequest,
    ) -> BoxFuture<'_, Result<CreateOutcome, PromiseStoreError>> {
        let forged = self.forge(claimed_actor, actual_signer, req);
        Box::pin(async move { self.store.create_task(forged).await })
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
}

/// Domain-specific language (DSL) for intent-scoped naming and lineage scenarios.
struct PromiseNamingDsl<'a, D: PromiseNamingProtocol> {
    driver: &'a mut D,
    aliases: CachedAlias<SysRng>,
    records: BTreeMap<String, Promise>,
    attempted_names: BTreeMap<String, String>,
    parsed_names: BTreeMap<String, PromiseName>,
    custom_limits: Option<NameLimits>,
    last_outcome: Option<Result<CreateOutcome, PromiseStoreError>>,
    last_errors: Vec<PromiseStoreError>,
    saved_outcomes: BTreeMap<String, CreateOutcome>,
    saved_compact_ids: BTreeMap<String, CompactId>,
    saved_segments: BTreeMap<String, NameSegment>,
}

impl<'a, D: PromiseNamingProtocol> PromiseNamingDsl<'a, D> {
    fn new(driver: &'a mut D) -> Self {
        Self {
            driver,
            aliases: CachedAlias::with_generator(ALIAS_GENERATOR.clone()),
            records: BTreeMap::new(),
            attempted_names: BTreeMap::new(),
            parsed_names: BTreeMap::new(),
            custom_limits: None,
            last_outcome: None,
            last_errors: Vec::new(),
            saved_outcomes: BTreeMap::new(),
            saved_compact_ids: BTreeMap::new(),
            saved_segments: BTreeMap::new(),
        }
    }

    fn limits(&self) -> NameLimits {
        self.custom_limits
            .unwrap_or_else(|| self.driver.name_limits())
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

    fn stored(&self, alias: &str) -> &Promise {
        self.records
            .get(alias)
            .expect("scenario alias must exist in DSL record cache")
    }

    // -------------------------------------------------------------------------
    // Given steps
    // -------------------------------------------------------------------------

    fn given_default_name_limits(&mut self) {
        let limits = self.driver.name_limits();
        assert_eq!(limits, NameLimits::in_memory_default());
        assert_eq!(limits.max_name_bytes, 1_024);
        assert_eq!(limits.max_segment_bytes, 128);
        assert_eq!(limits.max_nesting_depth, 32);
    }

    fn given_custom_name_limits(
        &mut self,
        max_name_bytes: usize,
        max_segment_bytes: usize,
        max_nesting_depth: usize,
    ) {
        let limits = NameLimits::new(max_name_bytes, max_segment_bytes, max_nesting_depth)
            .expect("valid custom NameLimits");
        self.custom_limits = Some(limits);
    }

    fn given_store_with_tight_name_limits(
        &mut self,
        max_name_bytes: usize,
        max_segment_bytes: usize,
        max_nesting_depth: usize,
    ) {
        let limits = NameLimits::new(max_name_bytes, max_segment_bytes, max_nesting_depth)
            .expect("valid tight NameLimits");
        self.driver.configure_limits(limits);
        self.custom_limits = Some(limits);
    }

    async fn given_a_stored_long_root_promise(&mut self, alias: &str, length: usize) {
        let long_root = "r".repeat(length);
        let deadline = self.future_deadline();
        let created = self
            .driver
            .create_promise(
                ActorRole::Requester,
                CreatePromiseRequest {
                    unique_name: long_root.clone(),
                    root_scope: long_root.clone(),
                    parent: None,
                    parent_fence: None,
                    detached: false,
                    action_name: DEFAULT_ACTION.to_owned(),
                    version: None,
                    data: PromisePayload::binary(b"stored"),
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
            .expect("store under default limits")
            .into_promise();
        self.attempted_names.insert(alias.to_owned(), long_root);
        self.records.insert(alias.to_owned(), created);
    }

    async fn given_locked_root_task(&mut self, alias: &str, worker: ActorRole) {
        let root_name = self.root_alias(alias);
        let deadline = self.future_deadline();
        let outcome = self
            .driver
            .create_task(
                ActorRole::Requester,
                CreateTaskRequest {
                    unique_name: root_name.clone(),
                    root_scope: root_name,
                    parent: None,
                    parent_fence: None,
                    detached: false,
                    action_name: DEFAULT_ACTION.to_owned(),
                    version: DEFAULT_VERSION.to_owned(),
                    data: PromisePayload::binary(b"root"),
                    metadata: BTreeMap::new(),
                    start_at: None,
                    deadline: Some(deadline),
                    document: PromiseDocument::None,
                    retry_policy: None,
                    quarantine_policy: None,
                    ancestry_group_id: None,
                    awaiting_trigger: false,
                    scope: None,
                },
            )
            .await
            .expect("root task must create");
        assert!(outcome.is_created());
        let root = outcome.into_promise();
        let locked = self
            .driver
            .lock_task(
                worker,
                LockTaskRequest {
                    promise_id: root.id,
                    lease_duration_ms: DEFAULT_LEASE_MS,
                },
            )
            .await
            .expect("worker must lock root task");
        self.records.insert(alias.to_owned(), locked);
    }

    async fn given_locked_child_task(
        &mut self,
        alias: &str,
        parent_alias: &str,
        parent_worker: ActorRole,
        child_worker: ActorRole,
        child_segment: &str,
    ) {
        let parent = self.stored(parent_alias).clone();
        let parent_fence = parent.task.as_ref().expect("parent task").fence;
        let parent_name = PromiseName::parse(&parent.unique_name, self.limits())
            .expect("stored parent name must parse");
        let seg =
            NameSegment::parse(child_segment, self.limits()).expect("child segment must be valid");
        let child_name = parent_name
            .child(seg, self.limits())
            .expect("child promise name must build");
        let deadline = self.future_deadline();

        let outcome = self
            .driver
            .create_task(
                parent_worker,
                CreateTaskRequest {
                    unique_name: child_name.as_str().to_owned(),
                    root_scope: parent.root_scope.clone(),
                    parent: Some(parent.id),
                    parent_fence: Some(parent_fence),
                    detached: false,
                    action_name: DEFAULT_ACTION.to_owned(),
                    version: DEFAULT_VERSION.to_owned(),
                    data: PromisePayload::binary(b"child"),
                    metadata: BTreeMap::new(),
                    start_at: None,
                    deadline: Some(deadline),
                    document: PromiseDocument::None,
                    retry_policy: None,
                    quarantine_policy: None,
                    ancestry_group_id: None,
                    awaiting_trigger: false,
                    scope: None,
                },
            )
            .await
            .expect("child task must create");
        assert!(outcome.is_created());
        let child = outcome.into_promise();
        let locked = self
            .driver
            .lock_task(
                child_worker,
                LockTaskRequest {
                    promise_id: child.id,
                    lease_duration_ms: DEFAULT_LEASE_MS,
                },
            )
            .await
            .expect("worker must lock child task");
        self.records.insert(alias.to_owned(), locked);
    }

    // -------------------------------------------------------------------------
    // When steps
    // -------------------------------------------------------------------------

    fn when_parsing_promise_name(&mut self, label: &str, raw: &str) {
        let parsed = PromiseName::parse(raw, self.limits()).expect("valid promise name must parse");
        self.parsed_names.insert(label.to_owned(), parsed);
    }

    fn when_building_direct_child_name(&mut self, label: &str, root: &str, child: &str) {
        let limits = self.limits();
        let root_seg = NameSegment::parse(root, limits).expect("root segment");
        let child_seg = NameSegment::parse(child, limits).expect("child segment");
        let root_name = PromiseName::root(root_seg, limits).expect("root promise name");
        let direct = root_name
            .child(child_seg, limits)
            .expect("direct child name");
        self.parsed_names.insert(label.to_owned(), direct);
    }

    fn when_building_nested_chain(&mut self, label: &str, root: &str, children: &[&str]) {
        let limits = self.limits();
        let mut current =
            PromiseName::root(NameSegment::parse(root, limits).expect("root"), limits)
                .expect("root name");
        for seg in children {
            let parsed_seg = NameSegment::parse(seg, limits).expect("child segment");
            current = current.child(parsed_seg, limits).expect("nested child");
        }
        self.parsed_names.insert(label.to_owned(), current);
    }

    async fn when_creating_mixed_case_promise_and_replaying_lowercase(&mut self) {
        let limits = self.limits();
        let deadline = self.future_deadline();

        let upper_parsed = PromiseName::parse("Order-1", limits).expect("Order-1 parses");
        let lower_parsed = PromiseName::parse("order-1", limits).expect("order-1 parses");
        assert_eq!(upper_parsed, lower_parsed);
        assert_eq!(upper_parsed.as_str(), "order-1");
        assert_eq!(upper_parsed.promise_id(), lower_parsed.promise_id());

        let created = self
            .driver
            .create_promise(
                ActorRole::Requester,
                CreatePromiseRequest {
                    unique_name: "Order-1".to_owned(),
                    root_scope: "Order-1".to_owned(),
                    parent: None,
                    parent_fence: None,
                    detached: false,
                    action_name: DEFAULT_ACTION.to_owned(),
                    version: None,
                    data: PromisePayload::binary(b"same-payload"),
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
            .expect("Order-1 must create");
        self.saved_outcomes.insert("created".to_owned(), created);

        let replay = self
            .driver
            .create_promise(
                ActorRole::Requester,
                CreatePromiseRequest {
                    unique_name: "order-1".to_owned(),
                    root_scope: "order-1".to_owned(),
                    parent: None,
                    parent_fence: None,
                    detached: false,
                    action_name: DEFAULT_ACTION.to_owned(),
                    version: None,
                    data: PromisePayload::binary(b"same-payload"),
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
            .expect("order-1 replay must succeed");
        self.saved_outcomes.insert("replay".to_owned(), replay);
    }

    fn when_building_intent_children_in_both_orders(&mut self) {
        let limits = self.limits();
        let root = PromiseName::root(
            NameSegment::parse("checkout-7", limits).expect("root"),
            limits,
        )
        .expect("root");
        let intent_charge = PaymentIntent {
            account: "acct_1".to_owned(),
            amount_cents: 4_200,
        };
        let intent_receipt = PaymentIntent {
            account: "acct_1".to_owned(),
            amount_cents: 0,
        };

        let first_charge_seg = intent_charge
            .to_segment("charge_card", "1.0.0", limits)
            .expect("first_charge_seg");
        let first_receipt_seg = intent_receipt
            .to_segment("send_receipt", "1.0.0", limits)
            .expect("first_receipt_seg");
        self.parsed_names.insert(
            "a1".to_owned(),
            root.child(first_charge_seg, limits).expect("name_a1"),
        );
        self.parsed_names.insert(
            "b1".to_owned(),
            root.child(first_receipt_seg, limits).expect("name_b1"),
        );

        let second_receipt_seg = intent_receipt
            .to_segment("send_receipt", "1.0.0", limits)
            .expect("second_receipt_seg");
        let second_charge_seg = intent_charge
            .to_segment("charge_card", "1.0.0", limits)
            .expect("second_charge_seg");
        self.parsed_names.insert(
            "b2".to_owned(),
            root.child(second_receipt_seg, limits).expect("name_b2"),
        );
        self.parsed_names.insert(
            "a2".to_owned(),
            root.child(second_charge_seg, limits).expect("name_a2"),
        );
    }

    fn when_parsing_reserved_task_prefix_names(&mut self) {
        let limits = self.limits();
        self.last_errors.clear();
        for raw in [
            "task::order-1",
            "TASK::order-1",
            "Task::Order-1",
            "task::",
            "task::bad segment with spaces",
            "task::a.b.c",
        ] {
            let err = PromiseName::parse(raw, limits)
                .expect_err("leading task:: must fail with ReservedTaskPrefix");
            self.last_errors.push(err);
        }
    }

    fn when_parsing_root_segment_with_dot(&mut self) {
        self.last_errors.clear();
        let err = NameSegment::parse("order.42", self.limits())
            .expect_err("root segment containing a dot must fail");
        self.last_errors.push(err);
    }

    fn when_parsing_forbidden_segments(&mut self) {
        let limits = self.limits();
        self.last_errors.clear();
        let invalid_segments = [
            "",
            "has:colon",
            "has::double",
            "has.dot",
            "has space",
            "has\ttab",
            "has\nnewline",
            "has\u{0000}nul",
            "has\u{001F}ctrl",
            "has\u{200B}zwsp",
            "has\u{200D}zwj",
            "has\u{202E}bidi",
        ];
        for raw in invalid_segments {
            let err = NameSegment::parse(raw, limits)
                .expect_err("forbidden segment characters or empty text must fail");
            self.last_errors.push(err);
        }
    }

    fn when_parsing_malformed_promise_names(&mut self) {
        let limits = self.limits();
        self.last_errors.clear();
        let malformed = [
            "",
            ".child",
            "root.",
            "root..child",
            "root.child.extra",
            "root.::child",
            "root.child::",
            "root.child::::sub",
            "root.child:sub",
            "root.child:::sub",
            "root:child",
            "root::child",
            "root with space",
            "root.child with space",
            "root.\u{0007}bell",
            "root.child::\u{200B}zwsp",
        ];
        for raw in malformed {
            let err =
                PromiseName::parse(raw, limits).expect_err("malformed promise name must fail");
            self.last_errors.push(err);
        }
    }

    fn when_constructing_invalid_name_limits(&mut self) {
        self.last_errors.clear();
        self.last_errors
            .push(NameLimits::new(100, 0, 8).unwrap_err());
        self.last_errors.push(NameLimits::new(0, 0, 8).unwrap_err());
        self.last_errors
            .push(NameLimits::new(32, 64, 8).unwrap_err());
        let invalid_struct = NameLimits {
            max_name_bytes: 16,
            max_segment_bytes: 32,
            max_nesting_depth: 4,
        };
        self.last_errors
            .push(invalid_struct.validate().unwrap_err());
    }

    fn when_testing_segment_at_and_above_limit(&mut self, max_len: usize) {
        let limits = self.limits();
        let exact = "a".repeat(max_len);
        let parsed = NameSegment::parse(&exact, limits).expect("exact limit must succeed");
        assert_eq!(parsed.as_str().len(), max_len);

        let too_long = "a".repeat(max_len + 1);
        let err = NameSegment::parse(&too_long, limits)
            .expect_err("segment above max_segment_bytes must fail");
        self.last_errors = vec![err];
    }

    fn when_building_name_exceeding_max_name_bytes(&mut self) {
        let limits = self.limits();
        let root = PromiseName::root(
            NameSegment::parse("root1234", limits).expect("root"),
            limits,
        )
        .expect("root");
        let child = NameSegment::parse("child12345678901", limits).expect("valid 16-byte segment");
        let err = root
            .child(child, limits)
            .expect_err("name exceeding max_name_bytes must fail");
        self.last_errors = vec![err];
    }

    fn when_nesting_to_limit_and_attempting_one_more(&mut self, max_depth: usize) {
        let limits = self.limits();
        let mut current =
            PromiseName::root(NameSegment::parse("r", limits).expect("r"), limits).expect("root");
        for idx in 1..=max_depth {
            let seg = NameSegment::parse(&format!("c{idx}"), limits).expect("seg");
            current = current.child(seg, limits).expect("depth within limit");
            assert_eq!(current.depth(), idx);
        }
        let extra = NameSegment::parse(&format!("c{}", max_depth + 1), limits).expect("extra seg");
        let err = current
            .child(extra, limits)
            .expect_err("depth max_nesting_depth + 1 must fail");
        self.last_errors = vec![err];
    }

    fn when_reopening_store_with_tighter_limits(
        &mut self,
        max_name_bytes: usize,
        max_segment_bytes: usize,
        max_nesting_depth: usize,
    ) {
        let tighter = NameLimits::new(max_name_bytes, max_segment_bytes, max_nesting_depth)
            .expect("valid tighter limits");
        self.driver.reopen_with_limits(tighter);
        self.custom_limits = Some(tighter);
    }

    fn when_computing_compact_ids_for_content_and_versions(&mut self) {
        self.saved_compact_ids.insert(
            "id1".to_owned(),
            CompactId::from_bytes("1.0.0", b"invoice:2026:001"),
        );
        self.saved_compact_ids.insert(
            "id2".to_owned(),
            CompactId::from_bytes("1.0.0", b"invoice:2026:001"),
        );
        self.saved_compact_ids.insert(
            "id3".to_owned(),
            CompactId::from_bytes("1.0.0", b"invoice:2026:002"),
        );
        self.saved_compact_ids.insert(
            "id_v2".to_owned(),
            CompactId::from_bytes("2.0.0", b"invoice:2026:001"),
        );
    }

    fn when_testing_compact_id_length_bounds(&mut self) {
        self.last_errors.clear();
        self.last_errors
            .push(CompactId::from_bytes_with_len("1.0.0", b"abc", 0).unwrap_err());
        self.last_errors
            .push(CompactId::from_bytes_with_len("1.0.0", b"abc", 129).unwrap_err());
        self.saved_compact_ids.insert(
            "min".to_owned(),
            CompactId::from_bytes_with_len("1.0.0", b"abc", 1).expect("len 1 valid"),
        );
        self.saved_compact_ids.insert(
            "max".to_owned(),
            CompactId::from_bytes_with_len("1.0.0", b"abc", 128).expect("len 128 valid"),
        );
    }

    fn when_testing_over_length_and_invalid_intent_labels(&mut self) {
        let tight = NameLimits::new(64, 24, 8).expect("valid limits");
        let intent = PaymentIntent {
            account: "acct_overflow".to_owned(),
            amount_cents: 500,
        };
        let too_long = NameSegment::from_label_and_intent("charge_card", "1.0.0", &intent, tight)
            .expect_err("over-length combined intent segment must fail");
        self.last_errors = vec![too_long];

        let default_limits = NameLimits::in_memory_default();
        for bad_label in ["", "bad.label", "bad:label", "bad label"] {
            let err =
                NameSegment::from_label_and_intent(bad_label, "1.0.0", &intent, default_limits)
                    .expect_err("invalid label must fail");
            self.last_errors.push(err);
        }
    }

    async fn when_creating_and_replaying_matching_promise_and_task(&mut self) {
        let root_p = self.root_alias("prom");
        let root_t = self.root_alias("task");
        let deadline = self.future_deadline();

        let p_req = CreatePromiseRequest {
            unique_name: root_p.clone(),
            root_scope: root_p,
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: DEFAULT_ACTION.to_owned(),
            version: None,
            data: PromisePayload::binary(b"same"),
            metadata: BTreeMap::new(),
            start_at: None,
            deadline: Some(deadline),
            document: PromiseDocument::None,
            quarantine_policy: None,
            ancestry_group_id: None,
            awaiting_trigger: false,
            scope: None,
        };
        let first_p = self
            .driver
            .create_promise(ActorRole::Requester, p_req.clone())
            .await
            .expect("first create_promise");
        let replay_p = self
            .driver
            .create_promise(ActorRole::WorkerA, p_req)
            .await
            .expect("replay create_promise");
        self.saved_outcomes.insert("first_p".to_owned(), first_p);
        self.saved_outcomes.insert("replay_p".to_owned(), replay_p);

        let t_req = CreateTaskRequest {
            unique_name: root_t.clone(),
            root_scope: root_t,
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: DEFAULT_ACTION.to_owned(),
            version: DEFAULT_VERSION.to_owned(),
            data: PromisePayload::binary(b"task-same"),
            metadata: BTreeMap::new(),
            start_at: None,
            deadline: Some(deadline),
            document: PromiseDocument::None,
            retry_policy: None,
            quarantine_policy: None,
            ancestry_group_id: None,
            awaiting_trigger: false,
            scope: None,
        };
        let first_t = self
            .driver
            .create_task(ActorRole::Requester, t_req.clone())
            .await
            .expect("first create_task");
        let replay_t = self
            .driver
            .create_task(ActorRole::WorkerB, t_req)
            .await
            .expect("replay create_task");
        self.saved_outcomes.insert("first_t".to_owned(), first_t);
        self.saved_outcomes.insert("replay_t".to_owned(), replay_t);
    }

    async fn when_submitting_forged_promise_and_task_with_invalid_names(&mut self) {
        let deadline = self.future_deadline();
        let err_p = self
            .driver
            .create_promise_forged(
                ActorRole::Requester,
                ActorRole::UnrelatedCaller,
                CreatePromiseRequest {
                    unique_name: "task::bad.name..".to_owned(),
                    root_scope: "other".to_owned(),
                    parent: Some(PromiseId::from_unique_name("missing")),
                    parent_fence: None,
                    detached: false,
                    action_name: DEFAULT_ACTION.to_owned(),
                    version: None,
                    data: PromisePayload::empty(),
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
            .expect_err("forged promise must fail with InvalidSignature first");
        let err_t = self
            .driver
            .create_task_forged(
                ActorRole::Requester,
                ActorRole::UnrelatedCaller,
                CreateTaskRequest {
                    unique_name: "task::bad.name..".to_owned(),
                    root_scope: "other".to_owned(),
                    parent: Some(PromiseId::from_unique_name("missing")),
                    parent_fence: None,
                    detached: false,
                    action_name: DEFAULT_ACTION.to_owned(),
                    version: DEFAULT_VERSION.to_owned(),
                    data: PromisePayload::empty(),
                    metadata: BTreeMap::new(),
                    start_at: None,
                    deadline: Some(deadline),
                    document: PromiseDocument::None,
                    retry_policy: None,
                    quarantine_policy: None,
                    ancestry_group_id: None,
                    awaiting_trigger: false,
                    scope: None,
                },
            )
            .await
            .expect_err("forged task must fail with InvalidSignature first");
        self.last_errors = vec![err_p, err_t];
    }

    async fn when_submitting_reserved_prefix_and_over_bound_names_with_missing_parent(&mut self) {
        let deadline = self.future_deadline();
        let reserved_err = self
            .driver
            .create_promise(
                ActorRole::Requester,
                CreatePromiseRequest {
                    unique_name: "task::abc".to_owned(),
                    root_scope: "other".to_owned(),
                    parent: Some(PromiseId::from_unique_name("nonexistent")),
                    parent_fence: None,
                    detached: false,
                    action_name: DEFAULT_ACTION.to_owned(),
                    version: None,
                    data: PromisePayload::empty(),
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
            .expect_err("reserved prefix must fail");
        self.attempted_names
            .insert("reserved".to_owned(), "task::abc".to_owned());

        let over_seg = "aaaaaaaaa".to_owned();
        let over_err = self
            .driver
            .create_task(
                ActorRole::Requester,
                CreateTaskRequest {
                    unique_name: over_seg.clone(),
                    root_scope: "other".to_owned(),
                    parent: Some(PromiseId::from_unique_name("nonexistent")),
                    parent_fence: None,
                    detached: false,
                    action_name: DEFAULT_ACTION.to_owned(),
                    version: DEFAULT_VERSION.to_owned(),
                    data: PromisePayload::empty(),
                    metadata: BTreeMap::new(),
                    start_at: None,
                    deadline: Some(deadline),
                    document: PromiseDocument::None,
                    retry_policy: None,
                    quarantine_policy: None,
                    ancestry_group_id: None,
                    awaiting_trigger: false,
                    scope: None,
                },
            )
            .await
            .expect_err("over-bound segment must fail");
        self.attempted_names.insert("over_seg".to_owned(), over_seg);
        self.last_errors = vec![reserved_err, over_err];
    }

    async fn when_creating_root_promise_and_task_with_child_shaped_name(&mut self) {
        let root_name = self.root_alias("root_dot");
        let child_shaped = format!("{root_name}.child");
        let deadline = self.future_deadline();
        self.attempted_names
            .insert("child_shaped".to_owned(), child_shaped.clone());

        let err_p = self
            .driver
            .create_promise(
                ActorRole::Requester,
                CreatePromiseRequest {
                    unique_name: child_shaped.clone(),
                    root_scope: root_name.clone(),
                    parent: None,
                    parent_fence: None,
                    detached: false,
                    action_name: DEFAULT_ACTION.to_owned(),
                    version: None,
                    data: PromisePayload::empty(),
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
            .expect_err("child-shaped root promise must fail");
        let err_t = self
            .driver
            .create_task(
                ActorRole::Requester,
                CreateTaskRequest {
                    unique_name: child_shaped,
                    root_scope: root_name,
                    parent: None,
                    parent_fence: None,
                    detached: false,
                    action_name: DEFAULT_ACTION.to_owned(),
                    version: DEFAULT_VERSION.to_owned(),
                    data: PromisePayload::empty(),
                    metadata: BTreeMap::new(),
                    start_at: None,
                    deadline: Some(deadline),
                    document: PromiseDocument::None,
                    retry_policy: None,
                    quarantine_policy: None,
                    ancestry_group_id: None,
                    awaiting_trigger: false,
                    scope: None,
                },
            )
            .await
            .expect_err("child-shaped root task must fail");
        self.last_errors = vec![err_p, err_t];
    }

    async fn when_creating_child_task_with_missing_parent(&mut self) {
        let root_name = self.root_alias("missing_parent_root");
        let child_name = format!("{root_name}.child");
        let missing_parent_id = PromiseId::from_unique_name(&root_name);
        let deadline = self.future_deadline();
        self.attempted_names
            .insert("missing_child".to_owned(), child_name.clone());

        self.last_outcome = Some(
            self.driver
                .create_task(
                    ActorRole::WorkerA,
                    CreateTaskRequest {
                        unique_name: child_name,
                        root_scope: root_name,
                        parent: Some(missing_parent_id),
                        parent_fence: Some(1),
                        detached: false,
                        action_name: DEFAULT_ACTION.to_owned(),
                        version: DEFAULT_VERSION.to_owned(),
                        data: PromisePayload::empty(),
                        metadata: BTreeMap::new(),
                        start_at: None,
                        deadline: Some(deadline),
                        document: PromiseDocument::None,
                        retry_policy: None,
                        quarantine_policy: None,
                        ancestry_group_id: None,
                        awaiting_trigger: false,
                        scope: None,
                    },
                )
                .await,
        );
    }

    async fn when_creating_child_with_disagreeing_parent_name(&mut self, root_alias: &str) {
        let root = self.stored(root_alias).clone();
        let root_fence = root.task.as_ref().expect("root task").fence;
        let wrong_child = format!("{}.other::leaf", root.unique_name);
        let deadline = self.future_deadline();
        self.attempted_names
            .insert("wrong_child".to_owned(), wrong_child.clone());

        self.last_outcome = Some(
            self.driver
                .create_task(
                    ActorRole::WorkerA,
                    CreateTaskRequest {
                        unique_name: wrong_child,
                        root_scope: root.root_scope,
                        parent: Some(root.id),
                        parent_fence: Some(root_fence),
                        detached: false,
                        action_name: DEFAULT_ACTION.to_owned(),
                        version: DEFAULT_VERSION.to_owned(),
                        data: PromisePayload::empty(),
                        metadata: BTreeMap::new(),
                        start_at: None,
                        deadline: Some(deadline),
                        document: PromiseDocument::None,
                        retry_policy: None,
                        quarantine_policy: None,
                        ancestry_group_id: None,
                        awaiting_trigger: false,
                        scope: None,
                    },
                )
                .await,
        );
    }

    async fn when_creating_child_with_disagreeing_root_scope(&mut self, root_alias: &str) {
        let root = self.stored(root_alias).clone();
        let root_fence = root.task.as_ref().expect("root task").fence;
        let other_root = self.root_alias("other_root");
        let mismatched = format!("{other_root}.child");
        let deadline = self.future_deadline();
        self.attempted_names
            .insert("mismatched".to_owned(), mismatched.clone());

        self.last_outcome = Some(
            self.driver
                .create_task(
                    ActorRole::WorkerA,
                    CreateTaskRequest {
                        unique_name: mismatched,
                        root_scope: root.root_scope,
                        parent: Some(root.id),
                        parent_fence: Some(root_fence),
                        detached: false,
                        action_name: DEFAULT_ACTION.to_owned(),
                        version: DEFAULT_VERSION.to_owned(),
                        data: PromisePayload::empty(),
                        metadata: BTreeMap::new(),
                        start_at: None,
                        deadline: Some(deadline),
                        document: PromiseDocument::None,
                        retry_policy: None,
                        quarantine_policy: None,
                        ancestry_group_id: None,
                        awaiting_trigger: false,
                        scope: None,
                    },
                )
                .await,
        );
    }

    async fn when_nested_worker_spawns_detached_branch(
        &mut self,
        root_alias: &str,
        parent_alias: &str,
        worker: ActorRole,
    ) {
        let root = self.stored(root_alias).clone();
        let parent = self.stored(parent_alias).clone();
        let parent_fence = parent.task.as_ref().expect("parent task").fence;
        let branch_name = format!("{}::branch", parent.unique_name);
        let deadline = self.future_deadline();

        self.last_outcome = Some(
            self.driver
                .create_task(
                    worker,
                    CreateTaskRequest {
                        unique_name: branch_name,
                        root_scope: root.root_scope,
                        parent: Some(parent.id),
                        parent_fence: Some(parent_fence),
                        detached: true,
                        action_name: DEFAULT_ACTION.to_owned(),
                        version: DEFAULT_VERSION.to_owned(),
                        data: PromisePayload::binary(b"detached-branch"),
                        metadata: BTreeMap::new(),
                        start_at: None,
                        deadline: Some(deadline),
                        document: PromiseDocument::None,
                        retry_policy: None,
                        quarantine_policy: None,
                        ancestry_group_id: None,
                        awaiting_trigger: false,
                        scope: None,
                    },
                )
                .await,
        );
    }

    async fn when_nested_worker_attempts_branch_under_root_without_roots_lock(
        &mut self,
        root_alias: &str,
        worker: ActorRole,
    ) {
        let root = self.stored(root_alias).clone();
        let root_fence = root.task.as_ref().expect("root task").fence;
        let unauthorized_branch = format!("{}.branch", root.unique_name);
        let deadline = self.future_deadline();
        self.attempted_names
            .insert("unauthorized".to_owned(), unauthorized_branch.clone());

        self.last_outcome = Some(
            self.driver
                .create_task(
                    worker,
                    CreateTaskRequest {
                        unique_name: unauthorized_branch,
                        root_scope: root.root_scope,
                        parent: Some(root.id),
                        parent_fence: Some(root_fence),
                        detached: true,
                        action_name: DEFAULT_ACTION.to_owned(),
                        version: DEFAULT_VERSION.to_owned(),
                        data: PromisePayload::empty(),
                        metadata: BTreeMap::new(),
                        start_at: None,
                        deadline: Some(deadline),
                        document: PromiseDocument::None,
                        retry_policy: None,
                        quarantine_policy: None,
                        ancestry_group_id: None,
                        awaiting_trigger: false,
                        scope: None,
                    },
                )
                .await,
        );
    }

    // -------------------------------------------------------------------------
    // Then steps
    // -------------------------------------------------------------------------

    fn then_parsed_root_has_expected_fields(&self, label: &str, expected: &str) {
        let parsed = self.parsed_names.get(label).expect("parsed name");
        assert_eq!(parsed.as_str(), expected);
        assert_eq!(parsed.depth(), 0);
        assert_eq!(parsed.root_name(), expected);
        assert_eq!(parsed.parent_name(), None);
        assert_eq!(parsed.segments().len(), 1);
        assert_eq!(parsed.segments()[0].as_str(), expected);
        assert_eq!(parsed.task_name().as_str(), format!("task::{expected}"));
    }

    fn then_parsed_direct_child_has_expected_fields(
        &self,
        label: &str,
        expected: &str,
        expected_root: &str,
    ) {
        let parsed = self.parsed_names.get(label).expect("parsed name");
        assert_eq!(parsed.as_str(), expected);
        assert_eq!(parsed.depth(), 1);
        assert_eq!(parsed.root_name(), expected_root);
        assert_eq!(parsed.parent_name(), Some(expected_root));
        assert_eq!(parsed.task_name().as_str(), format!("task::{expected}"));
        let reparsed = PromiseName::parse(expected, self.limits()).expect("reparse direct child");
        assert_eq!(&reparsed, parsed);
    }

    fn then_parsed_nested_chain_matches_expected(
        &self,
        label: &str,
        expected: &str,
        expected_root: &str,
        expected_parent: &str,
        expected_depth: usize,
        expected_segments: usize,
    ) {
        let parsed = self.parsed_names.get(label).expect("parsed name");
        assert_eq!(parsed.as_str(), expected);
        assert_eq!(parsed.depth(), expected_depth);
        assert_eq!(parsed.root_name(), expected_root);
        assert_eq!(parsed.parent_name(), Some(expected_parent));
        assert_eq!(parsed.segments().len(), expected_segments);
        let reparsed = PromiseName::parse(expected, self.limits()).expect("reparse nested");
        assert_eq!(&reparsed, parsed);
    }

    fn then_round_trip_formatting_preserves_fields_and_ids(&self, label: &str) {
        let original = self.parsed_names.get(label).expect("parsed name");
        let formatted = original.to_string();
        let reparsed = PromiseName::parse(&formatted, self.limits()).expect("reparse");
        assert_eq!(&reparsed, original);
        assert_eq!(reparsed.root_name(), original.root_name());
        assert_eq!(reparsed.parent_name(), original.parent_name());
        assert_eq!(reparsed.segments(), original.segments());
        assert_eq!(reparsed.depth(), original.depth());
        assert_eq!(reparsed.promise_id(), original.promise_id());
        assert_eq!(reparsed.task_id(), original.task_id());
        assert_eq!(
            reparsed.promise_id(),
            PromiseId::from_unique_name(reparsed.as_str())
        );
        assert_eq!(
            reparsed.task_id(),
            TaskId::from_promise_name(reparsed.as_str())
        );
    }

    async fn then_canonical_lowercase_name_and_replay_match(&self) {
        let created = self.saved_outcomes.get("created").expect("created");
        assert!(created.is_created());
        assert_eq!(created.promise().unique_name, "order-1");
        assert_eq!(created.promise().root_scope, "order-1");
        assert_eq!(created.id(), PromiseId::from_unique_name("order-1"));

        let lower_lookup = self
            .driver
            .get_by_name("order-1")
            .await
            .expect("get_by_name lower")
            .expect("order-1 must find canonical promise");
        let upper_lookup = self
            .driver
            .get_by_name("Order-1")
            .await
            .expect("get_by_name upper")
            .expect("Order-1 must find canonical promise");
        assert_eq!(lower_lookup, *created.promise());
        assert_eq!(upper_lookup, *created.promise());

        let replay = self.saved_outcomes.get("replay").expect("replay");
        assert!(replay.is_existing());
        assert_eq!(replay.promise(), created.promise());
        assert_eq!(replay.id(), created.id());
    }

    fn then_relocated_intent_children_have_identical_names_and_ids(&self) {
        let a1 = self.parsed_names.get("a1").expect("a1");
        let a2 = self.parsed_names.get("a2").expect("a2");
        let b1 = self.parsed_names.get("b1").expect("b1");
        let b2 = self.parsed_names.get("b2").expect("b2");
        assert_eq!(a1.as_str(), a2.as_str());
        assert_eq!(a1.promise_id(), a2.promise_id());
        assert_eq!(b1.as_str(), b2.as_str());
        assert_eq!(b1.promise_id(), b2.promise_id());
    }

    fn then_all_recorded_errors_equal(&self, expected: &PromiseStoreError) {
        assert!(!self.last_errors.is_empty(), "expected recorded errors");
        for err in &self.last_errors {
            assert_eq!(err, expected);
        }
    }

    fn then_all_recorded_errors_are_invalid_name_or_segment(&self) {
        assert!(!self.last_errors.is_empty(), "expected recorded errors");
        for err in &self.last_errors {
            assert!(
                matches!(
                    err,
                    PromiseStoreError::InvalidPromiseName | PromiseStoreError::InvalidSegment
                ),
                "unexpected error {err:?}"
            );
        }
    }

    fn then_exact_name_and_task_name_lengths_match_limits(&self, label: &str) {
        let limits = self.limits();
        let exact = self.parsed_names.get(label).expect("exact name");
        assert_eq!(exact.as_str().len(), limits.max_name_bytes);
        assert_eq!(exact.task_name().len(), limits.max_name_bytes + 6);
        assert_eq!(exact.task_name().len(), limits.max_task_name_bytes());
    }

    async fn then_existing_record_remains_readable_under_tighter_limits(&self, alias: &str) {
        let expected_limits = self.limits();
        assert_eq!(self.driver.name_limits(), expected_limits);
        let created = self.stored(alias);
        let long_root = self.attempted_names.get(alias).expect("long root name");
        let by_name = self
            .driver
            .get_by_name(long_root)
            .await
            .expect("get_by_name must succeed")
            .expect("record must remain readable by name");
        let by_id = self
            .driver
            .get_by_id(created.id)
            .await
            .expect("get_by_id must succeed")
            .expect("record must remain readable by id");
        assert_eq!(&by_name, created);
        assert_eq!(&by_id, created);
    }

    fn then_compact_ids_are_26_char_base32_and_version_distinct(&self) {
        let id1 = self.saved_compact_ids.get("id1").expect("id1");
        let id2 = self.saved_compact_ids.get("id2").expect("id2");
        let id3 = self.saved_compact_ids.get("id3").expect("id3");
        let id_v2 = self.saved_compact_ids.get("id_v2").expect("id_v2");
        assert_eq!(id1, id2);
        assert_ne!(id1, id3);
        assert_ne!(id1, id_v2);
        assert_eq!(id1.as_str().len(), 26);
        assert!(id1
            .as_str()
            .bytes()
            .all(|b| matches!(b, b'a'..=b'z' | b'2'..=b'7')));
        assert!(!id1.as_str().contains(['.', ':', '=', ' ']));
    }

    fn then_compact_id_bounds_reject_out_of_range_and_accept_extremes(&self) {
        assert_eq!(
            self.last_errors,
            vec![
                PromiseStoreError::InvalidCompactIdLength,
                PromiseStoreError::InvalidCompactIdLength,
            ]
        );
        assert_eq!(
            self.saved_compact_ids
                .get("min")
                .expect("min")
                .as_str()
                .len(),
            1
        );
        assert_eq!(
            self.saved_compact_ids
                .get("max")
                .expect("max")
                .as_str()
                .len(),
            128
        );
    }

    fn when_joining_label_with_intent_and_uuid(&mut self) {
        let limits = self.limits();
        let intent = PaymentIntent {
            account: "acct_99".to_owned(),
            amount_cents: 1_999,
        };
        let seg_intent_1 =
            NameSegment::from_label_and_intent("charge_card", "1.0.0", &intent, limits)
                .expect("intent segment");
        let seg_intent_2 = intent
            .to_segment("charge_card", "1.0.0", limits)
            .expect("intent to_segment");
        self.saved_compact_ids
            .insert("intent".to_owned(), intent.compact_id("1.0.0"));
        self.saved_segments
            .insert("intent_1".to_owned(), seg_intent_1);
        self.saved_segments
            .insert("intent_2".to_owned(), seg_intent_2);

        let uuid = UuidV8::from_blake3_seed(b"uuid-seed-42");
        let uuid_bytes = *uuid.as_uuid().as_bytes();
        let compact_uuid = CompactId::from_uuid(uuid);
        let seg_uuid = NameSegment::from_label_and_uuid("charge_card", uuid_bytes, limits)
            .expect("uuid segment");
        self.saved_compact_ids
            .insert("uuid".to_owned(), compact_uuid);
        self.saved_segments.insert("uuid".to_owned(), seg_uuid);
    }

    fn then_label_joined_with_intent_and_uuid_builds_valid_segments(&self) {
        let seg_intent_1 = self.saved_segments.get("intent_1").expect("intent_1");
        let seg_intent_2 = self.saved_segments.get("intent_2").expect("intent_2");
        let intent_id = self.saved_compact_ids.get("intent").expect("intent");
        assert_eq!(seg_intent_1, seg_intent_2);
        assert_eq!(seg_intent_1.as_str(), format!("charge_card-{intent_id}"));

        let compact_uuid = self.saved_compact_ids.get("uuid").expect("uuid");
        assert_eq!(compact_uuid.as_str().len(), 26);
        assert!(compact_uuid
            .as_str()
            .bytes()
            .all(|b| matches!(b, b'a'..=b'z' | b'2'..=b'7')));
        let seg_uuid = self.saved_segments.get("uuid").expect("uuid segment");
        assert_eq!(seg_uuid.as_str(), format!("charge_card-{compact_uuid}"));
    }

    fn then_over_length_and_invalid_intent_labels_failed_without_truncating(&self) {
        assert_eq!(self.last_errors.len(), 5);
        assert_eq!(self.last_errors[0], PromiseStoreError::SegmentTooLong);
        for err in &self.last_errors[1..] {
            assert_eq!(err, &PromiseStoreError::InvalidSegment);
        }
    }

    fn then_first_creates_returned_created_and_replays_returned_existing(&self) {
        let first_p = self.saved_outcomes.get("first_p").expect("first_p");
        let replay_p = self.saved_outcomes.get("replay_p").expect("replay_p");
        assert!(first_p.is_created());
        assert!(!first_p.is_existing());
        assert!(replay_p.is_existing());
        assert!(!replay_p.is_created());
        assert_eq!(replay_p.promise(), first_p.promise());

        let first_t = self.saved_outcomes.get("first_t").expect("first_t");
        let replay_t = self.saved_outcomes.get("replay_t").expect("replay_t");
        assert!(first_t.is_created());
        assert!(replay_t.is_existing());
        assert_eq!(replay_t.promise(), first_t.promise());
    }

    async fn then_reserved_prefix_and_over_bound_names_failed_atomically(&self) {
        assert_eq!(
            self.last_errors,
            vec![
                PromiseStoreError::ReservedTaskPrefix,
                PromiseStoreError::SegmentTooLong,
            ]
        );
        self.then_nothing_stored_for(self.attempted_names.get("reserved").expect("reserved"))
            .await;
        self.then_nothing_stored_for(self.attempted_names.get("over_seg").expect("over_seg"))
            .await;
    }

    async fn then_attempted_name_was_not_stored(&self, key: &str) {
        let unique_name = self.attempted_names.get(key).expect("attempted name");
        self.then_nothing_stored_for(unique_name).await;
    }

    fn then_last_failed_with(&self, expected: &PromiseStoreError) {
        let err = self
            .last_outcome
            .as_ref()
            .expect("outcome recorded")
            .as_ref()
            .expect_err("operation must fail");
        assert_eq!(err, expected);
    }

    fn then_last_failed_as_missing_parent(&self) {
        let err = self
            .last_outcome
            .as_ref()
            .expect("outcome")
            .as_ref()
            .expect_err("missing parent must fail");
        assert!(
            matches!(
                err,
                PromiseStoreError::InvalidLineage | PromiseStoreError::NotFound
            ),
            "expected InvalidLineage or NotFound, got {err:?}"
        );
    }

    async fn then_root_task_remains_locked_with_original_fence(&self, alias: &str) {
        let root = self.stored(alias);
        let root_fence = root.task.as_ref().expect("root task").fence;
        let reloaded = self
            .driver
            .get_by_id(root.id)
            .await
            .expect("get_by_id")
            .expect("root exists");
        let task = reloaded.task.expect("root task");
        assert_eq!(task.status, TaskStatus::Locked);
        assert_eq!(task.fence, root_fence);
    }

    async fn then_detached_branch_is_created_and_parent_stays_locked(
        &self,
        root_alias: &str,
        parent_alias: &str,
    ) {
        let root = self.stored(root_alias);
        let parent = self.stored(parent_alias);
        let outcome = self
            .last_outcome
            .as_ref()
            .expect("outcome")
            .as_ref()
            .expect("detached branch must succeed");
        assert!(outcome.is_created());
        let branch = outcome.promise();
        assert_eq!(branch.root, Some(root.id));
        assert_eq!(branch.parent, Some(parent.id));
        assert!(branch.detached);

        let parsed =
            PromiseName::parse(&branch.unique_name, self.limits()).expect("branch name must parse");
        assert_eq!(parsed.root_name(), root.unique_name);
        assert_eq!(parsed.parent_name(), Some(parent.unique_name.as_str()));
        assert_eq!(parsed.depth(), 3);

        let reloaded = self
            .driver
            .get_by_id(parent.id)
            .await
            .expect("get_by_id")
            .expect("parent exists");
        assert_eq!(
            reloaded.task.expect("parent task").status,
            TaskStatus::Locked
        );
    }

    #[allow(clippy::too_many_lines)]
    async fn when_settling_bound_taskless_promise_and_task_handles(&mut self) {
        let promises = self.driver.durable_promises();
        assert_eq!(promises.name_limits(), NameLimits::in_memory_default());
        let deadline = self.future_deadline();

        let bound_p: BoundCreateOutcome<MemoryPromiseStore> = promises
            .create_promise(self.driver.sign_create_promise(
                ActorRole::Requester,
                CreatePromiseRequest {
                    unique_name: "await-promise".to_owned(),
                    root_scope: "await-promise".to_owned(),
                    parent: None,
                    parent_fence: None,
                    detached: false,
                    action_name: DEFAULT_ACTION.to_owned(),
                    version: None,
                    data: PromisePayload::binary(b"wait-me"),
                    metadata: BTreeMap::new(),
                    start_at: None,
                    deadline: Some(deadline),
                    document: PromiseDocument::None,
                    quarantine_policy: None,
                    ancestry_group_id: None,
                    awaiting_trigger: false,
                    scope: None,
                },
            ))
            .await
            .expect("create_promise");
        assert!(bound_p.is_created());
        assert!(!bound_p.is_existing());

        let handle: PromiseHandle = bound_p.handle();
        assert_eq!(handle.id, bound_p.id());
        assert_eq!(handle.unique_name, "await-promise");
        assert_eq!(handle.status, PromiseStatus::Pending);
        assert_eq!(handle.task_id, None);
        assert_eq!(handle.task_status, None);

        let settle_req = self.driver.sign_settle_promise(
            ActorRole::Requester,
            SettlePromiseRequest {
                promise_id: handle.id,
                version: handle.version.clone(),
                status: PromiseStatus::Resolved,
                result: Some(PromisePayload::binary(b"resolved-value")),
            },
        );
        let wait_fut = bound_p.into_future();
        let settle_fut = async { promises.settle_promise(settle_req).await };
        let (waited, settled) = futures_lite::future::zip(wait_fut, settle_fut).await;
        let waited_p = waited.expect("into_future must resolve on settlement");
        let settled_p = settled.expect("settle_promise must succeed");
        self.records.insert("waited_p".to_owned(), waited_p);
        self.records.insert("settled_p".to_owned(), settled_p);

        let bound_t = promises
            .create_task(self.driver.sign_create_task(
                ActorRole::Requester,
                CreateTaskRequest {
                    unique_name: "await-task".to_owned(),
                    root_scope: "await-task".to_owned(),
                    parent: None,
                    parent_fence: None,
                    detached: false,
                    action_name: DEFAULT_ACTION.to_owned(),
                    version: DEFAULT_VERSION.to_owned(),
                    data: PromisePayload::binary(b"work"),
                    metadata: BTreeMap::new(),
                    start_at: None,
                    deadline: Some(deadline),
                    document: PromiseDocument::None,
                    retry_policy: None,
                    quarantine_policy: None,
                    ancestry_group_id: None,
                    awaiting_trigger: false,
                    scope: None,
                },
            ))
            .await
            .expect("create_task");
        let task_handle = bound_t.handle();
        assert_eq!(task_handle.task_id, bound_t.task_id());
        assert!(task_handle.task_id.is_some());
        assert_eq!(task_handle.task_status, Some(TaskStatus::Pending));

        let locked = promises
            .lock_task(self.driver.sign_lock_task(
                ActorRole::WorkerA,
                LockTaskRequest {
                    promise_id: task_handle.id,
                    lease_duration_ms: DEFAULT_LEASE_MS,
                },
            ))
            .await
            .expect("lock_task");
        let fence = locked.task.as_ref().expect("task").fence;
        let settle_task_req = self.driver.sign_settle_task(
            ActorRole::WorkerA,
            SettleTaskRequest {
                promise_id: task_handle.id,
                fence,
                version: DEFAULT_VERSION.to_owned(),
                status: TaskStatus::Fulfilled,
                result: Some(PromisePayload::binary(b"task-done")),
                retryable: false,
            },
        );
        let (waited_t, settled_t) =
            futures_lite::future::zip(bound_t.into_future(), promises.settle_task(settle_task_req))
                .await;
        let waited_t = waited_t.expect("task into_future must resolve");
        let settled_t = settled_t.expect("settle_task must succeed");
        self.records.insert("waited_t".to_owned(), waited_t);
        self.records.insert("settled_t".to_owned(), settled_t);
    }

    fn then_bound_taskless_promise_handle_resolved_on_settlement(&self) {
        let waited_p = self.stored("waited_p");
        let settled_p = self.stored("settled_p");
        assert_eq!(waited_p.status, PromiseStatus::Resolved);
        assert_eq!(
            waited_p.result.as_ref(),
            Some(&PromisePayload::binary(b"resolved-value"))
        );
        assert_eq!(waited_p, settled_p);
    }

    fn and_bound_task_handle_resolved_on_settlement(&self) {
        let waited_t = self.stored("waited_t");
        let settled_t = self.stored("settled_t");
        assert_eq!(waited_t.status, PromiseStatus::Resolved);
        assert_eq!(
            waited_t.result.as_ref(),
            Some(&PromisePayload::binary(b"task-done"))
        );
        assert_eq!(waited_t, settled_t);
    }

    async fn then_nothing_stored_for(&self, unique_name: &str) {
        let by_name = self
            .driver
            .get_by_name(unique_name)
            .await
            .expect("get_by_name");
        assert!(by_name.is_none(), "no record may exist for {unique_name}");
        let by_id = self
            .driver
            .get_by_id(PromiseId::from_unique_name(unique_name))
            .await
            .expect("get_by_id");
        assert!(
            by_id.is_none(),
            "no record may exist by id for {unique_name}"
        );
    }
}

/// Async fixture owning one naming protocol driver instance.
struct NamingFixture<D> {
    driver: D,
}

impl<D: Default + PromiseNamingProtocol> AsyncFixture for NamingFixture<D> {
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

/// Executable specification for Story 1 Feature 02: Intent-scoped naming and lineage.
struct PromiseNamingSpec<'a, D: PromiseNamingProtocol> {
    dsl: PromiseNamingDsl<'a, D>,
}

impl<'a, D: PromiseNamingProtocol> Deref for PromiseNamingSpec<'a, D> {
    type Target = PromiseNamingDsl<'a, D>;

    fn deref(&self) -> &Self::Target {
        &self.dsl
    }
}

impl<D: PromiseNamingProtocol> DerefMut for PromiseNamingSpec<'_, D> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.dsl
    }
}

// `ewe_specs::specification(..., async_fixture)` requires every `#[scenario]` to be `async fn`.
#[allow(clippy::unused_async)]
#[specification(tests = naming_cases, async_fixture)]
impl<'a, D> PromiseNamingSpec<'a, D>
where
    D: PromiseNamingProtocol,
{
    pub(crate) fn new(fixture: &'a mut NamingFixture<D>) -> Self {
        Self {
            dsl: PromiseNamingDsl::new(&mut fixture.driver),
        }
    }

    // -------------------------------------------------------------------------
    // Rule 1: Valid promise names follow the root, direct-child, and nested
    // sub-child grammar
    // -------------------------------------------------------------------------

    #[scenario]
    #[valtron::test]
    pub async fn valid_root_promise_name_parses_with_depth_zero_and_no_parent(&mut self) {
        self.given_default_name_limits();
        self.when_parsing_promise_name("root", "order-42");
        self.then_parsed_root_has_expected_fields("root", "order-42");
    }

    #[scenario]
    #[valtron::test]
    pub async fn bare_segment_named_task_is_valid_as_a_root_name(&mut self) {
        self.given_default_name_limits();
        self.when_parsing_promise_name("root", "task");
        self.then_parsed_root_has_expected_fields("root", "task");
    }

    #[scenario]
    #[valtron::test]
    pub async fn bare_segment_named_task_is_valid_as_a_child_segment_under_another_root(&mut self) {
        self.given_default_name_limits();
        self.when_parsing_promise_name("child", "order.task");
        self.then_parsed_direct_child_has_expected_fields("child", "order.task", "order");
    }

    #[scenario]
    #[valtron::test]
    pub async fn valid_direct_child_name_parses_with_depth_one_and_root_as_parent(&mut self) {
        self.given_default_name_limits();
        self.when_building_direct_child_name("direct", "order-42", "charge");
        self.then_parsed_direct_child_has_expected_fields("direct", "order-42.charge", "order-42");
    }

    #[scenario]
    #[valtron::test]
    pub async fn valid_nested_sub_child_name_parses_with_exact_child_segment_depth_and_immediate_parent(
        &mut self,
    ) {
        self.given_default_name_limits();
        self.when_building_nested_chain("nested", "order-42", &["payment", "authorize", "retry-1"]);
        self.then_parsed_nested_chain_matches_expected(
            "nested",
            "order-42.payment::authorize::retry-1",
            "order-42",
            "order-42.payment::authorize",
            3,
            4,
        );
    }

    #[scenario]
    #[valtron::test]
    pub async fn formatting_and_reparsing_a_validated_promise_name_preserves_every_field_and_deterministic_id(
        &mut self,
    ) {
        self.given_default_name_limits();
        self.when_parsing_promise_name("orig", "wf-9.step-a::sub-b::leaf-c");
        self.then_round_trip_formatting_preserves_fields_and_ids("orig");
    }

    #[scenario]
    #[valtron::test]
    pub async fn name_matching_normalizes_to_lowercase_canonical_promise_and_id(&mut self) {
        self.given_default_name_limits();
        self.when_creating_mixed_case_promise_and_replaying_lowercase()
            .await;
        self.then_canonical_lowercase_name_and_replay_match().await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn relocating_named_child_calls_preserves_identical_unique_names_and_deterministic_ids(
        &mut self,
    ) {
        self.given_default_name_limits();
        self.when_building_intent_children_in_both_orders();
        self.then_relocated_intent_children_have_identical_names_and_ids();
    }

    // -------------------------------------------------------------------------
    // Rule 2: Segments forbid empty values, dots, colons, whitespace, control
    // characters, and leading task prefixes
    // -------------------------------------------------------------------------

    #[scenario]
    #[valtron::test]
    pub async fn promise_name_starting_with_reserved_task_prefix_fails_with_reserved_task_prefix_before_segment_checks(
        &mut self,
    ) {
        self.given_default_name_limits();
        self.when_parsing_reserved_task_prefix_names();
        self.then_all_recorded_errors_equal(&PromiseStoreError::ReservedTaskPrefix);
    }

    #[scenario]
    #[valtron::test]
    pub async fn root_name_containing_a_dot_fails_validation(&mut self) {
        self.given_default_name_limits();
        self.when_parsing_root_segment_with_dot();
        self.then_all_recorded_errors_equal(&PromiseStoreError::InvalidSegment);
    }

    #[scenario]
    #[valtron::test]
    pub async fn segment_containing_forbidden_characters_or_empty_text_fails(&mut self) {
        self.given_default_name_limits();
        self.when_parsing_forbidden_segments();
        self.then_all_recorded_errors_equal(&PromiseStoreError::InvalidSegment);
    }

    #[scenario]
    #[valtron::test]
    pub async fn malformed_raw_promise_names_fail_parsing(&mut self) {
        self.given_default_name_limits();
        self.when_parsing_malformed_promise_names();
        self.then_all_recorded_errors_are_invalid_name_or_segment();
    }

    // -------------------------------------------------------------------------
    // Rule 3: Backend NameLimits validate at construction and enforce bounds
    // without truncation
    // -------------------------------------------------------------------------

    #[scenario]
    #[valtron::test]
    pub async fn name_limits_rejects_zero_max_segment_bytes_or_max_name_bytes_smaller_than_max_segment_bytes(
        &mut self,
    ) {
        self.given_default_name_limits();
        self.when_constructing_invalid_name_limits();
        self.then_all_recorded_errors_equal(&PromiseStoreError::InvalidNameLimits);
    }

    #[scenario]
    #[valtron::test]
    pub async fn segment_exceeding_max_segment_bytes_fails_without_truncating(&mut self) {
        self.given_custom_name_limits(128, 16, 8);
        self.when_testing_segment_at_and_above_limit(16);
        self.then_all_recorded_errors_equal(&PromiseStoreError::SegmentTooLong);
    }

    #[scenario]
    #[valtron::test]
    pub async fn promise_name_at_max_name_bytes_succeeds_with_task_name_at_max_name_bytes_plus_six(
        &mut self,
    ) {
        self.given_custom_name_limits(24, 16, 8);
        self.when_building_direct_child_name("exact", "root1234", "child1234567890");
        self.then_exact_name_and_task_name_lengths_match_limits("exact");
    }

    #[scenario]
    #[valtron::test]
    pub async fn promise_name_exceeding_max_name_bytes_fails_without_truncating(&mut self) {
        self.given_custom_name_limits(24, 16, 8);
        self.when_building_name_exceeding_max_name_bytes();
        self.then_all_recorded_errors_equal(&PromiseStoreError::NameTooLong);
    }

    #[scenario]
    #[valtron::test]
    pub async fn nesting_depth_at_max_nesting_depth_succeeds_and_max_nesting_depth_plus_one_fails(
        &mut self,
    ) {
        self.given_custom_name_limits(256, 32, 3);
        self.when_nesting_to_limit_and_attempting_one_more(3);
        self.then_all_recorded_errors_equal(&PromiseStoreError::NestingDepthExceeded);
    }

    #[scenario]
    #[valtron::test]
    pub async fn reading_an_existing_stored_promise_succeeds_even_after_name_limits_are_tightened(
        &mut self,
    ) {
        self.given_a_stored_long_root_promise("long_root", 64).await;
        self.when_reopening_store_with_tighter_limits(16, 8, 2);
        self.then_existing_record_remains_readable_under_tighter_limits("long_root")
            .await;
    }

    // -------------------------------------------------------------------------
    // Rule 4: Compact IDs and derived intent segments join label and
    // deterministic identity without truncation
    // -------------------------------------------------------------------------

    #[scenario]
    #[valtron::test]
    pub async fn compact_id_helper_hashes_content_into_a_26_character_128_bit_blake3_base32_id(
        &mut self,
    ) {
        self.given_default_name_limits();
        self.when_computing_compact_ids_for_content_and_versions();
        self.then_compact_ids_are_26_char_base32_and_version_distinct();
    }

    #[scenario]
    #[valtron::test]
    pub async fn compact_id_helper_rejects_requested_lengths_outside_1_to_128_bytes(&mut self) {
        self.given_default_name_limits();
        self.when_testing_compact_id_length_bounds();
        self.then_compact_id_bounds_reject_out_of_range_and_accept_extremes();
    }

    #[scenario]
    #[valtron::test]
    pub async fn joining_a_label_with_a_context_value_or_uuid_builds_a_validated_segment(
        &mut self,
    ) {
        self.given_default_name_limits();
        self.when_joining_label_with_intent_and_uuid();
        self.then_label_joined_with_intent_and_uuid_builds_valid_segments();
    }

    #[scenario]
    #[valtron::test]
    pub async fn over_length_or_invalid_label_or_intent_segment_fails_without_truncating(
        &mut self,
    ) {
        self.given_default_name_limits();
        self.when_testing_over_length_and_invalid_intent_labels();
        self.then_over_length_and_invalid_intent_labels_failed_without_truncating();
    }

    // -------------------------------------------------------------------------
    // Rule 5: Store creation enforces the 5-step validation order, lineage
    // consistency, and Created vs Existing outcomes
    // -------------------------------------------------------------------------

    #[scenario]
    #[valtron::test]
    pub async fn creating_a_new_promise_or_task_returns_created_and_matching_replay_returns_existing_unchanged(
        &mut self,
    ) {
        self.given_default_name_limits();
        self.when_creating_and_replaying_matching_promise_and_task()
            .await;
        self.then_first_creates_returned_created_and_replays_returned_existing();
    }

    #[scenario]
    #[valtron::test]
    pub async fn invalid_signature_fails_before_name_syntax_or_lineage_checks(&mut self) {
        self.given_default_name_limits();
        self.when_submitting_forged_promise_and_task_with_invalid_names()
            .await;
        self.then_all_recorded_errors_equal(&PromiseStoreError::InvalidSignature);
    }

    #[scenario]
    #[valtron::test]
    pub async fn malformed_or_over_bound_unique_name_fails_before_lineage_or_idempotent_lookup(
        &mut self,
    ) {
        self.given_store_with_tight_name_limits(16, 8, 2);
        self.when_submitting_reserved_prefix_and_over_bound_names_with_missing_parent()
            .await;
        self.then_reserved_prefix_and_over_bound_names_failed_atomically()
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn creating_a_root_promise_with_a_child_shaped_unique_name_fails_atomically(
        &mut self,
    ) {
        self.given_default_name_limits();
        self.when_creating_root_promise_and_task_with_child_shaped_name()
            .await;
        self.then_all_recorded_errors_equal(&PromiseStoreError::InvalidLineage);
        self.then_attempted_name_was_not_stored("child_shaped")
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn creating_a_child_promise_with_a_missing_parent_fails_as_parent_not_found(
        &mut self,
    ) {
        self.given_default_name_limits();
        self.when_creating_child_task_with_missing_parent().await;
        self.then_last_failed_as_missing_parent();
        self.then_attempted_name_was_not_stored("missing_child")
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn creating_a_child_promise_whose_parsed_parent_disagrees_with_the_supplied_parent_fails_atomically(
        &mut self,
    ) {
        self.given_locked_root_task("root", ActorRole::WorkerA)
            .await;
        self.when_creating_child_with_disagreeing_parent_name("root")
            .await;
        self.then_last_failed_with(&PromiseStoreError::InvalidLineage);
        self.then_attempted_name_was_not_stored("wrong_child").await;
        self.then_root_task_remains_locked_with_original_fence("root")
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn creating_a_child_promise_whose_parsed_root_disagrees_with_root_scope_fails_atomically(
        &mut self,
    ) {
        self.given_locked_root_task("root", ActorRole::WorkerA)
            .await;
        self.when_creating_child_with_disagreeing_root_scope("root")
            .await;
        self.then_last_failed_with(&PromiseStoreError::InvalidLineage);
        self.then_attempted_name_was_not_stored("mismatched").await;
        self.then_root_task_remains_locked_with_original_fence("root")
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn worker_locked_on_a_nested_sub_child_spawns_a_detached_child_under_its_own_locked_task(
        &mut self,
    ) {
        self.given_locked_root_task("root", ActorRole::WorkerA)
            .await;
        self.given_locked_child_task("c1", "root", ActorRole::WorkerA, ActorRole::WorkerA, "c1")
            .await;
        self.given_locked_child_task("c2", "c1", ActorRole::WorkerA, ActorRole::WorkerB, "c2")
            .await;
        self.when_nested_worker_spawns_detached_branch("root", "c2", ActorRole::WorkerB)
            .await;
        self.then_detached_branch_is_created_and_parent_stays_locked("root", "c2")
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn worker_locked_on_a_nested_sub_child_cannot_spawn_a_child_claiming_parent_root_without_holding_roots_lock(
        &mut self,
    ) {
        self.given_locked_root_task("root", ActorRole::WorkerA)
            .await;
        self.given_locked_child_task("c1", "root", ActorRole::WorkerA, ActorRole::WorkerA, "c1")
            .await;
        self.given_locked_child_task("c2", "c1", ActorRole::WorkerA, ActorRole::WorkerB, "c2")
            .await;
        self.when_nested_worker_attempts_branch_under_root_without_roots_lock(
            "root",
            ActorRole::WorkerB,
        )
        .await;
        self.then_last_failed_with(&PromiseStoreError::NotOwner);
        self.then_attempted_name_was_not_stored("unauthorized")
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn promise_handle_and_bound_create_outcome_into_future_resolve_on_settlement(
        &mut self,
    ) {
        self.given_default_name_limits();
        self.when_settling_bound_taskless_promise_and_task_handles()
            .await;
        self.then_bound_taskless_promise_handle_resolved_on_settlement();
        self.and_bound_task_handle_resolved_on_settlement();
    }
}

type MemoryNamingFixture = NamingFixture<MemoryNamingDriver>;
naming_cases!(memory, MemoryNamingFixture);
