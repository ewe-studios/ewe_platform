//! Acceptance scenarios for external-trigger promises, `TriggerStreamReader`,
//! operational failure metrics, and dead-letter listing over `ConnectRPC` and plain HTTP/JSON.

use super::valtron;
use crate::infra::{
    ActorRole, InProcessDriver, NativeServerDriver, PlainHttpJsonDriver, PromiseTransportDriver,
    ServerTestHarness,
};
use core::future::Future;
use core::ops::{Deref, DerefMut};
use ewe_specs::{scenario, specification, AsyncFixture};
use foundation_compact::cron::CalendarDate;
use foundation_core::durable::promises::shared::{
    ActionRegistry, AuditEventQuery, AuditEventType, CancelPromiseRequest, CreateTaskRequest,
    DeadLetterPage, DeadLetterQuery, DurableTask, DurableWorker, LockTaskRequest,
    MetricsTimeFilter, OperationalMetrics, OperationalMetricsQuery, Promise, PromiseConfig,
    PromiseDocument, PromiseId, PromisePayload, PromiseStatus, PromiseStoreError, PromiseTransport,
    SettleTaskRequest, TaskContext, TaskRunFuture, TaskStatus, TriggerOutcome,
    TriggerPromiseRequest, TriggerTarget, WorkerConfig,
};
use foundation_core::durable::streams::shared::{
    AppendRequest, Chunk, ContentType, CreateSpec, DurableStream, DurableStreamStore, MemoryVfs,
    ReadFrom, StreamName,
};
use foundation_core::valtron::{execute, Stream as ValtronStream, StreamIteratorExt};
use foundation_durables::promises::{
    HttpJsonResponse, PromiseServerConfig, RegisterWorkerPayload, TriggerInboxBatchReport,
    TriggerInboxConfig, TriggerStreamMessage, TriggerStreamReader,
};
use futures::StreamExt;
use serde_json::json;
use std::collections::BTreeMap;
use std::sync::Arc;

/// Test durable task that echoes the received trigger payload and trigger timestamp.
struct EchoTriggerTask;

impl DurableTask for EchoTriggerTask {
    fn action_name(&self) -> &'static str {
        "approve_order"
    }

    fn version(&self) -> &'static str {
        "1.0.0"
    }

    fn run(&self, ctx: TaskContext, _payload: PromisePayload) -> TaskRunFuture<'_> {
        Box::pin(async move {
            let triggered_at = ctx.triggered_at().unwrap_or(0);
            let payload_json = match ctx.trigger_payload() {
                Some(PromisePayload::Json { value, .. }) => value.clone(),
                _ => serde_json::Value::Null,
            };
            Ok(PromisePayload::json(json!({
                "triggered_at": triggered_at,
                "payload": payload_json,
            })))
        })
    }
}

/// Domain-Specific Language (DSL) fixture for external-trigger and metrics scenarios over
/// `ConnectRPC`.
pub struct ExternalTriggersRpcDsl<D: PromiseTransportDriver> {
    driver: D,
    gated_id: Option<PromiseId>,
    poll_before_trigger: Option<Promise>,
    lock_before_trigger_err: Option<PromiseStoreError>,
    delayed_lock_err: Option<PromiseStoreError>,
    delayed_start_at: u64,
    first_trigger: Option<TriggerOutcome>,
    replay_trigger: Option<TriggerOutcome>,
    conflict_trigger_err: Option<PromiseStoreError>,
    non_gated_trigger_err: Option<PromiseStoreError>,
    settled_by_worker: Option<Promise>,
    trigger_audit_count: usize,
    notifier_hits_after_create: usize,
    notifier_hits_after_trigger: usize,
    notifier_hits_after_replay: usize,
    metrics_all: Option<OperationalMetrics>,
    metrics_day1: Option<OperationalMetrics>,
    metrics_range: Option<OperationalMetrics>,
    invalid_metrics_err: Option<PromiseStoreError>,
    dlq_page1: Option<DeadLetterPage>,
    dlq_page2: Option<DeadLetterPage>,
    dlq_with_cancelled: Option<DeadLetterPage>,
    invalid_cursor_err: Option<PromiseStoreError>,
}

impl<D: PromiseTransportDriver> ExternalTriggersRpcDsl<D> {
    fn new(driver: D) -> Self {
        Self {
            driver,
            gated_id: None,
            poll_before_trigger: None,
            lock_before_trigger_err: None,
            delayed_lock_err: None,
            delayed_start_at: 0,
            first_trigger: None,
            replay_trigger: None,
            conflict_trigger_err: None,
            non_gated_trigger_err: None,
            settled_by_worker: None,
            trigger_audit_count: 0,
            notifier_hits_after_create: 0,
            notifier_hits_after_trigger: 0,
            notifier_hits_after_replay: 0,
            metrics_all: None,
            metrics_day1: None,
            metrics_range: None,
            invalid_metrics_err: None,
            dlq_page1: None,
            dlq_page2: None,
            dlq_with_cancelled: None,
            invalid_cursor_err: None,
        }
    }

    fn given_server_with_default_config(&mut self) {
        self.driver
            .reconfigure(PromiseConfig::default(), PromiseServerConfig::default());
    }

