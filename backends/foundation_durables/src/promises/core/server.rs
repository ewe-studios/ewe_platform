//! Authoritative [`PromiseServer`] wrapping any [`PromiseStore`].

use crate::promises::core::config::{
    PromiseServerConfig, PromiseServerError, RegisterWorkerPayload, WorkerRegistration,
};
use foundation_compact::crypto::SignatureVerifier;
use foundation_context::Ctx;
use foundation_core::durable::promises::shared::{
    AncestrySnapshot, AuditEventPage, AuditEventQuery, CancelPromiseRequest,
    ClearQuarantineRequest, CreateOutcome, CreatePromiseRequest, CreateScheduleOutcome,
    CreateScheduleRequest, CreateTaskRequest, DeadLetterPage, DeadLetterQuery,
    DeleteScheduleRequest, LockTaskRequest, OperationalMetrics, OperationalMetricsQuery,
    PauseScheduleRequest, Promise, PromiseId, PromiseStore, PromiseStoreError, QuarantineListQuery,
    QuarantinePage, QuarantineRecord, ReleaseLockRequest, RenewLeaseRequest, ResumeScheduleRequest,
    Schedule, ScheduleId, ScheduleListQuery, SchedulePage, SettlePromiseRequest, SettleTaskRequest,
    SignedRequest, TaskStatus, TickSchedulesReport, TriggerOutcome, TriggerPromiseRequest,
    UpdateDocumentRequest,
};
use futures::future::BoxFuture;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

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

/// Authoritative, WebAssembly-safe durable promise server core.
pub struct PromiseServer<S: PromiseStore> {
    store: Arc<S>,
    ctx: Ctx,
    verifier: Arc<dyn SignatureVerifier>,
    config: PromiseServerConfig,
    workers: Mutex<BTreeMap<WorkerKey, WorkerRegistration>>,
    notifier: Option<Arc<dyn WorkerNotifier>>,
    notify_cursor: AtomicUsize,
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
        }
    }

    /// Attaches an optional [`WorkerNotifier`] for server-push task wakeup notifications.
    #[must_use]
    pub fn with_notifier(mut self, notifier: Arc<dyn WorkerNotifier>) -> Self {
        self.notifier = Some(notifier);
        self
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

    /// Creates a taskless promise idempotently from a signed request.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when verification or storage fails.
    pub async fn create_promise(
        &self,
        req: SignedRequest<CreatePromiseRequest>,
    ) -> Result<CreateOutcome, PromiseServerError> {
        self.store
            .create_promise(req)
            .await
            .map_err(PromiseServerError::from)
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
        let outcome = self
            .store
            .create_task(req)
            .await
            .map_err(PromiseServerError::from)?;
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
        self.store
            .lock_task(req)
            .await
            .map_err(PromiseServerError::from)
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
        self.store
            .renew_lease(req)
            .await
            .map_err(PromiseServerError::from)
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
        self.store
            .release_lock(req)
            .await
            .map_err(PromiseServerError::from)
    }

    /// Runs server-clock lease expiry for one promise identifier.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when storage fails.
    pub async fn expire_lease(&self, id: PromiseId) -> Result<Promise, PromiseServerError> {
        self.store
            .expire_lease(id)
            .await
            .map_err(PromiseServerError::from)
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
        self.store
            .settle_promise(req)
            .await
            .map_err(PromiseServerError::from)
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
        self.store
            .settle_task(req)
            .await
            .map_err(PromiseServerError::from)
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
        self.store
            .cancel(req)
            .await
            .map_err(PromiseServerError::from)
    }

    /// Runs server-clock deadline expiry for one promise identifier.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when storage fails.
    pub async fn expire_deadline(&self, id: PromiseId) -> Result<Promise, PromiseServerError> {
        self.store
            .expire_deadline(id)
            .await
            .map_err(PromiseServerError::from)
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
        self.store
            .update_document(req)
            .await
            .map_err(PromiseServerError::from)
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
        let report = self
            .store
            .tick_schedules()
            .await
            .map_err(PromiseServerError::from)?;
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
        self.store
            .clear_quarantine(req)
            .await
            .map_err(PromiseServerError::from)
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
        let outcome = self
            .store
            .trigger_promise(req)
            .await
            .map_err(PromiseServerError::from)?;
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
}
