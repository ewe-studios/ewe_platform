//! Acceptance scenarios for worker capability registration, TTL expiry,
//! `require_registered_action` gating, and `PollPendingTask`.

use super::valtron;
use crate::infra::{ActorRole, InProcessDriver, PromiseTransportDriver};
use core::future::Future;
use core::ops::{Deref, DerefMut};
use ewe_specs::{scenario, specification, AsyncFixture};
use foundation_core::durable::promises::shared::{
    CreateOutcome, CreateTaskRequest, Promise, PromiseConfig, PromiseDocument, PromisePayload,
    PromiseStoreError,
};
use foundation_durables::promises::{
    PromiseServerConfig, RegisterWorkerPayload, WorkerRegistration,
};
use std::collections::BTreeMap;

/// DSL fixture for worker registry, TTL expiry, gating, and task polling scenarios.
pub struct WorkersDsl<D: PromiseTransportDriver> {
    driver: D,
    workers_before_expiry: Vec<WorkerRegistration>,
    workers_after_expiry: Vec<WorkerRegistration>,
    unregistered_result: Option<Result<CreateOutcome, PromiseStoreError>>,
    registered_result: Option<Result<CreateOutcome, PromiseStoreError>>,
    polled_matching: Option<Promise>,
    polled_non_matching: Option<Promise>,
}

impl<D: PromiseTransportDriver + Default> Default for WorkersDsl<D> {
    fn default() -> Self {
        Self {
            driver: D::default(),
            workers_before_expiry: Vec::new(),
            workers_after_expiry: Vec::new(),
            unregistered_result: None,
            registered_result: None,
            polled_matching: None,
            polled_non_matching: None,
        }
    }
}

/// Async fixture wrapper for `ewe_specs`.
pub struct InProcessWorkersFixture {
    dsl: WorkersDsl<InProcessDriver>,
}

impl AsyncFixture for InProcessWorkersFixture {
    type ProtocolDriver = WorkersDsl<InProcessDriver>;

    fn setup() -> impl Future<Output = Self> {
        core::future::ready(Self {
            dsl: WorkersDsl::default(),
        })
    }

    fn protocol_driver(&mut self) -> &mut Self::ProtocolDriver {
        &mut self.dsl
    }

    fn shutdown(self) -> impl Future<Output = ()> {
        core::future::ready(())
    }
}

/// Executable specification for worker capability registration and task polling.
pub struct WorkersSpec<'a> {
    dsl: &'a mut WorkersDsl<InProcessDriver>,
}

impl Deref for WorkersSpec<'_> {
    type Target = WorkersDsl<InProcessDriver>;

    fn deref(&self) -> &Self::Target {
        self.dsl
    }
}

impl DerefMut for WorkersSpec<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.dsl
    }
}

impl<D: PromiseTransportDriver> WorkersDsl<D> {
    fn given_server_with_short_worker_ttl(&mut self) {
        self.driver.reconfigure(
            PromiseConfig::default(),
            PromiseServerConfig::default().with_worker_capability_ttl_ms(5_000),
        );
    }

    fn given_server_requiring_registered_actions(&mut self) {
        self.driver.reconfigure(
            PromiseConfig::default(),
            PromiseServerConfig::default().with_require_registered_action(true),
        );
    }

    fn given_server_with_pending_tasks(&mut self) {
        self.driver
            .reconfigure(PromiseConfig::default(), PromiseServerConfig::default());
    }

    async fn when_worker_registers_and_clock_advances_past_ttl(&mut self) {
        let req = self.driver.harness().sign(
            ActorRole::WorkerA,
            RegisterWorkerPayload {
                worker_id: String::from("worker-1"),
                capabilities: vec![(String::from("charge"), String::from("1.0"))],
                ttl_ms: Some(5_000),
            },
        );
        let _ = self
            .driver
            .register_worker(req)
            .await
            .expect("register_worker");
        self.workers_before_expiry = self
            .driver
            .list_worker_capabilities()
            .await
            .expect("list_worker_capabilities before expiry");

        self.driver.harness().advance_ms(5_000);
        self.workers_after_expiry = self
            .driver
            .list_worker_capabilities()
            .await
            .expect("list_worker_capabilities after expiry");
    }