    #[allow(clippy::too_many_lines)]
    async fn when_external_trigger_lifecycle_runs(&mut self) {
        self.driver.harness().advance_ms(1_700_000_000_000);
        let now = self.driver.harness().now_ms();

        // Register a push worker so WorkerNotifier wakeups are tracked.
        let reg = self.driver.harness().sign(
            ActorRole::WorkerA,
            RegisterWorkerPayload {
                worker_id: String::from("trigger-worker"),
                capabilities: vec![(String::from("approve_order"), String::from("1.0.0"))],
                ttl_ms: Some(120_000),
            },
        );
        self.driver
            .register_worker_with_endpoint(reg, Some(String::from("do://WORKERS/trigger-worker")))
            .await
            .expect("register worker");

        // Create a gated task with no fallback start_at.
        let gated_req = self.driver.harness().sign(
            ActorRole::Requester,
            CreateTaskRequest {
                unique_name: String::from("order_approval_1"),
                root_scope: String::from("order_approval_1"),
                parent: None,
                parent_fence: None,
                detached: false,
                action_name: String::from("approve_order"),
                version: String::from("1.0.0"),
                data: PromisePayload::json(json!({ "order": 1 })),
                metadata: BTreeMap::new(),
                start_at: None,
                deadline: Some(now + 60_000),
                document: PromiseDocument::None,
                retry_policy: None,
                quarantine_policy: None,
                ancestry_group_id: None,
                awaiting_trigger: true,
                scope: None,
            },
        );
        let created = self
            .driver
            .create_task(gated_req)
            .await
            .expect("create gated task");
        let gated_id = created.id();
        self.gated_id = Some(gated_id);
        self.notifier_hits_after_create = self.driver.harness().notifier.snapshot().len();

        // Create a second gated task with a future fallback start_at to verify lossless start_at error.
        let fallback_ts = now + 15_000;
        self.delayed_start_at = fallback_ts;
        let delayed_req = self.driver.harness().sign(
            ActorRole::Requester,
            CreateTaskRequest {
                unique_name: String::from("order_approval_fallback"),
                root_scope: String::from("order_approval_fallback"),
                parent: None,
                parent_fence: None,
                detached: false,
                action_name: String::from("approve_order"),
                version: String::from("1.0.0"),
                data: PromisePayload::empty(),
                metadata: BTreeMap::new(),
                start_at: Some(fallback_ts),
                deadline: Some(now + 60_000),
                document: PromiseDocument::None,
                retry_policy: None,
                quarantine_policy: None,
                ancestry_group_id: None,
                awaiting_trigger: true,
                scope: None,
            },
        );
        let delayed_created = self
            .driver
            .create_task(delayed_req)
            .await
            .expect("create fallback gated task");
        self.delayed_lock_err = self
            .driver
            .lock_task(self.driver.harness().sign(
                ActorRole::WorkerA,
                LockTaskRequest {
                    promise_id: delayed_created.id(),
                    lease_duration_ms: 10_000,
                },
            ))
            .await
            .err();

        // Create a non-gated task and verify trigger_promise returns NotAwaitingTrigger.
        let normal_req = self.driver.harness().sign(
            ActorRole::Requester,
            CreateTaskRequest {
                unique_name: String::from("order_normal_1"),
                root_scope: String::from("order_normal_1"),
                parent: None,
                parent_fence: None,
                detached: false,
                action_name: String::from("other_action"),
                version: String::from("1.0.0"),
                data: PromisePayload::empty(),
                metadata: BTreeMap::new(),
                start_at: None,
                deadline: Some(now + 60_000),
                document: PromiseDocument::None,
                retry_policy: None,
                quarantine_policy: None,
                ancestry_group_id: None,
                awaiting_trigger: false,
                scope: None,
            },
        );
        let normal_created = self
            .driver
            .create_task(normal_req)
            .await
            .expect("create normal task");
        self.non_gated_trigger_err = self
            .driver
            .trigger_promise(self.driver.harness().sign(
                ActorRole::Requester,
                TriggerPromiseRequest {
                    target: TriggerTarget::ById(normal_created.id()),
                    trigger_payload: None,
                    idempotency_key: None,
                },
            ))
            .await
            .err();

        // Before triggering, polling returns None and lock_task returns AwaitingTrigger.
        self.poll_before_trigger = self
            .driver
            .poll_pending_task(&[(String::from("approve_order"), String::from("1.0.0"))])
            .await
            .expect("poll before trigger");
        self.lock_before_trigger_err = self
            .driver
            .lock_task(self.driver.harness().sign(
                ActorRole::WorkerA,
                LockTaskRequest {
                    promise_id: gated_id,
                    lease_duration_ms: 10_000,
                },
            ))
            .await
            .err();

        // Trigger the gated task with a JSON payload.
        let trigger_payload = PromisePayload::json(json!({ "approved_by": "alice" }));
        let trigger_req = self.driver.harness().sign(
            ActorRole::Requester,
            TriggerPromiseRequest {
                target: TriggerTarget::ById(gated_id),
                trigger_payload: Some(trigger_payload.clone()),
                idempotency_key: Some(String::from("hook-1")),
            },
        );
        self.first_trigger = Some(
            self.driver
                .trigger_promise(trigger_req)
                .await
                .expect("first trigger"),
        );
        self.notifier_hits_after_trigger = self.driver.harness().notifier.snapshot().len();

        // Idempotent replay with identical payload returns AlreadyTriggered and no extra wakeup.
        let replay_req = self.driver.harness().sign(
            ActorRole::Requester,
            TriggerPromiseRequest {
                target: TriggerTarget::ByName(String::from("ORDER_APPROVAL_1")),
                trigger_payload: Some(trigger_payload),
                idempotency_key: Some(String::from("hook-1")),
            },
        );
        self.replay_trigger = Some(
            self.driver
                .trigger_promise(replay_req)
                .await
                .expect("idempotent replay trigger"),
        );
        self.notifier_hits_after_replay = self.driver.harness().notifier.snapshot().len();

        // Conflicting replay returns ParameterConflict.
        let conflict_req = self.driver.harness().sign(
            ActorRole::Requester,
            TriggerPromiseRequest {
                target: TriggerTarget::ById(gated_id),
                trigger_payload: Some(PromisePayload::json(json!({ "approved_by": "bob" }))),
                idempotency_key: Some(String::from("hook-2")),
            },
        );
        self.conflict_trigger_err = self.driver.trigger_promise(conflict_req).await.err();

        // Audit log records exactly one PromiseTriggered event.
        let audit_page = self
            .driver
            .list_audit_events(AuditEventQuery {
                promise_id: Some(gated_id),
                ..AuditEventQuery::default()
            })
            .await
            .expect("list audit events");
        self.trigger_audit_count = audit_page
            .events
            .iter()
            .filter(|event| event.event_type == AuditEventType::PromiseTriggered)
            .count();

        // Worker polls and executes the task using TaskContext::trigger_payload.
        let polled = self
            .driver
            .poll_pending_task(&[(String::from("approve_order"), String::from("1.0.0"))])
            .await
            .expect("poll after trigger")
            .expect("task claimable after trigger");
        assert_eq!(polled.id, gated_id);

        let mut registry = ActionRegistry::new();
        registry
            .register_instance(EchoTriggerTask)
            .expect("register echo task");
        let transport: Arc<dyn PromiseTransport> = self.driver.remote_transport();
        let worker = DurableWorker::new(
            transport,
            Arc::new(self.driver.harness().worker_a.clone()),
            self.driver.harness().ctx.fork(),
            registry,
            WorkerConfig::default(),
        );
        let settled = worker
            .dispatch_promise(gated_id)
            .await
            .expect("worker executes triggered task");
        self.settled_by_worker = Some(settled);
    }

