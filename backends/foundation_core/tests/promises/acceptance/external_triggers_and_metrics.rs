//! Executable specification for Story 13 Feature 01: External-trigger promises,
//! operational failure metrics, and Dead-Letter Queue (DLQ) pagination.
//!
//! Structure:
//! - [`ExternalTriggersAndMetricsProtocol`] defines the typed domain boundary with no assertions.
//! - [`MemoryExternalTriggersAndMetricsDriver`] adapts [`MemoryPromiseStore`],
//!   [`DurableTaskClient`], and [`DurableWorker`].
//! - [`ExternalTriggersAndMetricsDsl`] owns aliases, defaults, step ordering, and all assertions.
//! - [`ExternalTriggersAndMetricsSpec`] runs all Story 13 scenarios matching
//!   `01-external-triggers-and-metrics.md`.

use super::valtron;
use crate::infra::helpers::promise_signer::{TestActorSigner, TestSignatureVerifier};
use core::future::Future;
use core::ops::{Deref, DerefMut};
use core::pin::Pin;
use ewe_specs::{scenario, specification, AliasGenerator, AsyncFixture, CachedAlias};
use foundation_compact::crypto::ActorSigner;
use foundation_compact::rng::SysRng;
use foundation_compact::time::unix_millis;
use foundation_context::{Clock, Ctx};
use foundation_core::durable::promises::shared::{
    ActionFailureCount, ActionFuture, ActionRegistry, AuditEventPage, AuditEventQuery,
    AuditEventType, CalendarDate, CanonicalSigningPayload, ClientConfig, ClientError,
    CreateOutcome, CreatePromiseRequest, CreateTaskRequest, DeadLetterPage, DeadLetterQuery,
    DurableAction, DurableTask, DurableTaskClient, DurableWorker, LocalStoreTransport,
    LockTaskRequest, MemoryPromiseStore, MetricsTimeFilter, OperationalMetrics,
    OperationalMetricsQuery, Promise, PromiseConfig, PromiseDocument, PromiseId, PromisePayload,
    PromiseStatus, PromiseStore, PromiseStoreError, QuarantinePolicy, SettlePromiseRequest,
    SettleTaskRequest, SignedRequest, TaskContext, TaskRunFuture, TaskStatus, TriggerOutcome,
    TriggerPromiseRequest, TriggerTarget, WorkerConfig, WorkerError,
};
use foundation_core::valtron::SimulatedClock;
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};
use std::time::Duration;

static ALIAS_GENERATOR: AliasGenerator<SysRng> = AliasGenerator::with_rng(SysRng);

const DEFAULT_DEADLINE_MS: u64 = 60_000;
const DEFAULT_LEASE_MS: i64 = 10_000;
const DEFAULT_ACTION: &str = "approve_order";
const DEFAULT_VERSION: &str = "1.0.0";

type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// Named actor roles available in Story 13 scenarios.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ActorRole {
    Requester,
    ExternalCaller,
    WorkerA,
}

/// Captured trigger context observed inside a running [`DurableTask`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct ObservedTriggerContext {
    payload: Option<PromisePayload>,
    triggered_at: Option<u64>,
}

/// Outcome of attempting immediate `.execute()` with `.await_external_trigger()`.
#[derive(Clone, Debug)]
struct ImmediateExecuteCheck {
    client_rejected_invalid_config: bool,
    child_action_rejected_invalid_config: bool,
    child_task_rejected_invalid_config: bool,
}

/// Outcome of the externally-triggered root task fan-out flow.
#[derive(Clone, Debug)]
struct FanOutSummary {
    parked_before_trigger: bool,
    trigger_outcome: TriggerOutcome,
    settled_root: Promise,
    observed_trigger: ObservedTriggerContext,
    child_results: Vec<Promise>,
}

/// Protocol boundary for external triggers, operational metrics, and dead-letter listing.
trait ExternalTriggersAndMetricsProtocol: Send + Sync {
    fn now_ms(&self) -> u64;
    fn advance_ms(&self, delta_ms: u64);
    fn set_wall_time_ms(&self, epoch_ms: u64);
    fn configure(&mut self, config: PromiseConfig);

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

    fn get_by_id(&self, id: PromiseId)
        -> BoxFuture<'_, Result<Option<Promise>, PromiseStoreError>>;

    fn poll_pending_task(
        &self,
        capabilities: Vec<(String, String)>,
    ) -> BoxFuture<'_, Result<Option<Promise>, PromiseStoreError>>;

    fn lock_task(
        &self,
        actor: ActorRole,
        req: LockTaskRequest,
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

    fn expire_deadline(&self, id: PromiseId) -> BoxFuture<'_, Result<Promise, PromiseStoreError>>;

    fn cancel_promise(
        &self,
        actor: ActorRole,
        id: PromiseId,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>>;

    fn trigger_promise(
        &self,
        actor: ActorRole,
        req: TriggerPromiseRequest,
    ) -> BoxFuture<'_, Result<TriggerOutcome, PromiseStoreError>>;

    fn list_audit_events(
        &self,
        query: AuditEventQuery,
    ) -> BoxFuture<'_, Result<AuditEventPage, PromiseStoreError>>;

    fn get_operational_metrics(
        &self,
        query: OperationalMetricsQuery,
    ) -> BoxFuture<'_, Result<OperationalMetrics, PromiseStoreError>>;

    fn list_dead_letters(
        &self,
        query: DeadLetterQuery,
    ) -> BoxFuture<'_, Result<DeadLetterPage, PromiseStoreError>>;

    fn dispatch_and_observe_trigger(
        &self,
        promise_id: PromiseId,
        action_name: String,
        version: String,
    ) -> BoxFuture<'_, Result<(Promise, ObservedTriggerContext), String>>;

    fn run_fan_out_flow(
        &self,
        root_name: String,
        trigger_payload: PromisePayload,
    ) -> BoxFuture<'_, Result<FanOutSummary, String>>;

    fn run_immediate_execute_rejection_flow(
        &self,
        parent_name: String,
    ) -> BoxFuture<'_, Result<ImmediateExecuteCheck, String>>;
}

/// Simple local action used to verify child fan-out and immediate `.execute()` rejection.
#[derive(Clone, Debug, Default)]
struct EchoChildAction;

impl DurableAction for EchoChildAction {
    fn action_name(&self) -> &'static str {
        "echo_child"
    }

    fn version(&self) -> &'static str {
        DEFAULT_VERSION
    }

    fn run(&self, payload: PromisePayload) -> ActionFuture<'_> {
        Box::pin(async move { Ok(payload) })
    }
}

/// Default-constructible child task used to verify `ChildTaskBuilder::execute` rejection.
#[derive(Clone, Debug, Default)]
struct EchoChildTask;

impl DurableTask for EchoChildTask {
    fn action_name(&self) -> &'static str {
        "echo_child_task"
    }

    fn version(&self) -> &'static str {
        DEFAULT_VERSION
    }

    fn run(&self, _ctx: TaskContext, payload: PromisePayload) -> TaskRunFuture<'_> {
        Box::pin(async move { Ok(payload) })
    }
}

/// Stateful task handler that captures `TaskContext::trigger_payload` and `triggered_at`.
struct CaptureTriggerTask {
    action_name: String,
    version: String,
    observed: Arc<Mutex<Option<ObservedTriggerContext>>>,
}

impl DurableTask for CaptureTriggerTask {
    fn action_name(&self) -> &str {
        &self.action_name
    }

    fn version(&self) -> &str {
        &self.version
    }

    fn run(&self, ctx: TaskContext, payload: PromisePayload) -> TaskRunFuture<'_> {
        let observed = Arc::clone(&self.observed);
        Box::pin(async move {
            let captured = ObservedTriggerContext {
                payload: ctx.trigger_payload().cloned(),
                triggered_at: ctx.triggered_at(),
            };
            *observed
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(captured);
            Ok(payload)
        })
    }
}

