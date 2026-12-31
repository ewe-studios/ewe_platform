//! Acceptance scenarios for automatic task retries, backoff, and scope quarantine
//! over `ConnectRPC` and plain Hypertext Transfer Protocol (HTTP) JavaScript Object Notation (JSON).

use super::valtron;
use crate::infra::{
    ActorRole, InProcessDriver, NativeServerDriver, PlainHttpJsonDriver, PromiseTransportDriver,
};
use core::future::Future;
use core::ops::{Deref, DerefMut};
use ewe_specs::{scenario, specification, AsyncFixture};
use foundation_core::durable::promises::shared::{
    AuditEventQuery, AuditEventType, BackoffStrategy, ClearQuarantineRequest, CreateTaskRequest,
    LockTaskRequest, Promise, PromiseConfig, PromiseDocument, PromisePayload, PromiseStatus,
    PromiseStoreError, QuarantineAlert, QuarantineAlertKind, QuarantineListQuery, QuarantinePage,
    QuarantinePolicy, QuarantineRecord, QuarantineStatus, RetryPolicy, SettleTaskRequest,
    TaskStatus,
};
use foundation_durables::promises::{HttpJsonResponse, PromiseServerConfig};
use std::collections::BTreeMap;

/// Domain-Specific Language (DSL) fixture for retry and quarantine scenarios over `ConnectRPC`.
pub struct RetriesAndQuarantineDsl<D: PromiseTransportDriver> {
    driver: D,
    now_at_retry_failure: u64,
    retried_promise: Option<Promise>,
    retry_audit_events: Vec<AuditEventType>,
    permanent_failed_promise: Option<Promise>,
    quarantined_err: Option<PromiseStoreError>,
    fetched_quarantine: Option<QuarantineRecord>,
    listed_quarantines: Option<QuarantinePage>,
    cleared_quarantine: Option<QuarantineRecord>,
    post_clear_created: bool,
    recorded_alerts: Vec<QuarantineAlert>,
}

impl<D: PromiseTransportDriver> RetriesAndQuarantineDsl<D> {
    fn new(driver: D) -> Self {
        Self {
            driver,
            now_at_retry_failure: 0,
            retried_promise: None,
            retry_audit_events: Vec::new(),
            permanent_failed_promise: None,
            quarantined_err: None,
            fetched_quarantine: None,
            listed_quarantines: None,
            cleared_quarantine: None,
            post_clear_created: false,
            recorded_alerts: Vec::new(),
        }
    }

    fn given_server_with_default_config(&mut self) {
        self.driver
            .reconfigure(PromiseConfig::default(), PromiseServerConfig::default());
    }

    #[allow(clippy::too_many_lines)]
    async fn when_worker_settles_retryable_and_permanent_failures(&mut self) {
        let retry_policy = RetryPolicy {
            max_attempts: 3,
            backoff: BackoffStrategy::Fixed { delay_ms: 5_000 },
            jitter_bps: 0,
        };
        let now = self.driver.harness().now_ms();
        self.now_at_retry_failure = now;

        let retry_req = self.driver.harness().sign(
            ActorRole::Requester,
            CreateTaskRequest {
                unique_name: String::from("retryable_task_rpc"),
                root_scope: String::from("retryable_task_rpc"),
                parent: None,
                parent_fence: None,
                detached: false,
                action_name: String::from("charge"),
                version: String::from("1.0.0"),
                data: PromisePayload::text("attempt-1"),
                metadata: BTreeMap::new(),
                start_at: None,
                deadline: Some(now + 60_000),
                document: PromiseDocument::None,
                retry_policy: Some(retry_policy),
                quarantine_policy: None,
                ancestry_group_id: None,
                awaiting_trigger: false,
                scope: None,
            },
        );
        let retry_promise = self
            .driver
            .create_task(retry_req)
            .await
            .expect("create retryable task")
            .into_promise();

        let locked = self
            .driver
            .lock_task(self.driver.harness().sign(
                ActorRole::WorkerA,
                LockTaskRequest {
                    promise_id: retry_promise.id,
                    lease_duration_ms: 10_000,
                },
            ))
            .await
            .expect("lock retryable task");
        let fence = locked.task.as_ref().expect("locked task").fence;

        let retried = self
            .driver
            .settle_task(self.driver.harness().sign(
                ActorRole::WorkerA,
                SettleTaskRequest {
                    promise_id: retry_promise.id,
                    fence,
                    version: String::from("1.0.0"),
                    status: TaskStatus::Failed,
                    result: Some(PromisePayload::text("transient timeout")),
                    retryable: true,
                },
            ))
            .await
            .expect("settle retryable failure");

        let audit_page = self
            .driver
            .list_audit_events(AuditEventQuery::default().for_promise(retry_promise.id))
            .await
            .expect("list audit events");
        self.retry_audit_events = audit_page
            .events
            .into_iter()
            .map(|event| event.event_type)
            .collect();
        self.retried_promise = Some(retried);

        let perm_req = self.driver.harness().sign(
            ActorRole::Requester,
            CreateTaskRequest {
                unique_name: String::from("permanent_task_rpc"),
                root_scope: String::from("permanent_task_rpc"),
                parent: None,
                parent_fence: None,
                detached: false,
                action_name: String::from("charge"),
                version: String::from("1.0.0"),
                data: PromisePayload::text("bad-card"),
                metadata: BTreeMap::new(),
                start_at: None,
                deadline: Some(now + 60_000),
                document: PromiseDocument::None,
                retry_policy: Some(retry_policy),
                quarantine_policy: None,
                ancestry_group_id: None,
                awaiting_trigger: false,
                scope: None,
            },
        );
        let perm_promise = self
            .driver
            .create_task(perm_req)
            .await
            .expect("create permanent task")
            .into_promise();

        let locked_perm = self
            .driver
            .lock_task(self.driver.harness().sign(
                ActorRole::WorkerA,
                LockTaskRequest {
                    promise_id: perm_promise.id,
                    lease_duration_ms: 10_000,
                },
            ))
            .await
            .expect("lock permanent task");
        let perm_fence = locked_perm.task.as_ref().expect("locked perm task").fence;

        let settled_perm = self
            .driver
            .settle_task(self.driver.harness().sign(
                ActorRole::WorkerA,
                SettleTaskRequest {
                    promise_id: perm_promise.id,
                    fence: perm_fence,
                    version: String::from("1.0.0"),
                    status: TaskStatus::Failed,
                    result: Some(PromisePayload::text("card declined")),
                    retryable: false,
                },
            ))
            .await
            .expect("settle permanent failure");
        self.permanent_failed_promise = Some(settled_perm);
    }