    fn then_external_trigger_lifecycle_succeeds(&self) {
        assert!(self.poll_before_trigger.is_none());
        assert_eq!(
            self.lock_before_trigger_err,
            Some(PromiseStoreError::AwaitingTrigger { start_at: None })
        );
        assert_eq!(
            self.delayed_lock_err,
            Some(PromiseStoreError::AwaitingTrigger {
                start_at: Some(self.delayed_start_at),
            })
        );
        assert_eq!(
            self.non_gated_trigger_err,
            Some(PromiseStoreError::NotAwaitingTrigger)
        );

        let first = self.first_trigger.as_ref().expect("first trigger");
        assert!(first.is_triggered());
        assert!(!first.promise().awaiting_trigger);
        assert!(first.promise().triggered_at.is_some());

        let replay = self.replay_trigger.as_ref().expect("replay trigger");
        assert!(replay.is_already_triggered());

        assert_eq!(
            self.conflict_trigger_err,
            Some(PromiseStoreError::ParameterConflict)
        );
        assert_eq!(self.trigger_audit_count, 1);
        assert_eq!(self.notifier_hits_after_create, 0);
        assert_eq!(self.notifier_hits_after_trigger, 1);
        assert_eq!(self.notifier_hits_after_replay, 1);

        let settled = self.settled_by_worker.as_ref().expect("settled promise");
        assert_eq!(settled.status, PromiseStatus::Resolved);
        match settled.result.as_ref() {
            Some(PromisePayload::Json { value, .. }) => {
                assert_eq!(value["payload"]["approved_by"], "alice");
                assert!(value["triggered_at"].as_u64().unwrap_or(0) > 0);
            }
            other => panic!("expected JSON worker result, got {other:?}"),
        }
    }

    async fn create_and_fail_task(&self, name: &str, action: &str) -> PromiseId {
        let now = self.driver.harness().now_ms();
        let req = self.driver.harness().sign(
            ActorRole::Requester,
            CreateTaskRequest {
                unique_name: name.to_owned(),
                root_scope: name.to_owned(),
                parent: None,
                parent_fence: None,
                detached: false,
                action_name: action.to_owned(),
                version: String::from("1.0.0"),
                data: PromisePayload::empty(),
                metadata: BTreeMap::new(),
                start_at: None,
                deadline: Some(now + 60_000),
                document: PromiseDocument::None,
                retry_policy: None,
                quarantine_policy: None,
                ancestry_group_id: None,
                awaiting_trigger: false,
                scope: None,
            },
        );
        let id = self
            .driver
            .create_task(req)
            .await
            .expect("create task")
            .id();
        let locked = self
            .driver
            .lock_task(self.driver.harness().sign(
                ActorRole::WorkerA,
                LockTaskRequest {
                    promise_id: id,
                    lease_duration_ms: 10_000,
                },
            ))
            .await
            .expect("lock task");
        let fence = locked.task.as_ref().expect("locked task").fence;
        let _ = self
            .driver
            .settle_task(self.driver.harness().sign(
                ActorRole::WorkerA,
                SettleTaskRequest {
                    promise_id: id,
                    fence,
                    version: String::from("1.0.0"),
                    status: TaskStatus::Failed,
                    result: Some(PromisePayload::text("boom")),
                    retryable: false,
                },
            ))
            .await
            .expect("fail task");
        id
    }

