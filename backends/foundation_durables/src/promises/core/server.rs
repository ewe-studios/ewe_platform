//! Authoritative [`PromiseServer`] wrapping any [`PromiseStore`].

use crate::promises::core::config::{
    PromiseServerConfig, PromiseServerError, RegisterWorkerPayload, WorkerRegistration,
};
use crate::promises::hooks::driver::{drain_quarantine_bridge, json_content_type};
use crate::promises::hooks::handle::PromiseServerHandleBackend;
use crate::promises::hooks::{
    DurableEventStreams, HookConfig, HookError, HookRuntimeHandle, HookSignal, PrefixRouter,
    PromiseLifecycleEvent, PromiseServerHandle, QuarantineAlertBridge, ServerEvent, ServerHook,
    ServerHookContext, StreamEventHook,
};
#[cfg(feature = "multi")]
use crate::promises::hooks::{QuarantineAlertDrainer, StreamEventHookDriver};
use foundation_compact::crypto::SignatureVerifier;
use foundation_context::Ctx;
use foundation_core::durable::promises::shared::{
    AncestrySnapshot, AuditDeleteFilter, AuditEventPage, AuditEventQuery, AuditStreamFilter,
    CancelPromiseRequest, ClearQuarantineRequest, CreateOutcome, CreatePromiseRequest,
    CreateScheduleOutcome, CreateScheduleRequest, CreateTaskRequest, DeadLetterPage,
    DeadLetterQuery, DeleteScheduleRequest, LockTaskRequest, OperationalMetrics,
    OperationalMetricsQuery, PauseScheduleRequest, Promise, PromiseId, PromisePage, PromiseStore,
    PromiseStoreError, PromiseStreamFilter, QuarantineListQuery, QuarantinePage, QuarantineRecord,
    ReleaseLockRequest, RenewLeaseRequest, ResumeScheduleRequest, Schedule, ScheduleId,
    ScheduleListQuery, SchedulePage, SettlePromiseRequest, SettleTaskRequest, SignedRequest,
    TaskStatus, TickSchedulesReport, TriggerOutcome, TriggerPromiseRequest, UpdateDocumentRequest,
};
use foundation_core::durable::streams::shared::{
    AppendRequest, Chunk, CreateSpec, DurableService, DurableStream, DurableStreamVfs, MemoryVfs,
    StreamName,
};
use futures::future::BoxFuture;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

type WorkerKey = (String, Vec<u8>);

/// Asynchronous wakeup hook called when [`PromiseServer::create_task`] enqueues a new pending task.
pub trait WorkerNotifier: Send + Sync + 'static {
    /// Sends a best-effort wakeup notification to `notify_endpoint` for `promise_id`.
    fn notify_task_ready<'a>(
        &'a self,
        notify_endpoint: &'a str,
        promise_id: PromiseId,
    ) -> BoxFuture<'a, ()>;
}

struct AttachedHooksRuntime {
    streams: DurableEventStreams,
    router: Arc<PrefixRouter>,
    audit_pump_lock: futures::lock::Mutex<u64>,
    quarantine_drain_lock: Arc<futures::lock::Mutex<()>>,
    quarantine_bridge: Option<Arc<QuarantineAlertBridge>>,
}

struct AttachResetGuard<'a> {
    flag: &'a AtomicBool,
    armed: bool,
}

impl Drop for AttachResetGuard<'_> {
    fn drop(&mut self) {
        if self.armed {
            self.flag.store(false, Ordering::Release);
        }
    }
}

/// Authoritative, WebAssembly-safe durable promise server core.
pub struct PromiseServer<S: PromiseStore> {
    store: Arc<S>,
    ctx: Ctx,
    verifier: Arc<dyn SignatureVerifier>,
    config: PromiseServerConfig,
    workers: Mutex<BTreeMap<WorkerKey, WorkerRegistration>>,
    notifier: Option<Arc<dyn WorkerNotifier>>,
    notify_cursor: AtomicUsize,
    hook_config: HookConfig,
    default_event_stream_vfs: Option<Arc<dyn DurableStreamVfs>>,
    audit_stream_vfs: Option<Arc<dyn DurableStreamVfs>>,
    quarantine_stream_vfs: Option<Arc<dyn DurableStreamVfs>>,
    prefix_stream_vfs: BTreeMap<StreamName, Arc<dyn DurableStreamVfs>>,
    quarantine_alert_bridge: Option<Arc<QuarantineAlertBridge>>,
    registered_hooks: Vec<Arc<dyn ServerHook>>,
    registered_stream_hooks: Vec<Arc<dyn StreamEventHook>>,
    attaching_hooks: AtomicBool,
    attached_hooks: OnceLock<Arc<AttachedHooksRuntime>>,
}

impl<S: PromiseStore> PromiseServer<S> {
    /// Builds a new [`PromiseServer`] over `store`, `ctx`, `verifier`, and `config`.
    #[must_use]
    pub fn new(
        store: Arc<S>,
        ctx: Ctx,
        verifier: Arc<dyn SignatureVerifier>,
        config: PromiseServerConfig,
    ) -> Self {
        Self {
            store,
            ctx,
            verifier,
            config,
            workers: Mutex::new(BTreeMap::new()),
            notifier: None,
            notify_cursor: AtomicUsize::new(0),
            hook_config: HookConfig::default(),
            default_event_stream_vfs: None,
            audit_stream_vfs: None,
            quarantine_stream_vfs: None,
            prefix_stream_vfs: BTreeMap::new(),
            quarantine_alert_bridge: None,
            registered_hooks: Vec::new(),
            registered_stream_hooks: Vec::new(),
            attaching_hooks: AtomicBool::new(false),
            attached_hooks: OnceLock::new(),
        }
    }