    fn then_retryable_reschedules_with_backoff_and_permanent_settles_immediately(&self) {
        let retried = self.retried_promise.as_ref().expect("retried promise");
        assert_eq!(retried.status, PromiseStatus::Pending);
        assert_eq!(retried.start_at, Some(self.now_at_retry_failure + 5_000));
        let task = retried.task.as_ref().expect("retried task");
        assert_eq!(task.status, TaskStatus::Unlocked);
        assert_eq!(task.attempt, 2);
        assert_eq!(task.max_attempts, 3);
        assert_eq!(
            task.last_error,
            Some(PromisePayload::text("transient timeout"))
        );
        assert!(
            self.retry_audit_events
                .contains(&AuditEventType::RetryScheduled),
            "expected RetryScheduled audit event over ConnectRPC"
        );

        let perm = self
            .permanent_failed_promise
            .as_ref()
            .expect("permanent failed promise");
        assert_eq!(perm.status, PromiseStatus::RejectedFailed);
        let perm_task = perm.task.as_ref().expect("permanent failed task");
        assert_eq!(perm_task.status, TaskStatus::Failed);
        assert_eq!(perm_task.attempt, 1);
    }

    #[allow(clippy::too_many_lines)]
    async fn when_terminal_failures_trigger_quarantine_relapse_and_clear(&mut self) {
        let policy = QuarantinePolicy {
            failure_threshold: 2,
            probe_every_n: 2,
            recovery_successes: 2,
            window_ms: None,
        };
        let now = self.driver.harness().now_ms();

        let root_task = self
            .driver
            .create_task(self.driver.harness().sign(
                ActorRole::Requester,
                CreateTaskRequest {
                    unique_name: String::from("tenant_a"),
                    root_scope: String::from("tenant_a"),
                    parent: None,
                    parent_fence: None,
                    detached: false,
                    action_name: String::from("workflow"),
                    version: String::from("1.0.0"),
                    data: PromisePayload::text("root"),
                    metadata: BTreeMap::new(),
                    start_at: None,
                    deadline: Some(now + 120_000),
                    document: PromiseDocument::None,
                    retry_policy: None,
                    quarantine_policy: None,
                    ancestry_group_id: None,
                    awaiting_trigger: false,
                    scope: None,
                },
            ))
            .await
            .expect("create root task")
            .into_promise();
        let locked_root = self
            .driver
            .lock_task(self.driver.harness().sign(
                ActorRole::WorkerB,
                LockTaskRequest {
                    promise_id: root_task.id,
                    lease_duration_ms: 60_000,
                },
            ))
            .await
            .expect("lock root task");
        let parent_fence = locked_root.task.as_ref().expect("locked root").fence;

        for idx in 1..=2_u32 {
            let created = self
                .driver
                .create_task(self.driver.harness().sign(
                    ActorRole::WorkerB,
                    CreateTaskRequest {
                        unique_name: format!("tenant_a.q_fail_{idx}"),
                        root_scope: String::from("tenant_a"),
                        parent: Some(root_task.id),
                        parent_fence: Some(parent_fence),
                        detached: true,
                        action_name: String::from("bill"),
                        version: String::from("1.0.0"),
                        data: PromisePayload::text("fail"),
                        metadata: BTreeMap::new(),
                        start_at: None,
                        deadline: Some(now + 60_000),
                        document: PromiseDocument::None,
                        retry_policy: None,
                        quarantine_policy: Some(policy),
                        ancestry_group_id: None,
                        awaiting_trigger: false,
                        scope: None,
                    },
                ))
                .await
                .expect("create failing task")
                .into_promise();
            let locked = self
                .driver
                .lock_task(self.driver.harness().sign(
                    ActorRole::WorkerA,
                    LockTaskRequest {
                        promise_id: created.id,
                        lease_duration_ms: 10_000,
                    },
                ))
                .await
                .expect("lock failing task");
            let fence = locked.task.as_ref().expect("locked task").fence;
            let _ = self
                .driver
                .settle_task(self.driver.harness().sign(
                    ActorRole::WorkerA,
                    SettleTaskRequest {
                        promise_id: created.id,
                        fence,
                        version: String::from("1.0.0"),
                        status: TaskStatus::Failed,
                        result: Some(PromisePayload::text("upstream down")),
                        retryable: false,
                    },
                ))
                .await
                .expect("settle failing task");
        }

        // First request while quarantined is rejected with lossless Quarantined error.
        let rejected = self
            .driver
            .create_task(self.driver.harness().sign(
                ActorRole::WorkerB,
                CreateTaskRequest {
                    unique_name: String::from("tenant_a.q_blocked_1"),
                    root_scope: String::from("tenant_a"),
                    parent: Some(root_task.id),
                    parent_fence: Some(parent_fence),
                    detached: true,
                    action_name: String::from("bill"),
                    version: String::from("1.0.0"),
                    data: PromisePayload::text("blocked"),
                    metadata: BTreeMap::new(),
                    start_at: None,
                    deadline: Some(now + 60_000),
                    document: PromiseDocument::None,
                    retry_policy: None,
                    quarantine_policy: Some(policy),
                    ancestry_group_id: None,
                    awaiting_trigger: false,
                    scope: None,
                },
            ))
            .await;
        self.quarantined_err = rejected.err();

        // Second request is admitted as a probe; failing it triggers a Relapsed alert.
        let probe = self
            .driver
            .create_task(self.driver.harness().sign(
                ActorRole::WorkerB,
                CreateTaskRequest {
                    unique_name: String::from("tenant_a.q_probe_1"),
                    root_scope: String::from("tenant_a"),
                    parent: Some(root_task.id),
                    parent_fence: Some(parent_fence),
                    detached: true,
                    action_name: String::from("bill"),
                    version: String::from("1.0.0"),
                    data: PromisePayload::text("probe"),
                    metadata: BTreeMap::new(),
                    start_at: None,
                    deadline: Some(now + 60_000),
                    document: PromiseDocument::None,
                    retry_policy: None,
                    quarantine_policy: Some(policy),
                    ancestry_group_id: None,
                    awaiting_trigger: false,
                    scope: None,
                },
            ))
            .await
            .expect("probe task must be admitted")
            .into_promise();
        let locked_probe = self
            .driver
            .lock_task(self.driver.harness().sign(
                ActorRole::WorkerA,
                LockTaskRequest {
                    promise_id: probe.id,
                    lease_duration_ms: 10_000,
                },
            ))
            .await
            .expect("lock probe task");
        let probe_fence = locked_probe.task.as_ref().expect("locked probe").fence;
        let _ = self
            .driver
            .settle_task(self.driver.harness().sign(
                ActorRole::WorkerA,
                SettleTaskRequest {
                    promise_id: probe.id,
                    fence: probe_fence,
                    version: String::from("1.0.0"),
                    status: TaskStatus::Failed,
                    result: Some(PromisePayload::text("probe still failing")),
                    retryable: false,
                },
            ))
            .await
            .expect("settle failed probe");

        self.fetched_quarantine = self
            .driver
            .get_quarantine("bill", "1.0.0", "tenant_a")
            .await
            .expect("get_quarantine");
        self.listed_quarantines = Some(
            self.driver
                .list_quarantines(
                    QuarantineListQuery::default()
                        .with_status(QuarantineStatus::Quarantined)
                        .with_action_name("bill"),
                )
                .await
                .expect("list_quarantines"),
        );

        let clear_req = self.driver.harness().sign(
            ActorRole::Requester,
            ClearQuarantineRequest {
                action_name: String::from("bill"),
                version: String::from("1.0.0"),
                scope_key: String::from("tenant_a"),
            },
        );
        self.cleared_quarantine = self
            .driver
            .clear_quarantine(clear_req)
            .await
            .expect("clear_quarantine");

        let after_clear = self
            .driver
            .create_task(self.driver.harness().sign(
                ActorRole::WorkerB,
                CreateTaskRequest {
                    unique_name: String::from("tenant_a.q_after_clear"),
                    root_scope: String::from("tenant_a"),
                    parent: Some(root_task.id),
                    parent_fence: Some(parent_fence),
                    detached: true,
                    action_name: String::from("bill"),
                    version: String::from("1.0.0"),
                    data: PromisePayload::text("ok-now"),
                    metadata: BTreeMap::new(),
                    start_at: None,
                    deadline: Some(now + 60_000),
                    document: PromiseDocument::None,
                    retry_policy: None,
                    quarantine_policy: Some(policy),
                    ancestry_group_id: None,
                    awaiting_trigger: false,
                    scope: None,
                },
            ))
            .await
            .expect("create_task after clear_quarantine");
        self.post_clear_created = after_clear.is_created();
        self.recorded_alerts = self.driver.harness().alert_sink.snapshot();
    }