    #[allow(clippy::too_many_lines)]
    async fn when_metrics_and_dead_letters_are_queried(&mut self) {
        self.driver.harness().advance_ms(1_700_000_000_000);
        let start_day1 = self.driver.harness().now_ms();

        // 1. One pending gated task.
        let _ = self
            .driver
            .create_task(self.driver.harness().sign(
                ActorRole::Requester,
                CreateTaskRequest {
                    unique_name: String::from("metrics_gated"),
                    root_scope: String::from("metrics_gated"),
                    parent: None,
                    parent_fence: None,
                    detached: false,
                    action_name: String::from("charge"),
                    version: String::from("1.0.0"),
                    data: PromisePayload::empty(),
                    metadata: BTreeMap::new(),
                    start_at: None,
                    deadline: Some(start_day1 + 120_000),
                    document: PromiseDocument::None,
                    retry_policy: None,
                    quarantine_policy: None,
                    ancestry_group_id: None,
                    awaiting_trigger: true,
                    scope: None,
                },
            ))
            .await
            .expect("create gated");

        // 2. Three failed tasks settled at distinct timestamps.
        let _ = self.create_and_fail_task("dlq_fail_1", "charge").await;
        self.driver.harness().advance_ms(1_000);
        let range_start = self.driver.harness().now_ms();
        let _ = self.create_and_fail_task("dlq_fail_2", "charge").await;
        self.driver.harness().advance_ms(1_000);
        let _ = self.create_and_fail_task("dlq_fail_3", "ship").await;
        self.driver.harness().advance_ms(1_000);
        let range_end = self.driver.harness().now_ms();

        // 3. One cancelled task.
        let now_cancel = self.driver.harness().now_ms();
        let cancel_id = self
            .driver
            .create_task(self.driver.harness().sign(
                ActorRole::Requester,
                CreateTaskRequest {
                    unique_name: String::from("dlq_cancel_1"),
                    root_scope: String::from("dlq_cancel_1"),
                    parent: None,
                    parent_fence: None,
                    detached: false,
                    action_name: String::from("ship"),
                    version: String::from("1.0.0"),
                    data: PromisePayload::empty(),
                    metadata: BTreeMap::new(),
                    start_at: None,
                    deadline: Some(now_cancel + 60_000),
                    document: PromiseDocument::None,
                    retry_policy: None,
                    quarantine_policy: None,
                    ancestry_group_id: None,
                    awaiting_trigger: false,
                    scope: None,
                },
            ))
            .await
            .expect("create cancel task")
            .id();
        let _ = self
            .driver
            .cancel(self.driver.harness().sign(
                ActorRole::Requester,
                CancelPromiseRequest {
                    promise_id: cancel_id,
                    fence: None,
                    result: Some(PromisePayload::text("cancelled")),
                },
            ))
            .await
            .expect("cancel task");

        // Query operational metrics: All, Date(2023-11-14), DateRange, and invalid DateRange.
        self.metrics_all = Some(
            self.driver
                .get_operational_metrics(OperationalMetricsQuery::default())
                .await
                .expect("metrics all"),
        );
        self.metrics_day1 = Some(
            self.driver
                .get_operational_metrics(OperationalMetricsQuery {
                    time_filter: MetricsTimeFilter::Date(
                        CalendarDate::new(2023, 11, 14).expect("valid date"),
                    ),
                    ..OperationalMetricsQuery::default()
                })
                .await
                .expect("metrics day1"),
        );
        self.metrics_range = Some(
            self.driver
                .get_operational_metrics(OperationalMetricsQuery {
                    time_filter: MetricsTimeFilter::DateRange {
                        start_ms: range_start,
                        end_ms: range_end,
                    },
                    ..OperationalMetricsQuery::default()
                })
                .await
                .expect("metrics range"),
        );
        self.invalid_metrics_err = self
            .driver
            .get_operational_metrics(OperationalMetricsQuery {
                time_filter: MetricsTimeFilter::DateRange {
                    start_ms: 500,
                    end_ms: 500,
                },
                ..OperationalMetricsQuery::default()
            })
            .await
            .err();

        // Paginate dead letters with limit = 2.
        let page1 = self
            .driver
            .list_dead_letters(DeadLetterQuery {
                limit: 2,
                ..DeadLetterQuery::default()
            })
            .await
            .expect("dead letters page 1");
        let cursor = page1.next_cursor.clone();
        let page2 = self
            .driver
            .list_dead_letters(DeadLetterQuery {
                limit: 2,
                cursor,
                ..DeadLetterQuery::default()
            })
            .await
            .expect("dead letters page 2");
        self.dlq_page1 = Some(page1);
        self.dlq_page2 = Some(page2);

        self.dlq_with_cancelled = Some(
            self.driver
                .list_dead_letters(DeadLetterQuery {
                    include_cancelled: true,
                    limit: 10,
                    ..DeadLetterQuery::default()
                })
                .await
                .expect("dead letters with cancelled"),
        );

        self.invalid_cursor_err = self
            .driver
            .list_dead_letters(DeadLetterQuery {
                cursor: Some(String::from("bad:cursor")),
                ..DeadLetterQuery::default()
            })
            .await
            .err();
    }

    fn then_metrics_and_dead_letters_match_expected_results(&self) {
        let all = self.metrics_all.as_ref().expect("metrics all");
        assert_eq!(all.pending, 1);
        assert_eq!(all.awaiting_trigger, 1);
        assert_eq!(all.rejected_failed, 3);
        assert_eq!(all.rejected_cancelled, 1);
        assert_eq!(all.total_dead_letters, 3);
        assert_eq!(all.by_action.len(), 2);
        assert_eq!(all.by_action[0].action_name, "charge");
        assert_eq!(all.by_action[0].failed, 2);
        assert_eq!(all.by_action[1].action_name, "ship");
        assert_eq!(all.by_action[1].failed, 1);
        assert_eq!(all.by_action[1].cancelled, 1);

        let day1 = self.metrics_day1.as_ref().expect("metrics day1");
        assert_eq!(day1.rejected_failed, 3);

        let range = self.metrics_range.as_ref().expect("metrics range");
        assert_eq!(range.rejected_failed, 2);
        assert_eq!(range.total_dead_letters, 2);

        assert!(matches!(
            self.invalid_metrics_err,
            Some(PromiseStoreError::InvalidQuery { .. })
        ));

        let page1 = self.dlq_page1.as_ref().expect("page 1");
        let page2 = self.dlq_page2.as_ref().expect("page 2");
        assert_eq!(page1.items.len(), 2);
        assert_eq!(page1.items[0].unique_name, "dlq_fail_3");
        assert_eq!(page1.items[1].unique_name, "dlq_fail_2");
        let cursor = page1.next_cursor.as_deref().expect("next cursor");
        assert!(cursor.contains('_'));
        assert!(!cursor.contains(':'));
        assert_eq!(page2.items.len(), 1);
        assert_eq!(page2.items[0].unique_name, "dlq_fail_1");
        assert!(page2.next_cursor.is_none());

        let with_cancelled = self
            .dlq_with_cancelled
            .as_ref()
            .expect("dead letters with cancelled");
        assert_eq!(with_cancelled.items.len(), 4);

        assert!(matches!(
            self.invalid_cursor_err,
            Some(PromiseStoreError::InvalidQuery { .. })
        ));
    }
}

/// Async fixture over in-process `ConnectRPC`.
pub struct InProcessExternalTriggersFixture {
    dsl: ExternalTriggersRpcDsl<InProcessDriver>,
}

impl AsyncFixture for InProcessExternalTriggersFixture {
    type ProtocolDriver = ExternalTriggersRpcDsl<InProcessDriver>;

    fn setup() -> impl Future<Output = Self> {
        core::future::ready(Self {
            dsl: ExternalTriggersRpcDsl::new(InProcessDriver::default()),
        })
    }

    fn protocol_driver(&mut self) -> &mut Self::ProtocolDriver {
        &mut self.dsl
    }

    fn shutdown(self) -> impl Future<Output = ()> {
        core::future::ready(())
    }
}

/// Async fixture over live HTTP/1.1 `ConnectRPC`.
pub struct Http1ExternalTriggersFixture {
    dsl: ExternalTriggersRpcDsl<NativeServerDriver>,
}

impl AsyncFixture for Http1ExternalTriggersFixture {
    type ProtocolDriver = ExternalTriggersRpcDsl<NativeServerDriver>;

    fn setup() -> impl Future<Output = Self> {
        core::future::ready(Self {
            dsl: ExternalTriggersRpcDsl::new(NativeServerDriver::http1()),
        })
    }

    fn protocol_driver(&mut self) -> &mut Self::ProtocolDriver {
        &mut self.dsl
    }