    /// Attaches an optional [`WorkerNotifier`] for server-push task wakeup notifications.
    #[must_use]
    pub fn with_notifier(mut self, notifier: Arc<dyn WorkerNotifier>) -> Self {
        self.notifier = Some(notifier);
        self
    }

    /// Configures hook queue, batch, and prefix-stream limits.
    #[must_use]
    pub const fn with_hook_config(mut self, config: HookConfig) -> Self {
        self.hook_config = config;
        self
    }

    /// Sets the default [`DurableStreamVfs`] used for event streams without a specific override.
    #[must_use]
    pub fn with_default_event_stream_vfs(mut self, vfs: Arc<dyn DurableStreamVfs>) -> Self {
        self.default_event_stream_vfs = Some(vfs);
        self
    }

    /// Sets the [`DurableStreamVfs`] override for the `"audit"` durable event stream.
    #[must_use]
    pub fn with_audit_stream_vfs(mut self, vfs: Arc<dyn DurableStreamVfs>) -> Self {
        self.audit_stream_vfs = Some(vfs);
        self
    }

    /// Sets the [`DurableStreamVfs`] override for the `"quarantine"` durable event stream.
    #[must_use]
    pub fn with_quarantine_stream_vfs(mut self, vfs: Arc<dyn DurableStreamVfs>) -> Self {
        self.quarantine_stream_vfs = Some(vfs);
        self
    }

    /// Sets a [`DurableStreamVfs`] override for one named prefix durable event stream.
    #[must_use]
    pub fn with_prefix_stream_vfs(
        mut self,
        stream_name: StreamName,
        vfs: Arc<dyn DurableStreamVfs>,
    ) -> Self {
        self.prefix_stream_vfs.insert(stream_name, vfs);
        self
    }

    /// Wires a shared [`QuarantineAlertBridge`] so store quarantine alerts flow into the `"quarantine"` stream.
    #[must_use]
    pub fn with_quarantine_alert_bridge(mut self, bridge: Arc<QuarantineAlertBridge>) -> Self {
        self.quarantine_alert_bridge = Some(bridge);
        self
    }

    /// Registers a low-level [`ServerHook`] to attach when [`PromiseServer::attach_hooks`] runs.
    #[must_use]
    pub fn with_hook(mut self, hook: Arc<dyn ServerHook>) -> Self {
        self.registered_hooks.push(hook);
        self
    }

    /// Registers a stream-driven [`StreamEventHook`] to attach when [`PromiseServer::attach_hooks`] runs.
    #[must_use]
    pub fn with_stream_hook(mut self, hook: Arc<dyn StreamEventHook>) -> Self {
        self.registered_stream_hooks.push(hook);
        self
    }

    /// Returns the active [`HookConfig`].
    #[must_use]
    pub const fn hook_config(&self) -> &HookConfig {
        &self.hook_config
    }

    /// Returns a shared reference to the underlying [`PromiseStore`].
    #[must_use]
    pub const fn store(&self) -> &Arc<S> {
        &self.store
    }

    /// Returns a shared reference to the injected [`Ctx`].
    #[must_use]
    pub const fn ctx(&self) -> &Ctx {
        &self.ctx
    }

    /// Returns the active [`PromiseServerConfig`].
    #[must_use]
    pub const fn config(&self) -> &PromiseServerConfig {
        &self.config
    }

    fn now_ms(&self) -> Result<u64, PromiseServerError> {
        let millis = foundation_compact::time::unix_millis(self.ctx.clock().wall_now());
        u64::try_from(millis)
            .map_err(|_| PromiseServerError::Store(PromiseStoreError::MissingContext))
    }

    fn prune_expired_locked(workers: &mut BTreeMap<WorkerKey, WorkerRegistration>, now_ms: u64) {
        workers.retain(|_, reg| reg.expires_at_ms > now_ms);
    }

    fn has_active_hooks(&self) -> bool {
        self.attached_hooks.get().is_some()
    }

    async fn emit_prefix_lifecycle_event(
        &self,
        runtime: &AttachedHooksRuntime,
        event: &foundation_core::durable::promises::shared::PromiseAuditEvent,
        content_type: &foundation_core::durable::streams::shared::ContentType,
    ) {
        let Ok(Some(promise)) = self.store.get_by_id(event.promise_id).await else {
            return;
        };
        let matched = runtime.router.matching_streams(&promise.unique_name);
        if matched.is_empty() {
            return;
        }
        let lifecycle = PromiseLifecycleEvent {
            seq: event.seq,
            event_type: event.event_type,
            promise_id: event.promise_id,
            unique_name: promise.unique_name,
            root_scope: promise.root_scope,
            action_name: promise.action_name,
            version: promise.version,
            status: promise.status,
            ancestry_group_id: promise.ancestry_group_id,
            occurred_at: event.occurred_at,
        };
        let Ok(bytes) = serde_json::to_vec(&ServerEvent::PromiseLifecycle(lifecycle)) else {
            return;
        };
        for stream_name in matched {
            if let Some(service) = runtime.streams.service_for(&stream_name) {
                let req = AppendRequest {
                    chunk: Chunk::new(bytes.clone()),
                    content_type: Some(content_type.clone()),
                    stream_seq: None,
                    producer: None,
                    close: false,
                };
                if service.append(&stream_name, req).await.is_ok() {
                    runtime.router.notify_prefix(&stream_name);
                }
            }
        }
    }

