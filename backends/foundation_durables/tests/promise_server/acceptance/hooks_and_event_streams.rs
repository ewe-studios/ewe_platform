//! Executable acceptance specifications for Story 14 Part 2: `PromiseServer` hooks,
//! durable event streams, `QuarantineAlertBridge`, per-stream `DurableStreamVfs` overrides,
//! `PrefixStream` validation and segment-delimited routing, and `PromiseServerHandle` streaming.

use super::valtron;
use crate::infra::{ActorRole, TestActorSigner, TestSignatureVerifier};
use core::future::Future;
use core::ops::{Deref, DerefMut};
use core::pin::Pin;
use core::time::Duration;
use ewe_specs::{scenario, specification, AsyncFixture};
use foundation_compact::time::unix_millis;
use foundation_context::{Clock, Ctx};
use foundation_core::durable::promises::shared::{
    AuditDeleteFilter, AuditStreamFilter, CanonicalSigningPayload, ClearQuarantineRequest,
    CreatePromiseRequest, CreateTaskRequest, LockTaskRequest, MemoryPromiseStore, PromiseConfig,
    PromiseDocument, PromisePayload, PromiseStatus, PromiseStoreError, PromiseStreamFilter,
    QuarantineListQuery, QuarantinePolicy, QuarantineRecord, QuarantineStatus,
    SettlePromiseRequest, SettleTaskRequest, SignedRequest, TaskStatus,
};
use foundation_core::durable::streams::shared::{
    DurableStreamVfs, MemoryVfs, StreamName, StreamOffset,
};
use foundation_core::valtron::{execute, from_future, SimulatedClock};
use foundation_durables::promises::{
    DurableEventStreams, HookConfig, HookError, HookRuntimeHandle, HookSignal, HookSubscription,
    PromiseServer, PromiseServerConfig, PromiseServerError, QuarantineAlertBridge, ServerEvent,
    ServerHook, ServerHookContext, StreamEventHook,
};
use futures::StreamExt;
use serde_json::json;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};

const DEFAULT_DEADLINE_MS: u64 = 60_000;
const DEFAULT_LEASE_MS: i64 = 10_000;

/// Test `StreamEventHook` that records every delivered [`ServerEvent`] and persists `next_offset`.
struct RecordingStreamHook {
    hook_name: String,
    subscription: HookSubscription,
    events: Arc<Mutex<Vec<ServerEvent>>>,
    saved_offset: Arc<Mutex<Option<StreamOffset>>>,
}

impl RecordingStreamHook {
    fn new(
        hook_name: impl Into<String>,
        subscription: HookSubscription,
        initial_offset: Option<StreamOffset>,
    ) -> Self {
        Self {
            hook_name: hook_name.into(),
            subscription,
            events: Arc::new(Mutex::new(Vec::new())),
            saved_offset: Arc::new(Mutex::new(initial_offset)),
        }
    }

    fn events(&self) -> Vec<ServerEvent> {
        self.events
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn saved_offset(&self) -> Option<StreamOffset> {
        self.saved_offset
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl StreamEventHook for RecordingStreamHook {
    fn name(&self) -> &str {
        &self.hook_name
    }

    fn subscription(&self) -> HookSubscription {
        self.subscription.clone()
    }

    fn load_offset(
        &self,
    ) -> Pin<Box<dyn Future<Output = Result<Option<StreamOffset>, HookError>> + Send + '_>> {
        Box::pin(async move { Ok(self.saved_offset()) })
    }

    fn on_batch<'a>(
        &'a self,
        _ctx: &'a ServerHookContext,
        batch: &'a [ServerEvent],
        next_offset: &'a StreamOffset,
    ) -> Pin<Box<dyn Future<Output = Result<(), HookError>> + Send + 'a>> {
        Box::pin(async move {
            self.events
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .extend_from_slice(batch);
            *self
                .saved_offset
                .lock()
                .unwrap_or_else(PoisonError::into_inner) = Some(next_offset.clone());
            Ok(())
        })
    }
}

/// Test `ServerHook` with `BackgroundOnly` subscription that streams promises, streams audit logs,
/// and prunes archived audit entries through `PromiseServerHandle`.
struct BackgroundAuditPrunerHook {
    archived_event_count: Arc<Mutex<usize>>,
    pruned_event_count: Arc<Mutex<u64>>,
    streamed_promise_names: Arc<Mutex<Vec<String>>>,
    done: Arc<std::sync::atomic::AtomicBool>,
}

impl BackgroundAuditPrunerHook {
    fn new() -> Self {
        Self {
            archived_event_count: Arc::new(Mutex::new(0)),
            pruned_event_count: Arc::new(Mutex::new(0)),
            streamed_promise_names: Arc::new(Mutex::new(Vec::new())),
            done: Arc::new(std::sync::atomic::AtomicBool::new(false)),
        }
    }

    fn is_done(&self) -> bool {
        self.done.load(std::sync::atomic::Ordering::Acquire)
    }