    fn shutdown(self) -> impl Future<Output = ()> {
        core::future::ready(())
    }
}

/// Executable specification for `ConnectRPC` external triggers and operational metrics.
pub struct ExternalTriggersRpcSpec<'a, D: PromiseTransportDriver> {
    dsl: &'a mut ExternalTriggersRpcDsl<D>,
}

impl<D: PromiseTransportDriver> Deref for ExternalTriggersRpcSpec<'_, D> {
    type Target = ExternalTriggersRpcDsl<D>;

    fn deref(&self) -> &Self::Target {
        self.dsl
    }
}

impl<D: PromiseTransportDriver> DerefMut for ExternalTriggersRpcSpec<'_, D> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.dsl
    }
}

#[specification(tests = external_triggers_rpc_cases, async_fixture)]
impl<'a, D: PromiseTransportDriver> ExternalTriggersRpcSpec<'a, D> {
    pub(crate) fn new<F>(fixture: &'a mut F) -> Self
    where
        F: AsyncFixture<ProtocolDriver = ExternalTriggersRpcDsl<D>>,
    {
        Self {
            dsl: fixture.protocol_driver(),
        }
    }

    #[scenario]
    #[valtron::test]
    pub async fn external_trigger_lifecycle_and_worker_delivery_work_over_connectrpc(&mut self) {
        self.given_server_with_default_config();
        self.when_external_trigger_lifecycle_runs().await;
        self.then_external_trigger_lifecycle_succeeds();
    }

    #[scenario]
    #[valtron::test]
    pub async fn operational_metrics_and_dead_letter_pagination_work_over_connectrpc(&mut self) {
        self.given_server_with_default_config();
        self.when_metrics_and_dead_letters_are_queried().await;
        self.then_metrics_and_dead_letters_match_expected_results();
    }
}

external_triggers_rpc_cases!(in_process_connectrpc, InProcessExternalTriggersFixture);
external_triggers_rpc_cases!(http1_connectrpc, Http1ExternalTriggersFixture);

/// DSL fixture driving plain HTTP/JSON external trigger and operational metrics routes.
#[derive(Default)]
pub struct ExternalTriggersHttpJsonDsl {
    driver: PlainHttpJsonDriver,
    lock_before_trigger_resp: Option<HttpJsonResponse>,
    mismatch_id_resp: Option<HttpJsonResponse>,
    mismatch_name_resp: Option<HttpJsonResponse>,
    trigger_by_name_resp: Option<HttpJsonResponse>,
    replay_by_id_resp: Option<HttpJsonResponse>,
    conflict_resp: Option<HttpJsonResponse>,
    non_gated_resp: Option<HttpJsonResponse>,
    metrics_date_resp: Option<HttpJsonResponse>,
    metrics_conflict_resp: Option<HttpJsonResponse>,
    metrics_incomplete_range_resp: Option<HttpJsonResponse>,
    dlq_page1_resp: Option<HttpJsonResponse>,
    dlq_page2_resp: Option<HttpJsonResponse>,
}

/// Async fixture wrapper for plain HTTP/JSON external trigger and metrics routes.
pub struct PlainHttpJsonExternalTriggersFixture {
    dsl: ExternalTriggersHttpJsonDsl,
}

impl AsyncFixture for PlainHttpJsonExternalTriggersFixture {
    type ProtocolDriver = ExternalTriggersHttpJsonDsl;

    fn setup() -> impl Future<Output = Self> {
        core::future::ready(Self {
            dsl: ExternalTriggersHttpJsonDsl::default(),
        })
    }

    fn protocol_driver(&mut self) -> &mut Self::ProtocolDriver {
        &mut self.dsl
    }

    fn shutdown(self) -> impl Future<Output = ()> {
        core::future::ready(())
    }
}

/// Executable specification for plain HTTP/JSON external trigger and metrics routes.
pub struct ExternalTriggersHttpJsonSpec<'a> {
    dsl: &'a mut ExternalTriggersHttpJsonDsl,
}

impl Deref for ExternalTriggersHttpJsonSpec<'_> {
    type Target = ExternalTriggersHttpJsonDsl;

    fn deref(&self) -> &Self::Target {
        self.dsl
    }
}

impl DerefMut for ExternalTriggersHttpJsonSpec<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.dsl
    }
}

impl ExternalTriggersHttpJsonDsl {
    fn given_plain_http_json_router(&mut self) {
        self.driver
            .reconfigure(PromiseConfig::default(), PromiseServerConfig::default());
    }

