//! Executable specification for Story 14 Part 1: Paginated promise streaming,
//! filtered audit streaming, and audit-log pruning with monotonic `seq` preservation.
//!
//! Structure:
//! - [`AuditStreamingAndPruningProtocol`] defines the typed domain boundary with no assertions.
//! - [`MemoryAuditStreamingAndPruningDriver`] adapts [`MemoryPromiseStore`].
//! - [`AuditStreamingAndPruningDsl`] owns defaults, step ordering, and all assertions.
//! - [`AuditStreamingAndPruningSpec`] runs all Story 14 Part 1 scenarios.

use super::valtron;
use crate::infra::helpers::promise_signer::{TestActorSigner, TestSignatureVerifier};
use core::future::Future;
use core::ops::{Deref, DerefMut};
use core::pin::Pin;
use ewe_specs::{scenario, specification, AsyncFixture};
use foundation_compact::time::unix_millis;
use foundation_context::{Clock, Ctx};
use foundation_core::durable::promises::shared::{
    AuditDeleteFilter, AuditEntryId, AuditEventPage, AuditEventType, AuditStreamFilter,
    CalendarDate, CanonicalSigningPayload, CreateOutcome, CreatePromiseRequest, CreateTaskRequest,
    LockTaskRequest, MemoryPromiseStore, MetricsTimeFilter, Promise, PromiseAuditEvent,
    PromiseConfig, PromiseDocument, PromiseId, PromisePage, PromisePayload, PromiseStatus,
    PromiseStore, PromiseStoreError, PromiseStreamFilter, SettlePromiseRequest, SignedRequest,
};
use foundation_core::valtron::SimulatedClock;
use serde_json::json;
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

const DEFAULT_DEADLINE_MS: u64 = 60_000;

type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// Protocol boundary for paginated promise listing, audit streaming, and audit pruning.
trait AuditStreamingAndPruningProtocol: Send + Sync {
    fn now_ms(&self) -> u64;
    fn advance_ms(&self, delta_ms: u64);
    fn set_wall_time_ms(&self, epoch_ms: u64);
    fn configure(&mut self, config: PromiseConfig);

    fn create_promise(
        &self,
        req: CreatePromiseRequest,
    ) -> BoxFuture<'_, Result<CreateOutcome, PromiseStoreError>>;

    fn create_task(
        &self,
        req: CreateTaskRequest,
    ) -> BoxFuture<'_, Result<CreateOutcome, PromiseStoreError>>;

    fn lock_task(&self, req: LockTaskRequest) -> BoxFuture<'_, Result<Promise, PromiseStoreError>>;

    fn settle_promise(
        &self,
        req: SettlePromiseRequest,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>>;

    fn list_promises_page(
        &self,
        filter: PromiseStreamFilter,
        cursor: Option<String>,
    ) -> BoxFuture<'_, Result<PromisePage, PromiseStoreError>>;

    fn list_audit_page(
        &self,
        filter: AuditStreamFilter,
        after_seq: Option<u64>,
    ) -> BoxFuture<'_, Result<AuditEventPage, PromiseStoreError>>;

    fn delete_audit_logs(
        &self,
        filter: AuditDeleteFilter,
    ) -> BoxFuture<'_, Result<u64, PromiseStoreError>>;
}

/// In-memory driver backing [`AuditStreamingAndPruningProtocol`].
struct MemoryAuditStreamingAndPruningDriver {
    clock: Arc<SimulatedClock>,
    ctx: Ctx,
    verifier: Arc<TestSignatureVerifier>,
    requester: TestActorSigner,
    store: Arc<MemoryPromiseStore>,
}

impl MemoryAuditStreamingAndPruningDriver {
    fn new() -> Self {
        let clock = Arc::new(SimulatedClock::new(Duration::from_hours(494_868)));
        let ctx = Ctx::fixed(Arc::clone(&clock) as Arc<dyn Clock>);
        let requester = TestActorSigner::from_name("story14-requester");
        let verifier = Arc::new(TestSignatureVerifier::new());
        verifier.register(&requester);
        let store = Arc::new(MemoryPromiseStore::new(
            &ctx,
            Arc::clone(&verifier) as Arc<dyn foundation_compact::crypto::SignatureVerifier>,
            PromiseConfig::default(),
        ));
        Self {
            clock,
            ctx,
            verifier,
            requester,
            store,
        }
    }