    async fn pump_hooks_after_mutation(&self) {
        let Some(runtime) = self.attached_hooks.get() else {
            return;
        };

        if runtime.router.has_quarantine_subscribers() {
            if let (Some(bridge), Some(service)) = (
                runtime.quarantine_bridge.as_ref(),
                runtime
                    .streams
                    .service_for(&DurableEventStreams::quarantine_stream_name()),
            ) {
                drain_quarantine_bridge(
                    bridge,
                    &service,
                    &runtime.router,
                    &runtime.quarantine_drain_lock,
                )
                .await;
            }
        }

        let need_audit = runtime.router.has_audit_subscribers();
        let need_prefix = runtime.router.has_prefix_streams();
        if !need_audit && !need_prefix {
            return;
        }

        let mut last_seq = runtime.audit_pump_lock.lock().await;
        let audit_name = DurableEventStreams::audit_stream_name();
        let audit_service = if need_audit {
            runtime.streams.service_for(&audit_name)
        } else {
            None
        };
        let content_type = json_content_type();
        let mut after_seq = Some(*last_seq);

        loop {
            let Ok(page) = self
                .store
                .list_audit_page(AuditStreamFilter::default(), after_seq)
                .await
            else {
                break;
            };
            if page.events.is_empty() {
                break;
            }
            for event in page.events {
                if let Some(service) = &audit_service {
                    if let Ok(bytes) = serde_json::to_vec(&ServerEvent::Audit(event.clone())) {
                        let req = AppendRequest {
                            chunk: Chunk::new(bytes),
                            content_type: Some(content_type.clone()),
                            stream_seq: None,
                            producer: None,
                            close: false,
                        };
                        if service.append(&audit_name, req).await.is_ok() {
                            runtime.router.notify_audit();
                        }
                    }
                }
                if need_prefix {
                    self.emit_prefix_lifecycle_event(runtime, &event, &content_type)
                        .await;
                }
                *last_seq = event.seq;
            }
            if page.next_after_seq.is_none() {
                break;
            }
            after_seq = page.next_after_seq;
        }
    }

    /// Creates a taskless promise idempotently from a signed request.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when verification or storage fails.
    pub async fn create_promise(
        &self,
        req: SignedRequest<CreatePromiseRequest>,
    ) -> Result<CreateOutcome, PromiseServerError> {
        let result = self
            .store
            .create_promise(req)
            .await
            .map_err(PromiseServerError::from);
        if self.has_active_hooks() {
            self.pump_hooks_after_mutation().await;
        }
        result
    }

    /// Atomically creates a task-backed promise idempotently from a signed request.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when verification, capability gating, or storage fails.
    pub async fn create_task(
        &self,
        req: SignedRequest<CreateTaskRequest>,
    ) -> Result<CreateOutcome, PromiseServerError> {
        if self.config.require_registered_action {
            req.verify(self.verifier.as_ref())?;
            let now_ms = self.now_ms()?;
            let has_worker = {
                let mut workers = self.workers.lock().unwrap_or_else(PoisonError::into_inner);
                Self::prune_expired_locked(&mut workers, now_ms);
                workers.values().any(|reg| {
                    reg.capabilities.iter().any(|(action, version)| {
                        action == &req.payload.action_name && version == &req.payload.version
                    })
                })
            };
            if !has_worker {
                return Err(PromiseServerError::UnregisteredAction {
                    action_name: req.payload.action_name,
                    version: req.payload.version,
                });
            }
        }
        let action_name = req.payload.action_name.clone();
        let version = req.payload.version.clone();
        let outcome = match self
            .store
            .create_task(req)
            .await
            .map_err(PromiseServerError::from)
        {
            Ok(outcome) => outcome,
            Err(err) => {
                if self.has_active_hooks() {
                    self.pump_hooks_after_mutation().await;
                }
                return Err(err);
            }
        };
        if self.has_active_hooks() {
            self.pump_hooks_after_mutation().await;
        }
        let is_delayed = outcome
            .promise()
            .start_at
            .is_some_and(|start_at| self.now_ms().is_ok_and(|now| start_at > now));
        let is_gated = outcome.promise().awaiting_trigger
            && outcome
                .promise()
                .start_at
                .is_none_or(|start_at| self.now_ms().is_ok_and(|now| start_at > now));
        if outcome.is_created() && !is_delayed && !is_gated {
            if let Some(notifier) = &self.notifier {
                let endpoint = self.pick_notify_endpoint(&action_name, &version);
                if let Some(endpoint) = endpoint {
                    notifier.notify_task_ready(&endpoint, outcome.id()).await;
                }
            }
        }
        Ok(outcome)
    }

    fn pick_notify_endpoint(&self, action_name: &str, version: &str) -> Option<String> {
        let now_ms = self.now_ms().ok()?;
        let mut workers = self.workers.lock().unwrap_or_else(PoisonError::into_inner);
        Self::prune_expired_locked(&mut workers, now_ms);
        let endpoints: Vec<String> = workers
            .values()
            .filter(|reg| {
                reg.capabilities
                    .iter()
                    .any(|(action, ver)| action == action_name && ver == version)
            })
            .filter_map(|reg| reg.notify_endpoint.clone())
            .collect();
        if endpoints.is_empty() {
            return None;
        }
        let idx = self.notify_cursor.fetch_add(1, Ordering::Relaxed) % endpoints.len();
        endpoints.into_iter().nth(idx)
    }

    /// Reads one promise by deterministic [`PromiseId`].
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when storage fails.
    pub async fn get_by_id(&self, id: PromiseId) -> Result<Option<Promise>, PromiseServerError> {
        self.store
            .get_by_id(id)
            .await
            .map_err(PromiseServerError::from)
    }