    fn then_quarantine_gating_inspection_clear_and_alerts_succeed(&self) {
        assert_eq!(
            self.quarantined_err,
            Some(PromiseStoreError::Quarantined {
                action_name: String::from("bill"),
                version: String::from("1.0.0"),
                scope_key: String::from("tenant_a"),
                quarantine_level: 2,
                requests_rejected: 1,
            })
        );

        let fetched = self
            .fetched_quarantine
            .as_ref()
            .expect("fetched quarantine");
        assert_eq!(fetched.status, QuarantineStatus::Quarantined);
        assert_eq!(fetched.quarantine_level, 2);
        assert_eq!(fetched.requests_rejected, 1);

        let listed = self
            .listed_quarantines
            .as_ref()
            .expect("listed quarantines");
        assert_eq!(listed.records.len(), 1);
        assert_eq!(listed.records[0].action_name, "bill");
        assert_eq!(listed.records[0].scope_key, "tenant_a");

        let cleared = self
            .cleared_quarantine
            .as_ref()
            .expect("cleared quarantine");
        assert_eq!(cleared.status, QuarantineStatus::Active);
        assert_eq!(cleared.quarantine_level, 0);
        assert!(self.post_clear_created);

        let kinds: Vec<QuarantineAlertKind> = self.recorded_alerts.iter().map(|a| a.kind).collect();
        assert!(kinds.contains(&QuarantineAlertKind::Entered));
        assert!(kinds.contains(&QuarantineAlertKind::Rejected));
        assert!(kinds.contains(&QuarantineAlertKind::Relapsed));
        assert!(kinds.contains(&QuarantineAlertKind::Cleared));
    }
}