    fn sign<T: CanonicalSigningPayload>(&self, payload: T) -> SignedRequest<T> {
        SignedRequest::sign(&self.requester, payload).expect("sign request")
    }
}

impl AuditStreamingAndPruningProtocol for MemoryAuditStreamingAndPruningDriver {
    fn now_ms(&self) -> u64 {
        u64::try_from(unix_millis(self.clock.wall_now())).expect("non-negative clock ms")
    }

    fn advance_ms(&self, delta_ms: u64) {
        self.clock.advance_wall(Duration::from_millis(delta_ms));
    }

    fn set_wall_time_ms(&self, epoch_ms: u64) {
        let now = self.now_ms();
        if epoch_ms > now {
            self.clock
                .advance_wall(Duration::from_millis(epoch_ms - now));
        }
    }

    fn configure(&mut self, config: PromiseConfig) {
        self.store = Arc::new(MemoryPromiseStore::new(
            &self.ctx,
            Arc::clone(&self.verifier) as Arc<dyn foundation_compact::crypto::SignatureVerifier>,
            config,
        ));
    }

    fn create_promise(
        &self,
        req: CreatePromiseRequest,
    ) -> BoxFuture<'_, Result<CreateOutcome, PromiseStoreError>> {
        let signed = self.sign(req);
        Box::pin(async move { self.store.create_promise(signed).await })
    }

    fn create_task(
        &self,
        req: CreateTaskRequest,
    ) -> BoxFuture<'_, Result<CreateOutcome, PromiseStoreError>> {
        let signed = self.sign(req);
        Box::pin(async move { self.store.create_task(signed).await })
    }

    fn lock_task(&self, req: LockTaskRequest) -> BoxFuture<'_, Result<Promise, PromiseStoreError>> {
        let signed = self.sign(req);
        Box::pin(async move { self.store.lock_task(signed).await })
    }

    fn settle_promise(
        &self,
        req: SettlePromiseRequest,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>> {
        let signed = self.sign(req);
        Box::pin(async move { self.store.settle_promise(signed).await })
    }

    fn list_promises_page(
        &self,
        filter: PromiseStreamFilter,
        cursor: Option<String>,
    ) -> BoxFuture<'_, Result<PromisePage, PromiseStoreError>> {
        Box::pin(async move { self.store.list_promises_page(filter, cursor).await })
    }

    fn list_audit_page(
        &self,
        filter: AuditStreamFilter,
        after_seq: Option<u64>,
    ) -> BoxFuture<'_, Result<AuditEventPage, PromiseStoreError>> {
        Box::pin(async move { self.store.list_audit_page(filter, after_seq).await })
    }

    fn delete_audit_logs(
        &self,
        filter: AuditDeleteFilter,
    ) -> BoxFuture<'_, Result<u64, PromiseStoreError>> {
        Box::pin(async move { self.store.delete_audit_logs(filter).await })
    }
}

/// Domain-Specific Language (DSL) owning scenario state and assertions for Story 14 Part 1.
struct AuditStreamingAndPruningDsl<P: AuditStreamingAndPruningProtocol> {
    protocol: P,
    promises_by_label: BTreeMap<String, PromiseId>,
    locked_roots: BTreeMap<String, (PromiseId, u64, u64)>,
    streamed_promises: Vec<Promise>,
    observed_page_sizes: Vec<usize>,
    last_promise_error: Option<PromiseStoreError>,
    streamed_audit_events: Vec<PromiseAuditEvent>,
    last_deleted_count: u64,
    max_seq_before_delete: u64,
    newest_audit_events: Vec<PromiseAuditEvent>,
}

