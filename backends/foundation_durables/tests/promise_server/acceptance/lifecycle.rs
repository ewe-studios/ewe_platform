//! Acceptance scenarios for signed promise and task lifecycle RPCs,
//! lossless `PromiseStoreError` round-trips, and server-streaming `WatchPromise`.

use super::valtron;
use crate::infra::{ActorRole, InProcessDriver, PromiseTransportDriver};
use core::future::Future;
use core::ops::{Deref, DerefMut};
use ewe_specs::{scenario, specification, AsyncFixture};
use foundation_core::durable::promises::shared::{
    AuditEventPage, AuditEventQuery, CancelPromiseRequest, CreatePromiseRequest, CreateTaskRequest,
    DocumentMetadata, LockTaskRequest, Promise, PromiseDocument, PromiseId, PromisePayload,
    PromiseStatus, PromiseStoreError, ReleaseLockRequest, RenewLeaseRequest, SettlePromiseRequest,
    SettleTaskRequest, TaskStatus, UpdateDocumentRequest,
};
use std::collections::BTreeMap;

/// DSL fixture driving lifecycle, error round-trip, and `WatchPromise` scenarios.
pub struct LifecycleDsl<D: PromiseTransportDriver> {
    driver: D,
    promise_id: Option<PromiseId>,
    task_promise_id: Option<PromiseId>,
    cancel_promise_id: Option<PromiseId>,
    expire_promise_id: Option<PromiseId>,
    fetched_by_id: Option<Promise>,
    fetched_by_name: Option<Promise>,
    settled_promise: Option<Promise>,
    settled_task_promise: Option<Promise>,
    cancelled_promise: Option<Promise>,
    expired_promise: Option<Promise>,
    audit_page: Option<AuditEventPage>,
    recorded_errors: Vec<PromiseStoreError>,
    watched_terminal: Option<Promise>,
    watched_immediate: Option<Promise>,
}

impl<D: PromiseTransportDriver + Default> Default for LifecycleDsl<D> {
    fn default() -> Self {
        Self {
            driver: D::default(),
            promise_id: None,
            task_promise_id: None,
            cancel_promise_id: None,
            expire_promise_id: None,
            fetched_by_id: None,
            fetched_by_name: None,
            settled_promise: None,
            settled_task_promise: None,
            cancelled_promise: None,
            expired_promise: None,
            audit_page: None,
            recorded_errors: Vec::new(),
            watched_terminal: None,
            watched_immediate: None,
        }
    }
}

/// Async fixture wrapper for `ewe_specs`.
pub struct InProcessLifecycleFixture {
    dsl: LifecycleDsl<InProcessDriver>,
}

impl AsyncFixture for InProcessLifecycleFixture {
    type ProtocolDriver = LifecycleDsl<InProcessDriver>;

    fn setup() -> impl Future<Output = Self> {
        core::future::ready(Self {
            dsl: LifecycleDsl::default(),
        })
    }

    fn protocol_driver(&mut self) -> &mut Self::ProtocolDriver {
        &mut self.dsl
    }

    fn shutdown(self) -> impl Future<Output = ()> {
        core::future::ready(())
    }
}

/// Executable specification for lifecycle, wire error round-trips, and `WatchPromise`.
pub struct LifecycleSpec<'a> {
    dsl: &'a mut LifecycleDsl<InProcessDriver>,
}

impl Deref for LifecycleSpec<'_> {
    type Target = LifecycleDsl<InProcessDriver>;

    fn deref(&self) -> &Self::Target {
        self.dsl
    }
}

impl DerefMut for LifecycleSpec<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.dsl
    }
}

impl<D: PromiseTransportDriver> LifecycleDsl<D> {
    fn given_remote_promise_server(&mut self) {
        self.recorded_errors.clear();
    }