    #[allow(clippy::too_many_lines)]
    async fn when_http_trigger_routes_are_exercised(&mut self) {
        let now = self.driver.harness().now_ms();
        let create_gated = self.driver.harness().sign(
            ActorRole::Requester,
            CreateTaskRequest {
                unique_name: String::from("http_gated_task"),
                root_scope: String::from("http_gated_task"),
                parent: None,
                parent_fence: None,
                detached: false,
                action_name: String::from("approve"),
                version: String::from("1.0.0"),
                data: PromisePayload::empty(),
                metadata: BTreeMap::new(),
                start_at: None,
                deadline: Some(now + 60_000),
                document: PromiseDocument::None,
                retry_policy: None,
                quarantine_policy: None,
                ancestry_group_id: None,
                awaiting_trigger: true,
                scope: None,
            },
        );
        let resp = self
            .driver
            .request(
                "POST",
                "/v1/tasks",
                None,
                &serde_json::to_vec(&create_gated).expect("serialize create gated"),
            )
            .await;
        assert_eq!(resp.status, 200);
        let created_json: serde_json::Value =
            serde_json::from_slice(&resp.body).expect("parse create gated");
        let gated_id_str = created_json["promise"]["id"]
            .as_str()
            .expect("gated promise id")
            .to_owned();
        let gated_id = PromiseId::from_uuid(
            gated_id_str
                .parse()
                .expect("parse gated promise id as UuidV8"),
        );

        // Lock before trigger -> HTTP 412 awaiting_trigger.
        let lock_req = self.driver.harness().sign(
            ActorRole::WorkerA,
            LockTaskRequest {
                promise_id: gated_id,
                lease_duration_ms: 10_000,
            },
        );
        self.lock_before_trigger_resp = Some(
            self.driver
                .request(
                    "POST",
                    &format!("/v1/tasks/{gated_id_str}/lock"),
                    None,
                    &serde_json::to_vec(&lock_req).expect("serialize lock"),
                )
                .await,
        );

        // Path-vs-body mismatch on by-id trigger -> HTTP 400.
        let by_name_req = self.driver.harness().sign(
            ActorRole::Requester,
            TriggerPromiseRequest {
                target: TriggerTarget::ByName(String::from("http_gated_task")),
                trigger_payload: Some(PromisePayload::text("approved")),
                idempotency_key: Some(String::from("http-1")),
            },
        );
        let by_name_body = serde_json::to_vec(&by_name_req).expect("serialize by-name trigger");
        self.mismatch_id_resp = Some(
            self.driver
                .request(
                    "POST",
                    &format!("/v1/promises/{gated_id_str}/trigger"),
                    None,
                    &by_name_body,
                )
                .await,
        );

        // Path-vs-body mismatch on by-name trigger -> HTTP 400.
        self.mismatch_name_resp = Some(
            self.driver
                .request(
                    "POST",
                    "/v1/promises/by-name/wrong_name/trigger",
                    None,
                    &by_name_body,
                )
                .await,
        );

        // Valid by-name trigger -> HTTP 200, triggered = true.
        self.trigger_by_name_resp = Some(
            self.driver
                .request(
                    "POST",
                    "/v1/promises/by-name/http_gated_task/trigger",
                    None,
                    &by_name_body,
                )
                .await,
        );

        // Idempotent replay by ID -> HTTP 200, triggered = false.
        let replay_by_id = self.driver.harness().sign(
            ActorRole::Requester,
            TriggerPromiseRequest {
                target: TriggerTarget::ById(gated_id),
                trigger_payload: Some(PromisePayload::text("approved")),
                idempotency_key: Some(String::from("http-1")),
            },
        );
        self.replay_by_id_resp = Some(
            self.driver
                .request(
                    "POST",
                    &format!("/v1/promises/{gated_id_str}/trigger"),
                    None,
                    &serde_json::to_vec(&replay_by_id).expect("serialize replay"),
                )
                .await,
        );

        // Conflicting payload -> HTTP 409.
        let conflict = self.driver.harness().sign(
            ActorRole::Requester,
            TriggerPromiseRequest {
                target: TriggerTarget::ById(gated_id),
                trigger_payload: Some(PromisePayload::text("different")),
                idempotency_key: None,
            },
        );
        self.conflict_resp = Some(
            self.driver
                .request(
                    "POST",
                    &format!("/v1/promises/{gated_id_str}/trigger"),
                    None,
                    &serde_json::to_vec(&conflict).expect("serialize conflict"),
                )
                .await,
        );

        // Non-gated task trigger -> HTTP 412.
        let create_normal = self.driver.harness().sign(
            ActorRole::Requester,
            CreateTaskRequest {
                unique_name: String::from("http_normal_task"),
                root_scope: String::from("http_normal_task"),
                parent: None,
                parent_fence: None,
                detached: false,
                action_name: String::from("approve"),
                version: String::from("1.0.0"),
                data: PromisePayload::empty(),
                metadata: BTreeMap::new(),
                start_at: None,
                deadline: Some(now + 60_000),
                document: PromiseDocument::None,
                retry_policy: None,
                quarantine_policy: None,
                ancestry_group_id: None,
                awaiting_trigger: false,
                scope: None,
            },
        );
        let normal_resp = self
            .driver
            .request(
                "POST",
                "/v1/tasks",
                None,
                &serde_json::to_vec(&create_normal).expect("serialize normal"),
            )
            .await;
        let normal_json: serde_json::Value =
            serde_json::from_slice(&normal_resp.body).expect("parse normal");
        let normal_id_str = normal_json["promise"]["id"]
            .as_str()
            .expect("normal id")
            .to_owned();
        let normal_id = PromiseId::from_uuid(normal_id_str.parse().expect("parse normal id"));
        let non_gated = self.driver.harness().sign(
            ActorRole::Requester,
            TriggerPromiseRequest {
                target: TriggerTarget::ById(normal_id),
                trigger_payload: None,
                idempotency_key: None,
            },
        );
        self.non_gated_resp = Some(
            self.driver
                .request(
                    "POST",
                    &format!("/v1/promises/{normal_id_str}/trigger"),
                    None,
                    &serde_json::to_vec(&non_gated).expect("serialize non-gated"),
                )
                .await,
        );
    }

    fn then_http_trigger_routes_return_expected_statuses(&self) {
        assert_eq!(
            self.lock_before_trigger_resp.as_ref().map(|r| r.status),
            Some(412)
        );
        assert_eq!(self.mismatch_id_resp.as_ref().map(|r| r.status), Some(400));
        assert_eq!(
            self.mismatch_name_resp.as_ref().map(|r| r.status),
            Some(400)
        );
        let trigger_resp = self.trigger_by_name_resp.as_ref().expect("trigger resp");
        assert_eq!(trigger_resp.status, 200);
        let trigger_json: serde_json::Value =
            serde_json::from_slice(&trigger_resp.body).expect("parse trigger resp");
        assert_eq!(trigger_json["triggered"], true);

        let replay_resp = self.replay_by_id_resp.as_ref().expect("replay resp");
        assert_eq!(replay_resp.status, 200);
        let replay_json: serde_json::Value =
            serde_json::from_slice(&replay_resp.body).expect("parse replay resp");
        assert_eq!(replay_json["triggered"], false);

        assert_eq!(self.conflict_resp.as_ref().map(|r| r.status), Some(409));
        assert_eq!(self.non_gated_resp.as_ref().map(|r| r.status), Some(412));
    }