    fn archived_count(&self) -> usize {
        *self
            .archived_event_count
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn pruned_count(&self) -> u64 {
        *self
            .pruned_event_count
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn promise_names(&self) -> Vec<String> {
        self.streamed_promise_names
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl ServerHook for BackgroundAuditPrunerHook {
    #[allow(clippy::unnecessary_literal_bound)]
    fn name(&self) -> &str {
        "background-audit-pruner"
    }

    fn subscriptions(&self) -> Vec<HookSubscription> {
        vec![HookSubscription::BackgroundOnly]
    }

    fn on_attach(
        self: Arc<Self>,
        ctx: ServerHookContext,
        _signal: HookSignal,
    ) -> Result<(), HookError> {
        let task = from_future(async move {
            let mut promise_stream = ctx.server.stream_promises(
                PromiseStreamFilter::default()
                    .with_status(PromiseStatus::Resolved)
                    .with_page_size(2),
            );
            let mut names = Vec::new();
            while let Some(item) = promise_stream.next().await {
                if let Ok(promise) = item {
                    names.push(promise.unique_name);
                }
            }
            *self
                .streamed_promise_names
                .lock()
                .unwrap_or_else(PoisonError::into_inner) = names;

            let mut audit_stream = ctx
                .server
                .stream_audit_logs(AuditStreamFilter::default().with_page_size(2));
            let mut ids = Vec::new();
            while let Some(item) = audit_stream.next().await {
                if let Ok(event) = item {
                    ids.push(event.event_id);
                }
            }
            *self
                .archived_event_count
                .lock()
                .unwrap_or_else(PoisonError::into_inner) = ids.len();

            let deleted = ctx
                .server
                .delete_audit_logs(AuditDeleteFilter::ByIds(ids))
                .await
                .unwrap_or(0);
            *self
                .pruned_event_count
                .lock()
                .unwrap_or_else(PoisonError::into_inner) = deleted;

            self.done.store(true, std::sync::atomic::Ordering::Release);
        });
        let _ = execute(task, None)
            .map_err(|err| HookError::Runtime(format!("schedule background hook: {err:?}")))?;
        Ok(())
    }
}

/// Test `ServerHook` that calls `ctx.server.stream_quarantines(...)` to stream all latest
/// quarantined records across pages without specifying an action name.
struct QuarantineSnapshotHook {
    all_quarantined: Arc<Mutex<Vec<QuarantineRecord>>>,
    limited_quarantined: Arc<Mutex<Vec<QuarantineRecord>>>,
    invalid_cursor_error: Arc<Mutex<Option<PromiseServerError>>>,
    done: Arc<std::sync::atomic::AtomicBool>,
}

impl QuarantineSnapshotHook {
    fn new() -> Self {
        Self {
            all_quarantined: Arc::new(Mutex::new(Vec::new())),
            limited_quarantined: Arc::new(Mutex::new(Vec::new())),
            invalid_cursor_error: Arc::new(Mutex::new(None)),
            done: Arc::new(std::sync::atomic::AtomicBool::new(false)),
        }
    }

    fn is_done(&self) -> bool {
        self.done.load(std::sync::atomic::Ordering::Acquire)
    }

    fn all_quarantined(&self) -> Vec<QuarantineRecord> {
        self.all_quarantined
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn limited_quarantined(&self) -> Vec<QuarantineRecord> {
        self.limited_quarantined
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn invalid_cursor_error(&self) -> Option<String> {
        self.invalid_cursor_error
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
            .map(ToString::to_string)
    }
}

impl ServerHook for QuarantineSnapshotHook {
    #[allow(clippy::unnecessary_literal_bound)]
    fn name(&self) -> &str {
        "quarantine-snapshot-hook"
    }

    fn subscriptions(&self) -> Vec<HookSubscription> {
        vec![HookSubscription::BackgroundOnly]
    }

    fn on_attach(
        self: Arc<Self>,
        ctx: ServerHookContext,
        _signal: HookSignal,
    ) -> Result<(), HookError> {
        let task = from_future(async move {
            let mut stream = ctx.server.stream_quarantines(
                QuarantineListQuery::default().with_status(QuarantineStatus::Quarantined),
            );
            let mut all = Vec::new();
            while let Some(item) = stream.next().await {
                if let Ok(record) = item {
                    all.push(record);
                }
            }
            *self
                .all_quarantined
                .lock()
                .unwrap_or_else(PoisonError::into_inner) = all;

            let mut limited_stream = ctx.server.stream_quarantines(
                QuarantineListQuery::default()
                    .with_status(QuarantineStatus::Quarantined)
                    .with_limit(3),
            );
            let mut limited = Vec::new();
            while let Some(item) = limited_stream.next().await {
                if let Ok(record) = item {
                    limited.push(record);
                }
            }
            *self
                .limited_quarantined
                .lock()
                .unwrap_or_else(PoisonError::into_inner) = limited;

            let mut bad_stream = ctx
                .server
                .stream_quarantines(QuarantineListQuery::default().with_cursor("bad-cursor"));
            if let Some(Err(err)) = bad_stream.next().await {
                *self
                    .invalid_cursor_error
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner) = Some(err);
            }

            self.done.store(true, std::sync::atomic::Ordering::Release);
        });
        let _ = execute(task, None).map_err(|err| {
            HookError::Runtime(format!("schedule quarantine snapshot hook: {err:?}"))
        })?;
        Ok(())
    }
}

/// Minimal test harness owning clock, signers, verifier, and `MemoryPromiseStore` builder helpers.
struct HookScenarioEnv {
    clock: Arc<SimulatedClock>,
    ctx: Ctx,
    verifier: Arc<TestSignatureVerifier>,
    requester: TestActorSigner,
    worker_a: TestActorSigner,
}

impl HookScenarioEnv {
    fn new() -> Self {
        let clock = Arc::new(SimulatedClock::new(Duration::from_hours(494_868)));
        let ctx = Ctx::fixed(Arc::clone(&clock) as Arc<dyn Clock>);
        let requester = TestActorSigner::from_name("story14-hooks-requester");
        let worker_a = TestActorSigner::from_name("story14-hooks-worker-a");
        let verifier = Arc::new(TestSignatureVerifier::new());
        verifier.register(&requester);
        verifier.register(&worker_a);
        Self {
            clock,
            ctx,
            verifier,
            requester,
            worker_a,
        }
    }

    fn now_ms(&self) -> u64 {
        u64::try_from(unix_millis(self.clock.wall_now())).expect("non-negative clock ms")
    }

    fn advance_ms(&self, delta_ms: u64) {
        self.clock.advance(Duration::from_millis(delta_ms));
    }

    fn sign<T: CanonicalSigningPayload>(&self, role: ActorRole, payload: T) -> SignedRequest<T> {
        let signer = match role {
            ActorRole::WorkerA => &self.worker_a,
            _ => &self.requester,
        };
        SignedRequest::sign(signer, payload).expect("sign request")
    }

    fn build_store(&self, bridge: Option<Arc<QuarantineAlertBridge>>) -> Arc<MemoryPromiseStore> {
        let mut store = MemoryPromiseStore::new(
            &self.ctx,
            Arc::clone(&self.verifier) as Arc<dyn foundation_compact::crypto::SignatureVerifier>,
            PromiseConfig::default(),
        );
        if let Some(bridge) = bridge {
            store = store.with_quarantine_alert_sink(bridge);
        }
        Arc::new(store)
    }

    fn build_server(&self, store: Arc<MemoryPromiseStore>) -> PromiseServer<MemoryPromiseStore> {
        PromiseServer::new(
            store,
            self.ctx.clone(),
            Arc::clone(&self.verifier) as Arc<dyn foundation_compact::crypto::SignatureVerifier>,
            PromiseServerConfig::default(),
        )
    }
}

/// Polls until `predicate` returns `true` or yields up to a bounded iteration cap.
async fn wait_until<F>(mut predicate: F) -> bool
where
    F: FnMut() -> bool + Send,
{
    for _ in 0..400 {
        if predicate() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(5));
        futures_lite::future::yield_now().await;
    }
    predicate()
}

/// Domain-Specific Language (DSL) for Story 14 Part 2 acceptance scenarios.
pub struct HooksAndEventStreamsDsl {
    env: HookScenarioEnv,
    validation_errors: Vec<HookError>,
    duplicate_attach_error: Option<HookError>,
    audit_hook: Option<Arc<RecordingStreamHook>>,
    quarantine_hook: Option<Arc<RecordingStreamHook>>,
    orders_hook: Option<Arc<RecordingStreamHook>>,
    resumed_orders_hook: Option<Arc<RecordingStreamHook>>,
    audit_vfs: Option<Arc<MemoryVfs>>,
    quarantine_vfs: Option<Arc<MemoryVfs>>,
    orders_vfs: Option<Arc<MemoryVfs>>,
    default_vfs: Option<Arc<MemoryVfs>>,
    watermark_seq_before_attach: u64,
    quarantine_rejected_create: bool,
    background_hook: Option<Arc<BackgroundAuditPrunerHook>>,
    quarantine_snapshot_hook: Option<Arc<QuarantineSnapshotHook>>,
    remaining_audit_after_prune: usize,
    zero_overhead_streams_created: bool,
    runtime_handles: Vec<HookRuntimeHandle>,
}

impl HooksAndEventStreamsDsl {
    fn new() -> Self {
        Self {
            env: HookScenarioEnv::new(),
            validation_errors: Vec::new(),
            duplicate_attach_error: None,
            audit_hook: None,
            quarantine_hook: None,
            orders_hook: None,
            resumed_orders_hook: None,
            audit_vfs: None,
            quarantine_vfs: None,
            orders_vfs: None,
            default_vfs: None,
            watermark_seq_before_attach: 0,
            quarantine_rejected_create: false,
            background_hook: None,
            quarantine_snapshot_hook: None,
            remaining_audit_after_prune: 0,
            zero_overhead_streams_created: false,
            runtime_handles: Vec::new(),
        }
    }

    async fn when_attaching_invalid_subscriptions(&mut self) {
        self.validation_errors.clear();
        let invalid_cases = vec![
            HookSubscription::PrefixStream {
                stream_name: StreamName::parse("bad-root").expect("stream name"),
                prefix: String::from("*"),
            },
            HookSubscription::PrefixStream {
                stream_name: StreamName::parse("bad-task").expect("stream name"),
                prefix: String::from("task::*"),
            },
            HookSubscription::PrefixStream {
                stream_name: StreamName::parse("bad-ws").expect("stream name"),
                prefix: String::from("orders *"),
            },
            HookSubscription::PrefixStream {
                stream_name: DurableEventStreams::audit_stream_name(),
                prefix: String::from("orders.*"),
            },
            HookSubscription::BackgroundOnly,
        ];

        for subscription in invalid_cases {
            let store = self.env.build_store(None);
            let hook = Arc::new(RecordingStreamHook::new("invalid-hook", subscription, None));
            let server = Arc::new(self.env.build_server(store).with_stream_hook(hook));
            let err = server
                .attach_hooks()
                .await
                .err()
                .expect("invalid subscription must fail");
            self.validation_errors.push(err);
        }

        // Conflicting prefixes on the same stream_name must fail.
        {
            let store = self.env.build_store(None);
            let shared_name = StreamName::parse("shared-orders").expect("stream name");
            let hook_a = Arc::new(RecordingStreamHook::new(
                "hook-a",
                HookSubscription::PrefixStream {
                    stream_name: shared_name.clone(),
                    prefix: String::from("orders.*"),
                },
                None,
            ));
            let hook_b = Arc::new(RecordingStreamHook::new(
                "hook-b",
                HookSubscription::PrefixStream {
                    stream_name: shared_name,
                    prefix: String::from("billing.*"),
                },
                None,
            ));
            let server = Arc::new(
                self.env
                    .build_server(store)
                    .with_stream_hook(hook_a)
                    .with_stream_hook(hook_b),
            );
            let err = server
                .attach_hooks()
                .await
                .err()
                .expect("conflicting prefix on same stream_name must fail");
            self.validation_errors.push(err);
        }

        // Exceeding HookConfig::max_prefix_streams must fail.
        {
            let store = self.env.build_store(None);
            let hook_a = Arc::new(RecordingStreamHook::new(
                "hook-limit-a",
                HookSubscription::PrefixStream {
                    stream_name: StreamName::parse("p-a").expect("stream name"),
                    prefix: String::from("alpha.*"),
                },
                None,
            ));
            let hook_b = Arc::new(RecordingStreamHook::new(
                "hook-limit-b",
                HookSubscription::PrefixStream {
                    stream_name: StreamName::parse("p-b").expect("stream name"),
                    prefix: String::from("beta.*"),
                },
                None,
            ));
            let server = Arc::new(
                self.env
                    .build_server(store)
                    .with_hook_config(HookConfig::default().with_max_prefix_streams(1))
                    .with_stream_hook(hook_a)
                    .with_stream_hook(hook_b),
            );
            let err = server
                .attach_hooks()
                .await
                .err()
                .expect("exceeding max_prefix_streams must fail");
            self.validation_errors.push(err);
        }
    }

    async fn when_attaching_hooks_twice_on_same_server(&mut self) {
        let store = self.env.build_store(None);
        let hook = Arc::new(RecordingStreamHook::new(
            "audit-once",
            HookSubscription::AuditStream,
            None,
        ));
        let server = Arc::new(self.env.build_server(store).with_stream_hook(hook));
        let handle = server
            .attach_hooks()
            .await
            .expect("first attach_hooks succeeds");
        self.duplicate_attach_error = server.attach_hooks().await.err();
        handle.stop();
        self.runtime_handles.push(handle);
    }

    fn then_all_invalid_subscriptions_and_duplicate_attach_are_rejected(&self) {
        assert_eq!(self.validation_errors.len(), 7);
        for err in &self.validation_errors {
            assert!(
                matches!(err, HookError::InvalidSubscription(_)),
                "expected InvalidSubscription, got {err:?}"
            );
        }
        assert!(
            matches!(
                self.duplicate_attach_error,
                Some(HookError::AlreadyAttached)
            ),
            "expected AlreadyAttached, got {:?}",
            self.duplicate_attach_error
        );
    }

    #[allow(clippy::too_many_lines)]
    async fn when_running_full_event_stream_routing_and_resume_flow(&mut self) {
        let hook_config = HookConfig::default();
        let bridge = Arc::new(QuarantineAlertBridge::new(&hook_config));
        let store = self.env.build_store(Some(Arc::clone(&bridge)));

        let audit_vfs = Arc::new(MemoryVfs::new());
        let quarantine_vfs = Arc::new(MemoryVfs::new());
        let orders_vfs = Arc::new(MemoryVfs::new());
        let default_vfs = Arc::new(MemoryVfs::new());

        let orders_stream_name = StreamName::parse("orders-events").expect("stream name");

        let audit_hook = Arc::new(RecordingStreamHook::new(
            "audit-recorder",
            HookSubscription::AuditStream,
            None,
        ));
        let quarantine_hook = Arc::new(RecordingStreamHook::new(
            "quarantine-recorder",
            HookSubscription::QuarantineStream,
            None,
        ));
        let orders_hook = Arc::new(RecordingStreamHook::new(
            "orders-recorder",
            HookSubscription::PrefixStream {
                stream_name: orders_stream_name.clone(),
                prefix: String::from("orders"),
            },
            None,
        ));

        let server =
            Arc::new(
                self.env
                    .build_server(Arc::clone(&store))
                    .with_hook_config(hook_config)
                    .with_default_event_stream_vfs(
                        Arc::clone(&default_vfs) as Arc<dyn DurableStreamVfs>
                    )
                    .with_audit_stream_vfs(Arc::clone(&audit_vfs) as Arc<dyn DurableStreamVfs>)
                    .with_quarantine_stream_vfs(
                        Arc::clone(&quarantine_vfs) as Arc<dyn DurableStreamVfs>
                    )
                    .with_prefix_stream_vfs(
                        orders_stream_name.clone(),
                        Arc::clone(&orders_vfs) as Arc<dyn DurableStreamVfs>,
                    )
                    .with_quarantine_alert_bridge(Arc::clone(&bridge))
                    .with_stream_hook(Arc::clone(&audit_hook) as Arc<dyn StreamEventHook>)
                    .with_stream_hook(Arc::clone(&quarantine_hook) as Arc<dyn StreamEventHook>)
                    .with_stream_hook(Arc::clone(&orders_hook) as Arc<dyn StreamEventHook>),
            );

        // Create and lock root parent tasks before attach_hooks so child promises satisfy lineage rules.
        let now = self.env.now_ms();
        let parent_lease_ms = i64::try_from(DEFAULT_DEADLINE_MS).expect("lease ms");
        let orders_root_created = server
            .create_task(self.env.sign(
                ActorRole::Requester,
                CreateTaskRequest {
                    unique_name: String::from("orders"),
                    root_scope: String::from("orders"),
                    parent: None,
                    parent_fence: None,
                    detached: false,
                    action_name: String::from("root"),
                    version: String::from("1.0.0"),
                    data: PromisePayload::json(json!({ "root": "orders" })),
                    metadata: BTreeMap::new(),
                    start_at: None,
                    deadline: Some(now + DEFAULT_DEADLINE_MS),
                    document: PromiseDocument::None,
                    retry_policy: None,
                    quarantine_policy: None,
                    ancestry_group_id: None,
                    awaiting_trigger: false,
                    scope: None,
                },
            ))
            .await
            .expect("create orders root");
        let orders_root = server
            .lock_task(self.env.sign(
                ActorRole::WorkerA,
                LockTaskRequest {
                    promise_id: orders_root_created.id(),
                    lease_duration_ms: parent_lease_ms,
                },
            ))
            .await
            .expect("lock orders root");
        let orders_root_fence = orders_root.task.as_ref().expect("orders root task").fence;

        let orders_eu_created = server
            .create_task(self.env.sign(
                ActorRole::WorkerA,
                CreateTaskRequest {
                    unique_name: String::from("orders.eu"),
                    root_scope: String::from("orders"),
                    parent: Some(orders_root.id),
                    parent_fence: Some(orders_root_fence),
                    detached: true,
                    action_name: String::from("region"),
                    version: String::from("1.0.0"),
                    data: PromisePayload::json(json!({ "region": "eu" })),
                    metadata: BTreeMap::new(),
                    start_at: None,
                    deadline: Some(now + DEFAULT_DEADLINE_MS),
                    document: PromiseDocument::None,
                    retry_policy: None,
                    quarantine_policy: None,
                    ancestry_group_id: None,
                    awaiting_trigger: false,
                    scope: None,
                },
            ))
            .await
            .expect("create orders.eu parent");
        let orders_eu = server
            .lock_task(self.env.sign(
                ActorRole::WorkerA,
                LockTaskRequest {
                    promise_id: orders_eu_created.id(),
                    lease_duration_ms: parent_lease_ms,
                },
            ))
            .await
            .expect("lock orders.eu parent");
        let orders_eu_fence = orders_eu.task.as_ref().expect("orders.eu task").fence;

        let alt_orders_created = server
            .create_task(self.env.sign(
                ActorRole::Requester,
                CreateTaskRequest {
                    unique_name: String::from("orders2"),
                    root_scope: String::from("orders2"),
                    parent: None,
                    parent_fence: None,
                    detached: false,
                    action_name: String::from("root"),
                    version: String::from("1.0.0"),
                    data: PromisePayload::json(json!({ "root": "orders2" })),
                    metadata: BTreeMap::new(),
                    start_at: None,
                    deadline: Some(now + DEFAULT_DEADLINE_MS),
                    document: PromiseDocument::None,
                    retry_policy: None,
                    quarantine_policy: None,
                    ancestry_group_id: None,
                    awaiting_trigger: false,
                    scope: None,
                },
            ))
            .await
            .expect("create orders2 root");
        let alt_orders = server
            .lock_task(self.env.sign(
                ActorRole::WorkerA,
                LockTaskRequest {
                    promise_id: alt_orders_created.id(),
                    lease_duration_ms: parent_lease_ms,
                },
            ))
            .await
            .expect("lock orders2 root");
        let alt_orders_fence = alt_orders.task.as_ref().expect("orders2 root task").fence;

        let billing_root_created = server
            .create_task(self.env.sign(
                ActorRole::Requester,
                CreateTaskRequest {
                    unique_name: String::from("billing"),
                    root_scope: String::from("billing"),
                    parent: None,
                    parent_fence: None,
                    detached: false,
                    action_name: String::from("root"),
                    version: String::from("1.0.0"),
                    data: PromisePayload::json(json!({ "root": "billing" })),
                    metadata: BTreeMap::new(),
                    start_at: None,
                    deadline: Some(now + DEFAULT_DEADLINE_MS),
                    document: PromiseDocument::None,
                    retry_policy: None,
                    quarantine_policy: None,
                    ancestry_group_id: None,
                    awaiting_trigger: false,
                    scope: None,
                },
            ))
            .await
            .expect("create billing root");
        let billing_root = server
            .lock_task(self.env.sign(
                ActorRole::WorkerA,
                LockTaskRequest {
                    promise_id: billing_root_created.id(),
                    lease_duration_ms: parent_lease_ms,
                },
            ))
            .await
            .expect("lock billing root");
        let billing_root_fence = billing_root.task.as_ref().expect("billing root task").fence;

        let _ = server
            .create_promise(self.env.sign(
                ActorRole::WorkerA,
                CreatePromiseRequest {
                    unique_name: String::from("orders.preattach"),
                    root_scope: String::from("orders"),
                    parent: Some(orders_root.id),
                    parent_fence: Some(orders_root_fence),
                    detached: true,
                    action_name: String::from("charge"),
                    version: Some(String::from("1.0.0")),
                    data: PromisePayload::json(json!({ "stage": "pre" })),
                    metadata: BTreeMap::new(),
                    start_at: None,
                    deadline: Some(now + DEFAULT_DEADLINE_MS),
                    document: PromiseDocument::None,
                    quarantine_policy: None,
                    ancestry_group_id: None,
                    awaiting_trigger: false,
                    scope: None,
                },
            ))
            .await
            .expect("create pre-attach promise");
        let pre_audit = server
            .list_audit_page(AuditStreamFilter::default(), None)
            .await
            .expect("read pre-attach audit watermark");
        self.watermark_seq_before_attach = pre_audit.events.last().map_or(0, |event| event.seq);

        let handle = server.attach_hooks().await.expect("attach hooks");

        // Create matching ("orders.100", "orders.eu::123") and non-matching ("orders2.100", "billing.200") promises.
        for (name, root_scope, parent_id, parent_fence) in [
            ("orders.100", "orders", orders_root.id, orders_root_fence),
            ("orders.eu::123", "orders", orders_eu.id, orders_eu_fence),
            ("orders2.100", "orders2", alt_orders.id, alt_orders_fence),
            (
                "billing.200",
                "billing",
                billing_root.id,
                billing_root_fence,
            ),
        ] {
            self.env.advance_ms(100);
            let now = self.env.now_ms();
            let created = server
                .create_promise(self.env.sign(
                    ActorRole::WorkerA,
                    CreatePromiseRequest {
                        unique_name: name.to_owned(),
                        root_scope: root_scope.to_owned(),
                        parent: Some(parent_id),
                        parent_fence: Some(parent_fence),
                        detached: true,
                        action_name: String::from("charge"),
                        version: Some(String::from("1.0.0")),
                        data: PromisePayload::json(json!({ "name": name })),
                        metadata: BTreeMap::new(),
                        start_at: None,
                        deadline: Some(now + DEFAULT_DEADLINE_MS),
                        document: PromiseDocument::None,
                        quarantine_policy: None,
                        ancestry_group_id: None,
                        awaiting_trigger: false,
                        scope: None,
                    },
                ))
                .await
                .expect("create promise");
            let _ = server
                .settle_promise(self.env.sign(
                    ActorRole::WorkerA,
                    SettlePromiseRequest {
                        promise_id: created.id(),
                        version: String::from("1.0.0"),
                        status: PromiseStatus::Resolved,
                        result: Some(PromisePayload::json(json!({ "ok": true }))),
                    },
                ))
                .await
                .expect("settle promise");
        }

        // Trigger quarantine with failure_threshold = 1 and then observe Err(Quarantined).
        let q_policy = QuarantinePolicy {
            failure_threshold: 1,
            probe_every_n: 100,
            recovery_successes: 1,
            window_ms: Some(300_000),
        };
        let now = self.env.now_ms();
        let q_task = server
            .create_task(self.env.sign(
                ActorRole::WorkerA,
                CreateTaskRequest {
                    unique_name: String::from("billing.q1"),
                    root_scope: String::from("billing"),
                    parent: Some(billing_root.id),
                    parent_fence: Some(billing_root_fence),
                    detached: true,
                    action_name: String::from("flaky_action"),
                    version: String::from("1.0.0"),
                    data: PromisePayload::json(json!({})),
                    metadata: BTreeMap::new(),
                    start_at: None,
                    deadline: Some(now + DEFAULT_DEADLINE_MS),
                    document: PromiseDocument::None,
                    retry_policy: None,
                    quarantine_policy: Some(q_policy),
                    ancestry_group_id: None,
                    awaiting_trigger: false,
                    scope: None,
                },
            ))
            .await
            .expect("create quarantined task 1");
        let locked = server
            .lock_task(self.env.sign(
                ActorRole::WorkerA,
                LockTaskRequest {
                    promise_id: q_task.id(),
                    lease_duration_ms: DEFAULT_LEASE_MS,
                },
            ))
            .await
            .expect("lock task 1");
        let _ = server
            .settle_task(self.env.sign(
                ActorRole::WorkerA,
                SettleTaskRequest {
                    promise_id: q_task.id(),
                    fence: locked.task.as_ref().expect("task").fence,
                    version: String::from("1.0.0"),
                    status: TaskStatus::Failed,
                    result: Some(PromisePayload::text("boom")),
                    retryable: false,
                },
            ))
            .await
            .expect("fail task 1 to trigger quarantine");

        let blocked = server
            .create_task(self.env.sign(
                ActorRole::WorkerA,
                CreateTaskRequest {
                    unique_name: String::from("billing.q2"),
                    root_scope: String::from("billing"),
                    parent: Some(billing_root.id),
                    parent_fence: Some(billing_root_fence),
                    detached: true,
                    action_name: String::from("flaky_action"),
                    version: String::from("1.0.0"),
                    data: PromisePayload::json(json!({})),
                    metadata: BTreeMap::new(),
                    start_at: None,
                    deadline: Some(now + DEFAULT_DEADLINE_MS),
                    document: PromiseDocument::None,
                    retry_policy: None,
                    quarantine_policy: Some(q_policy),
                    ancestry_group_id: None,
                    awaiting_trigger: false,
                    scope: None,
                },
            ))
            .await;
        self.quarantine_rejected_create = matches!(
            blocked,
            Err(PromiseServerError::Store(
                PromiseStoreError::Quarantined { .. }
            ))
        );

        let _ = wait_until(|| {
            orders_hook.events().len() >= 4
                && quarantine_hook.events().len() >= 2
                && audit_hook.events().len() >= 11
        })
        .await;

        handle.stop();

        // Re-attach a new server over the same orders_vfs with the saved offset and verify resume.
        let saved_offset = orders_hook.saved_offset();
        let resumed_orders_hook = Arc::new(RecordingStreamHook::new(
            "orders-resumed",
            HookSubscription::PrefixStream {
                stream_name: orders_stream_name.clone(),
                prefix: String::from("orders"),
            },
            saved_offset,
        ));
        let server2 = Arc::new(
            self.env
                .build_server(Arc::clone(&store))
                .with_prefix_stream_vfs(
                    orders_stream_name,
                    Arc::clone(&orders_vfs) as Arc<dyn DurableStreamVfs>,
                )
                .with_stream_hook(Arc::clone(&resumed_orders_hook) as Arc<dyn StreamEventHook>),
        );
        let handle2 = server2.attach_hooks().await.expect("attach resumed hook");

        self.env.advance_ms(100);
        let now = self.env.now_ms();
        let _ = server2
            .create_promise(self.env.sign(
                ActorRole::WorkerA,
                CreatePromiseRequest {
                    unique_name: String::from("orders.300"),
                    root_scope: String::from("orders"),
                    parent: Some(orders_root.id),
                    parent_fence: Some(orders_root_fence),
                    detached: true,
                    action_name: String::from("charge"),
                    version: Some(String::from("1.0.0")),
                    data: PromisePayload::json(json!({ "resumed": true })),
                    metadata: BTreeMap::new(),
                    start_at: None,
                    deadline: Some(now + DEFAULT_DEADLINE_MS),
                    document: PromiseDocument::None,
                    quarantine_policy: None,
                    ancestry_group_id: None,
                    awaiting_trigger: false,
                    scope: None,
                },
            ))
            .await
            .expect("create post-resume promise");

        let _ = wait_until(|| !resumed_orders_hook.events().is_empty()).await;
        handle2.stop();

        self.audit_hook = Some(audit_hook);
        self.quarantine_hook = Some(quarantine_hook);
        self.orders_hook = Some(orders_hook);
        self.resumed_orders_hook = Some(resumed_orders_hook);
        self.audit_vfs = Some(audit_vfs);
        self.quarantine_vfs = Some(quarantine_vfs);
        self.orders_vfs = Some(orders_vfs);
        self.default_vfs = Some(default_vfs);
    }

    async fn then_event_streams_routed_isolated_vfs_and_resumed_cleanly(&self) {
        assert!(self.quarantine_rejected_create);

        let orders_events = self.orders_hook.as_ref().expect("orders hook").events();
        assert_eq!(orders_events.len(), 4);
        for event in &orders_events {
            match event {
                ServerEvent::PromiseLifecycle(lifecycle) => {
                    assert!(
                        lifecycle.unique_name == "orders.100"
                            || lifecycle.unique_name == "orders.eu::123",
                        "unexpected prefix match: {}",
                        lifecycle.unique_name
                    );
                }
                other => panic!("expected PromiseLifecycle, got {other:?}"),
            }
        }
        assert!(
            self.orders_hook
                .as_ref()
                .expect("orders hook")
                .saved_offset()
                .is_some(),
            "expected StreamEventHook::on_batch to receive and persist next_offset"
        );

        let audit_events = self.audit_hook.as_ref().expect("audit hook").events();
        assert!(audit_events.len() >= 11);
        let mut prev_seq = self.watermark_seq_before_attach;
        for event in &audit_events {
            match event {
                ServerEvent::Audit(audit) => {
                    assert!(
                        audit.seq > prev_seq,
                        "audit seq {} must exceed {}",
                        audit.seq,
                        prev_seq
                    );
                    prev_seq = audit.seq;
                }
                other => panic!("expected Audit event, got {other:?}"),
            }
        }

        let quarantine_events = self
            .quarantine_hook
            .as_ref()
            .expect("quarantine hook")
            .events();
        assert!(
            quarantine_events.len() >= 2,
            "expected quarantine entered + rejected alerts, got {}",
            quarantine_events.len()
        );
        for event in &quarantine_events {
            assert!(matches!(event, ServerEvent::Quarantine(_)));
        }

        // Verify per-stream VFS isolation: each VFS holds only its assigned stream.
        let audit_vfs = self.audit_vfs.as_ref().expect("audit vfs");
        let quarantine_vfs = self.quarantine_vfs.as_ref().expect("quarantine vfs");
        let orders_vfs = self.orders_vfs.as_ref().expect("orders vfs");
        let default_vfs = self.default_vfs.as_ref().expect("default vfs");
        let orders_name = StreamName::parse("orders-events").expect("stream name");

        assert!(audit_vfs
            .meta(&DurableEventStreams::audit_stream_name())
            .await
            .is_ok());
        assert!(quarantine_vfs
            .meta(&DurableEventStreams::quarantine_stream_name())
            .await
            .is_ok());
        assert!(orders_vfs.meta(&orders_name).await.is_ok());
        assert!(default_vfs
            .meta(&DurableEventStreams::audit_stream_name())
            .await
            .is_err());

        // Verify offset resume: resumed hook saw only "orders.300", never earlier events.
        let resumed_events = self
            .resumed_orders_hook
            .as_ref()
            .expect("resumed hook")
            .events();
        assert_eq!(resumed_events.len(), 1);
        match &resumed_events[0] {
            ServerEvent::PromiseLifecycle(lifecycle) => {
                assert_eq!(lifecycle.unique_name, "orders.300");
            }
            other => panic!("expected PromiseLifecycle for orders.300, got {other:?}"),
        }
    }

    async fn when_background_hook_streams_promises_and_prunes_audit_logs(&mut self) {
        let store = self.env.build_store(None);
        let bg_hook = Arc::new(BackgroundAuditPrunerHook::new());
        let server = Arc::new(
            self.env
                .build_server(Arc::clone(&store))
                .with_hook(Arc::clone(&bg_hook) as Arc<dyn ServerHook>),
        );

        for (idx, settle) in [(1, true), (2, false), (3, true)] {
            self.env.advance_ms(500);
            let now = self.env.now_ms();
            let created = server
                .create_promise(self.env.sign(
                    ActorRole::Requester,
                    CreatePromiseRequest {
                        unique_name: format!("bg-item-{idx}"),
                        root_scope: format!("bg-item-{idx}"),
                        parent: None,
                        parent_fence: None,
                        detached: false,
                        action_name: String::from("archive"),
                        version: Some(String::from("1.0.0")),
                        data: PromisePayload::json(json!({ "idx": idx })),
                        metadata: BTreeMap::new(),
                        start_at: None,
                        deadline: Some(now + DEFAULT_DEADLINE_MS),
                        document: PromiseDocument::None,
                        quarantine_policy: None,
                        ancestry_group_id: None,
                        awaiting_trigger: false,
                        scope: None,
                    },
                ))
                .await
                .expect("create bg promise");
            if settle {
                let _ = server
                    .settle_promise(self.env.sign(
                        ActorRole::Requester,
                        SettlePromiseRequest {
                            promise_id: created.id(),
                            version: String::from("1.0.0"),
                            status: PromiseStatus::Resolved,
                            result: Some(PromisePayload::json(json!({ "done": true }))),
                        },
                    ))
                    .await
                    .expect("settle bg promise");
            }
        }

        let handle = server.attach_hooks().await.expect("attach background hook");
        let _ = wait_until(|| bg_hook.is_done()).await;
        handle.stop();

        let remaining = server
            .list_audit_page(AuditStreamFilter::default(), None)
            .await
            .expect("list remaining audit logs");
        self.remaining_audit_after_prune = remaining.events.len();
        self.background_hook = Some(bg_hook);
    }

    fn then_background_hook_streamed_resolved_promises_and_pruned_audit_logs(&self) {
        let hook = self.background_hook.as_ref().expect("background hook");
        assert!(hook.is_done());
        assert_eq!(hook.promise_names(), vec!["bg-item-1", "bg-item-3"]);
        assert_eq!(hook.archived_count(), 5);
        assert_eq!(hook.pruned_count(), 5);
        assert_eq!(self.remaining_audit_after_prune, 0);
    }

    async fn when_mutating_server_with_zero_hooks(&mut self) {
        let store = self.env.build_store(None);
        let default_vfs = Arc::new(MemoryVfs::new());
        let server = Arc::new(
            self.env.build_server(store).with_default_event_stream_vfs(
                Arc::clone(&default_vfs) as Arc<dyn DurableStreamVfs>
            ),
        );

        let now = self.env.now_ms();
        let created = server
            .create_promise(self.env.sign(
                ActorRole::Requester,
                CreatePromiseRequest {
                    unique_name: String::from("zero-overhead-1"),
                    root_scope: String::from("zero-overhead-1"),
                    parent: None,
                    parent_fence: None,
                    detached: false,
                    action_name: String::from("noop"),
                    version: Some(String::from("1.0.0")),
                    data: PromisePayload::json(json!({})),
                    metadata: BTreeMap::new(),
                    start_at: None,
                    deadline: Some(now + DEFAULT_DEADLINE_MS),
                    document: PromiseDocument::None,
                    quarantine_policy: None,
                    ancestry_group_id: None,
                    awaiting_trigger: false,
                    scope: None,
                },
            ))
            .await
            .expect("create promise without hooks");
        let _ = server
            .settle_promise(self.env.sign(
                ActorRole::Requester,
                SettlePromiseRequest {
                    promise_id: created.id(),
                    version: String::from("1.0.0"),
                    status: PromiseStatus::Resolved,
                    result: None,
                },
            ))
            .await
            .expect("settle promise without hooks");

        let audit_exists = default_vfs
            .meta(&DurableEventStreams::audit_stream_name())
            .await
            .is_ok();
        let quarantine_exists = default_vfs
            .meta(&DurableEventStreams::quarantine_stream_name())
            .await
            .is_ok();
        self.zero_overhead_streams_created = audit_exists || quarantine_exists;
    }

    fn then_no_event_streams_were_created(&self) {
        assert!(!self.zero_overhead_streams_created);
    }

    async fn create_quarantined_action_for_stream_test(
        &self,
        server: &PromiseServer<MemoryPromiseStore>,
        root_id: foundation_core::durable::promises::shared::PromiseId,
        root_fence: u64,
        idx: usize,
        action: &str,
        q_policy: QuarantinePolicy,
    ) {
        let now = self.env.now_ms();
        let task = server
            .create_task(self.env.sign(
                ActorRole::WorkerA,
                CreateTaskRequest {
                    unique_name: format!("q_stream_root.item_{idx}"),
                    root_scope: String::from("q_stream_root"),
                    parent: Some(root_id),
                    parent_fence: Some(root_fence),
                    detached: true,
                    action_name: action.to_owned(),
                    version: String::from("1.0.0"),
                    data: PromisePayload::json(json!({})),
                    metadata: BTreeMap::new(),
                    start_at: None,
                    deadline: Some(now + DEFAULT_DEADLINE_MS),
                    document: PromiseDocument::None,
                    retry_policy: None,
                    quarantine_policy: Some(q_policy),
                    ancestry_group_id: None,
                    awaiting_trigger: false,
                    scope: None,
                },
            ))
            .await
            .expect("create q child");
        let locked = server
            .lock_task(self.env.sign(
                ActorRole::WorkerA,
                LockTaskRequest {
                    promise_id: task.id(),
                    lease_duration_ms: DEFAULT_LEASE_MS,
                },
            ))
            .await
            .expect("lock q child");
        let _ = server
            .settle_task(self.env.sign(
                ActorRole::WorkerA,
                SettleTaskRequest {
                    promise_id: task.id(),
                    fence: locked.task.as_ref().expect("task").fence,
                    version: String::from("1.0.0"),
                    status: TaskStatus::Failed,
                    result: Some(PromisePayload::text("boom")),
                    retryable: false,
                },
            ))
            .await
            .expect("fail q child");
    }

    async fn when_hook_streams_quarantines_across_multiple_pages(&mut self) {
        let config = PromiseConfig::default().with_max_quarantine_page_size(2);
        let store = Arc::new(MemoryPromiseStore::new(
            &self.env.ctx,
            Arc::clone(&self.env.verifier)
                as Arc<dyn foundation_compact::crypto::SignatureVerifier>,
            config,
        ));
        let hook = Arc::new(QuarantineSnapshotHook::new());
        let server = Arc::new(
            self.env
                .build_server(Arc::clone(&store))
                .with_hook(Arc::clone(&hook) as Arc<dyn ServerHook>),
        );

        let now = self.env.now_ms();
        let root_created = server
            .create_task(self.env.sign(
                ActorRole::Requester,
                CreateTaskRequest {
                    unique_name: String::from("q_stream_root"),
                    root_scope: String::from("q_stream_root"),
                    parent: None,
                    parent_fence: None,
                    detached: false,
                    action_name: String::from("root"),
                    version: String::from("1.0.0"),
                    data: PromisePayload::json(json!({})),
                    metadata: BTreeMap::new(),
                    start_at: None,
                    deadline: Some(now + DEFAULT_DEADLINE_MS),
                    document: PromiseDocument::None,
                    retry_policy: None,
                    quarantine_policy: None,
                    ancestry_group_id: None,
                    awaiting_trigger: false,
                    scope: None,
                },
            ))
            .await
            .expect("create q_stream_root");
        let root = server
            .lock_task(self.env.sign(
                ActorRole::WorkerA,
                LockTaskRequest {
                    promise_id: root_created.id(),
                    lease_duration_ms: i64::try_from(DEFAULT_DEADLINE_MS).expect("lease ms"),
                },
            ))
            .await
            .expect("lock q_stream_root");
        let root_fence = root.task.as_ref().expect("root task").fence;

        let q_policy = QuarantinePolicy {
            failure_threshold: 1,
            probe_every_n: 5,
            recovery_successes: 1,
            window_ms: None,
        };
        let actions = [
            "action_epsilon",
            "action_alpha",
            "action_delta",
            "action_cleared",
            "action_beta",
            "action_gamma",
        ];
        for (idx, action) in actions.into_iter().enumerate() {
            self.create_quarantined_action_for_stream_test(
                &server, root.id, root_fence, idx, action, q_policy,
            )
            .await;
        }

        let _ = server
            .clear_quarantine(self.env.sign(
                ActorRole::Requester,
                ClearQuarantineRequest {
                    action_name: String::from("action_cleared"),
                    version: String::from("1.0.0"),
                    scope_key: String::from("q_stream_root"),
                },
            ))
            .await
            .expect("clear action_cleared");

        let handle = server
            .attach_hooks()
            .await
            .expect("attach quarantine snapshot hook");
        let _ = wait_until(|| hook.is_done()).await;
        handle.stop();
        self.quarantine_snapshot_hook = Some(hook);
    }

    fn then_hook_streamed_all_quarantined_records_in_order(&self) {
        let hook = self
            .quarantine_snapshot_hook
            .as_ref()
            .expect("quarantine snapshot hook");
        assert!(hook.is_done());

        let all_actions: Vec<String> = hook
            .all_quarantined()
            .into_iter()
            .map(|r| r.action_name)
            .collect();
        assert_eq!(
            all_actions,
            vec![
                "action_alpha",
                "action_beta",
                "action_delta",
                "action_epsilon",
                "action_gamma",
            ]
        );

        let limited_actions: Vec<String> = hook
            .limited_quarantined()
            .into_iter()
            .map(|r| r.action_name)
            .collect();
        assert_eq!(
            limited_actions,
            vec!["action_alpha", "action_beta", "action_delta"]
        );
        assert!(hook.invalid_cursor_error().is_some());
    }
}

struct HooksAndEventStreamsFixture {
    dsl: HooksAndEventStreamsDsl,
}

impl AsyncFixture for HooksAndEventStreamsFixture {
    type ProtocolDriver = HooksAndEventStreamsDsl;

    fn setup() -> impl Future<Output = Self> {
        core::future::ready(Self {
            dsl: HooksAndEventStreamsDsl::new(),
        })
    }

    fn protocol_driver(&mut self) -> &mut Self::ProtocolDriver {
        &mut self.dsl
    }

    fn shutdown(self) -> impl Future<Output = ()> {
        core::future::ready(())
    }
}

struct HooksAndEventStreamsSpec<'a> {
    dsl: &'a mut HooksAndEventStreamsDsl,
}

impl Deref for HooksAndEventStreamsSpec<'_> {
    type Target = HooksAndEventStreamsDsl;

    fn deref(&self) -> &Self::Target {
        self.dsl
    }
}

impl DerefMut for HooksAndEventStreamsSpec<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.dsl
    }
}