    /// Reads one promise by `unique_name`.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when storage fails.
    pub async fn get_by_name(
        &self,
        unique_name: &str,
    ) -> Result<Option<Promise>, PromiseServerError> {
        self.store
            .get_by_name(unique_name)
            .await
            .map_err(PromiseServerError::from)
    }

    /// Claims a `Pending` or `Unlocked` task exclusively for the signed worker.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when verification or storage fails.
    pub async fn lock_task(
        &self,
        req: SignedRequest<LockTaskRequest>,
    ) -> Result<Promise, PromiseServerError> {
        let result = self
            .store
            .lock_task(req)
            .await
            .map_err(PromiseServerError::from);
        if self.has_active_hooks() {
            self.pump_hooks_after_mutation().await;
        }
        result
    }

    /// Renews the active lease of a locked task for the owning worker.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when verification or storage fails.
    pub async fn renew_lease(
        &self,
        req: SignedRequest<RenewLeaseRequest>,
    ) -> Result<Promise, PromiseServerError> {
        let result = self
            .store
            .renew_lease(req)
            .await
            .map_err(PromiseServerError::from);
        if self.has_active_hooks() {
            self.pump_hooks_after_mutation().await;
        }
        result
    }

    /// Voluntarily releases the active lock held by the owning worker.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when verification or storage fails.
    pub async fn release_lock(
        &self,
        req: SignedRequest<ReleaseLockRequest>,
    ) -> Result<Promise, PromiseServerError> {
        let result = self
            .store
            .release_lock(req)
            .await
            .map_err(PromiseServerError::from);
        if self.has_active_hooks() {
            self.pump_hooks_after_mutation().await;
        }
        result
    }

    /// Runs server-clock lease expiry for one promise identifier.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when storage fails.
    pub async fn expire_lease(&self, id: PromiseId) -> Result<Promise, PromiseServerError> {
        let result = self
            .store
            .expire_lease(id)
            .await
            .map_err(PromiseServerError::from);
        if self.has_active_hooks() {
            self.pump_hooks_after_mutation().await;
        }
        result
    }

    /// Settles a taskless promise into `Resolved` or `RejectedFailed`.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when verification or storage fails.
    pub async fn settle_promise(
        &self,
        req: SignedRequest<SettlePromiseRequest>,
    ) -> Result<Promise, PromiseServerError> {
        let result = self
            .store
            .settle_promise(req)
            .await
            .map_err(PromiseServerError::from);
        if self.has_active_hooks() {
            self.pump_hooks_after_mutation().await;
        }
        result
    }

    /// Atomically settles a locked task and its linked promise.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when verification or storage fails.
    pub async fn settle_task(
        &self,
        req: SignedRequest<SettleTaskRequest>,
    ) -> Result<Promise, PromiseServerError> {
        let result = self
            .store
            .settle_task(req)
            .await
            .map_err(PromiseServerError::from);
        if self.has_active_hooks() {
            self.pump_hooks_after_mutation().await;
        }
        result
    }

    /// Cancels a promise and cascades to pending descendants.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when verification or storage fails.
    pub async fn cancel(
        &self,
        req: SignedRequest<CancelPromiseRequest>,
    ) -> Result<Promise, PromiseServerError> {
        let result = self
            .store
            .cancel(req)
            .await
            .map_err(PromiseServerError::from);
        if self.has_active_hooks() {
            self.pump_hooks_after_mutation().await;
        }
        result
    }

    /// Runs server-clock deadline expiry for one promise identifier.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when storage fails.
    pub async fn expire_deadline(&self, id: PromiseId) -> Result<Promise, PromiseServerError> {
        let result = self
            .store
            .expire_deadline(id)
            .await
            .map_err(PromiseServerError::from);
        if self.has_active_hooks() {
            self.pump_hooks_after_mutation().await;
        }
        result
    }

    /// Updates or clears the attached document on a pending promise.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when verification or storage fails.
    pub async fn update_document(
        &self,
        req: SignedRequest<UpdateDocumentRequest>,
    ) -> Result<Promise, PromiseServerError> {
        let result = self
            .store
            .update_document(req)
            .await
            .map_err(PromiseServerError::from);
        if self.has_active_hooks() {
            self.pump_hooks_after_mutation().await;
        }
        result
    }

    /// Lists append-only audit events matching `query` in strict ascending `seq` order.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when storage fails.
    pub async fn list_audit_events(
        &self,
        query: AuditEventQuery,
    ) -> Result<AuditEventPage, PromiseServerError> {
        self.store
            .list_audit_events(query)
            .await
            .map_err(PromiseServerError::from)
    }

    /// Registers a signed worker and its `(action_name, version)` capabilities with a TTL lease.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when verification or capacity checks fail.
    #[allow(clippy::unused_async, clippy::unused_async_trait_impl)]
    pub async fn register_worker(
        &self,
        req: SignedRequest<RegisterWorkerPayload>,
    ) -> Result<WorkerRegistration, PromiseServerError> {
        self.register_worker_with_endpoint(req, None).await
    }