impl<P: AuditStreamingAndPruningProtocol> AuditStreamingAndPruningDsl<P> {
    fn new(protocol: P) -> Self {
        Self {
            protocol,
            promises_by_label: BTreeMap::new(),
            locked_roots: BTreeMap::new(),
            streamed_promises: Vec::new(),
            observed_page_sizes: Vec::new(),
            last_promise_error: None,
            streamed_audit_events: Vec::new(),
            last_deleted_count: 0,
            max_seq_before_delete: 0,
            newest_audit_events: Vec::new(),
        }
    }

    fn given_store_configured(&mut self, config: PromiseConfig) {
        self.protocol.configure(config);
    }

    fn given_wall_time_ms(&self, epoch_ms: u64) {
        self.protocol.set_wall_time_ms(epoch_ms);
    }

    fn when_clock_advances_ms(&self, delta_ms: u64) {
        self.protocol.advance_ms(delta_ms);
    }

    #[allow(clippy::too_many_lines)]
    async fn given_promise(
        &mut self,
        label: &str,
        unique_name: &str,
        action_name: &str,
        ancestry_group_id: Option<&str>,
        settle_as: Option<PromiseStatus>,
    ) {
        let now = self.protocol.now_ms();
        let (root_scope, parent, parent_fence, detached) =
            if let Some((scope, _)) = unique_name.split_once('.') {
                let (root_id, root_fence) =
                    if let Some(&(id, fence, expires_at)) = self.locked_roots.get(scope) {
                        if now < expires_at {
                            (id, fence)
                        } else {
                            let relocked = self
                                .protocol
                                .lock_task(LockTaskRequest {
                                    promise_id: id,
                                    lease_duration_ms: 3_600_000,
                                })
                                .await
                                .expect("relock root task");
                            let task = relocked.task.as_ref().expect("root task");
                            let new_exp = task.lock_expires_at.unwrap_or(now);
                            self.locked_roots
                                .insert(scope.to_owned(), (id, task.fence, new_exp));
                            (id, task.fence)
                        }
                    } else {
                        let root_req = CreateTaskRequest {
                            unique_name: scope.to_owned(),
                            root_scope: scope.to_owned(),
                            parent: None,
                            parent_fence: None,
                            detached: false,
                            action_name: String::from("root_workflow"),
                            version: String::from("1.0.0"),
                            data: PromisePayload::json(json!({ "root": scope })),
                            metadata: BTreeMap::new(),
                            start_at: None,
                            deadline: Some(now + 86_400_000),
                            document: PromiseDocument::None,
                            retry_policy: None,
                            quarantine_policy: None,
                            ancestry_group_id: None,
                            awaiting_trigger: false,
                            scope: None,
                        };
                        let root_id = self
                            .protocol
                            .create_task(root_req)
                            .await
                            .expect("create root task")
                            .id();
                        let locked = self
                            .protocol
                            .lock_task(LockTaskRequest {
                                promise_id: root_id,
                                lease_duration_ms: 3_600_000,
                            })
                            .await
                            .expect("lock root task");
                        let task = locked.task.as_ref().expect("root task");
                        let exp = task.lock_expires_at.unwrap_or(now);
                        self.locked_roots
                            .insert(scope.to_owned(), (root_id, task.fence, exp));
                        (root_id, task.fence)
                    };
                (scope.to_owned(), Some(root_id), Some(root_fence), true)
            } else {
                (unique_name.to_owned(), None, None, false)
            };
        let req = CreatePromiseRequest {
            unique_name: unique_name.to_owned(),
            root_scope,
            parent,
            parent_fence,
            detached,
            action_name: action_name.to_owned(),
            version: Some(String::from("1.0.0")),
            data: PromisePayload::json(json!({ "label": label })),
            metadata: BTreeMap::new(),
            start_at: None,
            deadline: Some(now + DEFAULT_DEADLINE_MS),
            document: PromiseDocument::None,
            quarantine_policy: None,
            ancestry_group_id: ancestry_group_id.map(str::to_owned),
            awaiting_trigger: false,
            scope: None,
        };
        let outcome = self
            .protocol
            .create_promise(req)
            .await
            .expect("create promise");
        let id = outcome.id();
        self.promises_by_label.insert(label.to_owned(), id);

        if let Some(status) = settle_as {
            let settle_req = SettlePromiseRequest {
                promise_id: id,
                version: String::from("1.0.0"),
                status,
                result: Some(PromisePayload::json(json!({ "settled": label }))),
            };
            self.protocol
                .settle_promise(settle_req)
                .await
                .expect("settle promise");
        }
    }