    fn then_worker_appears_before_ttl_and_expires_after_ttl(&self) {
        assert_eq!(self.workers_before_expiry.len(), 1);
        assert_eq!(self.workers_before_expiry[0].worker_id, "worker-1");
        assert_eq!(self.workers_after_expiry.len(), 0);
    }

    async fn when_client_creates_unregistered_task_then_registers_worker_and_retries(&mut self) {
        let now = self.driver.harness().now_ms();
        let make_task = || {
            self.driver.harness().sign(
                ActorRole::Requester,
                CreateTaskRequest {
                    unique_name: String::from("gated_task"),
                    root_scope: String::from("gated_task"),
                    parent: None,
                    parent_fence: None,
                    detached: false,
                    action_name: String::from("unknown-action"),
                    version: String::from("1.0"),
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
            )
        };
        self.unregistered_result = Some(self.driver.create_task(make_task()).await);

        let reg = self.driver.harness().sign(
            ActorRole::WorkerA,
            RegisterWorkerPayload {
                worker_id: String::from("worker-gated"),
                capabilities: vec![(String::from("unknown-action"), String::from("1.0"))],
                ttl_ms: Some(30_000),
            },
        );
        let _ = self
            .driver
            .register_worker(reg)
            .await
            .expect("register_worker");
        self.registered_result = Some(self.driver.create_task(make_task()).await);
    }

    fn then_unregistered_task_is_rejected_and_retry_succeeds(&self) {
        assert!(
            self.unregistered_result
                .as_ref()
                .expect("unregistered result")
                .is_err(),
            "expected unregistered action rejection"
        );
        let created = self
            .registered_result
            .as_ref()
            .expect("registered result")
            .as_ref()
            .expect("expected Created after worker registration");
        assert!(created.is_created());
    }

    async fn when_worker_polls_matching_and_non_matching_capabilities(&mut self) {
        let now = self.driver.harness().now_ms();
        let create = self.driver.harness().sign(
            ActorRole::Requester,
            CreateTaskRequest {
                unique_name: String::from("poll_target"),
                root_scope: String::from("poll_target"),
                parent: None,
                parent_fence: None,
                detached: false,
                action_name: String::from("charge"),
                version: String::from("1.0"),
                data: PromisePayload::text("order-1"),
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
        let _ = self.driver.create_task(create).await.expect("create_task");

        self.polled_non_matching = self
            .driver
            .poll_pending_task(&[(String::from("other"), String::from("1.0"))])
            .await
            .expect("poll non-matching");
        self.polled_matching = self
            .driver
            .poll_pending_task(&[(String::from("charge"), String::from("1.0"))])
            .await
            .expect("poll matching");
    }

    fn then_poll_pending_task_returns_only_matching_claimable_task(&self) {
        assert!(self.polled_non_matching.is_none());
        let found = self
            .polled_matching
            .as_ref()
            .expect("expected matching task");
        assert_eq!(found.unique_name, "poll_target");
        assert_eq!(found.action_name, "charge");
        assert_eq!(found.version, "1.0");
    }
}

#[specification(tests = workers_cases, async_fixture)]
impl<'a> WorkersSpec<'a> {
    pub(crate) fn new(fixture: &'a mut InProcessWorkersFixture) -> Self {
        Self {
            dsl: &mut fixture.dsl,
        }
    }

    #[scenario]
    #[valtron::test]
    pub async fn worker_capability_registration_expires_after_ttl(&mut self) {
        self.given_server_with_short_worker_ttl();
        self.when_worker_registers_and_clock_advances_past_ttl()
            .await;
        self.then_worker_appears_before_ttl_and_expires_after_ttl();
    }

    #[scenario]
    #[valtron::test]
    pub async fn require_registered_action_rejects_unregistered_tasks_until_worker_registers(
        &mut self,
    ) {
        self.given_server_requiring_registered_actions();
        self.when_client_creates_unregistered_task_then_registers_worker_and_retries()
            .await;
        self.then_unregistered_task_is_rejected_and_retry_succeeds();
    }

    #[scenario]
    #[valtron::test]
    pub async fn poll_pending_task_discovers_claimable_tasks_for_worker_capabilities(&mut self) {
        self.given_server_with_pending_tasks();
        self.when_worker_polls_matching_and_non_matching_capabilities()
            .await;
        self.then_poll_pending_task_returns_only_matching_claimable_task();
    }
}

workers_cases!(in_process, InProcessWorkersFixture);