    /// Registers a signed worker with an optional server-push wakeup endpoint.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when verification or capacity checks fail.
    #[allow(clippy::unused_async, clippy::unused_async_trait_impl)]
    pub async fn register_worker_with_endpoint(
        &self,
        req: SignedRequest<RegisterWorkerPayload>,
        notify_endpoint: Option<String>,
    ) -> Result<WorkerRegistration, PromiseServerError> {
        req.verify(self.verifier.as_ref())?;
        if req.payload.worker_id.trim().is_empty() {
            return Err(PromiseServerError::InvalidRequest(String::from(
                "worker_id must not be empty",
            )));
        }
        if req.payload.capabilities.len() > self.config.max_capabilities_per_worker {
            return Err(PromiseServerError::WorkerLimitExceeded);
        }
        let requested_ttl = req
            .payload
            .ttl_ms
            .unwrap_or(self.config.worker_capability_ttl_ms);
        if requested_ttl == 0 {
            return Err(PromiseServerError::InvalidRequest(String::from(
                "worker registration ttl_ms must be greater than zero",
            )));
        }
        let effective_ttl = requested_ttl.min(self.config.worker_capability_ttl_ms);
        let now_ms = self.now_ms()?;
        let registration = WorkerRegistration {
            worker_id: req.payload.worker_id,
            actor_public_key: req.actor,
            capabilities: req.payload.capabilities,
            registered_at_ms: now_ms,
            expires_at_ms: now_ms.saturating_add(effective_ttl),
            notify_endpoint: notify_endpoint.filter(|ep| !ep.trim().is_empty()),
        };
        let key = (
            registration.worker_id.clone(),
            registration.actor_public_key.as_bytes().to_vec(),
        );
        let mut workers = self.workers.lock().unwrap_or_else(PoisonError::into_inner);
        Self::prune_expired_locked(&mut workers, now_ms);
        if !workers.contains_key(&key) && workers.len() >= self.config.max_workers {
            return Err(PromiseServerError::WorkerLimitExceeded);
        }
        workers.insert(key, registration.clone());
        Ok(registration)
    }

    /// Lists active non-expired worker registrations.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when the clock context is unavailable.
    #[allow(clippy::unused_async, clippy::unused_async_trait_impl)]
    pub async fn list_worker_capabilities(
        &self,
    ) -> Result<Vec<WorkerRegistration>, PromiseServerError> {
        let now_ms = self.now_ms()?;
        let mut workers = self.workers.lock().unwrap_or_else(PoisonError::into_inner);
        Self::prune_expired_locked(&mut workers, now_ms);
        Ok(workers.values().cloned().collect())
    }

    /// Returns one claimable pending or unlocked task matching one of `capabilities`.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when storage fails.
    pub async fn poll_pending_task(
        &self,
        capabilities: &[(String, String)],
    ) -> Result<Option<Promise>, PromiseServerError> {
        if let Ok(now_ms) = self.now_ms() {
            let mut workers = self.workers.lock().unwrap_or_else(PoisonError::into_inner);
            Self::prune_expired_locked(&mut workers, now_ms);
        }
        self.store
            .poll_pending_task(capabilities)
            .await
            .map_err(PromiseServerError::from)
    }

    /// Waits for `id` to reach a terminal state and returns the settled [`Promise`].
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when storage fails.
    pub async fn watch_promise(&self, id: PromiseId) -> Result<Promise, PromiseServerError> {
        self.store
            .wait_settled(id)
            .await
            .map_err(PromiseServerError::from)
    }

    /// Creates a recurring cron schedule idempotently from a signed request.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when verification or storage fails.
    pub async fn create_schedule(
        &self,
        req: SignedRequest<CreateScheduleRequest>,
    ) -> Result<CreateScheduleOutcome, PromiseServerError> {
        self.store
            .create_schedule(req)
            .await
            .map_err(PromiseServerError::from)
    }

    /// Reads one schedule by deterministic [`ScheduleId`].
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when storage fails.
    pub async fn get_schedule_by_id(
        &self,
        id: ScheduleId,
    ) -> Result<Option<Schedule>, PromiseServerError> {
        self.store
            .get_schedule_by_id(id)
            .await
            .map_err(PromiseServerError::from)
    }

    /// Reads one schedule by `unique_name` (case-insensitive).
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when storage fails.
    pub async fn get_schedule_by_name(
        &self,
        unique_name: &str,
    ) -> Result<Option<Schedule>, PromiseServerError> {
        self.store
            .get_schedule_by_name(unique_name)
            .await
            .map_err(PromiseServerError::from)
    }

    /// Pauses an active schedule owned by the signed requester.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when verification or storage fails.
    pub async fn pause_schedule(
        &self,
        req: SignedRequest<PauseScheduleRequest>,
    ) -> Result<Schedule, PromiseServerError> {
        self.store
            .pause_schedule(req)
            .await
            .map_err(PromiseServerError::from)
    }

    /// Resumes a paused schedule owned by the signed requester.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when verification or storage fails.
    pub async fn resume_schedule(
        &self,
        req: SignedRequest<ResumeScheduleRequest>,
    ) -> Result<Schedule, PromiseServerError> {
        self.store
            .resume_schedule(req)
            .await
            .map_err(PromiseServerError::from)
    }

    /// Soft-deletes a schedule owned by the signed requester.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when verification or storage fails.
    pub async fn delete_schedule(
        &self,
        req: SignedRequest<DeleteScheduleRequest>,
    ) -> Result<Schedule, PromiseServerError> {
        self.store
            .delete_schedule(req)
            .await
            .map_err(PromiseServerError::from)
    }

    /// Lists schedules matching `query` in ascending `unique_name` order.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when storage fails.
    pub async fn list_schedules(
        &self,
        query: ScheduleListQuery,
    ) -> Result<SchedulePage, PromiseServerError> {
        self.store
            .list_schedules(query)
            .await
            .map_err(PromiseServerError::from)
    }

