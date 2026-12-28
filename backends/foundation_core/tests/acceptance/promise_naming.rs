// Tests build simulated clocks and signers on purpose.
#![allow(clippy::disallowed_methods)]
#![cfg(all(feature = "valtron", feature = "test-clock"))]

//! Executable specification for Story 1 Feature 02: Intent-scoped naming and lineage.
//!
//! Structure:
//! - [`PromiseNamingProtocol`] defines the typed domain boundary with no business assertions.
//! - [`MemoryNamingDriver`] adapts [`MemoryPromiseStore`] and [`DurablePromises`] via [`PromiseFixture`].
//! - [`PromiseNamingDsl`] owns aliases, role defaults, step ordering, and all assertions.
//! - [`memory`] runs all 30 feature scenarios plus handle and future settlement verification.

#[path = "../infra/mod.rs"]
mod infra;

use crate::infra::fixtures::promise_fixture::PromiseFixture;
use crate::infra::helpers::promise_signer::TestActorSigner;
use core::future::Future;
use core::pin::Pin;
use ewe_specs::{AliasGenerator, CachedAlias};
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
    fn actor_public_key(&self, role: ActorRole) -> ActorPublicKey;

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

    fn with_limits(limits: NameLimits) -> Self {
        let fixture = PromiseFixture::new();
        let store = Arc::new(
            MemoryPromiseStore::with_name_limits(
                &fixture.ctx,
                fixture.verifier.clone(),
                PromiseConfig::default(),
                limits,
            )
            .expect("valid NameLimits for driver"),
        );
        Self { fixture, store }
    }

    fn reopen_with_limits(&mut self, limits: NameLimits) {
        let reopened = self
            .store
            .clone_with_name_limits(limits)
            .expect("valid NameLimits for reopened store");
        self.store = Arc::new(reopened);
    }

    fn durable_promises(&self) -> DurablePromises<MemoryPromiseStore> {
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
    last_outcome: Option<Result<CreateOutcome, PromiseStoreError>>,
}

impl<'a, D: PromiseNamingProtocol> PromiseNamingDsl<'a, D> {
    fn new(driver: &'a mut D) -> Self {
        Self {
            driver,
            aliases: CachedAlias::with_generator(ALIAS_GENERATOR.clone()),
            records: BTreeMap::new(),
            last_outcome: None,
        }
    }