#[specification(tests = hooks_and_event_streams_cases, async_fixture)]
impl<'a> HooksAndEventStreamsSpec<'a> {
    pub(crate) fn new(fixture: &'a mut HooksAndEventStreamsFixture) -> Self {
        Self {
            dsl: &mut fixture.dsl,
        }
    }

    #[scenario]
    #[valtron::test]
    pub async fn rejects_invalid_prefix_subscriptions_and_duplicate_attach(&mut self) {
        self.when_attaching_invalid_subscriptions().await;
        self.when_attaching_hooks_twice_on_same_server().await;
        self.then_all_invalid_subscriptions_and_duplicate_attach_are_rejected();
    }

    #[scenario]
    #[valtron::test]
    pub async fn routes_prefix_audit_and_quarantine_events_with_per_stream_vfs_and_resume(
        &mut self,
    ) {
        Box::pin(self.when_running_full_event_stream_routing_and_resume_flow()).await;
        self.then_event_streams_routed_isolated_vfs_and_resumed_cleanly()
            .await;
    }

    #[scenario]
    #[valtron::test]
    pub async fn background_only_hook_streams_promises_and_prunes_audit_logs(&mut self) {
        self.when_background_hook_streams_promises_and_prunes_audit_logs()
            .await;
        self.then_background_hook_streamed_resolved_promises_and_pruned_audit_logs();
    }

    #[scenario]
    #[valtron::test]
    pub async fn zero_overhead_when_no_hooks_are_attached(&mut self) {
        self.when_mutating_server_with_zero_hooks().await;
        self.then_no_event_streams_were_created();
    }

    #[scenario]
    #[valtron::test]
    pub async fn hook_streams_all_latest_quarantined_records_across_pages(&mut self) {
        self.when_hook_streams_quarantines_across_multiple_pages()
            .await;
        self.then_hook_streamed_all_quarantined_records_in_order();
    }
}

hooks_and_event_streams_cases!(memory_vfs_hooks, HooksAndEventStreamsFixture);