/// Async fixture for in-process `ConnectRPC` retry and quarantine scenarios.
pub struct InProcessRetriesFixture {
    dsl: RetriesAndQuarantineDsl<InProcessDriver>,
}

impl AsyncFixture for InProcessRetriesFixture {
    type ProtocolDriver = RetriesAndQuarantineDsl<InProcessDriver>;

    fn setup() -> impl Future<Output = Self> {
        core::future::ready(Self {
            dsl: RetriesAndQuarantineDsl::new(InProcessDriver::default()),
        })
    }

    fn protocol_driver(&mut self) -> &mut Self::ProtocolDriver {
        &mut self.dsl
    }

    fn shutdown(self) -> impl Future<Output = ()> {
        core::future::ready(())
    }
}

/// Async fixture for live HTTP/1.1 `ConnectRPC` retry and quarantine scenarios.
pub struct Http1RetriesFixture {
    dsl: RetriesAndQuarantineDsl<NativeServerDriver>,
}

impl AsyncFixture for Http1RetriesFixture {
    type ProtocolDriver = RetriesAndQuarantineDsl<NativeServerDriver>;

    fn setup() -> impl Future<Output = Self> {
        core::future::ready(Self {
            dsl: RetriesAndQuarantineDsl::new(NativeServerDriver::http1()),
        })
    }

    fn protocol_driver(&mut self) -> &mut Self::ProtocolDriver {
        &mut self.dsl
    }

    fn shutdown(self) -> impl Future<Output = ()> {
        core::future::ready(())
    }
}