    async fn when_paginating_all_promises(&mut self, filter: PromiseStreamFilter) {
        self.streamed_promises.clear();
        self.observed_page_sizes.clear();
        self.last_promise_error = None;
        let mut cursor = None;
        loop {
            match self
                .protocol
                .list_promises_page(filter.clone(), cursor)
                .await
            {
                Ok(page) => {
                    self.observed_page_sizes.push(page.items.len());
                    self.streamed_promises.extend(page.items);
                    cursor = page.next_cursor;
                    if cursor.is_none() {
                        break;
                    }
                }
                Err(err) => {
                    self.last_promise_error = Some(err);
                    break;
                }
            }
        }
    }

    async fn when_listing_promises_with_cursor(
        &mut self,
        filter: PromiseStreamFilter,
        cursor: Option<String>,
    ) {
        self.last_promise_error = self.protocol.list_promises_page(filter, cursor).await.err();
    }

    async fn when_paginating_all_audit_events(&mut self, filter: AuditStreamFilter) {
        self.streamed_audit_events.clear();
        let mut after_seq = None;
        loop {
            let page = self
                .protocol
                .list_audit_page(filter.clone(), after_seq)
                .await
                .expect("list audit page");
            self.streamed_audit_events.extend(page.events);
            after_seq = page.next_after_seq;
            if after_seq.is_none() {
                break;
            }
        }
    }

    async fn when_deleting_audit_logs(&mut self, filter: AuditDeleteFilter) {
        self.last_deleted_count = self
            .protocol
            .delete_audit_logs(filter)
            .await
            .expect("delete audit logs");
    }

    fn given_recorded_max_audit_seq(&mut self) {
        self.max_seq_before_delete = self
            .streamed_audit_events
            .iter()
            .map(|event| event.seq)
            .max()
            .unwrap_or(0);
    }

    async fn when_capturing_all_audit_events_after_delete(&mut self) {
        self.newest_audit_events.clear();
        let mut after_seq = None;
        loop {
            let page = self
                .protocol
                .list_audit_page(AuditStreamFilter::default(), after_seq)
                .await
                .expect("list audit page after delete");
            self.newest_audit_events.extend(page.events);
            after_seq = page.next_after_seq;
            if after_seq.is_none() {
                break;
            }
        }
    }

    fn then_streamed_promise_names_equal(&self, expected: &[&str], max_page_size: usize) {
        assert!(
            self.last_promise_error.is_none(),
            "unexpected promise query error: {:?}",
            self.last_promise_error
        );
        let actual: Vec<&str> = self
            .streamed_promises
            .iter()
            .map(|p| p.unique_name.as_str())
            .collect();
        assert_eq!(actual, expected);
        for &size in &self.observed_page_sizes {
            assert!(
                size <= max_page_size,
                "page size {size} exceeded bound {max_page_size}"
            );
        }
    }

    fn then_last_promise_query_returned_invalid_query(&self) {
        assert!(
            matches!(
                self.last_promise_error,
                Some(PromiseStoreError::InvalidQuery { .. })
            ),
            "expected InvalidQuery, got {:?}",
            self.last_promise_error
        );
    }

    fn then_streamed_audit_events_are_strictly_ascending(&self, expected_count: usize) {
        assert_eq!(self.streamed_audit_events.len(), expected_count);
        for pair in self.streamed_audit_events.windows(2) {
            assert!(
                pair[0].seq < pair[1].seq,
                "audit seq must be strictly ascending: {} >= {}",
                pair[0].seq,
                pair[1].seq
            );
        }
    }

    fn then_deleted_count_equals(&self, expected: u64) {
        assert_eq!(self.last_deleted_count, expected);
    }

    fn then_new_audit_seq_exceeds_previous_maximum(&self) {
        assert!(
            !self.newest_audit_events.is_empty(),
            "expected at least one new audit event after delete"
        );
        assert!(
            self.newest_audit_events[0].seq > self.max_seq_before_delete,
            "expected seq {} > previous max {}",
            self.newest_audit_events[0].seq,
            self.max_seq_before_delete
        );
    }