    #[allow(clippy::too_many_lines)]
    async fn when_http_metrics_and_dead_letters_are_exercised(&mut self) {
        self.driver.harness().advance_ms(1_700_000_000_000);
        let server = self.driver.harness().server.clone();
        for idx in 1..=3 {
            let now = self.driver.harness().now_ms();
            let id = server
                .create_task(self.driver.harness().sign(
                    ActorRole::Requester,
                    CreateTaskRequest {
                        unique_name: format!("http_dlq_{idx}"),
                        root_scope: format!("http_dlq_{idx}"),
                        parent: None,
                        parent_fence: None,
                        detached: false,
                        action_name: String::from("charge"),
                        version: String::from("1.0.0"),
                        data: PromisePayload::empty(),
                        metadata: BTreeMap::new(),
                        start_at: None,
                        deadline: Some(now + 60_000),
                        document: PromiseDocument::None,
                        retry_policy: None,
                        quarantine_policy: None,
                        ancestry_group_id: None,
                        awaiting_trigger: false,
                        scope: None,
                    },
                ))
                .await
                .expect("create task")
                .id();
            let locked = server
                .lock_task(self.driver.harness().sign(
                    ActorRole::WorkerA,
                    LockTaskRequest {
                        promise_id: id,
                        lease_duration_ms: 10_000,
                    },
                ))
                .await
                .expect("lock task");
            let fence = locked.task.as_ref().expect("locked task").fence;
            let _ = server
                .settle_task(self.driver.harness().sign(
                    ActorRole::WorkerA,
                    SettleTaskRequest {
                        promise_id: id,
                        fence,
                        version: String::from("1.0.0"),
                        status: TaskStatus::Failed,
                        result: Some(PromisePayload::text("err")),
                        retryable: false,
                    },
                ))
                .await
                .expect("fail task");
            self.driver.harness().advance_ms(1_000);
        }

        self.metrics_date_resp = Some(
            self.driver
                .request(
                    "GET",
                    "/v1/metrics/operations",
                    Some("date=2023-11-14&action_name=charge"),
                    b"",
                )
                .await,
        );
        self.metrics_conflict_resp = Some(
            self.driver
                .request(
                    "GET",
                    "/v1/metrics/operations",
                    Some("date=2023-11-14&start_ms=100&end_ms=200"),
                    b"",
                )
                .await,
        );
        self.metrics_incomplete_range_resp = Some(
            self.driver
                .request("GET", "/v1/metrics/operations", Some("start_ms=100"), b"")
                .await,
        );

        let page1 = self
            .driver
            .request("GET", "/v1/dead-letters", Some("limit=2"), b"")
            .await;
        let page1_json: serde_json::Value =
            serde_json::from_slice(&page1.body).expect("parse dlq page1");
        let cursor = page1_json["next_cursor"]
            .as_str()
            .expect("next_cursor in JSON")
            .to_owned();
        let page2 = self
            .driver
            .request(
                "GET",
                "/v1/dead-letters",
                Some(&format!("limit=2&cursor={cursor}")),
                b"",
            )
            .await;
        self.dlq_page1_resp = Some(page1);
        self.dlq_page2_resp = Some(page2);
    }

    fn then_http_metrics_and_dead_letters_return_expected_results(&self) {
        let metrics_resp = self.metrics_date_resp.as_ref().expect("metrics resp");
        assert_eq!(metrics_resp.status, 200);
        let metrics: OperationalMetrics =
            serde_json::from_slice(&metrics_resp.body).expect("parse metrics");
        assert_eq!(metrics.rejected_failed, 3);
        assert_eq!(metrics.total_dead_letters, 3);

        assert_eq!(
            self.metrics_conflict_resp.as_ref().map(|r| r.status),
            Some(400)
        );
        assert_eq!(
            self.metrics_incomplete_range_resp
                .as_ref()
                .map(|r| r.status),
            Some(400)
        );

        let page1_resp = self.dlq_page1_resp.as_ref().expect("page1 resp");
        assert_eq!(page1_resp.status, 200);
        let page1: DeadLetterPage = serde_json::from_slice(&page1_resp.body).expect("parse page1");
        assert_eq!(page1.items.len(), 2);
        let cursor = page1.next_cursor.as_deref().expect("next cursor");
        assert!(cursor.contains('_'));
        assert!(!cursor.contains(':'));

        let page2_resp = self.dlq_page2_resp.as_ref().expect("page2 resp");
        assert_eq!(page2_resp.status, 200);
        let page2: DeadLetterPage = serde_json::from_slice(&page2_resp.body).expect("parse page2");
        assert_eq!(page2.items.len(), 1);
        assert!(page2.next_cursor.is_none());
    }
}

#[specification(tests = external_triggers_http_json_cases, async_fixture)]
impl<'a> ExternalTriggersHttpJsonSpec<'a> {
    pub(crate) fn new(fixture: &'a mut PlainHttpJsonExternalTriggersFixture) -> Self {
        Self {
            dsl: &mut fixture.dsl,
        }
    }

    #[scenario]
    #[valtron::test]
    pub async fn plain_http_trigger_routes_enforce_target_matching_and_status_codes(&mut self) {
        self.given_plain_http_json_router();
        self.when_http_trigger_routes_are_exercised().await;
        self.then_http_trigger_routes_return_expected_statuses();
    }

    #[scenario]
    #[valtron::test]
    pub async fn plain_http_metrics_and_dead_letters_validate_queries_and_paginate(&mut self) {
        self.given_plain_http_json_router();
        self.when_http_metrics_and_dead_letters_are_exercised()
            .await;
        self.then_http_metrics_and_dead_letters_return_expected_results();
    }
}

external_triggers_http_json_cases!(plain_http_json, PlainHttpJsonExternalTriggersFixture);

/// DSL fixture verifying [`TriggerStreamReader`] wakeup, durable trigger delivery, and clean stop.
#[derive(Default)]
pub struct TriggerStreamReaderDsl {
    harness: ServerTestHarness,
    report: Option<TriggerInboxBatchReport>,
    promise_after_stream: Option<Promise>,
    handle_stopped: bool,
    stream_terminated: bool,
}

/// Async fixture wrapper for [`TriggerStreamReader`] scenarios.
pub struct TriggerStreamReaderFixture {
    dsl: TriggerStreamReaderDsl,
}

impl AsyncFixture for TriggerStreamReaderFixture {
    type ProtocolDriver = TriggerStreamReaderDsl;

    fn setup() -> impl Future<Output = Self> {
        core::future::ready(Self {
            dsl: TriggerStreamReaderDsl::default(),
        })
    }

    fn protocol_driver(&mut self) -> &mut Self::ProtocolDriver {
        &mut self.dsl
    }

    fn shutdown(self) -> impl Future<Output = ()> {
        core::future::ready(())
    }
}