/// Executable specification for task retries and scope quarantine over `ConnectRPC`.
pub struct RetriesAndQuarantineSpec<'a, D: PromiseTransportDriver> {
    dsl: &'a mut RetriesAndQuarantineDsl<D>,
}

impl<D: PromiseTransportDriver> Deref for RetriesAndQuarantineSpec<'_, D> {
    type Target = RetriesAndQuarantineDsl<D>;

    fn deref(&self) -> &Self::Target {
        self.dsl
    }
}

impl<D: PromiseTransportDriver> DerefMut for RetriesAndQuarantineSpec<'_, D> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.dsl
    }
}

#[specification(tests = retries_and_quarantine_cases, async_fixture)]
impl<'a, D: PromiseTransportDriver> RetriesAndQuarantineSpec<'a, D> {
    pub(crate) fn new<F>(fixture: &'a mut F) -> Self
    where
        F: AsyncFixture<ProtocolDriver = RetriesAndQuarantineDsl<D>>,
    {
        Self {
            dsl: fixture.protocol_driver(),
        }
    }

    #[scenario]
    #[valtron::test]
    pub async fn retryable_failure_reschedules_and_permanent_failure_settles_immediately(
        &mut self,
    ) {
        self.given_server_with_default_config();
        self.when_worker_settles_retryable_and_permanent_failures()
            .await;
        self.then_retryable_reschedules_with_backoff_and_permanent_settles_immediately();
    }

    #[scenario]
    #[valtron::test]
    pub async fn quarantine_gates_inspects_clears_and_emits_alerts(&mut self) {
        self.given_server_with_default_config();
        self.when_terminal_failures_trigger_quarantine_relapse_and_clear()
            .await;
        self.then_quarantine_gating_inspection_clear_and_alerts_succeed();
    }
}

retries_and_quarantine_cases!(in_process, InProcessRetriesFixture);
retries_and_quarantine_cases!(http1, Http1RetriesFixture);

/// DSL fixture driving plain HTTP/JSON retry and quarantine scenarios.
#[derive(Default)]
pub struct HttpJsonRetriesAndQuarantineDsl {
    driver: PlainHttpJsonDriver,
    now_at_retry_failure: u64,
    retry_settle_resp: Option<HttpJsonResponse>,
    quarantined_resp: Option<HttpJsonResponse>,
    get_quarantine_resp: Option<HttpJsonResponse>,
    list_quarantines_resp: Option<HttpJsonResponse>,
    clear_quarantine_resp: Option<HttpJsonResponse>,
    post_clear_create_resp: Option<HttpJsonResponse>,
    recorded_alerts: Vec<QuarantineAlert>,
}

/// Async fixture wrapper for plain HTTP/JSON retry and quarantine scenarios.
pub struct PlainHttpJsonRetriesFixture {
    dsl: HttpJsonRetriesAndQuarantineDsl,
}

impl AsyncFixture for PlainHttpJsonRetriesFixture {
    type ProtocolDriver = HttpJsonRetriesAndQuarantineDsl;

    fn setup() -> impl Future<Output = Self> {
        core::future::ready(Self {
            dsl: HttpJsonRetriesAndQuarantineDsl::default(),
        })
    }

    fn protocol_driver(&mut self) -> &mut Self::ProtocolDriver {
        &mut self.dsl
    }

    fn shutdown(self) -> impl Future<Output = ()> {
        core::future::ready(())
    }
}

/// Executable specification for plain HTTP/JSON retry and quarantine routes.
pub struct HttpJsonRetriesAndQuarantineSpec<'a> {
    dsl: &'a mut HttpJsonRetriesAndQuarantineDsl,
}

impl Deref for HttpJsonRetriesAndQuarantineSpec<'_> {
    type Target = HttpJsonRetriesAndQuarantineDsl;

    fn deref(&self) -> &Self::Target {
        self.dsl
    }
}

impl DerefMut for HttpJsonRetriesAndQuarantineSpec<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.dsl
    }
}

impl HttpJsonRetriesAndQuarantineDsl {
    fn given_plain_http_json_router(&mut self) {
        self.driver
            .reconfigure(PromiseConfig::default(), PromiseServerConfig::default());
    }