    #[allow(clippy::too_many_lines)]
    async fn when_client_executes_full_signed_rpc_lifecycle(&mut self) {
        let now = self.driver.harness().now_ms();

        // 1. Taskless promise: create, get_by_id, get_by_name, update_document, settle_promise.
        let create_promise = self.driver.harness().sign(
            ActorRole::Requester,
            CreatePromiseRequest {
                unique_name: String::from("lifecycle_taskless"),
                root_scope: String::from("lifecycle_taskless"),
                parent: None,
                parent_fence: None,
                detached: false,
                action_name: String::from("notify"),
                version: Some(String::from("1.0.0")),
                data: PromisePayload::text("hello"),
                metadata: BTreeMap::new(),
                start_at: None,
                deadline: Some(now + 60_000),
                document: PromiseDocument::None,
                quarantine_policy: None,
                ancestry_group_id: None,
                awaiting_trigger: false,
                scope: None,
            },
        );
        let created = self
            .driver
            .create_promise(create_promise)
            .await
            .expect("create_promise");
        let pid = created.id();
        self.promise_id = Some(pid);

        self.fetched_by_id = self.driver.get_by_id(pid).await.expect("get_by_id");
        self.fetched_by_name = self
            .driver
            .get_by_name("lifecycle_taskless")
            .await
            .expect("get_by_name");

        let update_doc = self.driver.harness().sign(
            ActorRole::Requester,
            UpdateDocumentRequest {
                promise_id: pid,
                expected_fence: None,
                expected_document_version: 0,
                document: PromiseDocument::Inline {
                    blob: b"doc-v1".to_vec(),
                    metadata: DocumentMetadata {
                        content_type: String::from("text/plain"),
                        byte_length: 6,
                        content_hash: None,
                        storage_uri: None,
                        attributes: BTreeMap::new(),
                    },
                },
            },
        );
        let _ = self
            .driver
            .update_document(update_doc)
            .await
            .expect("update_document");

        let settle_p = self.driver.harness().sign(
            ActorRole::Requester,
            SettlePromiseRequest {
                promise_id: pid,
                version: String::from("1.0.0"),
                status: PromiseStatus::Resolved,
                result: Some(PromisePayload::text("done")),
            },
        );
        self.settled_promise = Some(
            self.driver
                .settle_promise(settle_p)
                .await
                .expect("settle_promise"),
        );

        // 2. Task promise: create_task, lock_task, renew_lease, release_lock, lock_task, settle_task.
        let create_task = self.driver.harness().sign(
            ActorRole::Requester,
            CreateTaskRequest {
                unique_name: String::from("lifecycle_task"),
                root_scope: String::from("lifecycle_task"),
                parent: None,
                parent_fence: None,
                detached: false,
                action_name: String::from("compute"),
                version: String::from("1.0.0"),
                data: PromisePayload::text("input"),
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
        let task_created = self
            .driver
            .create_task(create_task)
            .await
            .expect("create_task");
        let tid = task_created.id();
        self.task_promise_id = Some(tid);

        let lock1 = self.driver.harness().sign(
            ActorRole::WorkerA,
            LockTaskRequest {
                promise_id: tid,
                lease_duration_ms: 10_000,
            },
        );
        let locked1 = self.driver.lock_task(lock1).await.expect("lock_task");
        let fence1 = locked1.task.as_ref().expect("task").fence;

        let renew = self.driver.harness().sign(
            ActorRole::WorkerA,
            RenewLeaseRequest {
                promise_id: tid,
                fence: fence1,
                lease_duration_ms: 15_000,
            },
        );
        let _ = self.driver.renew_lease(renew).await.expect("renew_lease");

        let unlock = self.driver.harness().sign(
            ActorRole::WorkerA,
            ReleaseLockRequest {
                promise_id: tid,
                fence: fence1,
            },
        );
        let _ = self
            .driver
            .release_lock(unlock)
            .await
            .expect("release_lock");

        let lock2 = self.driver.harness().sign(
            ActorRole::WorkerA,
            LockTaskRequest {
                promise_id: tid,
                lease_duration_ms: 10_000,
            },
        );
        let locked2 = self.driver.lock_task(lock2).await.expect("relock_task");
        let fence2 = locked2.task.as_ref().expect("task").fence;

        let settle_t = self.driver.harness().sign(
            ActorRole::WorkerA,
            SettleTaskRequest {
                promise_id: tid,
                fence: fence2,
                version: String::from("1.0.0"),
                status: TaskStatus::Fulfilled,
                result: Some(PromisePayload::text("computed")),
                retryable: false,
            },
        );
        self.settled_task_promise = Some(
            self.driver
                .settle_task(settle_t)
                .await
                .expect("settle_task"),
        );

        // 3. Cancel promise.
        let create_cancel = self.driver.harness().sign(
            ActorRole::Requester,
            CreatePromiseRequest {
                unique_name: String::from("lifecycle_cancel"),
                root_scope: String::from("lifecycle_cancel"),
                parent: None,
                parent_fence: None,
                detached: false,
                action_name: String::from("cancel_me"),
                version: Some(String::from("1.0.0")),
                data: PromisePayload::empty(),
                metadata: BTreeMap::new(),
                start_at: None,
                deadline: Some(now + 60_000),
                document: PromiseDocument::None,
                quarantine_policy: None,
                ancestry_group_id: None,
                awaiting_trigger: false,
                scope: None,
            },
        );
        let cancel_id = self
            .driver
            .create_promise(create_cancel)
            .await
            .expect("create_cancel")
            .id();
        self.cancel_promise_id = Some(cancel_id);
        let cancel_req = self.driver.harness().sign(
            ActorRole::Requester,
            CancelPromiseRequest {
                promise_id: cancel_id,
                fence: None,
                result: Some(PromisePayload::text("cancelled")),
            },
        );
        self.cancelled_promise = Some(self.driver.cancel(cancel_req).await.expect("cancel"));

        // 4. Expire deadline.
        let create_expire = self.driver.harness().sign(
            ActorRole::Requester,
            CreatePromiseRequest {
                unique_name: String::from("lifecycle_expire"),
                root_scope: String::from("lifecycle_expire"),
                parent: None,
                parent_fence: None,
                detached: false,
                action_name: String::from("expire_me"),
                version: Some(String::from("1.0.0")),
                data: PromisePayload::empty(),
                metadata: BTreeMap::new(),
                start_at: None,
                deadline: Some(now + 1_000),
                document: PromiseDocument::None,
                quarantine_policy: None,
                ancestry_group_id: None,
                awaiting_trigger: false,
                scope: None,
            },
        );
        let expire_id = self
            .driver
            .create_promise(create_expire)
            .await
            .expect("create_expire")
            .id();
        self.expire_promise_id = Some(expire_id);
        self.driver.harness().advance_ms(2_000);
        self.expired_promise = Some(
            self.driver
                .expire_deadline(expire_id)
                .await
                .expect("expire_deadline"),
        );

        // 5. Audit events.
        self.audit_page = Some(
            self.driver
                .list_audit_events(AuditEventQuery::default().for_promise(tid))
                .await
                .expect("list_audit_events"),
        );
    }

    fn then_all_signed_lifecycle_transitions_and_audit_events_succeed(&self) {
        assert!(self.fetched_by_id.is_some());
        assert!(self.fetched_by_name.is_some());
        assert_eq!(
            self.settled_promise.as_ref().map(|p| p.status),
            Some(PromiseStatus::Resolved)
        );
        assert_eq!(
            self.settled_promise.as_ref().map(|p| p.document_version),
            Some(1)
        );
        assert_eq!(
            self.settled_task_promise.as_ref().map(|p| p.status),
            Some(PromiseStatus::Resolved)
        );
        assert_eq!(
            self.cancelled_promise.as_ref().map(|p| p.status),
            Some(PromiseStatus::RejectedCancelled)
        );
        assert_eq!(
            self.expired_promise.as_ref().map(|p| p.status),
            Some(PromiseStatus::RejectedTimeout)
        );
        let events = &self.audit_page.as_ref().expect("audit page").events;
        assert!(events.len() >= 4, "expected full task audit trail");
    }

    #[allow(clippy::too_many_lines)]
    async fn when_client_triggers_each_lossless_store_error(&mut self) {
        let now = self.driver.harness().now_ms();

        // InvalidSignature via untrusted signer.
        let bad_sig = self.driver.harness().sign(
            ActorRole::Untrusted,
            CreatePromiseRequest {
                unique_name: String::from("err_bad_sig"),
                root_scope: String::from("err_bad_sig"),
                parent: None,
                parent_fence: None,
                detached: false,
                action_name: String::from("act"),
                version: Some(String::from("1.0.0")),
                data: PromisePayload::empty(),
                metadata: BTreeMap::new(),
                start_at: None,
                deadline: Some(now + 60_000),
                document: PromiseDocument::None,
                quarantine_policy: None,
                ancestry_group_id: None,
                awaiting_trigger: false,
                scope: None,
            },
        );
        self.recorded_errors.push(
            self.driver
                .create_promise(bad_sig)
                .await
                .expect_err("expected InvalidSignature"),
        );

        // InvalidDeadline exceeding max_deadline_duration_ms.
        let bad_deadline = self.driver.harness().sign(
            ActorRole::Requester,
            CreatePromiseRequest {
                unique_name: String::from("err_bad_deadline"),
                root_scope: String::from("err_bad_deadline"),
                parent: None,
                parent_fence: None,
                detached: false,
                action_name: String::from("act"),
                version: Some(String::from("1.0.0")),
                data: PromisePayload::empty(),
                metadata: BTreeMap::new(),
                start_at: None,
                deadline: Some(now + 999_999_999_999),
                document: PromiseDocument::None,
                quarantine_policy: None,
                ancestry_group_id: None,
                awaiting_trigger: false,
                scope: None,
            },
        );
        self.recorded_errors.push(
            self.driver
                .create_promise(bad_deadline)
                .await
                .expect_err("expected InvalidDeadline"),
        );

        // Create a task for ParameterConflict, FenceMismatch, VersionMismatch, DocumentVersionConflict, AlreadySettled.
        let task_req = self.driver.harness().sign(
            ActorRole::Requester,
            CreateTaskRequest {
                unique_name: String::from("err_task"),
                root_scope: String::from("err_task"),
                parent: None,
                parent_fence: None,
                detached: false,
                action_name: String::from("act"),
                version: String::from("1.0.0"),
                data: PromisePayload::text("one"),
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
        let created = self
            .driver
            .create_task(task_req)
            .await
            .expect("create_task");
        let id = created.id();

        // ParameterConflict.
        let conflict_req = self.driver.harness().sign(
            ActorRole::Requester,
            CreateTaskRequest {
                unique_name: String::from("err_task"),
                root_scope: String::from("err_task"),
                parent: None,
                parent_fence: None,
                detached: false,
                action_name: String::from("act"),
                version: String::from("1.0.0"),
                data: PromisePayload::text("two"),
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
        self.recorded_errors.push(
            self.driver
                .create_task(conflict_req)
                .await
                .expect_err("expected ParameterConflict"),
        );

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
            .expect("lock_task");
        let fence = locked.task.as_ref().expect("task").fence;

        // FenceMismatch.
        self.recorded_errors.push(
            self.driver
                .settle_task(self.driver.harness().sign(
                    ActorRole::WorkerA,
                    SettleTaskRequest {
                        promise_id: id,
                        fence: fence + 99,
                        version: String::from("1.0.0"),
                        status: TaskStatus::Fulfilled,
                        result: None,
                        retryable: false,
                    },
                ))
                .await
                .expect_err("expected FenceMismatch"),
        );

        // VersionMismatch.
        self.recorded_errors.push(
            self.driver
                .settle_task(self.driver.harness().sign(
                    ActorRole::WorkerA,
                    SettleTaskRequest {
                        promise_id: id,
                        fence,
                        version: String::from("9.9.9"),
                        status: TaskStatus::Fulfilled,
                        result: None,
                        retryable: false,
                    },
                ))
                .await
                .expect_err("expected VersionMismatch"),
        );

        // DocumentVersionConflict.
        self.recorded_errors.push(
            self.driver
                .update_document(self.driver.harness().sign(
                    ActorRole::WorkerA,
                    UpdateDocumentRequest {
                        promise_id: id,
                        expected_fence: Some(fence),
                        expected_document_version: 5,
                        document: PromiseDocument::None,
                    },
                ))
                .await
                .expect_err("expected DocumentVersionConflict"),
        );

        // Settle once, then trigger AlreadySettled(Box<Promise>).
        let _ = self
            .driver
            .settle_task(self.driver.harness().sign(
                ActorRole::WorkerA,
                SettleTaskRequest {
                    promise_id: id,
                    fence,
                    version: String::from("1.0.0"),
                    status: TaskStatus::Fulfilled,
                    result: Some(PromisePayload::text("final")),
                    retryable: false,
                },
            ))
            .await
            .expect("settle_task");
        self.recorded_errors.push(
            self.driver
                .settle_task(self.driver.harness().sign(
                    ActorRole::WorkerA,
                    SettleTaskRequest {
                        promise_id: id,
                        fence,
                        version: String::from("1.0.0"),
                        status: TaskStatus::Fulfilled,
                        result: None,
                        retryable: false,
                    },
                ))
                .await
                .expect_err("expected AlreadySettled"),
        );
    }

    fn then_every_store_error_variant_round_trips_losslessly(&self) {
        assert_eq!(self.recorded_errors.len(), 7);
        assert_eq!(self.recorded_errors[0], PromiseStoreError::InvalidSignature);
        assert_eq!(self.recorded_errors[1], PromiseStoreError::InvalidDeadline);
        assert_eq!(
            self.recorded_errors[2],
            PromiseStoreError::ParameterConflict
        );
        assert_eq!(self.recorded_errors[3], PromiseStoreError::FenceMismatch);
        assert_eq!(self.recorded_errors[4], PromiseStoreError::VersionMismatch);
        assert_eq!(
            self.recorded_errors[5],
            PromiseStoreError::DocumentVersionConflict {
                expected: 5,
                actual: 0,
            }
        );
        match &self.recorded_errors[6] {
            PromiseStoreError::AlreadySettled(settled) => {
                assert_eq!(settled.status, PromiseStatus::Resolved);
                assert_eq!(settled.result, Some(PromisePayload::text("final")));
            }
            other => panic!("expected AlreadySettled(Box<Promise>), got {other:?}"),
        }
    }

    async fn when_watching_pending_and_already_settled_promises(&mut self) {
        let now = self.driver.harness().now_ms();
        let req = self.driver.harness().sign(
            ActorRole::Requester,
            CreatePromiseRequest {
                unique_name: String::from("watch_target"),
                root_scope: String::from("watch_target"),
                parent: None,
                parent_fence: None,
                detached: false,
                action_name: String::from("watch"),
                version: Some(String::from("1.0.0")),
                data: PromisePayload::empty(),
                metadata: BTreeMap::new(),
                start_at: None,
                deadline: Some(now + 60_000),
                document: PromiseDocument::None,
                quarantine_policy: None,
                ancestry_group_id: None,
                awaiting_trigger: false,
                scope: None,
            },
        );
        let id = self.driver.create_promise(req).await.expect("create").id();
        let watch_fut = self.driver.wait_settled(id);
        let settle_req = self.driver.harness().sign(
            ActorRole::Requester,
            SettlePromiseRequest {
                promise_id: id,
                version: String::from("1.0.0"),
                status: PromiseStatus::Resolved,
                result: Some(PromisePayload::text("watched")),
            },
        );
        let (watched, settled) =
            futures_util::future::join(watch_fut, self.driver.settle_promise(settle_req)).await;
        let _ = settled.expect("settle");
        self.watched_terminal = Some(watched.expect("watch_settled"));
        self.watched_immediate = Some(self.driver.wait_settled(id).await.expect("watch_immediate"));
    }

    fn then_watch_promise_yields_terminal_state_on_transition_and_immediately(&self) {
        assert_eq!(
            self.watched_terminal.as_ref().map(|p| p.status),
            Some(PromiseStatus::Resolved)
        );
        assert_eq!(
            self.watched_immediate.as_ref().map(|p| p.status),
            Some(PromiseStatus::Resolved)
        );
    }
}

#[specification(tests = lifecycle_cases, async_fixture)]
impl<'a> LifecycleSpec<'a> {
    pub(crate) fn new(fixture: &'a mut InProcessLifecycleFixture) -> Self {
        Self {
            dsl: &mut fixture.dsl,
        }
    }

    #[scenario]
    #[valtron::test]
    pub async fn signed_promise_and_task_lifecycle_rpcs_execute_over_remote_transport(&mut self) {
        self.given_remote_promise_server();
        self.when_client_executes_full_signed_rpc_lifecycle().await;
        self.then_all_signed_lifecycle_transitions_and_audit_events_succeed();
    }

    #[scenario]
    #[valtron::test]
    pub async fn wire_error_round_trips_preserve_exact_promise_store_error_variants(&mut self) {
        self.given_remote_promise_server();
        self.when_client_triggers_each_lossless_store_error().await;
        self.then_every_store_error_variant_round_trips_losslessly();
    }

    #[scenario]
    #[valtron::test]
    pub async fn watch_promise_streams_terminal_settlement_and_immediate_settled_state(&mut self) {
        self.given_remote_promise_server();
        self.when_watching_pending_and_already_settled_promises()
            .await;
        self.then_watch_promise_yields_terminal_state_on_transition_and_immediately();
    }
}

lifecycle_cases!(in_process, InProcessLifecycleFixture);