/// Root task handler that fans out two child promises using the delivered trigger payload.
struct FanOutRootTask {
    observed: Arc<Mutex<Option<ObservedTriggerContext>>>,
    children: Arc<Mutex<Vec<Promise>>>,
}

impl DurableTask for FanOutRootTask {
    fn action_name(&self) -> &'static str {
        "fanout_root"
    }

    fn version(&self) -> &'static str {
        DEFAULT_VERSION
    }

    fn run(&self, ctx: TaskContext, _payload: PromisePayload) -> TaskRunFuture<'_> {
        let observed = Arc::clone(&self.observed);
        let children = Arc::clone(&self.children);
        Box::pin(async move {
            let trigger_payload = ctx.trigger_payload().cloned();
            let triggered_at = ctx.triggered_at();
            *observed
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) =
                Some(ObservedTriggerContext {
                    payload: trigger_payload.clone(),
                    triggered_at,
                });

            let base_payload = trigger_payload.unwrap_or_else(PromisePayload::empty);
            let child_a = ctx
                .create(EchoChildAction, base_payload.clone())
                .with_child_id("branch_a")
                .execute()
                .await
                .map_err(|err| PromisePayload::text(err.to_string()))?;
            let child_b = ctx
                .create(EchoChildAction, base_payload)
                .with_child_id("branch_b")
                .execute()
                .await
                .map_err(|err| PromisePayload::text(err.to_string()))?;

            *children
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) =
                vec![child_a.clone(), child_b.clone()];

            Ok(PromisePayload::json(json!({
                "children": [child_a.unique_name, child_b.unique_name]
            })))
        })
    }
}

/// Parent task handler that tests `ChildExecutionBuilder` and `ChildTaskBuilder` immediate
/// `.execute()` rejection when `.await_external_trigger()` is set.
struct ChildExecuteRejectionTask {
    child_action_rejected: Arc<Mutex<bool>>,
    child_task_rejected: Arc<Mutex<bool>>,
}

impl DurableTask for ChildExecuteRejectionTask {
    fn action_name(&self) -> &'static str {
        "check_child_reject"
    }

    fn version(&self) -> &'static str {
        DEFAULT_VERSION
    }

    fn run(&self, ctx: TaskContext, _payload: PromisePayload) -> TaskRunFuture<'_> {
        let action_flag = Arc::clone(&self.child_action_rejected);
        let task_flag = Arc::clone(&self.child_task_rejected);
        Box::pin(async move {
            let action_res = ctx
                .create(EchoChildAction, PromisePayload::empty())
                .with_child_id("bad_child_action")
                .await_external_trigger()
                .execute()
                .await;
            let action_rejected = matches!(
                action_res,
                Err(ref err) if matches!(err.current_context(), WorkerError::InvalidConfig(_))
            );
            *action_flag
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) = action_rejected;

            let task_res = ctx
                .task::<EchoChildTask>(PromisePayload::empty())
                .with_child_id("bad_child_task")
                .await_external_trigger()
                .execute()
                .await;
            let task_rejected = matches!(
                task_res,
                Err(ref err) if matches!(err.current_context(), WorkerError::InvalidConfig(_))
            );
            *task_flag
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) = task_rejected;

            Ok(PromisePayload::json(json!({ "checked": true })))
        })
    }
}

/// In-memory driver backed by [`MemoryPromiseStore`], [`DurableTaskClient`], and [`DurableWorker`].
struct MemoryExternalTriggersAndMetricsDriver {
    clock: Arc<SimulatedClock>,
    ctx: Ctx,
    store: Arc<MemoryPromiseStore>,
    requester: Arc<TestActorSigner>,
    external_caller: Arc<TestActorSigner>,
    worker_a: Arc<TestActorSigner>,
}

impl Default for MemoryExternalTriggersAndMetricsDriver {
    fn default() -> Self {
        Self::with_config(PromiseConfig::default())
    }
}

impl MemoryExternalTriggersAndMetricsDriver {
    fn with_config(config: PromiseConfig) -> Self {
        // Start at 2026-06-15T12:00:00.000Z so UTC calendar date tests have a clean baseline.
        let base_ms = utc_ms(2026, 6, 15, 12, 0, 0);
        let clock = Arc::new(SimulatedClock::new(Duration::ZERO));
        clock.advance_wall(Duration::from_millis(base_ms));
        let clock_dyn: Arc<dyn Clock> = clock.clone();
        let ctx = Ctx::with_seed(clock_dyn, 13);
        let verifier = Arc::new(TestSignatureVerifier::new());
        let requester = Arc::new(TestActorSigner::from_name("requester"));
        let external_caller = Arc::new(TestActorSigner::from_name("external_caller"));
        let worker_a = Arc::new(TestActorSigner::from_name("worker_a"));
        verifier.register(requester.as_ref());
        verifier.register(external_caller.as_ref());
        verifier.register(worker_a.as_ref());
        let store = Arc::new(MemoryPromiseStore::new(&ctx, verifier, config));
        Self {
            clock,
            ctx,
            store,
            requester,
            external_caller,
            worker_a,
        }
    }

    fn signer(&self, role: ActorRole) -> &Arc<TestActorSigner> {
        match role {
            ActorRole::Requester => &self.requester,
            ActorRole::ExternalCaller => &self.external_caller,
            ActorRole::WorkerA => &self.worker_a,
        }
    }

    fn sign<P: CanonicalSigningPayload>(&self, role: ActorRole, payload: P) -> SignedRequest<P> {
        SignedRequest::sign(self.signer(role).as_ref(), payload).expect("test signing succeeds")
    }
}

impl ExternalTriggersAndMetricsProtocol for MemoryExternalTriggersAndMetricsDriver {
    fn now_ms(&self) -> u64 {
        u64::try_from(unix_millis(self.ctx.clock().wall_now())).unwrap_or(0)
    }

    fn advance_ms(&self, delta_ms: u64) {
        self.clock.advance(Duration::from_millis(delta_ms));
        self.clock.advance_wall(Duration::from_millis(delta_ms));
    }

    fn set_wall_time_ms(&self, epoch_ms: u64) {
        let current = self.now_ms();
        assert!(
            epoch_ms >= current,
            "simulated clock only advances forward: current={current}, target={epoch_ms}"
        );
        self.advance_ms(epoch_ms - current);
    }

    fn configure(&mut self, config: PromiseConfig) {
        *self = Self::with_config(config);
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

    fn get_by_id(
        &self,
        id: PromiseId,
    ) -> BoxFuture<'_, Result<Option<Promise>, PromiseStoreError>> {
        Box::pin(async move { self.store.get_by_id(id).await })
    }