    #[allow(clippy::too_many_lines)]
    async fn when_client_exercises_http_json_retries_and_quarantines(&mut self) {
        let now = self.driver.harness().now_ms();
        self.now_at_retry_failure = now;
        let retry_policy = RetryPolicy {
            max_attempts: 3,
            backoff: BackoffStrategy::Fixed { delay_ms: 4_000 },
            jitter_bps: 0,
        };
        let quarantine_policy = QuarantinePolicy {
            failure_threshold: 1,
            probe_every_n: 3,
            recovery_successes: 2,
            window_ms: None,
        };

        // 1. Retryable task failure via POST /v1/tasks/:id/settle
        let create_retry_body = serde_json::to_vec(&self.driver.harness().sign(
            ActorRole::Requester,
            CreateTaskRequest {
                unique_name: String::from("http_retry_task"),
                root_scope: String::from("http_retry_task"),
                parent: None,
                parent_fence: None,
                detached: false,
                action_name: String::from("sync"),
                version: String::from("1.0.0"),
                data: PromisePayload::text("sync-1"),
                metadata: BTreeMap::new(),
                start_at: None,
                deadline: Some(now + 60_000),
                document: PromiseDocument::None,
                retry_policy: Some(retry_policy),
                quarantine_policy: None,
                ancestry_group_id: None,
                awaiting_trigger: false,
                scope: None,
            },
        ))
        .expect("serialize create retry task");
        let create_retry_resp = self
            .driver
            .request("POST", "/v1/tasks", None, &create_retry_body)
            .await;
        assert_eq!(create_retry_resp.status, 200);
        let retry_json: serde_json::Value =
            serde_json::from_slice(&create_retry_resp.body).expect("parse retry task");
        let retry_id_str = retry_json["promise"]["id"].as_str().expect("retry id");
        let retry_id = retry_id_str
            .parse::<foundation_compact::uuid::UuidV8>()
            .map(foundation_core::durable::promises::shared::PromiseId::from_uuid)
            .expect("parse retry id");

        let lock_body = serde_json::to_vec(&self.driver.harness().sign(
            ActorRole::WorkerA,
            LockTaskRequest {
                promise_id: retry_id,
                lease_duration_ms: 10_000,
            },
        ))
        .expect("serialize lock");
        let lock_resp = self
            .driver
            .request(
                "POST",
                &format!("/v1/tasks/{retry_id_str}/lock"),
                None,
                &lock_body,
            )
            .await;
        assert_eq!(lock_resp.status, 200);
        let lock_json: serde_json::Value =
            serde_json::from_slice(&lock_resp.body).expect("parse lock");
        let fence = lock_json["promise"]["task"]["fence"]
            .as_u64()
            .expect("fence");

        let settle_retry_body = serde_json::to_vec(&self.driver.harness().sign(
            ActorRole::WorkerA,
            SettleTaskRequest {
                promise_id: retry_id,
                fence,
                version: String::from("1.0.0"),
                status: TaskStatus::Failed,
                result: Some(PromisePayload::text("temporary outage")),
                retryable: true,
            },
        ))
        .expect("serialize settle retry");
        self.retry_settle_resp = Some(
            self.driver
                .request(
                    "POST",
                    &format!("/v1/tasks/{retry_id_str}/settle"),
                    None,
                    &settle_retry_body,
                )
                .await,
        );

        // 2. Activate quarantine via terminal failure, then test GET/LIST/CLEAR routes.
        let root_body = serde_json::to_vec(&self.driver.harness().sign(
            ActorRole::Requester,
            CreateTaskRequest {
                unique_name: String::from("http_scope"),
                root_scope: String::from("http_scope"),
                parent: None,
                parent_fence: None,
                detached: false,
                action_name: String::from("workflow"),
                version: String::from("1.0.0"),
                data: PromisePayload::text("root"),
                metadata: BTreeMap::new(),
                start_at: None,
                deadline: Some(now + 120_000),
                document: PromiseDocument::None,
                retry_policy: None,
                quarantine_policy: None,
                ancestry_group_id: None,
                awaiting_trigger: false,
                scope: None,
            },
        ))
        .expect("serialize http root");
        let root_resp = self
            .driver
            .request("POST", "/v1/tasks", None, &root_body)
            .await;
        assert_eq!(root_resp.status, 200);
        let root_json: serde_json::Value =
            serde_json::from_slice(&root_resp.body).expect("parse http root");
        let root_id_str = root_json["promise"]["id"].as_str().expect("root id");
        let root_id = root_id_str
            .parse::<foundation_compact::uuid::UuidV8>()
            .map(foundation_core::durable::promises::shared::PromiseId::from_uuid)
            .expect("parse root id");

        let root_lock_body = serde_json::to_vec(&self.driver.harness().sign(
            ActorRole::WorkerB,
            LockTaskRequest {
                promise_id: root_id,
                lease_duration_ms: 60_000,
            },
        ))
        .expect("serialize root lock");
        let root_lock_resp = self
            .driver
            .request(
                "POST",
                &format!("/v1/tasks/{root_id_str}/lock"),
                None,
                &root_lock_body,
            )
            .await;
        assert_eq!(root_lock_resp.status, 200);
        let root_lock_json: serde_json::Value =
            serde_json::from_slice(&root_lock_resp.body).expect("parse root lock");
        let parent_fence = root_lock_json["promise"]["task"]["fence"]
            .as_u64()
            .expect("parent fence");

        let q_create_body = serde_json::to_vec(&self.driver.harness().sign(
            ActorRole::WorkerB,
            CreateTaskRequest {
                unique_name: String::from("http_scope.http_q_fail_1"),
                root_scope: String::from("http_scope"),
                parent: Some(root_id),
                parent_fence: Some(parent_fence),
                detached: true,
                action_name: String::from("notify"),
                version: String::from("1.0.0"),
                data: PromisePayload::text("fail"),
                metadata: BTreeMap::new(),
                start_at: None,
                deadline: Some(now + 60_000),
                document: PromiseDocument::None,
                retry_policy: None,
                quarantine_policy: Some(quarantine_policy),
                ancestry_group_id: None,
                awaiting_trigger: false,
                scope: None,
            },
        ))
        .expect("serialize q task");
        let q_create_resp = self
            .driver
            .request("POST", "/v1/tasks", None, &q_create_body)
            .await;
        assert_eq!(q_create_resp.status, 200);
        let q_json: serde_json::Value =
            serde_json::from_slice(&q_create_resp.body).expect("parse q task");
        let q_id_str = q_json["promise"]["id"].as_str().expect("q id");
        let q_id = q_id_str
            .parse::<foundation_compact::uuid::UuidV8>()
            .map(foundation_core::durable::promises::shared::PromiseId::from_uuid)
            .expect("parse q id");

        let q_lock_body = serde_json::to_vec(&self.driver.harness().sign(
            ActorRole::WorkerA,
            LockTaskRequest {
                promise_id: q_id,
                lease_duration_ms: 10_000,
            },
        ))
        .expect("serialize q lock");
        let q_lock_resp = self
            .driver
            .request(
                "POST",
                &format!("/v1/tasks/{q_id_str}/lock"),
                None,
                &q_lock_body,
            )
            .await;
        let q_lock_json: serde_json::Value =
            serde_json::from_slice(&q_lock_resp.body).expect("parse q lock");
        let q_fence = q_lock_json["promise"]["task"]["fence"]
            .as_u64()
            .expect("q fence");

        let q_settle_body = serde_json::to_vec(&self.driver.harness().sign(
            ActorRole::WorkerA,
            SettleTaskRequest {
                promise_id: q_id,
                fence: q_fence,
                version: String::from("1.0.0"),
                status: TaskStatus::Failed,
                result: Some(PromisePayload::text("fatal error")),
                retryable: false,
            },
        ))
        .expect("serialize q settle");
        let q_settle_resp = self
            .driver
            .request(
                "POST",
                &format!("/v1/tasks/{q_id_str}/settle"),
                None,
                &q_settle_body,
            )
            .await;
        assert_eq!(q_settle_resp.status, 200);

        let blocked_body = serde_json::to_vec(&self.driver.harness().sign(
            ActorRole::WorkerB,
            CreateTaskRequest {
                unique_name: String::from("http_scope.http_q_blocked"),
                root_scope: String::from("http_scope"),
                parent: Some(root_id),
                parent_fence: Some(parent_fence),
                detached: true,
                action_name: String::from("notify"),
                version: String::from("1.0.0"),
                data: PromisePayload::text("blocked"),
                metadata: BTreeMap::new(),
                start_at: None,
                deadline: Some(now + 60_000),
                document: PromiseDocument::None,
                retry_policy: None,
                quarantine_policy: Some(quarantine_policy),
                ancestry_group_id: None,
                awaiting_trigger: false,
                scope: None,
            },
        ))
        .expect("serialize blocked");
        self.quarantined_resp = Some(
            self.driver
                .request("POST", "/v1/tasks", None, &blocked_body)
                .await,
        );

        self.get_quarantine_resp = Some(
            self.driver
                .request("GET", "/v1/quarantines/notify/1.0.0/http_scope", None, b"")
                .await,
        );
        self.list_quarantines_resp = Some(
            self.driver
                .request(
                    "GET",
                    "/v1/quarantines",
                    Some("status=quarantined&action_name=notify&limit=10"),
                    b"",
                )
                .await,
        );

        let clear_body = serde_json::to_vec(&self.driver.harness().sign(
            ActorRole::Requester,
            ClearQuarantineRequest {
                action_name: String::from("notify"),
                version: String::from("1.0.0"),
                scope_key: String::from("http_scope"),
            },
        ))
        .expect("serialize clear quarantine");
        self.clear_quarantine_resp = Some(
            self.driver
                .request("POST", "/v1/quarantines/clear", None, &clear_body)
                .await,
        );

        let post_clear_body = serde_json::to_vec(&self.driver.harness().sign(
            ActorRole::WorkerB,
            CreateTaskRequest {
                unique_name: String::from("http_scope.http_q_after_clear"),
                root_scope: String::from("http_scope"),
                parent: Some(root_id),
                parent_fence: Some(parent_fence),
                detached: true,
                action_name: String::from("notify"),
                version: String::from("1.0.0"),
                data: PromisePayload::text("allowed"),
                metadata: BTreeMap::new(),
                start_at: None,
                deadline: Some(now + 60_000),
                document: PromiseDocument::None,
                retry_policy: None,
                quarantine_policy: Some(quarantine_policy),
                ancestry_group_id: None,
                awaiting_trigger: false,
                scope: None,
            },
        ))
        .expect("serialize post clear");
        self.post_clear_create_resp = Some(
            self.driver
                .request("POST", "/v1/tasks", None, &post_clear_body)
                .await,
        );
        self.recorded_alerts = self.driver.harness().alert_sink.snapshot();
    }