    fn captured_event_ids(&self, count: usize) -> Vec<AuditEntryId> {
        self.streamed_audit_events
            .iter()
            .take(count)
            .map(|event| event.event_id)
            .collect()
    }
}

struct AuditStreamingAndPruningFixture<P: AuditStreamingAndPruningProtocol> {
    dsl: AuditStreamingAndPruningDsl<P>,
}

impl AsyncFixture for AuditStreamingAndPruningFixture<MemoryAuditStreamingAndPruningDriver> {
    type ProtocolDriver = AuditStreamingAndPruningDsl<MemoryAuditStreamingAndPruningDriver>;

    fn setup() -> impl Future<Output = Self> {
        core::future::ready(Self {
            dsl: AuditStreamingAndPruningDsl::new(MemoryAuditStreamingAndPruningDriver::new()),
        })
    }

    fn protocol_driver(&mut self) -> &mut Self::ProtocolDriver {
        &mut self.dsl
    }

    fn shutdown(self) -> impl Future<Output = ()> {
        core::future::ready(())
    }
}

struct AuditStreamingAndPruningSpec<'a, P: AuditStreamingAndPruningProtocol> {
    dsl: &'a mut AuditStreamingAndPruningDsl<P>,
}

impl<P: AuditStreamingAndPruningProtocol> Deref for AuditStreamingAndPruningSpec<'_, P> {
    type Target = AuditStreamingAndPruningDsl<P>;

    fn deref(&self) -> &Self::Target {
        self.dsl
    }
}

impl<P: AuditStreamingAndPruningProtocol> DerefMut for AuditStreamingAndPruningSpec<'_, P> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.dsl
    }
}

#[specification(tests = audit_streaming_and_pruning_cases, async_fixture)]
impl<'a, P: AuditStreamingAndPruningProtocol> AuditStreamingAndPruningSpec<'a, P> {
    pub(crate) fn new(fixture: &'a mut AuditStreamingAndPruningFixture<P>) -> Self {
        Self {
            dsl: &mut fixture.dsl,
        }
    }

    #[scenario]
    #[valtron::test]
    pub async fn paginates_promises_with_filters_bounds_and_cursor_validation(&mut self) {
        self.given_store_configured(PromiseConfig::default().with_max_list_limit(2));

        let day1 = CalendarDate::parse("2026-06-15").expect("day1");
        let (day1_start, day1_end) = day1.utc_day_bounds_ms().expect("day1 bounds");
        self.given_wall_time_ms(day1_start + 10_000);

        self.given_promise(
            "p1",
            "orders.1",
            "charge",
            Some("grp-alpha"),
            Some(PromiseStatus::Resolved),
        )
        .await;
        self.when_clock_advances_ms(1_000);
        self.given_promise(
            "p2",
            "orders.2",
            "charge",
            Some("grp-alpha"),
            Some(PromiseStatus::Resolved),
        )
        .await;
        self.when_clock_advances_ms(1_000);
        self.given_promise("p3", "orders.3", "charge", Some("grp-alpha"), None)
            .await;
        self.when_clock_advances_ms(1_000);
        self.given_promise(
            "p4",
            "billing.1",
            "invoice",
            Some("grp-beta"),
            Some(PromiseStatus::Resolved),
        )
        .await;
        self.when_clock_advances_ms(1_000);
        self.given_promise(
            "p5",
            "orders.4",
            "charge",
            Some("grp-alpha"),
            Some(PromiseStatus::Resolved),
        )
        .await;

        // Advance into day2.
        self.given_wall_time_ms(day1_end + 5_000);
        self.given_promise(
            "p6",
            "orders.5",
            "charge",
            Some("grp-alpha"),
            Some(PromiseStatus::Resolved),
        )
        .await;

        self.when_paginating_all_promises(
            PromiseStreamFilter::default()
                .with_time_filter(MetricsTimeFilter::Date(day1))
                .with_status(PromiseStatus::Resolved)
                .with_action_name("charge")
                .with_root_scope("ORDERS")
                .with_ancestry_group_id("grp-alpha")
                .with_page_size(10),
        )
        .await;
        self.then_streamed_promise_names_equal(&["orders.1", "orders.2", "orders.4"], 2);

        self.when_listing_promises_with_cursor(
            PromiseStreamFilter::default(),
            Some(String::from("malformed-cursor")),
        )
        .await;
        self.then_last_promise_query_returned_invalid_query();
    }