    /// Evaluates due active schedules and ready delayed tasks, then notifies registered workers.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when storage fails.
    pub async fn tick_schedules(&self) -> Result<TickSchedulesReport, PromiseServerError> {
        let report = match self
            .store
            .tick_schedules()
            .await
            .map_err(PromiseServerError::from)
        {
            Ok(report) => report,
            Err(err) => {
                if self.has_active_hooks() {
                    self.pump_hooks_after_mutation().await;
                }
                return Err(err);
            }
        };
        if self.has_active_hooks() {
            self.pump_hooks_after_mutation().await;
        }
        if let Some(notifier) = &self.notifier {
            for promise_id in report
                .fired_promise_ids
                .iter()
                .chain(report.ready_delayed_promises.iter())
            {
                if let Ok(Some(promise)) = self.store.get_by_id(*promise_id).await {
                    if let Some(endpoint) =
                        self.pick_notify_endpoint(&promise.action_name, &promise.version)
                    {
                        notifier.notify_task_ready(&endpoint, *promise_id).await;
                    }
                }
            }
        }
        Ok(report)
    }

    /// Reads the quarantine record for one `(action_name, version, scope_key)` key.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when storage fails.
    pub async fn get_quarantine(
        &self,
        action_name: &str,
        version: &str,
        scope_key: &str,
    ) -> Result<Option<QuarantineRecord>, PromiseServerError> {
        self.store
            .get_quarantine(action_name, version, scope_key)
            .await
            .map_err(PromiseServerError::from)
    }

    /// Lists quarantine records matching `query`.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when storage fails.
    pub async fn list_quarantines(
        &self,
        query: QuarantineListQuery,
    ) -> Result<QuarantinePage, PromiseServerError> {
        self.store
            .list_quarantines(query)
            .await
            .map_err(PromiseServerError::from)
    }

    /// Clears a quarantined `(action_name, version, scope_key)` key from a signed request.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when verification or storage fails.
    pub async fn clear_quarantine(
        &self,
        req: SignedRequest<ClearQuarantineRequest>,
    ) -> Result<Option<QuarantineRecord>, PromiseServerError> {
        let result = self
            .store
            .clear_quarantine(req)
            .await
            .map_err(PromiseServerError::from);
        if self.has_active_hooks() {
            self.pump_hooks_after_mutation().await;
        }
        result
    }

    /// Reads the current [`AncestrySnapshot`] for `ancestry_group_id`, optionally excluding
    /// `exclude_promise_id`.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when validation or storage fails.
    pub async fn get_ancestry_latest(
        &self,
        ancestry_group_id: &str,
        exclude_promise_id: Option<PromiseId>,
    ) -> Result<AncestrySnapshot, PromiseServerError> {
        self.store
            .get_ancestry_latest(ancestry_group_id, exclude_promise_id)
            .await
            .map_err(PromiseServerError::from)
    }

    /// Delivers a signed external trigger to a promise awaiting an external trigger.
    ///
    /// Notifies a matching worker only when this call newly triggers the promise, the promise is
    /// not delayed, and its linked task status is `Pending` or `Unlocked`.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when verification, validation, or storage fails.
    pub async fn trigger_promise(
        &self,
        req: SignedRequest<TriggerPromiseRequest>,
    ) -> Result<TriggerOutcome, PromiseServerError> {
        let outcome = match self
            .store
            .trigger_promise(req)
            .await
            .map_err(PromiseServerError::from)
        {
            Ok(outcome) => outcome,
            Err(err) => {
                if self.has_active_hooks() {
                    self.pump_hooks_after_mutation().await;
                }
                return Err(err);
            }
        };
        if self.has_active_hooks() {
            self.pump_hooks_after_mutation().await;
        }
        let promise = outcome.promise();
        let is_delayed = promise
            .start_at
            .is_some_and(|start_at| self.now_ms().is_ok_and(|now| start_at > now));
        let has_claimable_task = promise
            .task
            .as_ref()
            .is_some_and(|task| matches!(task.status, TaskStatus::Pending | TaskStatus::Unlocked));
        if outcome.is_triggered() && !is_delayed && has_claimable_task {
            if let Some(notifier) = &self.notifier {
                if let Some(endpoint) =
                    self.pick_notify_endpoint(&promise.action_name, &promise.version)
                {
                    notifier.notify_task_ready(&endpoint, promise.id).await;
                }
            }
        }
        Ok(outcome)
    }

    /// Computes operational promise and failure metrics matching `query`.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when query validation or storage fails.
    pub async fn get_operational_metrics(
        &self,
        query: OperationalMetricsQuery,
    ) -> Result<OperationalMetrics, PromiseServerError> {
        self.store
            .get_operational_metrics(query)
            .await
            .map_err(PromiseServerError::from)
    }

    /// Lists dead-letter promises matching `query` in deterministic `(settled_at DESC, id DESC)`
    /// order.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when query validation or storage fails.
    pub async fn list_dead_letters(
        &self,
        query: DeadLetterQuery,
    ) -> Result<DeadLetterPage, PromiseServerError> {
        self.store
            .list_dead_letters(query)
            .await
            .map_err(PromiseServerError::from)
    }

    /// Lists one bounded page of promises matching `filter` in `(created_at ASC, id ASC)` order.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when query validation or storage fails.
    pub async fn list_promises_page(
        &self,
        filter: PromiseStreamFilter,
        cursor: Option<String>,
    ) -> Result<PromisePage, PromiseServerError> {
        self.store
            .list_promises_page(filter, cursor)
            .await
            .map_err(PromiseServerError::from)
    }

    /// Lists one bounded page of audit events matching `filter` in ascending `seq` order.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when query validation or storage fails.
    pub async fn list_audit_page(
        &self,
        filter: AuditStreamFilter,
        after_seq: Option<u64>,
    ) -> Result<AuditEventPage, PromiseServerError> {
        self.store
            .list_audit_page(filter, after_seq)
            .await
            .map_err(PromiseServerError::from)
    }