    fn then_http_json_retry_and_quarantine_routes_work_end_to_end(&self) {
        let retry_resp = self
            .retry_settle_resp
            .as_ref()
            .expect("retry settle response");
        assert_eq!(retry_resp.status, 200);
        let retry_json: serde_json::Value =
            serde_json::from_slice(&retry_resp.body).expect("parse retry settle");
        assert_eq!(retry_json["promise"]["status"], "Pending");
        assert_eq!(
            retry_json["promise"]["start_at"].as_u64(),
            Some(self.now_at_retry_failure + 4_000)
        );
        assert_eq!(retry_json["promise"]["task"]["attempt"].as_u64(), Some(2));

        let q_resp = self
            .quarantined_resp
            .as_ref()
            .expect("quarantined response");
        assert_eq!(q_resp.status, 429);
        let q_json: serde_json::Value =
            serde_json::from_slice(&q_resp.body).expect("parse quarantined error");
        assert_eq!(q_json["code"], "quarantined");
        assert_eq!(q_json["detail"]["action_name"], "notify");
        assert_eq!(q_json["detail"]["version"], "1.0.0");
        assert_eq!(q_json["detail"]["scope_key"], "http_scope");
        assert_eq!(q_json["detail"]["quarantine_level"].as_u64(), Some(2));
        assert_eq!(q_json["detail"]["requests_rejected"].as_u64(), Some(1));

        let get_resp = self
            .get_quarantine_resp
            .as_ref()
            .expect("get quarantine response");
        assert_eq!(get_resp.status, 200);
        let get_json: serde_json::Value =
            serde_json::from_slice(&get_resp.body).expect("parse get quarantine");
        assert_eq!(get_json["record"]["status"], "quarantined");

        let list_resp = self
            .list_quarantines_resp
            .as_ref()
            .expect("list quarantines response");
        assert_eq!(list_resp.status, 200);
        let list_json: serde_json::Value =
            serde_json::from_slice(&list_resp.body).expect("parse list quarantines");
        assert_eq!(list_json["records"].as_array().map(Vec::len), Some(1));

        let clear_resp = self
            .clear_quarantine_resp
            .as_ref()
            .expect("clear quarantine response");
        assert_eq!(clear_resp.status, 200);
        let clear_json: serde_json::Value =
            serde_json::from_slice(&clear_resp.body).expect("parse clear quarantine");
        assert_eq!(clear_json["record"]["status"], "active");

        let post_clear = self
            .post_clear_create_resp
            .as_ref()
            .expect("post clear create response");
        assert_eq!(post_clear.status, 200);

        let kinds: Vec<QuarantineAlertKind> = self.recorded_alerts.iter().map(|a| a.kind).collect();
        assert!(kinds.contains(&QuarantineAlertKind::Entered));
        assert!(kinds.contains(&QuarantineAlertKind::Rejected));
        assert!(kinds.contains(&QuarantineAlertKind::Cleared));
    }
}

#[specification(tests = http_json_retries_and_quarantine_cases, async_fixture)]
impl<'a> HttpJsonRetriesAndQuarantineSpec<'a> {
    pub(crate) fn new(fixture: &'a mut PlainHttpJsonRetriesFixture) -> Self {
        Self {
            dsl: &mut fixture.dsl,
        }
    }

    #[scenario]
    #[valtron::test]
    pub async fn rest_json_retry_and_quarantine_routes_work_end_to_end(&mut self) {
        self.given_plain_http_json_router();
        self.when_client_exercises_http_json_retries_and_quarantines()
            .await;
        self.then_http_json_retry_and_quarantine_routes_work_end_to_end();
    }
}

http_json_retries_and_quarantine_cases!(plain_http_json, PlainHttpJsonRetriesFixture);