    fn poll_pending_task(
        &self,
        capabilities: Vec<(String, String)>,
    ) -> BoxFuture<'_, Result<Option<Promise>, PromiseStoreError>> {
        Box::pin(async move { self.store.poll_pending_task(&capabilities).await })
    }

    fn lock_task(
        &self,
        actor: ActorRole,
        req: LockTaskRequest,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>> {
        let signed = self.sign(actor, req);
        Box::pin(async move { self.store.lock_task(signed).await })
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

    fn expire_deadline(&self, id: PromiseId) -> BoxFuture<'_, Result<Promise, PromiseStoreError>> {
        Box::pin(async move { self.store.expire_deadline(id).await })
    }

    fn cancel_promise(
        &self,
        actor: ActorRole,
        id: PromiseId,
    ) -> BoxFuture<'_, Result<Promise, PromiseStoreError>> {
        let signed = self.sign(
            actor,
            foundation_core::durable::promises::shared::CancelPromiseRequest {
                promise_id: id,
                fence: None,
                result: None,
            },
        );
        Box::pin(async move { self.store.cancel(signed).await })
    }

    fn trigger_promise(
        &self,
        actor: ActorRole,
        req: TriggerPromiseRequest,
    ) -> BoxFuture<'_, Result<TriggerOutcome, PromiseStoreError>> {
        let signed = self.sign(actor, req);
        Box::pin(async move { self.store.trigger_promise(signed).await })
    }

    fn list_audit_events(
        &self,
        query: AuditEventQuery,
    ) -> BoxFuture<'_, Result<AuditEventPage, PromiseStoreError>> {
        Box::pin(async move { self.store.list_audit_events(query).await })
    }

    fn get_operational_metrics(
        &self,
        query: OperationalMetricsQuery,
    ) -> BoxFuture<'_, Result<OperationalMetrics, PromiseStoreError>> {
        Box::pin(async move { self.store.get_operational_metrics(query).await })
    }

    fn list_dead_letters(
        &self,
        query: DeadLetterQuery,
    ) -> BoxFuture<'_, Result<DeadLetterPage, PromiseStoreError>> {
        Box::pin(async move { self.store.list_dead_letters(query).await })
    }

    fn dispatch_and_observe_trigger(
        &self,
        promise_id: PromiseId,
        action_name: String,
        version: String,
    ) -> BoxFuture<'_, Result<(Promise, ObservedTriggerContext), String>> {
        let transport = Arc::new(LocalStoreTransport::new(Arc::clone(&self.store)));
        let worker_signer: Arc<dyn ActorSigner> = self.worker_a.clone();
        let ctx = self.ctx.fork();
        Box::pin(async move {
            let observed = Arc::new(Mutex::new(None));
            let mut registry = ActionRegistry::new();
            registry
                .register_instance(CaptureTriggerTask {
                    action_name,
                    version,
                    observed: Arc::clone(&observed),
                })
                .map_err(|err| err.to_string())?;
            let worker = DurableWorker::new(
                transport,
                worker_signer,
                ctx,
                registry,
                WorkerConfig::default(),
            );
            let settled = worker
                .dispatch_promise(promise_id)
                .await
                .map_err(|err| err.to_string())?;
            let captured = observed
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .clone()
                .ok_or_else(|| String::from("task handler did not execute"))?;
            Ok((settled, captured))
        })
    }

    fn run_fan_out_flow(
        &self,
        root_name: String,
        trigger_payload: PromisePayload,
    ) -> BoxFuture<'_, Result<FanOutSummary, String>> {
        let transport = Arc::new(LocalStoreTransport::new(Arc::clone(&self.store)));
        let req_signer: Arc<dyn ActorSigner> = self.requester.clone();
        let caller_signer: Arc<dyn ActorSigner> = self.external_caller.clone();
        let worker_signer: Arc<dyn ActorSigner> = self.worker_a.clone();
        let ctx = self.ctx.fork();
        Box::pin(async move {
            let requester_client = DurableTaskClient::new(
                Arc::clone(&transport),
                req_signer,
                ctx.fork(),
                ClientConfig::default(),
            );
            let caller_client = DurableTaskClient::new(
                Arc::clone(&transport),
                caller_signer,
                ctx.fork(),
                ClientConfig::default(),
            );

            let handle = requester_client
                .create_remote("fanout_root", DEFAULT_VERSION, PromisePayload::empty())
                .with_root_id(&root_name)
                .with_deadline_ms(DEFAULT_DEADLINE_MS)
                .await_external_trigger()
                .schedule()
                .await
                .map_err(|err| err.to_string())?;

            let polled_before = self
                .store
                .poll_pending_task(&[(String::from("fanout_root"), String::from(DEFAULT_VERSION))])
                .await
                .map_err(|err| err.to_string())?;
            let parked_before_trigger = polled_before.is_none();

            let trigger_outcome = caller_client
                .trigger_by_name(&root_name, Some(trigger_payload))
                .await
                .map_err(|err| err.to_string())?;

            let observed = Arc::new(Mutex::new(None));
            let children = Arc::new(Mutex::new(Vec::new()));
            let mut registry = ActionRegistry::new();
            registry
                .register_instance(FanOutRootTask {
                    observed: Arc::clone(&observed),
                    children: Arc::clone(&children),
                })
                .map_err(|err| err.to_string())?;
            let worker = DurableWorker::new(
                transport,
                worker_signer,
                ctx,
                registry,
                WorkerConfig::default(),
            );

            let settled_root = worker
                .dispatch_promise(handle.id())
                .await
                .map_err(|err| err.to_string())?;
            let observed_trigger = observed
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .clone()
                .ok_or_else(|| String::from("fanout root handler did not run"))?;
            let child_results = children
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .clone();

            Ok(FanOutSummary {
                parked_before_trigger,
                trigger_outcome,
                settled_root,
                observed_trigger,
                child_results,
            })
        })
    }

    fn run_immediate_execute_rejection_flow(
        &self,
        parent_name: String,
    ) -> BoxFuture<'_, Result<ImmediateExecuteCheck, String>> {
        let transport = Arc::new(LocalStoreTransport::new(Arc::clone(&self.store)));
        let req_signer: Arc<dyn ActorSigner> = self.requester.clone();
        let worker_signer: Arc<dyn ActorSigner> = self.worker_a.clone();
        let ctx = self.ctx.fork();
        Box::pin(async move {
            let client = DurableTaskClient::new(
                Arc::clone(&transport),
                req_signer,
                ctx.fork(),
                ClientConfig::default(),
            );
            let client_res = client
                .create(EchoChildAction, PromisePayload::empty())
                .with_root_id("bad_immediate_exec")
                .await_external_trigger()
                .execute()
                .await;
            let client_rejected_invalid_config = matches!(
                client_res,
                Err(ref err) if matches!(err.current_context(), ClientError::InvalidConfig(_))
            );

            let parent_handle = client
                .create_remote(
                    "check_child_reject",
                    DEFAULT_VERSION,
                    PromisePayload::empty(),
                )
                .with_root_id(&parent_name)
                .with_deadline_ms(DEFAULT_DEADLINE_MS)
                .schedule()
                .await
                .map_err(|err| err.to_string())?;

            let child_action_rejected = Arc::new(Mutex::new(false));
            let child_task_rejected = Arc::new(Mutex::new(false));
            let mut registry = ActionRegistry::new();
            registry
                .register_instance(ChildExecuteRejectionTask {
                    child_action_rejected: Arc::clone(&child_action_rejected),
                    child_task_rejected: Arc::clone(&child_task_rejected),
                })
                .map_err(|err| err.to_string())?;
            let worker = DurableWorker::new(
                transport,
                worker_signer,
                ctx,
                registry,
                WorkerConfig::default(),
            );
            let _ = worker
                .dispatch_promise(parent_handle.id())
                .await
                .map_err(|err| err.to_string())?;

            let child_action_rejected_invalid_config = *child_action_rejected
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let child_task_rejected_invalid_config = *child_task_rejected
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);

            Ok(ImmediateExecuteCheck {
                client_rejected_invalid_config,
                child_action_rejected_invalid_config,
                child_task_rejected_invalid_config,
            })
        })
    }
}

/// Converts a Coordinated Universal Time (UTC) `(year, month, day, hour, minute, second)` tuple
/// to unix milliseconds.
fn utc_ms(year: i64, month: i64, day: i64, hour: i64, min: i64, sec: i64) -> u64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let m = month;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    let total_secs = days * 86_400 + hour * 3_600 + min * 60 + sec;
    u64::try_from(total_secs * 1_000).expect("positive unix timestamp")
}

/// Result of the most recent `poll_pending_task` call.
#[derive(Clone, Debug)]
enum PollResult {
    NotPolled,
    Empty,
    Task(Box<Promise>),
}