    fn limits(&self) -> NameLimits {
        self.driver.name_limits()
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

    async fn given_locked_root_task(&mut self, alias: &str, worker: ActorRole) -> (Promise, u64) {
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
                    deadline: Some(deadline),
                    document: PromiseDocument::None,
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
        let fence = locked.task.as_ref().expect("task").fence;
        self.records.insert(alias.to_owned(), locked.clone());
        (locked, fence)
    }

    async fn given_locked_child_task(
        &mut self,
        alias: &str,
        parent_alias: &str,
        parent_worker: ActorRole,
        child_worker: ActorRole,
        child_segment: &str,
    ) -> (Promise, u64) {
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
                    deadline: Some(deadline),
                    document: PromiseDocument::None,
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
        let fence = locked.task.as_ref().expect("child task").fence;
        self.records.insert(alias.to_owned(), locked.clone());
        (locked, fence)
    }

    async fn when_creating_promise(&mut self, actor: ActorRole, req: CreatePromiseRequest) {
        self.last_outcome = Some(self.driver.create_promise(actor, req).await);
    }

    async fn when_creating_task(&mut self, actor: ActorRole, req: CreateTaskRequest) {
        self.last_outcome = Some(self.driver.create_task(actor, req).await);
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

mod memory {
    use super::*;
    use foundation_core::valtron::valtron_test;

    // -------------------------------------------------------------------------
    // Rule 1: Valid promise names follow the root, direct-child, and nested
    // sub-child grammar
    // -------------------------------------------------------------------------

    #[valtron_test]
    async fn valid_root_promise_name_parses_with_depth_zero_and_no_parent() {
        let driver = MemoryNamingDriver::new();
        let limits = driver.name_limits();
        assert_eq!(limits, NameLimits::in_memory_default());
        assert_eq!(limits.max_name_bytes, 1_024);
        assert_eq!(limits.max_segment_bytes, 128);
        assert_eq!(limits.max_nesting_depth, 32);

        let parsed = PromiseName::parse("order-42", limits).expect("valid root name must parse");
        assert_eq!(parsed.as_str(), "order-42");
        assert_eq!(parsed.depth(), 0);
        assert_eq!(parsed.root_name(), "order-42");
        assert_eq!(parsed.parent_name(), None);
        assert_eq!(parsed.segments().len(), 1);
        assert_eq!(parsed.segments()[0].as_str(), "order-42");
        assert_eq!(parsed.task_name().as_str(), "task::order-42");
    }

    #[valtron_test]
    async fn bare_segment_named_task_is_valid_as_a_root_name() {
        let driver = MemoryNamingDriver::new();
        let limits = driver.name_limits();

        let root_task = PromiseName::parse("task", limits).expect("bare root 'task' must parse");
        assert_eq!(root_task.depth(), 0);
        assert_eq!(root_task.root_name(), "task");
        assert_eq!(root_task.parent_name(), None);
        assert_eq!(root_task.task_name().as_str(), "task::task");
    }

    #[valtron_test]
    async fn bare_segment_named_task_is_valid_as_a_child_segment_under_another_root() {
        let driver = MemoryNamingDriver::new();
        let limits = driver.name_limits();

        let child_task =
            PromiseName::parse("order.task", limits).expect("direct child 'order.task' must parse");
        assert_eq!(child_task.depth(), 1);
        assert_eq!(child_task.root_name(), "order");
        assert_eq!(child_task.parent_name(), Some("order"));
        assert_eq!(child_task.task_name().as_str(), "task::order.task");
    }

    #[valtron_test]
    async fn valid_direct_child_name_parses_with_depth_one_and_root_as_parent() {
        let driver = MemoryNamingDriver::new();
        let limits = driver.name_limits();

        let root_seg = NameSegment::parse("order-42", limits).expect("root segment");
        let child_seg = NameSegment::parse("charge", limits).expect("child segment");
        let root = PromiseName::root(root_seg, limits).expect("root promise name");
        let direct = root.child(child_seg, limits).expect("direct child name");

        assert_eq!(direct.as_str(), "order-42.charge");
        assert_eq!(direct.depth(), 1);
        assert_eq!(direct.root_name(), "order-42");
        assert_eq!(direct.parent_name(), Some("order-42"));

        let reparsed = PromiseName::parse("order-42.charge", limits).expect("parse direct child");
        assert_eq!(reparsed, direct);
    }

    #[valtron_test]
    async fn valid_nested_sub_child_name_parses_with_exact_child_segment_depth_and_immediate_parent(
    ) {
        let driver = MemoryNamingDriver::new();
        let limits = driver.name_limits();

        let root = PromiseName::root(
            NameSegment::parse("order-42", limits).expect("root"),
            limits,
        )
        .expect("root name");
        let d1 = root
            .child(NameSegment::parse("payment", limits).expect("d1"), limits)
            .expect("depth 1");
        let d2 = d1
            .child(NameSegment::parse("authorize", limits).expect("d2"), limits)
            .expect("depth 2");
        let d3 = d2
            .child(NameSegment::parse("retry-1", limits).expect("d3"), limits)
            .expect("depth 3");

        assert_eq!(d3.as_str(), "order-42.payment::authorize::retry-1");
        assert_eq!(d3.depth(), 3);
        assert_eq!(d3.root_name(), "order-42");
        assert_eq!(d3.parent_name(), Some("order-42.payment::authorize"));
        assert_eq!(d3.segments().len(), 4);

        let parsed =
            PromiseName::parse("order-42.payment::authorize::retry-1", limits).expect("parse d3");
        assert_eq!(parsed, d3);
    }

    #[valtron_test]
    async fn formatting_and_reparsing_a_validated_promise_name_preserves_every_field_and_deterministic_id(
    ) {
        let driver = MemoryNamingDriver::new();
        let limits = driver.name_limits();

        let original = PromiseName::parse("wf-9.step-a::sub-b::leaf-c", limits).expect("parse");
        let formatted = original.to_string();
        let reparsed = PromiseName::parse(&formatted, limits).expect("reparse");

        assert_eq!(reparsed, original);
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

    #[valtron_test]
    async fn name_matching_normalizes_to_lowercase_canonical_promise_and_id() {
        let mut driver = MemoryNamingDriver::new();
        let mut dsl = PromiseNamingDsl::new(&mut driver);
        let limits = dsl.limits();
        let deadline = dsl.future_deadline();

        let upper_parsed = PromiseName::parse("Order-1", limits).expect("Order-1 parses");
        let lower_parsed = PromiseName::parse("order-1", limits).expect("order-1 parses");
        assert_eq!(upper_parsed, lower_parsed);
        assert_eq!(upper_parsed.as_str(), "order-1");
        assert_eq!(upper_parsed.promise_id(), lower_parsed.promise_id());

        dsl.when_creating_promise(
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
                deadline: Some(deadline),
                document: PromiseDocument::None,
            },
        )
        .await;
        let created = dsl
            .last_outcome
            .as_ref()
            .expect("outcome")
            .as_ref()
            .expect("Order-1 must create")
            .clone();
        assert!(created.is_created());
        assert_eq!(created.promise().unique_name, "order-1");
        assert_eq!(created.promise().root_scope, "order-1");
        assert_eq!(created.id(), PromiseId::from_unique_name("order-1"));

        let lower_lookup = dsl
            .driver
            .get_by_name("order-1")
            .await
            .expect("get_by_name lower")
            .expect("order-1 must find canonical promise");
        let upper_lookup = dsl
            .driver
            .get_by_name("Order-1")
            .await
            .expect("get_by_name upper")
            .expect("Order-1 must find canonical promise");
        assert_eq!(lower_lookup, *created.promise());
        assert_eq!(upper_lookup, *created.promise());

        // Replaying with lowercase name returns Existing with the same canonical PromiseId.
        dsl.when_creating_promise(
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
                deadline: Some(deadline),
                document: PromiseDocument::None,
            },
        )
        .await;
        let replay = dsl
            .last_outcome
            .as_ref()
            .expect("replay outcome")
            .as_ref()
            .expect("order-1 replay must succeed");
        assert!(replay.is_existing());
        assert_eq!(replay.promise(), created.promise());
        assert_eq!(replay.id(), created.id());
    }

    #[valtron_test]
    async fn relocating_named_child_calls_preserves_identical_unique_names_and_deterministic_ids() {
        let driver = MemoryNamingDriver::new();
        let limits = driver.name_limits();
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

        // Order A -> B.
        let seg_a1 = intent_charge
            .to_segment("charge_card", "1.0.0", limits)
            .expect("seg_a1");
        let seg_b1 = intent_receipt
            .to_segment("send_receipt", "1.0.0", limits)
            .expect("seg_b1");
        let name_a1 = root.child(seg_a1, limits).expect("name_a1");
        let name_b1 = root.child(seg_b1, limits).expect("name_b1");

        // Reordered B -> A.
        let seg_b2 = intent_receipt
            .to_segment("send_receipt", "1.0.0", limits)
            .expect("seg_b2");
        let seg_a2 = intent_charge
            .to_segment("charge_card", "1.0.0", limits)
            .expect("seg_a2");
        let name_b2 = root.child(seg_b2, limits).expect("name_b2");
        let name_a2 = root.child(seg_a2, limits).expect("name_a2");

        assert_eq!(name_a1.as_str(), name_a2.as_str());
        assert_eq!(name_a1.promise_id(), name_a2.promise_id());
        assert_eq!(name_b1.as_str(), name_b2.as_str());
        assert_eq!(name_b1.promise_id(), name_b2.promise_id());
    }

    // -------------------------------------------------------------------------
    // Rule 2: Segments forbid empty values, dots, colons, whitespace, control
    // characters, and leading task prefixes
    // -------------------------------------------------------------------------

    #[valtron_test]
    async fn promise_name_starting_with_reserved_task_prefix_fails_with_reserved_task_prefix_before_segment_checks(
    ) {
        let driver = MemoryNamingDriver::new();
        let limits = driver.name_limits();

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
            assert_eq!(err, PromiseStoreError::ReservedTaskPrefix);
        }
    }

    #[valtron_test]
    async fn root_name_containing_a_dot_fails_validation() {
        let driver = MemoryNamingDriver::new();
        let limits = driver.name_limits();

        let err = NameSegment::parse("order.42", limits)
            .expect_err("root segment containing a dot must fail");
        assert_eq!(err, PromiseStoreError::InvalidSegment);
    }

    #[valtron_test]
    async fn segment_containing_forbidden_characters_or_empty_text_fails() {
        let driver = MemoryNamingDriver::new();
        let limits = driver.name_limits();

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
            assert_eq!(
                err,
                PromiseStoreError::InvalidSegment,
                "expected InvalidSegment for {raw:?}"
            );
        }
    }