    #[scenario]
    #[valtron::test]
    pub async fn streams_and_prunes_audit_logs_by_chunked_ids_and_matching_filters(&mut self) {
        self.given_store_configured(
            PromiseConfig::default()
                .with_max_audit_page_size(2)
                .with_audit_delete_batch_size(2),
        );

        self.given_promise(
            "a1",
            "orders-10",
            "charge",
            Some("group-a"),
            Some(PromiseStatus::Resolved),
        )
        .await;
        self.when_clock_advances_ms(1_000);
        self.given_promise(
            "a2",
            "orders-11",
            "charge",
            Some("group-a"),
            Some(PromiseStatus::Resolved),
        )
        .await;
        self.when_clock_advances_ms(1_000);
        self.given_promise(
            "b1",
            "billing",
            "invoice",
            Some("group-b"),
            Some(PromiseStatus::Resolved),
        )
        .await;

        // Filter audit stream by ancestry_group_id + event_type Settled.
        self.when_paginating_all_audit_events(
            AuditStreamFilter::default()
                .with_ancestry_group_id("group-a")
                .with_event_type(AuditEventType::Settled)
                .with_page_size(1),
        )
        .await;
        self.then_streamed_audit_events_are_strictly_ascending(2);

        // Empty ByIds deletes zero rows.
        self.when_deleting_audit_logs(AuditDeleteFilter::ByIds(Vec::new()))
            .await;
        self.then_deleted_count_equals(0);

        // Delete 3 audit events across two chunks (batch size = 2).
        self.when_paginating_all_audit_events(AuditStreamFilter::default())
            .await;
        self.then_streamed_audit_events_are_strictly_ascending(6);
        let ids_to_delete = self.captured_event_ids(3);
        self.when_deleting_audit_logs(AuditDeleteFilter::ByIds(ids_to_delete))
            .await;
        self.then_deleted_count_equals(3);

        // Delete remaining group-a audit events via Matching(ancestry_group_id).
        self.when_deleting_audit_logs(AuditDeleteFilter::Matching(
            AuditStreamFilter::default().with_ancestry_group_id("group-a"),
        ))
        .await;
        self.then_deleted_count_equals(1);

        // Group-b audit events remain untouched.
        self.when_paginating_all_audit_events(
            AuditStreamFilter::default().with_root_scope("BILLING"),
        )
        .await;
        self.then_streamed_audit_events_are_strictly_ascending(2);
    }

    #[scenario]
    #[valtron::test]
    pub async fn preserves_monotonic_audit_seq_after_deleting_all_audit_logs(&mut self) {
        self.given_promise("m1", "orders-100", "charge", None, None)
            .await;
        self.given_promise(
            "m2",
            "orders-101",
            "charge",
            None,
            Some(PromiseStatus::Resolved),
        )
        .await;

        self.when_paginating_all_audit_events(AuditStreamFilter::default())
            .await;
        self.then_streamed_audit_events_are_strictly_ascending(3);
        self.given_recorded_max_audit_seq();

        self.when_deleting_audit_logs(AuditDeleteFilter::All).await;
        self.then_deleted_count_equals(3);

        self.when_paginating_all_audit_events(AuditStreamFilter::default())
            .await;
        self.then_streamed_audit_events_are_strictly_ascending(0);

        self.given_promise("m3", "orders-102", "charge", None, None)
            .await;
        self.when_capturing_all_audit_events_after_delete().await;
        self.then_new_audit_seq_exceeds_previous_maximum();
    }
}

audit_streaming_and_pruning_cases!(
    memory_store,
    AuditStreamingAndPruningFixture<MemoryAuditStreamingAndPruningDriver>
);