/// Reusable Domain-Specific Language (DSL) owning aliases, defaults, and assertions.
struct ExternalTriggersAndMetricsDsl<'a, D: ExternalTriggersAndMetricsProtocol> {
    driver: &'a mut D,
    aliases: CachedAlias<SysRng>,
    promises: BTreeMap<String, Promise>,
    last_polled: PollResult,
    last_lock_result: Option<Result<Promise, PromiseStoreError>>,
    last_trigger_result: Option<Result<TriggerOutcome, PromiseStoreError>>,
    last_create_result: Option<Result<CreateOutcome, PromiseStoreError>>,
    last_audit_page: Option<AuditEventPage>,
    last_observed_trigger: Option<ObservedTriggerContext>,
    last_fan_out: Option<FanOutSummary>,
    last_immediate_check: Option<ImmediateExecuteCheck>,
    last_metrics: Option<Result<OperationalMetrics, PromiseStoreError>>,
    last_dead_letters: Option<Result<DeadLetterPage, PromiseStoreError>>,
    collected_dead_letters: Vec<Promise>,
    collected_cursors: Vec<String>,
}

impl<'a, D: ExternalTriggersAndMetricsProtocol> ExternalTriggersAndMetricsDsl<'a, D> {
    fn new(driver: &'a mut D) -> Self {
        Self {
            driver,
            aliases: CachedAlias::with_generator(ALIAS_GENERATOR.clone()),
            promises: BTreeMap::new(),
            last_polled: PollResult::NotPolled,
            last_lock_result: None,
            last_trigger_result: None,
            last_create_result: None,
            last_audit_page: None,
            last_observed_trigger: None,
            last_fan_out: None,
            last_immediate_check: None,
            last_metrics: None,
            last_dead_letters: None,
            collected_dead_letters: Vec::new(),
            collected_cursors: Vec::new(),
        }
    }

    fn resolve_name(&mut self, label: &str) -> String {
        self.aliases
            .identity(label)
            .name()
            .replace(['.', ':', ' '], "_")
            .to_ascii_lowercase()
    }

    fn stored(&self, label: &str) -> &Promise {
        self.promises
            .get(label)
            .unwrap_or_else(|| panic!("no stored promise for label `{label}`"))
    }

    fn build_task_request(
        &mut self,
        label: &str,
        action_name: &str,
        start_at: Option<u64>,
        awaiting_trigger: bool,
        quarantine_policy: Option<QuarantinePolicy>,
        ancestry_group_id: Option<&str>,
    ) -> CreateTaskRequest {
        let name = self.resolve_name(label);
        let now = self.driver.now_ms();
        let effective_start = start_at.unwrap_or(now);
        CreateTaskRequest {
            unique_name: name.clone(),
            root_scope: name,
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: action_name.to_owned(),
            version: DEFAULT_VERSION.to_owned(),
            data: PromisePayload::json(json!({ "label": label })),
            metadata: BTreeMap::new(),
            start_at,
            deadline: Some(effective_start + DEFAULT_DEADLINE_MS),
            document: PromiseDocument::None,
            retry_policy: None,
            quarantine_policy,
            ancestry_group_id: ancestry_group_id.map(str::to_owned),
            awaiting_trigger,
            scope: None,
        }
    }

    fn build_promise_request(
        &mut self,
        label: &str,
        action_name: &str,
        awaiting_trigger: bool,
        ancestry_group_id: Option<&str>,
    ) -> CreatePromiseRequest {
        let name = self.resolve_name(label);
        let now = self.driver.now_ms();
        CreatePromiseRequest {
            unique_name: name.clone(),
            root_scope: name,
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: action_name.to_owned(),
            version: Some(DEFAULT_VERSION.to_owned()),
            data: PromisePayload::json(json!({ "label": label })),
            metadata: BTreeMap::new(),
            start_at: None,
            deadline: Some(now + DEFAULT_DEADLINE_MS),
            document: PromiseDocument::None,
            quarantine_policy: None,
            ancestry_group_id: ancestry_group_id.map(str::to_owned),
            awaiting_trigger,
            scope: None,
        }
    }

    // ── Given steps ──────────────────────────────────────────────────────────

    fn given_default_store(&mut self) {
        self.driver.configure(PromiseConfig::default());
    }

    fn given_store_with_max_list_limit(&mut self, max_list_limit: usize) {
        self.driver
            .configure(PromiseConfig::default().with_max_list_limit(max_list_limit));
    }

    async fn given_gated_task(&mut self, label: &str, start_at_offset_ms: Option<u64>) {
        let start_at = start_at_offset_ms.map(|offset| self.driver.now_ms() + offset);
        let req = self.build_task_request(label, DEFAULT_ACTION, start_at, true, None, None);
        let outcome = self
            .driver
            .create_task(ActorRole::Requester, req)
            .await
            .expect("create gated task succeeds");
        assert!(outcome.is_created());
        assert!(outcome.promise().awaiting_trigger);
        assert!(outcome.handle().awaiting_trigger);
        self.promises
            .insert(label.to_owned(), outcome.into_promise());
    }

    async fn given_regular_task(&mut self, label: &str, action_name: &str) {
        let req = self.build_task_request(label, action_name, None, false, None, None);
        let outcome = self
            .driver
            .create_task(ActorRole::Requester, req)
            .await
            .expect("create regular task succeeds");
        assert!(!outcome.promise().awaiting_trigger);
        self.promises
            .insert(label.to_owned(), outcome.into_promise());
    }

    async fn given_gated_promise(&mut self, label: &str) {
        let req = self.build_promise_request(label, DEFAULT_ACTION, true, None);
        let outcome = self
            .driver
            .create_promise(ActorRole::Requester, req)
            .await
            .expect("create gated promise succeeds");
        assert!(outcome.promise().awaiting_trigger);
        self.promises
            .insert(label.to_owned(), outcome.into_promise());
    }

    async fn given_settled_promise(
        &mut self,
        label: &str,
        action_name: &str,
        status: PromiseStatus,
        ancestry_group_id: Option<&str>,
    ) {
        let req = self.build_promise_request(label, action_name, false, ancestry_group_id);
        let created = self
            .driver
            .create_promise(ActorRole::Requester, req)
            .await
            .expect("create promise succeeds")
            .into_promise();

        let settled = match status {
            PromiseStatus::Resolved | PromiseStatus::RejectedFailed => self
                .driver
                .settle_promise(
                    ActorRole::Requester,
                    SettlePromiseRequest {
                        promise_id: created.id,
                        version: DEFAULT_VERSION.to_owned(),
                        status,
                        result: Some(PromisePayload::json(
                            json!({ "status": format!("{status:?}") }),
                        )),
                    },
                )
                .await
                .expect("settle promise succeeds"),
            PromiseStatus::RejectedCancelled => self
                .driver
                .cancel_promise(ActorRole::Requester, created.id)
                .await
                .expect("cancel promise succeeds"),
            PromiseStatus::RejectedTimeout => {
                let target = created.deadline + 1;
                self.driver.set_wall_time_ms(target);
                self.driver
                    .expire_deadline(created.id)
                    .await
                    .expect("expire deadline succeeds")
            }
            PromiseStatus::Pending => created,
        };
        self.promises.insert(label.to_owned(), settled);
    }

    async fn given_locked_task(&mut self, label: &str, action_name: &str) {
        self.given_regular_task(label, action_name).await;
        let id = self.stored(label).id;
        let locked = self
            .driver
            .lock_task(
                ActorRole::WorkerA,
                LockTaskRequest {
                    promise_id: id,
                    lease_duration_ms: DEFAULT_LEASE_MS,
                },
            )
            .await
            .expect("lock task succeeds");
        self.promises.insert(label.to_owned(), locked);
    }