    #[valtron_test]
    async fn malformed_raw_promise_names_fail_parsing() {
        let driver = MemoryNamingDriver::new();
        let limits = driver.name_limits();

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
            assert!(
                matches!(
                    err,
                    PromiseStoreError::InvalidPromiseName | PromiseStoreError::InvalidSegment
                ),
                "unexpected error {err:?} for malformed name {raw:?}"
            );
        }
    }

    // -------------------------------------------------------------------------
    // Rule 3: Backend NameLimits validate at construction and enforce bounds
    // without truncation
    // -------------------------------------------------------------------------

    #[valtron_test]
    async fn name_limits_rejects_zero_max_segment_bytes_or_max_name_bytes_smaller_than_max_segment_bytes(
    ) {
        assert_eq!(
            NameLimits::new(100, 0, 8).unwrap_err(),
            PromiseStoreError::InvalidNameLimits
        );
        assert_eq!(
            NameLimits::new(0, 0, 8).unwrap_err(),
            PromiseStoreError::InvalidNameLimits
        );
        assert_eq!(
            NameLimits::new(32, 64, 8).unwrap_err(),
            PromiseStoreError::InvalidNameLimits
        );

        let invalid_struct = NameLimits {
            max_name_bytes: 16,
            max_segment_bytes: 32,
            max_nesting_depth: 4,
        };
        assert_eq!(
            invalid_struct.validate().unwrap_err(),
            PromiseStoreError::InvalidNameLimits
        );
    }

    #[valtron_test]
    async fn segment_exceeding_max_segment_bytes_fails_without_truncating() {
        let limits = NameLimits::new(128, 16, 8).expect("valid limits");
        let exact = "a".repeat(16);
        let parsed = NameSegment::parse(&exact, limits).expect("exact limit must succeed");
        assert_eq!(parsed.as_str().len(), 16);

        let too_long = "a".repeat(17);
        let err = NameSegment::parse(&too_long, limits)
            .expect_err("segment above max_segment_bytes must fail");
        assert_eq!(err, PromiseStoreError::SegmentTooLong);
    }

    #[valtron_test]
    async fn promise_name_at_max_name_bytes_succeeds_with_task_name_at_max_name_bytes_plus_six() {
        let limits = NameLimits::new(24, 16, 8).expect("valid limits");
        // "root1234" (8) + "." (1) + "child1234567890" (15) = 24 bytes exactly.
        let root = PromiseName::root(
            NameSegment::parse("root1234", limits).expect("root"),
            limits,
        )
        .expect("root");
        let exact = root
            .child(
                NameSegment::parse("child1234567890", limits).expect("child"),
                limits,
            )
            .expect("exact max_name_bytes must succeed");

        assert_eq!(exact.as_str().len(), limits.max_name_bytes);
        assert_eq!(exact.task_name().len(), limits.max_name_bytes + 6);
        assert_eq!(exact.task_name().len(), limits.max_task_name_bytes());
    }

    #[valtron_test]
    async fn promise_name_exceeding_max_name_bytes_fails_without_truncating() {
        let limits = NameLimits::new(24, 16, 8).expect("valid limits");
        let root = PromiseName::root(
            NameSegment::parse("root1234", limits).expect("root"),
            limits,
        )
        .expect("root");
        // 8 + 1 + 16 = 25 > 24.
        let child = NameSegment::parse("child12345678901", limits).expect("valid 16-byte segment");
        let err = root
            .child(child, limits)
            .expect_err("name exceeding max_name_bytes must fail");
        assert_eq!(err, PromiseStoreError::NameTooLong);
    }

    #[valtron_test]
    async fn nesting_depth_at_max_nesting_depth_succeeds_and_max_nesting_depth_plus_one_fails() {
        let limits = NameLimits::new(256, 32, 3).expect("valid limits");
        let mut current =
            PromiseName::root(NameSegment::parse("r", limits).expect("r"), limits).expect("root");
        for idx in 1..=3 {
            let seg = NameSegment::parse(&format!("c{idx}"), limits).expect("seg");
            current = current.child(seg, limits).expect("depth within limit");
            assert_eq!(current.depth(), idx);
        }

        let extra = NameSegment::parse("c4", limits).expect("c4");
        let err = current
            .child(extra, limits)
            .expect_err("depth max_nesting_depth + 1 must fail");
        assert_eq!(err, PromiseStoreError::NestingDepthExceeded);
    }

    #[valtron_test]
    async fn reading_an_existing_stored_promise_succeeds_even_after_name_limits_are_tightened() {
        let mut driver = MemoryNamingDriver::new();
        let long_root = "r".repeat(64);
        let deadline = driver.now_ms() + DEFAULT_DEADLINE_OFFSET_MS;

        let created = driver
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
                    deadline: Some(deadline),
                    document: PromiseDocument::None,
                },
            )
            .await
            .expect("store under default limits")
            .into_promise();

        // Tighten limits to 16 bytes on a reopened store over the same records.
        let tighter = NameLimits::new(16, 8, 2).expect("valid tighter limits");
        driver.reopen_with_limits(tighter);
        assert_eq!(driver.name_limits(), tighter);

        let by_name = driver
            .get_by_name(&long_root)
            .await
            .expect("get_by_name must succeed")
            .expect("record must remain readable by name");
        let by_id = driver
            .get_by_id(created.id)
            .await
            .expect("get_by_id must succeed")
            .expect("record must remain readable by id");
        assert_eq!(by_name, created);
        assert_eq!(by_id, created);
    }

    // -------------------------------------------------------------------------
    // Rule 4: Compact IDs and derived intent segments join label and
    // deterministic identity without truncation
    // -------------------------------------------------------------------------

    #[valtron_test]
    async fn compact_id_helper_hashes_content_into_a_26_character_128_bit_blake3_base32_id() {
        let id1 = CompactId::from_bytes("1.0.0", b"invoice:2026:001");
        let id2 = CompactId::from_bytes("1.0.0", b"invoice:2026:001");
        let id3 = CompactId::from_bytes("1.0.0", b"invoice:2026:002");
        let id_v2 = CompactId::from_bytes("2.0.0", b"invoice:2026:001");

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

    #[valtron_test]
    async fn compact_id_helper_rejects_requested_lengths_outside_1_to_128_bytes() {
        assert_eq!(
            CompactId::from_bytes_with_len("1.0.0", b"abc", 0).unwrap_err(),
            PromiseStoreError::InvalidCompactIdLength
        );
        assert_eq!(
            CompactId::from_bytes_with_len("1.0.0", b"abc", 129).unwrap_err(),
            PromiseStoreError::InvalidCompactIdLength
        );

        let min = CompactId::from_bytes_with_len("1.0.0", b"abc", 1).expect("len 1 valid");
        let max = CompactId::from_bytes_with_len("1.0.0", b"abc", 128).expect("len 128 valid");
        assert_eq!(min.as_str().len(), 1);
        assert_eq!(max.as_str().len(), 128);
    }

    #[valtron_test]
    async fn joining_a_label_with_a_context_value_or_uuid_builds_a_validated_segment() {
        let driver = MemoryNamingDriver::new();
        let limits = driver.name_limits();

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
        assert_eq!(seg_intent_1, seg_intent_2);
        assert_eq!(
            seg_intent_1.as_str(),
            format!("charge_card-{}", intent.compact_id("1.0.0"))
        );

        let uuid = UuidV8::from_blake3_seed(b"uuid-seed-42");
        let uuid_bytes = *uuid.as_uuid().as_bytes();
        let compact_uuid = CompactId::from_uuid(uuid);
        assert_eq!(compact_uuid.as_str().len(), 26);
        assert!(compact_uuid
            .as_str()
            .bytes()
            .all(|b| matches!(b, b'a'..=b'z' | b'2'..=b'7')));
        let seg_uuid = NameSegment::from_label_and_uuid("charge_card", uuid_bytes, limits)
            .expect("uuid segment");
        assert_eq!(seg_uuid.as_str(), format!("charge_card-{compact_uuid}"));
    }

    #[valtron_test]
    async fn over_length_or_invalid_label_or_intent_segment_fails_without_truncating() {
        let tight = NameLimits::new(64, 24, 8).expect("valid limits");
        let intent = PaymentIntent {
            account: "acct_overflow".to_owned(),
            amount_cents: 500,
        };
        // "charge_card" (11) + "-" (1) + 26 = 38 > 24.
        let err = NameSegment::from_label_and_intent("charge_card", "1.0.0", &intent, tight)
            .expect_err("over-length combined intent segment must fail");
        assert_eq!(err, PromiseStoreError::SegmentTooLong);

        let default_limits = NameLimits::in_memory_default();
        for bad_label in ["", "bad.label", "bad:label", "bad label"] {
            let err =
                NameSegment::from_label_and_intent(bad_label, "1.0.0", &intent, default_limits)
                    .expect_err("invalid label must fail");
            assert_eq!(err, PromiseStoreError::InvalidSegment);
        }
    }

    // -------------------------------------------------------------------------
    // Rule 5: Store creation enforces the 5-step validation order, lineage
    // consistency, and Created vs Existing outcomes
    // -------------------------------------------------------------------------

    #[valtron_test]
    async fn creating_a_new_promise_or_task_returns_created_and_matching_replay_returns_existing_unchanged(
    ) {
        let mut driver = MemoryNamingDriver::new();
        let dsl = PromiseNamingDsl::new(&mut driver);
        let root_p = dsl.root_alias("prom");
        let root_t = dsl.root_alias("task");
        let deadline = dsl.future_deadline();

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
            deadline: Some(deadline),
            document: PromiseDocument::None,
        };
        let first_p = dsl
            .driver
            .create_promise(ActorRole::Requester, p_req.clone())
            .await
            .expect("first create_promise");
        assert!(first_p.is_created());
        assert!(!first_p.is_existing());

        let replay_p = dsl
            .driver
            .create_promise(ActorRole::WorkerA, p_req)
            .await
            .expect("replay create_promise");
        assert!(replay_p.is_existing());
        assert!(!replay_p.is_created());
        assert_eq!(replay_p.promise(), first_p.promise());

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
            deadline: Some(deadline),
            document: PromiseDocument::None,
        };
        let first_t = dsl
            .driver
            .create_task(ActorRole::Requester, t_req.clone())
            .await
            .expect("first create_task");
        assert!(first_t.is_created());

        let replay_t = dsl
            .driver
            .create_task(ActorRole::WorkerB, t_req)
            .await
            .expect("replay create_task");
        assert!(replay_t.is_existing());
        assert_eq!(replay_t.promise(), first_t.promise());
    }

    #[valtron_test]
    async fn invalid_signature_fails_before_name_syntax_or_lineage_checks() {
        let mut driver = MemoryNamingDriver::new();
        let dsl = PromiseNamingDsl::new(&mut driver);
        let deadline = dsl.future_deadline();

        let err_p = dsl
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
                    deadline: Some(deadline),
                    document: PromiseDocument::None,
                },
            )
            .await
            .expect_err("forged promise must fail with InvalidSignature first");
        assert_eq!(err_p, PromiseStoreError::InvalidSignature);

        let err_t = dsl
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
                    deadline: Some(deadline),
                    document: PromiseDocument::None,
                },
            )
            .await
            .expect_err("forged task must fail with InvalidSignature first");
        assert_eq!(err_t, PromiseStoreError::InvalidSignature);
    }

    #[valtron_test]
    async fn malformed_or_over_bound_unique_name_fails_before_lineage_or_idempotent_lookup() {
        let tight = NameLimits::new(16, 8, 2).expect("valid limits");
        let mut driver = MemoryNamingDriver::with_limits(tight);
        let mut dsl = PromiseNamingDsl::new(&mut driver);
        let deadline = dsl.future_deadline();

        // Reserved prefix fails with ReservedTaskPrefix before missing parent check.
        dsl.when_creating_promise(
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
                deadline: Some(deadline),
                document: PromiseDocument::None,
            },
        )
        .await;
        dsl.then_last_failed_with(&PromiseStoreError::ReservedTaskPrefix);
        dsl.then_nothing_stored_for("task::abc").await;

        // Over-bound segment fails with SegmentTooLong before lineage check.
        let over_seg = "aaaaaaaaa".to_owned(); // 9 > 8
        dsl.when_creating_task(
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
                deadline: Some(deadline),
                document: PromiseDocument::None,
            },
        )
        .await;
        dsl.then_last_failed_with(&PromiseStoreError::SegmentTooLong);
        dsl.then_nothing_stored_for(&over_seg).await;
    }

    #[valtron_test]
    async fn creating_a_root_promise_with_a_child_shaped_unique_name_fails_atomically() {
        let mut driver = MemoryNamingDriver::new();
        let mut dsl = PromiseNamingDsl::new(&mut driver);
        let root_name = dsl.root_alias("root_dot");
        let child_shaped = format!("{root_name}.child");
        let deadline = dsl.future_deadline();

        dsl.when_creating_promise(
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
                deadline: Some(deadline),
                document: PromiseDocument::None,
            },
        )
        .await;
        dsl.then_last_failed_with(&PromiseStoreError::InvalidLineage);
        dsl.then_nothing_stored_for(&child_shaped).await;

        dsl.when_creating_task(
            ActorRole::Requester,
            CreateTaskRequest {
                unique_name: child_shaped.clone(),
                root_scope: root_name,
                parent: None,
                parent_fence: None,
                detached: false,
                action_name: DEFAULT_ACTION.to_owned(),
                version: DEFAULT_VERSION.to_owned(),
                data: PromisePayload::empty(),
                metadata: BTreeMap::new(),
                deadline: Some(deadline),
                document: PromiseDocument::None,
            },
        )
        .await;
        dsl.then_last_failed_with(&PromiseStoreError::InvalidLineage);
        dsl.then_nothing_stored_for(&child_shaped).await;
    }

    #[valtron_test]
    async fn creating_a_child_promise_with_a_missing_parent_fails_as_parent_not_found() {
        let mut driver = MemoryNamingDriver::new();
        let mut dsl = PromiseNamingDsl::new(&mut driver);
        let root_name = dsl.root_alias("missing_parent_root");
        let child_name = format!("{root_name}.child");
        let missing_parent_id = PromiseId::from_unique_name(&root_name);
        let deadline = dsl.future_deadline();

        dsl.when_creating_task(
            ActorRole::WorkerA,
            CreateTaskRequest {
                unique_name: child_name.clone(),
                root_scope: root_name,
                parent: Some(missing_parent_id),
                parent_fence: Some(1),
                detached: false,
                action_name: DEFAULT_ACTION.to_owned(),
                version: DEFAULT_VERSION.to_owned(),
                data: PromisePayload::empty(),
                metadata: BTreeMap::new(),
                deadline: Some(deadline),
                document: PromiseDocument::None,
            },
        )
        .await;
        let err = dsl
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
        dsl.then_nothing_stored_for(&child_name).await;
    }

    #[valtron_test]
    async fn creating_a_child_promise_whose_parsed_parent_disagrees_with_the_supplied_parent_fails_atomically(
    ) {
        let mut driver = MemoryNamingDriver::new();
        let mut dsl = PromiseNamingDsl::new(&mut driver);
        let (root, root_fence) = dsl.given_locked_root_task("root", ActorRole::WorkerA).await;
        let wrong_child = format!("{}.other::leaf", root.unique_name);
        let deadline = dsl.future_deadline();

        dsl.when_creating_task(
            ActorRole::WorkerA,
            CreateTaskRequest {
                unique_name: wrong_child.clone(),
                root_scope: root.root_scope.clone(),
                parent: Some(root.id),
                parent_fence: Some(root_fence),
                detached: false,
                action_name: DEFAULT_ACTION.to_owned(),
                version: DEFAULT_VERSION.to_owned(),
                data: PromisePayload::empty(),
                metadata: BTreeMap::new(),
                deadline: Some(deadline),
                document: PromiseDocument::None,
            },
        )
        .await;
        dsl.then_last_failed_with(&PromiseStoreError::InvalidLineage);
        dsl.then_nothing_stored_for(&wrong_child).await;

        let reloaded = dsl
            .driver
            .get_by_id(root.id)
            .await
            .expect("get_by_id")
            .expect("root exists");
        let task = reloaded.task.expect("root task");
        assert_eq!(task.status, TaskStatus::Locked);
        assert_eq!(task.fence, root_fence);
    }

    #[valtron_test]
    async fn creating_a_child_promise_whose_parsed_root_disagrees_with_root_scope_fails_atomically()
    {
        let mut driver = MemoryNamingDriver::new();
        let mut dsl = PromiseNamingDsl::new(&mut driver);
        let (root, root_fence) = dsl.given_locked_root_task("root", ActorRole::WorkerA).await;
        let other_root = dsl.root_alias("other_root");
        let mismatched = format!("{other_root}.child");
        let deadline = dsl.future_deadline();

        dsl.when_creating_task(
            ActorRole::WorkerA,
            CreateTaskRequest {
                unique_name: mismatched.clone(),
                root_scope: root.root_scope.clone(),
                parent: Some(root.id),
                parent_fence: Some(root_fence),
                detached: false,
                action_name: DEFAULT_ACTION.to_owned(),
                version: DEFAULT_VERSION.to_owned(),
                data: PromisePayload::empty(),
                metadata: BTreeMap::new(),
                deadline: Some(deadline),
                document: PromiseDocument::None,
            },
        )
        .await;
        dsl.then_last_failed_with(&PromiseStoreError::InvalidLineage);
        dsl.then_nothing_stored_for(&mismatched).await;

        let reloaded = dsl
            .driver
            .get_by_id(root.id)
            .await
            .expect("get_by_id")
            .expect("root exists");
        let task = reloaded.task.expect("root task");
        assert_eq!(task.status, TaskStatus::Locked);
        assert_eq!(task.fence, root_fence);
    }

    #[valtron_test]
    async fn worker_locked_on_a_nested_sub_child_spawns_a_detached_child_under_its_own_locked_task()
    {
        let mut driver = MemoryNamingDriver::new();
        let mut dsl = PromiseNamingDsl::new(&mut driver);
        let (root, _) = dsl.given_locked_root_task("root", ActorRole::WorkerA).await;
        let (_c1, _) = dsl
            .given_locked_child_task("c1", "root", ActorRole::WorkerA, ActorRole::WorkerA, "c1")
            .await;
        let (c2, c2_fence) = dsl
            .given_locked_child_task("c2", "c1", ActorRole::WorkerA, ActorRole::WorkerB, "c2")
            .await;

        let branch_name = format!("{}::branch", c2.unique_name);
        let deadline = dsl.future_deadline();
        dsl.when_creating_task(
            ActorRole::WorkerB,
            CreateTaskRequest {
                unique_name: branch_name.clone(),
                root_scope: root.root_scope.clone(),
                parent: Some(c2.id),
                parent_fence: Some(c2_fence),
                detached: true,
                action_name: DEFAULT_ACTION.to_owned(),
                version: DEFAULT_VERSION.to_owned(),
                data: PromisePayload::binary(b"detached-branch"),
                metadata: BTreeMap::new(),
                deadline: Some(deadline),
                document: PromiseDocument::None,
            },
        )
        .await;

        let outcome = dsl
            .last_outcome
            .as_ref()
            .expect("outcome")
            .as_ref()
            .expect("detached branch must succeed");
        assert!(outcome.is_created());
        let branch = outcome.promise();
        assert_eq!(branch.root, Some(root.id));
        assert_eq!(branch.parent, Some(c2.id));
        assert!(branch.detached);

        let parsed =
            PromiseName::parse(&branch.unique_name, dsl.limits()).expect("branch name must parse");
        assert_eq!(parsed.root_name(), root.unique_name);
        assert_eq!(parsed.parent_name(), Some(c2.unique_name.as_str()));
        assert_eq!(parsed.depth(), 3);

        // c2 stays Locked without blocking.
        let reloaded_c2 = dsl
            .driver
            .get_by_id(c2.id)
            .await
            .expect("get_by_id")
            .expect("c2 exists");
        assert_eq!(
            reloaded_c2.task.expect("c2 task").status,
            TaskStatus::Locked
        );
    }

    #[valtron_test]
    async fn worker_locked_on_a_nested_sub_child_cannot_spawn_a_child_claiming_parent_root_without_holding_roots_lock(
    ) {
        let mut driver = MemoryNamingDriver::new();
        let mut dsl = PromiseNamingDsl::new(&mut driver);
        let (root, root_fence) = dsl.given_locked_root_task("root", ActorRole::WorkerA).await;
        let (_c1, _) = dsl
            .given_locked_child_task("c1", "root", ActorRole::WorkerA, ActorRole::WorkerA, "c1")
            .await;
        let (_c2, _) = dsl
            .given_locked_child_task("c2", "c1", ActorRole::WorkerA, ActorRole::WorkerB, "c2")
            .await;

        let unauthorized_branch = format!("{}.branch", root.unique_name);
        let deadline = dsl.future_deadline();
        dsl.when_creating_task(
            ActorRole::WorkerB,
            CreateTaskRequest {
                unique_name: unauthorized_branch.clone(),
                root_scope: root.root_scope.clone(),
                parent: Some(root.id),
                parent_fence: Some(root_fence),
                detached: true,
                action_name: DEFAULT_ACTION.to_owned(),
                version: DEFAULT_VERSION.to_owned(),
                data: PromisePayload::empty(),
                metadata: BTreeMap::new(),
                deadline: Some(deadline),
                document: PromiseDocument::None,
            },
        )
        .await;
        dsl.then_last_failed_with(&PromiseStoreError::NotOwner);
        dsl.then_nothing_stored_for(&unauthorized_branch).await;
    }

    #[valtron_test]
    async fn promise_handle_and_bound_create_outcome_into_future_resolve_on_settlement() {
        let driver = MemoryNamingDriver::new();
        let promises = driver.durable_promises();
        assert_eq!(promises.name_limits(), NameLimits::in_memory_default());
        let deadline = driver.now_ms() + DEFAULT_DEADLINE_OFFSET_MS;

        // 1. Taskless promise: inspect PromiseHandle, then settle while awaiting into_future().
        let bound_p: BoundCreateOutcome<MemoryPromiseStore> = promises
            .create_promise(driver.sign(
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
                    deadline: Some(deadline),
                    document: PromiseDocument::None,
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

        let settle_req = driver.sign(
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
        assert_eq!(waited_p.status, PromiseStatus::Resolved);
        assert_eq!(
            waited_p.result.as_ref(),
            Some(&PromisePayload::binary(b"resolved-value"))
        );
        assert_eq!(waited_p, settled_p);

        // 2. Task-backed promise: inspect PromiseHandle task fields and await task settlement.
        let bound_t = promises
            .create_task(driver.sign(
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
                    deadline: Some(deadline),
                    document: PromiseDocument::None,
                },
            ))
            .await
            .expect("create_task");
        let task_handle = bound_t.handle();
        assert_eq!(task_handle.task_id, bound_t.task_id());
        assert!(task_handle.task_id.is_some());
        assert_eq!(task_handle.task_status, Some(TaskStatus::Pending));

        let locked = promises
            .lock_task(driver.sign(
                ActorRole::WorkerA,
                LockTaskRequest {
                    promise_id: task_handle.id,
                    lease_duration_ms: DEFAULT_LEASE_MS,
                },
            ))
            .await
            .expect("lock_task");
        let fence = locked.task.as_ref().expect("task").fence;
        let settle_task_req = driver.sign(
            ActorRole::WorkerA,
            SettleTaskRequest {
                promise_id: task_handle.id,
                fence,
                version: DEFAULT_VERSION.to_owned(),
                status: TaskStatus::Fulfilled,
                result: Some(PromisePayload::binary(b"task-done")),
            },
        );
        let (waited_t, settled_t) =
            futures_lite::future::zip(bound_t.into_future(), promises.settle_task(settle_task_req))
                .await;
        let waited_t = waited_t.expect("task into_future must resolve");
        let settled_t = settled_t.expect("settle_task must succeed");
        assert_eq!(waited_t.status, PromiseStatus::Resolved);
        assert_eq!(
            waited_t.result.as_ref(),
            Some(&PromisePayload::binary(b"task-done"))
        );
        assert_eq!(waited_t, settled_t);
    }
}