/// Executable specification for [`TriggerStreamReader`].
pub struct TriggerStreamReaderSpec<'a> {
    dsl: &'a mut TriggerStreamReaderDsl,
}

impl Deref for TriggerStreamReaderSpec<'_> {
    type Target = TriggerStreamReaderDsl;

    fn deref(&self) -> &Self::Target {
        self.dsl
    }
}

impl DerefMut for TriggerStreamReaderSpec<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.dsl
    }
}

impl TriggerStreamReaderDsl {
    fn given_fresh_server_and_memory_stream(&mut self) {
        self.harness = ServerTestHarness::new();
    }

    #[allow(clippy::too_many_lines)]
    async fn when_trigger_stream_reader_processes_append_and_stops(&mut self) {
        let now = self.harness.now_ms();
        let gated_id = self
            .harness
            .server
            .create_task(self.harness.sign(
                ActorRole::Requester,
                CreateTaskRequest {
                    unique_name: String::from("stream_gated_task"),
                    root_scope: String::from("stream_gated_task"),
                    parent: None,
                    parent_fence: None,
                    detached: false,
                    action_name: String::from("approve_order"),
                    version: String::from("1.0.0"),
                    data: PromisePayload::empty(),
                    metadata: BTreeMap::new(),
                    start_at: None,
                    deadline: Some(now + 60_000),
                    document: PromiseDocument::None,
                    retry_policy: None,
                    quarantine_policy: None,
                    ancestry_group_id: None,
                    awaiting_trigger: true,
                    scope: None,
                },
            ))
            .await
            .expect("create gated task")
            .id();

        let vfs = Arc::new(MemoryVfs::new());
        let stream = DurableStream::new(vfs, &self.harness.ctx);
        let stream_name = StreamName::parse("triggers/inbox").expect("valid stream name");
        let _ = stream
            .create(
                stream_name.clone(),
                CreateSpec {
                    content_type: Some(ContentType::parse("application/json").expect("json ct")),
                    expires: None,
                    closed: false,
                    initial: None,
                    fork: None,
                },
            )
            .await
            .expect("create trigger inbox stream");

        let (reader, handle) = TriggerStreamReader::new(
            stream.clone(),
            stream_name.clone(),
            ReadFrom::Start,
            Arc::clone(&self.harness.server),
            TriggerInboxConfig::default(),
        );
        let mut reports = execute(reader, None)
            .expect("execute trigger stream reader")
            .into_future_stream();

        // Append one malformed JSON entry and one valid TriggerStreamMessage so the parked reader
        // wakes through the stream Notifier and processes the batch.
        let _ = stream
            .append(
                &stream_name,
                AppendRequest {
                    content_type: Some(ContentType::parse("application/json").expect("json ct")),
                    chunk: Chunk::new(br#"{"not_a_trigger":true}"#.to_vec()),
                    stream_seq: None,
                    producer: None,
                    close: false,
                },
            )
            .await
            .expect("append malformed message");

        let msg = TriggerStreamMessage {
            request: self.harness.sign(
                ActorRole::Requester,
                TriggerPromiseRequest {
                    target: TriggerTarget::ById(gated_id),
                    trigger_payload: Some(PromisePayload::json(json!({ "source": "inbox" }))),
                    idempotency_key: Some(String::from("stream-1")),
                },
            ),
        };
        let _ = stream
            .append(
                &stream_name,
                AppendRequest {
                    content_type: Some(ContentType::parse("application/json").expect("json ct")),
                    chunk: Chunk::new(serde_json::to_vec(&msg).expect("encode trigger message")),
                    stream_seq: None,
                    producer: None,
                    close: false,
                },
            )
            .await
            .expect("append trigger message");

        // Wait for the batch report containing our triggered promise.
        let mut total_triggered = 0usize;
        let mut total_rejected = 0usize;
        let mut last_report = TriggerInboxBatchReport::default();
        while let Some(item) = reports.next().await {
            if let ValtronStream::Next(report) = item {
                total_triggered += report.triggered;
                total_rejected += report.rejected;
                last_report = report;
                if total_triggered >= 1 {
                    break;
                }
            }
        }
        last_report.triggered = total_triggered;
        last_report.rejected = total_rejected;
        self.report = Some(last_report);

        self.promise_after_stream = self
            .harness
            .server
            .get_by_id(gated_id)
            .await
            .expect("get promise after trigger");

        // Stop the parked reader cleanly via handle.stop().
        handle.stop();
        self.handle_stopped = handle.is_stopped();
        while let Some(item) = reports.next().await {
            assert!(
                !matches!(item, ValtronStream::Next(_)),
                "unexpected batch after stop()"
            );
        }
        self.stream_terminated = true;
    }

    fn then_trigger_stream_reader_unblocked_promise_and_stopped_cleanly(&self) {
        let report = self.report.as_ref().expect("batch report");
        assert_eq!(report.triggered, 1);
        assert_eq!(report.rejected, 1);

        let promise = self
            .promise_after_stream
            .as_ref()
            .expect("promise after stream");
        assert!(!promise.awaiting_trigger);
        assert!(promise.triggered_at.is_some());
        match promise.trigger_payload.as_ref() {
            Some(PromisePayload::Json { value, .. }) => {
                assert_eq!(value["source"], "inbox");
            }
            other => panic!("expected JSON trigger_payload, got {other:?}"),
        }
        assert!(self.handle_stopped);
        assert!(self.stream_terminated);
    }
}

#[specification(tests = trigger_stream_reader_cases, async_fixture)]
impl<'a> TriggerStreamReaderSpec<'a> {
    pub(crate) fn new(fixture: &'a mut TriggerStreamReaderFixture) -> Self {
        Self {
            dsl: &mut fixture.dsl,
        }
    }

    #[scenario]
    #[valtron::test]
    pub async fn trigger_stream_reader_wakes_on_append_and_stops_cleanly(&mut self) {
        self.given_fresh_server_and_memory_stream();
        self.when_trigger_stream_reader_processes_append_and_stops()
            .await;
        self.then_trigger_stream_reader_unblocked_promise_and_stopped_cleanly();
    }
}

trigger_stream_reader_cases!(memory_vfs_inbox, TriggerStreamReaderFixture);