    async fn given_active_quarantine_for_charge(&mut self, label: &str) {
        let policy = QuarantinePolicy {
            failure_threshold: 1,
            probe_every_n: 5,
            recovery_successes: 2,
            window_ms: None,
        };
        let req = self.build_task_request(
            label,
            "charge",
            None,
            false,
            Some(policy),
            Some("billing-g1"),
        );
        let created = self
            .driver
            .create_task(ActorRole::Requester, req)
            .await
            .expect("create charge task succeeds")
            .into_promise();
        let locked = self
            .driver
            .lock_task(
                ActorRole::WorkerA,
                LockTaskRequest {
                    promise_id: created.id,
                    lease_duration_ms: DEFAULT_LEASE_MS,
                },
            )
            .await
            .expect("lock charge task succeeds");
        let fence = locked.task.as_ref().expect("task").fence;
        let failed = self
            .driver
            .settle_task(
                ActorRole::WorkerA,
                SettleTaskRequest {
                    promise_id: created.id,
                    fence,
                    version: DEFAULT_VERSION.to_owned(),
                    status: TaskStatus::Failed,
                    result: Some(PromisePayload::text("gateway_down")),
                    retryable: false,
                },
            )
            .await
            .expect("fail charge task succeeds");
        self.promises.insert(label.to_owned(), failed);
    }

    // ── When steps ───────────────────────────────────────────────────────────

    fn when_clock_advances_ms(&mut self, delta_ms: u64) {
        self.driver.advance_ms(delta_ms);
    }

    fn when_clock_advances_to_utc(&mut self, year: i64, month: i64, day: i64, hour: i64) {
        self.driver
            .set_wall_time_ms(utc_ms(year, month, day, hour, 0, 0));
    }

    async fn when_worker_polls_default_action(&mut self) {
        let polled = self
            .driver
            .poll_pending_task(vec![(
                DEFAULT_ACTION.to_owned(),
                DEFAULT_VERSION.to_owned(),
            )])
            .await
            .expect("poll succeeds");
        self.last_polled = match polled {
            Some(promise) => PollResult::Task(Box::new(promise)),
            None => PollResult::Empty,
        };
    }

    async fn when_worker_locks_task(&mut self, label: &str) {
        let id = self.stored(label).id;
        let res = self
            .driver
            .lock_task(
                ActorRole::WorkerA,
                LockTaskRequest {
                    promise_id: id,
                    lease_duration_ms: DEFAULT_LEASE_MS,
                },
            )
            .await;
        if let Ok(ref locked) = res {
            self.promises.insert(label.to_owned(), locked.clone());
        }
        self.last_lock_result = Some(res);
    }

    async fn when_external_caller_triggers_by_id(
        &mut self,
        label: &str,
        payload: Option<PromisePayload>,
        idempotency_key: Option<&str>,
    ) {
        let id = self.stored(label).id;
        let res = self
            .driver
            .trigger_promise(
                ActorRole::ExternalCaller,
                TriggerPromiseRequest {
                    target: TriggerTarget::ById(id),
                    trigger_payload: payload,
                    idempotency_key: idempotency_key.map(str::to_owned),
                },
            )
            .await;
        if let Ok(ref outcome) = res {
            self.promises
                .insert(label.to_owned(), outcome.promise().clone());
        }
        self.last_trigger_result = Some(res);
    }

    async fn when_external_caller_triggers_by_name(
        &mut self,
        label: &str,
        payload: Option<PromisePayload>,
    ) {
        let name = self.stored(label).unique_name.to_uppercase();
        let res = self
            .driver
            .trigger_promise(
                ActorRole::ExternalCaller,
                TriggerPromiseRequest {
                    target: TriggerTarget::ByName(name),
                    trigger_payload: payload,
                    idempotency_key: None,
                },
            )
            .await;
        if let Ok(ref outcome) = res {
            self.promises
                .insert(label.to_owned(), outcome.promise().clone());
        }
        self.last_trigger_result = Some(res);
    }

    async fn when_replaying_task_with_different_gate(&mut self, label: &str) {
        let existing = self.stored(label).clone();
        let req = CreateTaskRequest {
            unique_name: existing.unique_name,
            root_scope: existing.root_scope,
            parent: existing.parent,
            parent_fence: None,
            detached: existing.detached,
            action_name: existing.action_name,
            version: existing.version,
            data: existing.data,
            metadata: existing.metadata,
            start_at: existing.start_at,
            deadline: Some(existing.deadline),
            document: existing.document,
            retry_policy: None,
            quarantine_policy: existing.quarantine_policy,
            ancestry_group_id: existing.ancestry_group_id,
            awaiting_trigger: !existing.awaiting_trigger,
            scope: None,
        };
        let res = self.driver.create_task(ActorRole::Requester, req).await;
        self.last_create_result = Some(res);
    }

    async fn when_listing_audit_events_for(&mut self, label: &str) {
        let id = self.stored(label).id;
        let page = self
            .driver
            .list_audit_events(AuditEventQuery::default().for_promise(id))
            .await
            .expect("list audit events succeeds");
        self.last_audit_page = Some(page);
    }

    async fn when_worker_dispatches_and_observes_trigger(&mut self, label: &str) {
        let promise = self.stored(label).clone();
        let (settled, observed) = self
            .driver
            .dispatch_and_observe_trigger(promise.id, promise.action_name, promise.version)
            .await
            .expect("worker dispatch succeeds");
        self.promises.insert(label.to_owned(), settled);
        self.last_observed_trigger = Some(observed);
    }

    async fn when_running_fan_out_flow(&mut self, label: &str, payload: PromisePayload) {
        let root_name = self.resolve_name(label);
        let summary = self
            .driver
            .run_fan_out_flow(root_name, payload)
            .await
            .expect("fan-out flow succeeds");
        self.last_fan_out = Some(summary);
    }

    async fn when_checking_immediate_execute_rejections(&mut self, parent_label: &str) {
        let parent_name = self.resolve_name(parent_label);
        let check = self
            .driver
            .run_immediate_execute_rejection_flow(parent_name)
            .await
            .expect("immediate execute check flow succeeds");
        self.last_immediate_check = Some(check);
    }

    async fn when_querying_operational_metrics(&mut self, query: OperationalMetricsQuery) {
        let res = self.driver.get_operational_metrics(query).await;
        self.last_metrics = Some(res);
    }

    async fn when_listing_dead_letters(&mut self, query: DeadLetterQuery) {
        let res = self.driver.list_dead_letters(query).await;
        self.last_dead_letters = Some(res);
    }

    async fn when_paginating_all_dead_letters(&mut self, mut base_query: DeadLetterQuery) {
        self.collected_dead_letters.clear();
        self.collected_cursors.clear();
        loop {
            let page = self
                .driver
                .list_dead_letters(base_query.clone())
                .await
                .expect("dead letter page succeeds");
            self.collected_dead_letters.extend(page.items);
            match page.next_cursor {
                Some(cursor) => {
                    self.collected_cursors.push(cursor.clone());
                    base_query.cursor = Some(cursor);
                }
                None => break,
            }
        }
    }

    // ── Then / And steps ─────────────────────────────────────────────────────

    fn then_poll_returned_none(&self) {
        match &self.last_polled {
            PollResult::Empty => {}
            other => panic!("expected no claimable task, got {other:?}"),
        }
    }

    fn then_poll_returned_task(&self, label: &str) {
        let expected_id = self.stored(label).id;
        match &self.last_polled {
            PollResult::Task(polled) => assert_eq!(polled.id, expected_id),
            other => panic!("expected claimable task {expected_id}, got {other:?}"),
        }
    }