    /// Deletes audit log entries matching `filter` and returns the deleted row count.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when filter validation or storage fails.
    pub async fn delete_audit_logs(
        &self,
        filter: AuditDeleteFilter,
    ) -> Result<u64, PromiseServerError> {
        self.store
            .delete_audit_logs(filter)
            .await
            .map_err(PromiseServerError::from)
    }
}

impl<S: PromiseStore + 'static> PromiseServer<S> {
    /// Returns a type-erased [`PromiseServerHandle`] for reading, streaming, and pruning audit logs.
    #[must_use]
    pub fn handle(self: &Arc<Self>) -> PromiseServerHandle {
        let server: Arc<Self> = Arc::clone(self);
        let backend: Arc<dyn PromiseServerHandleBackend> = server;
        PromiseServerHandle::new(backend)
    }

    fn resolve_vfs_for_stream(&self, stream_name: &StreamName) -> Arc<dyn DurableStreamVfs> {
        if stream_name == &DurableEventStreams::audit_stream_name() {
            self.audit_stream_vfs
                .clone()
                .or_else(|| self.default_event_stream_vfs.clone())
                .unwrap_or_else(|| Arc::new(MemoryVfs::new()))
        } else if stream_name == &DurableEventStreams::quarantine_stream_name() {
            self.quarantine_stream_vfs
                .clone()
                .or_else(|| self.default_event_stream_vfs.clone())
                .unwrap_or_else(|| Arc::new(MemoryVfs::new()))
        } else {
            self.prefix_stream_vfs
                .get(stream_name)
                .cloned()
                .or_else(|| self.default_event_stream_vfs.clone())
                .unwrap_or_else(|| Arc::new(MemoryVfs::new()))
        }
    }

    async fn read_current_max_audit_seq(&self) -> Result<u64, HookError> {
        let mut max_seq = 0_u64;
        let mut after_seq = None;
        loop {
            let page = self
                .store
                .list_audit_page(AuditStreamFilter::default(), after_seq)
                .await
                .map_err(PromiseServerError::from)?;
            if let Some(last) = page.events.last() {
                max_seq = last.seq;
            }
            if page.next_after_seq.is_none() {
                break;
            }
            after_seq = page.next_after_seq;
        }
        Ok(max_seq)
    }

    async fn init_subscribed_streams(
        &self,
        router: &PrefixRouter,
    ) -> Result<DurableEventStreams, HookError> {
        let mut services = BTreeMap::new();
        let json_type = json_content_type();
        for stream_name in router.subscribed_stream_names() {
            let vfs = self.resolve_vfs_for_stream(&stream_name);
            let service = Arc::new(DurableService::new(DurableStream::new(vfs, &self.ctx)));
            let spec = CreateSpec {
                content_type: Some(json_type.clone()),
                ..CreateSpec::default()
            };
            let _ = service
                .create(stream_name.clone(), spec)
                .await
                .map_err(|err| HookError::Stream(err.to_string()))?;
            services.insert(stream_name, service);
        }
        Ok(DurableEventStreams::new(services))
    }

    #[cfg(feature = "multi")]
    fn schedule_hook_drivers(
        &self,
        stream_hook_entries: Vec<(Arc<dyn StreamEventHook>, StreamName, HookSignal)>,
        hook_ctx: &ServerHookContext,
        router: &Arc<PrefixRouter>,
        event_streams: &DurableEventStreams,
        quarantine_bridge: Option<&Arc<QuarantineAlertBridge>>,
        quarantine_drain_lock: &Arc<futures::lock::Mutex<()>>,
    ) -> Result<(), HookError> {
        for (hook, stream_name, signal) in stream_hook_entries {
            let driver = StreamEventHookDriver::new(
                hook,
                hook_ctx.clone(),
                stream_name,
                signal,
                self.hook_config.clone(),
            );
            foundation_core::valtron::send(driver)
                .map_err(|err| HookError::Runtime(format!("schedule stream hook driver: {err}")))?;
        }
        if router.has_quarantine_subscribers() {
            if let (Some(bridge), Some(service)) = (
                quarantine_bridge,
                event_streams.service_for(&DurableEventStreams::quarantine_stream_name()),
            ) {
                let drainer = QuarantineAlertDrainer::new(
                    Arc::clone(bridge),
                    service,
                    Arc::clone(router),
                    Arc::clone(quarantine_drain_lock),
                    self.hook_config.clone(),
                );
                foundation_core::valtron::send(drainer).map_err(|err| {
                    HookError::Runtime(format!("schedule quarantine drainer: {err}"))
                })?;
            }
        }
        Ok(())
    }

    /// Validates subscriptions, initializes subscribed durable streams, and attaches registered hooks.
    ///
    /// # Errors
    ///
    /// Returns [`HookError`] when validation fails, hooks are already attached, or stream setup fails.
    pub async fn attach_hooks(self: &Arc<Self>) -> Result<HookRuntimeHandle, HookError> {
        if self.attached_hooks.get().is_some() || self.attaching_hooks.swap(true, Ordering::AcqRel)
        {
            return Err(HookError::AlreadyAttached);
        }
        let mut reset_guard = AttachResetGuard {
            flag: &self.attaching_hooks,
            armed: true,
        };

        let mut router = PrefixRouter::new(self.hook_config.max_prefix_streams);
        let mut all_signals = Vec::with_capacity(
            self.registered_hooks
                .len()
                .saturating_add(self.registered_stream_hooks.len()),
        );
        let mut server_hook_entries = Vec::with_capacity(self.registered_hooks.len());
        let mut stream_hook_entries = Vec::with_capacity(self.registered_stream_hooks.len());

        for hook in &self.registered_hooks {
            let signal = HookSignal::bounded(self.hook_config.notification_queue_capacity);
            for subscription in hook.subscriptions() {
                router.register_server_hook_subscription(&subscription, signal.clone())?;
            }
            all_signals.push(signal.clone());
            server_hook_entries.push((Arc::clone(hook), signal));
        }
        for hook in &self.registered_stream_hooks {
            let signal = HookSignal::bounded(self.hook_config.notification_queue_capacity);
            let stream_name =
                router.register_stream_hook_subscription(&hook.subscription(), signal.clone())?;
            all_signals.push(signal.clone());
            stream_hook_entries.push((Arc::clone(hook), stream_name, signal));
        }

        let event_streams = self.init_subscribed_streams(&router).await?;
        let initial_seq = if router.has_audit_subscribers() || router.has_prefix_streams() {
            self.read_current_max_audit_seq().await?
        } else {
            0
        };

        let router = Arc::new(router);
        let quarantine_drain_lock = Arc::new(futures::lock::Mutex::new(()));
        let quarantine_bridge = if router.has_quarantine_subscribers() {
            if let Some(bridge) = &self.quarantine_alert_bridge {
                bridge.set_active(true);
            }
            self.quarantine_alert_bridge.clone()
        } else {
            None
        };

        let runtime = Arc::new(AttachedHooksRuntime {
            streams: event_streams.clone(),
            router: Arc::clone(&router),
            audit_pump_lock: futures::lock::Mutex::new(initial_seq),
            quarantine_drain_lock: Arc::clone(&quarantine_drain_lock),
            quarantine_bridge: quarantine_bridge.clone(),
        });
        if self.attached_hooks.set(runtime).is_err() {
            return Err(HookError::AlreadyAttached);
        }
        reset_guard.armed = false;

        let hook_ctx = ServerHookContext {
            server: self.handle(),
            streams: event_streams.clone(),
        };
        for (hook, signal) in server_hook_entries {
            if let Err(err) = hook.on_attach(hook_ctx.clone(), signal) {
                for sig in &all_signals {
                    sig.close();
                }
                if let Some(bridge) = &quarantine_bridge {
                    bridge.close();
                }
                return Err(err);
            }
        }

        #[cfg(feature = "multi")]
        self.schedule_hook_drivers(
            stream_hook_entries,
            &hook_ctx,
            &router,
            &event_streams,
            quarantine_bridge.as_ref(),
            &quarantine_drain_lock,
        )?;
        #[cfg(not(feature = "multi"))]
        let _ = (&stream_hook_entries, &hook_ctx, &quarantine_drain_lock);

        Ok(HookRuntimeHandle::new(all_signals, quarantine_bridge))
    }
}