    fn and_lock_returned_awaiting_trigger(&self, expected_start_at: Option<u64>) {
        let res = self.last_lock_result.as_ref().expect("lock ran");
        assert_eq!(
            *res,
            Err(PromiseStoreError::AwaitingTrigger {
                start_at: expected_start_at,
            })
        );
    }

    fn then_lock_succeeded_with_fallback_cleared(&self) {
        let locked = self
            .last_lock_result
            .as_ref()
            .expect("lock ran")
            .as_ref()
            .expect("fallback lock succeeded");
        assert!(!locked.awaiting_trigger);
        assert_eq!(locked.triggered_at, None);
        assert_eq!(locked.trigger_payload, None);
        assert_eq!(
            locked.task.as_ref().map(|t| t.status),
            Some(TaskStatus::Locked)
        );
    }

    fn then_trigger_returned_triggered(&self, expected_payload: Option<&PromisePayload>) {
        let outcome = self
            .last_trigger_result
            .as_ref()
            .expect("trigger ran")
            .as_ref()
            .expect("trigger succeeded");
        assert!(outcome.is_triggered());
        assert!(!outcome.promise().awaiting_trigger);
        assert!(outcome.promise().triggered_at.is_some());
        assert_eq!(outcome.promise().trigger_payload.as_ref(), expected_payload);
    }

    fn then_trigger_returned_already_triggered(&self, expected_payload: Option<&PromisePayload>) {
        let outcome = self
            .last_trigger_result
            .as_ref()
            .expect("trigger ran")
            .as_ref()
            .expect("idempotent trigger succeeded");
        assert!(outcome.is_already_triggered());
        assert!(!outcome.promise().awaiting_trigger);
        assert_eq!(outcome.promise().trigger_payload.as_ref(), expected_payload);
    }

    fn then_trigger_returned_error(&self, expected: &PromiseStoreError) {
        let res = self.last_trigger_result.as_ref().expect("trigger ran");
        assert_eq!(res.as_ref().err(), Some(expected));
    }

    fn then_trigger_returned_already_settled(&self) {
        let res = self.last_trigger_result.as_ref().expect("trigger ran");
        assert!(
            matches!(res, Err(PromiseStoreError::AlreadySettled(_))),
            "expected AlreadySettled, got {res:?}"
        );
    }

    async fn and_promise_expired_as_timeout(&self, label: &str) {
        let id = self.stored(label).id;
        let fetched = self
            .driver
            .get_by_id(id)
            .await
            .expect("get_by_id succeeds")
            .expect("promise exists");
        assert_eq!(fetched.status, PromiseStatus::RejectedTimeout);
    }

    fn then_create_replay_returned_parameter_conflict(&self) {
        let res = self.last_create_result.as_ref().expect("create ran");
        assert_eq!(res, &Err(PromiseStoreError::ParameterConflict));
    }

    fn and_audit_contains_promise_triggered_count(&self, expected_count: usize) {
        let page = self.last_audit_page.as_ref().expect("audit query ran");
        let count = page
            .events
            .iter()
            .filter(|ev| ev.event_type == AuditEventType::PromiseTriggered)
            .count();
        assert_eq!(count, expected_count);
    }

    fn then_worker_observed_trigger_payload(&self, expected_payload: Option<&PromisePayload>) {
        let observed = self
            .last_observed_trigger
            .as_ref()
            .expect("worker observed trigger");
        assert_eq!(observed.payload.as_ref(), expected_payload);
        if expected_payload.is_some() {
            assert!(observed.triggered_at.is_some());
        } else {
            assert_eq!(observed.triggered_at, None);
        }
    }

    fn then_fan_out_delivered_trigger_to_root_and_children(
        &self,
        expected_payload: &PromisePayload,
    ) {
        let summary = self.last_fan_out.as_ref().expect("fan-out ran");
        assert!(summary.parked_before_trigger);
        assert!(summary.trigger_outcome.is_triggered());
        assert_eq!(summary.settled_root.status, PromiseStatus::Resolved);
        assert_eq!(
            summary.observed_trigger.payload.as_ref(),
            Some(expected_payload)
        );
        assert!(summary.observed_trigger.triggered_at.is_some());
        assert_eq!(summary.child_results.len(), 2);
        for child in &summary.child_results {
            assert_eq!(child.status, PromiseStatus::Resolved);
            assert_eq!(child.result.as_ref(), Some(expected_payload));
        }
    }

    fn then_all_immediate_execute_builders_rejected_trigger_gate(&self) {
        let check = self
            .last_immediate_check
            .as_ref()
            .expect("immediate execute check ran");
        assert!(check.client_rejected_invalid_config);
        assert!(check.child_action_rejected_invalid_config);
        assert!(check.child_task_rejected_invalid_config);
    }

    fn then_metrics_match(&self, expected: &OperationalMetrics) {
        let metrics = self
            .last_metrics
            .as_ref()
            .expect("metrics query ran")
            .as_ref()
            .expect("metrics query succeeded");
        assert_eq!(metrics, expected);
        assert_eq!(
            metrics.total_dead_letters,
            metrics.rejected_failed + metrics.rejected_timeout
        );
    }

    fn then_metrics_returned_invalid_query(&self) {
        let res = self.last_metrics.as_ref().expect("metrics query ran");
        assert!(
            matches!(res, Err(PromiseStoreError::InvalidQuery { .. })),
            "expected InvalidQuery, got {res:?}"
        );
    }

    fn then_dead_letters_returned_invalid_query(&self) {
        let res = self
            .last_dead_letters
            .as_ref()
            .expect("dead letters query ran");
        assert!(
            matches!(res, Err(PromiseStoreError::InvalidQuery { .. })),
            "expected InvalidQuery, got {res:?}"
        );
    }

    fn then_dead_letters_page_ids_equal(&self, expected_labels: &[&str]) {
        let page = self
            .last_dead_letters
            .as_ref()
            .expect("dead letters query ran")
            .as_ref()
            .expect("dead letters query succeeded");
        let actual_ids: Vec<PromiseId> = page.items.iter().map(|p| p.id).collect();
        let expected_ids: Vec<PromiseId> = expected_labels
            .iter()
            .map(|label| self.stored(label).id)
            .collect();
        assert_eq!(actual_ids, expected_ids);
    }

    fn then_paginated_dead_letters_match_order_with_url_safe_cursors(
        &self,
        expected_labels_desc: &[&str],
    ) {
        let expected_ids: Vec<PromiseId> = expected_labels_desc
            .iter()
            .map(|label| self.stored(label).id)
            .collect();
        let actual_ids: Vec<PromiseId> = self.collected_dead_letters.iter().map(|p| p.id).collect();
        assert_eq!(actual_ids, expected_ids);

        let unique: BTreeSet<PromiseId> = actual_ids.iter().copied().collect();
        assert_eq!(unique.len(), expected_ids.len());

        assert!(
            !self.collected_cursors.is_empty(),
            "expected multiple pages to produce cursors"
        );
        for cursor in &self.collected_cursors {
            assert!(
                !cursor.contains(':'),
                "cursor must be URL-safe without colons: {cursor}"
            );
            let (ts_part, id_part) = cursor.split_once('_').unwrap_or_else(|| {
                panic!("cursor must use settled_at_promise_id format: {cursor}")
            });
            assert!(
                ts_part.parse::<u64>().is_ok(),
                "cursor timestamp part must be u64: {cursor}"
            );
            assert!(
                !id_part.is_empty(),
                "cursor promise_id part must be non-empty"
            );
        }
    }
}

struct ExternalTriggersAndMetricsFixture<D: ExternalTriggersAndMetricsProtocol> {
    driver: D,
}

impl<D: ExternalTriggersAndMetricsProtocol + Default> AsyncFixture
    for ExternalTriggersAndMetricsFixture<D>
{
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

struct ExternalTriggersAndMetricsSpec<'a, D: ExternalTriggersAndMetricsProtocol> {
    dsl: ExternalTriggersAndMetricsDsl<'a, D>,
}

impl<'a, D: ExternalTriggersAndMetricsProtocol> Deref for ExternalTriggersAndMetricsSpec<'a, D> {
    type Target = ExternalTriggersAndMetricsDsl<'a, D>;

    fn deref(&self) -> &Self::Target {
        &self.dsl
    }
}

impl<D: ExternalTriggersAndMetricsProtocol> DerefMut for ExternalTriggersAndMetricsSpec<'_, D> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.dsl
    }
}

#[specification(tests = external_triggers_and_metrics_cases, async_fixture)]
impl<'a, D> ExternalTriggersAndMetricsSpec<'a, D>
where
    D: ExternalTriggersAndMetricsProtocol,
{
    pub(crate) fn new(fixture: &'a mut ExternalTriggersAndMetricsFixture<D>) -> Self {
        Self {
            dsl: ExternalTriggersAndMetricsDsl::new(&mut fixture.driver),
        }
    }

    #[scenario]
    #[valtron::test]
    pub async fn gated_task_waits_for_external_trigger_and_delivers_payload_to_worker(&mut self) {
        let payload = Some(PromisePayload::json(json!({
            "approved_by": "ops@example.com",
            "ticket": "CHG-42"
        })));

        self.given_default_store();
        self.given_gated_task("gated_order", None).await;
        self.when_worker_polls_default_action().await;
        self.then_poll_returned_none();
        self.when_worker_locks_task("gated_order").await;
        self.and_lock_returned_awaiting_trigger(None);

        self.when_external_caller_triggers_by_id(
            "gated_order",
            payload.clone(),
            Some("webhook-evt-1"),
        )
        .await;
        self.then_trigger_returned_triggered(payload.as_ref());
        self.when_listing_audit_events_for("gated_order").await;
        self.and_audit_contains_promise_triggered_count(1);

        self.when_worker_polls_default_action().await;
        self.then_poll_returned_task("gated_order");
        self.when_worker_dispatches_and_observes_trigger("gated_order")
            .await;
        self.then_worker_observed_trigger_payload(payload.as_ref());
    }

    #[scenario]
    #[valtron::test]
    pub async fn gated_task_with_fallback_start_at_runs_after_start_at_and_rejects_late_trigger(
        &mut self,
    ) {
        self.given_default_store();
        self.given_gated_task("fallback_order", Some(5_000)).await;
        let expected_start_at = self.stored("fallback_order").start_at;

        self.when_clock_advances_ms(2_000);
        self.when_worker_polls_default_action().await;
        self.then_poll_returned_none();
        self.when_worker_locks_task("fallback_order").await;
        self.and_lock_returned_awaiting_trigger(expected_start_at);

        self.when_clock_advances_ms(3_500);
        self.when_worker_polls_default_action().await;
        self.then_poll_returned_task("fallback_order");
        self.when_worker_locks_task("fallback_order").await;
        self.then_lock_succeeded_with_fallback_cleared();

        self.when_external_caller_triggers_by_id(
            "fallback_order",
            Some(PromisePayload::json(json!({ "late": true }))),
            None,
        )
        .await;
        self.then_trigger_returned_error(&PromiseStoreError::NotAwaitingTrigger);
    }

    #[scenario]
    #[valtron::test]
    pub async fn trigger_promise_enforces_idempotency_conflicts_non_gated_expired_and_settled_rules(
        &mut self,
    ) {
        let payload_a = Some(PromisePayload::json(json!({ "decision": "approve" })));
        let payload_b = Some(PromisePayload::json(json!({ "decision": "reject" })));

        self.given_default_store();
        self.given_gated_promise("idempotent_gate").await;
        self.when_external_caller_triggers_by_name("idempotent_gate", payload_a.clone())
            .await;
        self.then_trigger_returned_triggered(payload_a.as_ref());

        // Idempotent replay with identical payload returns AlreadyTriggered and appends no audit event.
        self.when_external_caller_triggers_by_id("idempotent_gate", payload_a.clone(), None)
            .await;
        self.then_trigger_returned_already_triggered(payload_a.as_ref());
        self.when_listing_audit_events_for("idempotent_gate").await;
        self.and_audit_contains_promise_triggered_count(1);

        // Differing payload returns ParameterConflict.
        self.when_external_caller_triggers_by_id("idempotent_gate", payload_b, None)
            .await;
        self.then_trigger_returned_error(&PromiseStoreError::ParameterConflict);

        // Non-gated promise returns NotAwaitingTrigger.
        self.given_regular_task("non_gated", DEFAULT_ACTION).await;
        self.when_external_caller_triggers_by_id("non_gated", None, None)
            .await;
        self.then_trigger_returned_error(&PromiseStoreError::NotAwaitingTrigger);

        // Idempotent create_task replay with mismatched awaiting_trigger returns ParameterConflict.
        self.when_replaying_task_with_different_gate("non_gated")
            .await;
        self.then_create_replay_returned_parameter_conflict();

        // Settled promise returns AlreadySettled.
        self.given_settled_promise(
            "already_done",
            DEFAULT_ACTION,
            PromiseStatus::Resolved,
            None,
        )
        .await;
        self.when_external_caller_triggers_by_id("already_done", None, None)
            .await;
        self.then_trigger_returned_already_settled();

        // Expired gated promise transitions to RejectedTimeout and returns DeadlineExpired.
        self.given_gated_promise("expiring_gate").await;
        self.when_clock_advances_ms(DEFAULT_DEADLINE_MS + 10);
        self.when_external_caller_triggers_by_id("expiring_gate", None, None)
            .await;
        self.then_trigger_returned_error(&PromiseStoreError::DeadlineExpired);
        self.and_promise_expired_as_timeout("expiring_gate").await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn externally_triggered_root_task_fans_out_child_work(&mut self) {
        let batch_payload = PromisePayload::json(json!({ "batch_id": "b-99", "items": 2 }));

        self.given_default_store();
        self.when_running_fan_out_flow("fanout_root_order", batch_payload.clone())
            .await;
        self.then_fan_out_delivered_trigger_to_root_and_children(&batch_payload);
    }

    #[scenario]
    #[valtron::test]
    pub async fn immediate_execute_rejects_await_external_trigger_on_client_and_child_builders(
        &mut self,
    ) {
        self.given_default_store();
        self.when_checking_immediate_execute_rejections("parent_reject_check")
            .await;
        self.then_all_immediate_execute_builders_rejected_trigger_gate();
    }

    #[scenario]
    #[valtron::test]
    #[allow(clippy::too_many_lines)]
    pub async fn operational_metrics_aggregates_counts_by_all_utc_date_range_and_filters(
        &mut self,
    ) {
        self.given_default_store();
        // Day 1: 2026-06-15 UTC
        let day1 = CalendarDate::parse("2026-06-15").expect("day1");
        let day2 = CalendarDate::parse("2026-06-16").expect("day2");

        self.given_regular_task("m_pending", "email").await;
        self.given_gated_task("m_gated", None).await;
        self.given_locked_task("m_locked", "email").await;
        self.given_settled_promise(
            "m_resolved",
            "email",
            PromiseStatus::Resolved,
            Some("grp-a"),
        )
        .await;
        self.given_active_quarantine_for_charge("m_charge_fail")
            .await;
        self.given_settled_promise(
            "m_cancel",
            "notify",
            PromiseStatus::RejectedCancelled,
            Some("grp-a"),
        )
        .await;
        self.given_settled_promise(
            "m_timeout",
            "email",
            PromiseStatus::RejectedTimeout,
            Some("grp-a"),
        )
        .await;

        // Day 2: 2026-06-16 UTC
        self.when_clock_advances_to_utc(2026, 6, 16, 10);
        self.given_settled_promise(
            "m_day2_fail",
            "notify",
            PromiseStatus::RejectedFailed,
            Some("grp-b"),
        )
        .await;

        // Query Day 1 UTC date.
        self.when_querying_operational_metrics(OperationalMetricsQuery {
            time_filter: MetricsTimeFilter::Date(day1),
            action_name: None,
            root_scope: None,
            ancestry_group_id: None,
        })
        .await;
        self.then_metrics_match(&OperationalMetrics {
            pending: 3,
            awaiting_trigger: 1,
            locked: 1,
            resolved: 1,
            rejected_failed: 1,
            rejected_timeout: 1,
            rejected_cancelled: 1,
            active_quarantines: 1,
            total_dead_letters: 2,
            by_action: vec![
                ActionFailureCount {
                    action_name: String::from("charge"),
                    failed: 1,
                    timeout: 0,
                    cancelled: 0,
                },
                ActionFailureCount {
                    action_name: String::from("email"),
                    failed: 0,
                    timeout: 1,
                    cancelled: 0,
                },
                ActionFailureCount {
                    action_name: String::from("notify"),
                    failed: 0,
                    timeout: 0,
                    cancelled: 1,
                },
            ],
        });

        // Query Day 2 UTC date.
        self.when_querying_operational_metrics(OperationalMetricsQuery {
            time_filter: MetricsTimeFilter::Date(day2),
            action_name: None,
            root_scope: None,
            ancestry_group_id: None,
        })
        .await;
        self.then_metrics_match(&OperationalMetrics {
            pending: 0,
            awaiting_trigger: 0,
            locked: 0,
            resolved: 0,
            rejected_failed: 1,
            rejected_timeout: 0,
            rejected_cancelled: 0,
            active_quarantines: 1,
            total_dead_letters: 1,
            by_action: vec![ActionFailureCount {
                action_name: String::from("notify"),
                failed: 1,
                timeout: 0,
                cancelled: 0,
            }],
        });

        // Query All filtered by ancestry_group_id.
        self.when_querying_operational_metrics(OperationalMetricsQuery {
            time_filter: MetricsTimeFilter::All,
            action_name: None,
            root_scope: None,
            ancestry_group_id: Some(String::from("GRP-A")),
        })
        .await;
        self.then_metrics_match(&OperationalMetrics {
            pending: 0,
            awaiting_trigger: 0,
            locked: 0,
            resolved: 1,
            rejected_failed: 0,
            rejected_timeout: 1,
            rejected_cancelled: 1,
            active_quarantines: 1,
            total_dead_letters: 1,
            by_action: vec![
                ActionFailureCount {
                    action_name: String::from("email"),
                    failed: 0,
                    timeout: 1,
                    cancelled: 0,
                },
                ActionFailureCount {
                    action_name: String::from("notify"),
                    failed: 0,
                    timeout: 0,
                    cancelled: 1,
                },
            ],
        });

        // Query DateRange covering both days filtered by action_name = "charge".
        let (d1_start, _) = day1.utc_day_bounds_ms().expect("day1 bounds");
        let (_, d2_end) = day2.utc_day_bounds_ms().expect("day2 bounds");
        self.when_querying_operational_metrics(OperationalMetricsQuery {
            time_filter: MetricsTimeFilter::DateRange {
                start_ms: d1_start,
                end_ms: d2_end,
            },
            action_name: Some(String::from("charge")),
            root_scope: None,
            ancestry_group_id: None,
        })
        .await;
        self.then_metrics_match(&OperationalMetrics {
            pending: 0,
            awaiting_trigger: 0,
            locked: 0,
            resolved: 0,
            rejected_failed: 1,
            rejected_timeout: 0,
            rejected_cancelled: 0,
            active_quarantines: 1,
            total_dead_letters: 1,
            by_action: vec![ActionFailureCount {
                action_name: String::from("charge"),
                failed: 1,
                timeout: 0,
                cancelled: 0,
            }],
        });

        // Invalid DateRange (start_ms >= end_ms) returns InvalidQuery.
        self.when_querying_operational_metrics(OperationalMetricsQuery {
            time_filter: MetricsTimeFilter::DateRange {
                start_ms: d2_end,
                end_ms: d1_start,
            },
            action_name: None,
            root_scope: None,
            ancestry_group_id: None,
        })
        .await;
        self.then_metrics_returned_invalid_query();
    }

    #[scenario]
    #[valtron::test]
    pub async fn dead_letter_listing_paginates_deterministically_with_filters_and_cursors(
        &mut self,
    ) {
        self.given_store_with_max_list_limit(2);

        let day1 = CalendarDate::parse("2026-06-15").expect("day1");

        self.given_settled_promise(
            "dlq_1",
            "charge",
            PromiseStatus::RejectedFailed,
            Some("dlq-g1"),
        )
        .await;
        self.when_clock_advances_ms(1_000);
        self.given_settled_promise(
            "dlq_2",
            "email",
            PromiseStatus::RejectedFailed,
            Some("dlq-g1"),
        )
        .await;
        self.when_clock_advances_ms(1_000);
        self.given_settled_promise(
            "dlq_resolved",
            "charge",
            PromiseStatus::Resolved,
            Some("dlq-g1"),
        )
        .await;
        self.when_clock_advances_ms(1_000);
        self.given_settled_promise(
            "dlq_cancelled",
            "charge",
            PromiseStatus::RejectedCancelled,
            Some("dlq-g1"),
        )
        .await;
        self.when_clock_advances_ms(1_000);
        self.given_settled_promise(
            "dlq_3",
            "charge",
            PromiseStatus::RejectedFailed,
            Some("dlq-g2"),
        )
        .await;
        self.when_clock_advances_ms(1_000);
        self.given_settled_promise(
            "dlq_4",
            "email",
            PromiseStatus::RejectedTimeout,
            Some("dlq-g2"),
        )
        .await;
        self.when_clock_advances_ms(1_000);
        self.given_settled_promise(
            "dlq_5",
            "charge",
            PromiseStatus::RejectedFailed,
            Some("dlq-g2"),
        )
        .await;

        // Paginate across all 5 failed/timed-out promises with limit 2 (clamped by max_list_limit = 2).
        self.when_paginating_all_dead_letters(DeadLetterQuery {
            time_filter: MetricsTimeFilter::Date(day1),
            action_name: None,
            root_scope: None,
            ancestry_group_id: None,
            include_failed: true,
            include_timeout: true,
            include_cancelled: false,
            limit: 10,
            cursor: None,
        })
        .await;
        self.then_paginated_dead_letters_match_order_with_url_safe_cursors(&[
            "dlq_5", "dlq_4", "dlq_3", "dlq_2", "dlq_1",
        ]);

        // Filter by action_name = "charge" and include_cancelled = true.
        self.when_listing_dead_letters(DeadLetterQuery {
            time_filter: MetricsTimeFilter::All,
            action_name: Some(String::from("charge")),
            root_scope: None,
            ancestry_group_id: Some(String::from("dlq-g1")),
            include_failed: true,
            include_timeout: true,
            include_cancelled: true,
            limit: 2,
            cursor: None,
        })
        .await;
        self.then_dead_letters_page_ids_equal(&["dlq_cancelled", "dlq_1"]);

        // Malformed cursor returns InvalidQuery.
        self.when_listing_dead_letters(DeadLetterQuery {
            cursor: Some(String::from("not-a-valid-cursor")),
            ..DeadLetterQuery::default()
        })
        .await;
        self.then_dead_letters_returned_invalid_query();
    }
}

external_triggers_and_metrics_cases!(
    memory_store,
    ExternalTriggersAndMetricsFixture<MemoryExternalTriggersAndMetricsDriver>
);