impl<S: PromiseStore + 'static> PromiseServerHandleBackend for PromiseServer<S> {
    fn get_by_id(
        &self,
        id: PromiseId,
    ) -> BoxFuture<'_, Result<Option<Promise>, PromiseServerError>> {
        Box::pin(async move { Self::get_by_id(self, id).await })
    }

    fn get_by_name<'a>(
        &'a self,
        unique_name: &'a str,
    ) -> BoxFuture<'a, Result<Option<Promise>, PromiseServerError>> {
        Box::pin(async move { Self::get_by_name(self, unique_name).await })
    }

    fn get_quarantine<'a>(
        &'a self,
        action_name: &'a str,
        version: &'a str,
        scope_key: &'a str,
    ) -> BoxFuture<'a, Result<Option<QuarantineRecord>, PromiseServerError>> {
        Box::pin(async move { Self::get_quarantine(self, action_name, version, scope_key).await })
    }

    fn list_quarantines(
        self: Arc<Self>,
        query: QuarantineListQuery,
    ) -> BoxFuture<'static, Result<QuarantinePage, PromiseServerError>> {
        Box::pin(async move { Self::list_quarantines(&self, query).await })
    }

    fn get_ancestry_latest<'a>(
        &'a self,
        ancestry_group_id: &'a str,
        exclude_promise_id: Option<PromiseId>,
    ) -> BoxFuture<'a, Result<AncestrySnapshot, PromiseServerError>> {
        Box::pin(async move {
            Self::get_ancestry_latest(self, ancestry_group_id, exclude_promise_id).await
        })
    }

    fn get_operational_metrics(
        &self,
        query: OperationalMetricsQuery,
    ) -> BoxFuture<'_, Result<OperationalMetrics, PromiseServerError>> {
        Box::pin(async move { Self::get_operational_metrics(self, query).await })
    }

    fn list_dead_letters(
        &self,
        query: DeadLetterQuery,
    ) -> BoxFuture<'_, Result<DeadLetterPage, PromiseServerError>> {
        Box::pin(async move { Self::list_dead_letters(self, query).await })
    }

    fn list_promises_page_owned(
        self: Arc<Self>,
        filter: PromiseStreamFilter,
        cursor: Option<String>,
    ) -> BoxFuture<'static, Result<PromisePage, PromiseServerError>> {
        Box::pin(async move { Self::list_promises_page(&self, filter, cursor).await })
    }

    fn list_audit_page_owned(
        self: Arc<Self>,
        filter: AuditStreamFilter,
        after_seq: Option<u64>,
    ) -> BoxFuture<'static, Result<AuditEventPage, PromiseServerError>> {
        Box::pin(async move { Self::list_audit_page(&self, filter, after_seq).await })
    }

    fn delete_audit_logs(
        &self,
        filter: AuditDeleteFilter,
    ) -> BoxFuture<'_, Result<u64, PromiseServerError>> {
        Box::pin(async move { Self::delete_audit_logs(self, filter).await })
    }
}
