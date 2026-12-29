//! In-memory [`PromiseStore`] implementation backed by a mutex-guarded state map.

use crate::durable::promises::shared::error::PromiseStoreError;
use crate::durable::promises::shared::naming::{NameLimits, NameSegment, PromiseName};
use crate::durable::promises::shared::store::{PromiseFuture, PromiseStore};
use crate::durable::promises::shared::types::{
    validate_and_normalize_document, AuditEventPage, AuditEventQuery, AuditEventType,
    CancelPromiseRequest, ClearQuarantineRequest, CreateOutcome, CreatePromiseRequest,
    CreateScheduleOutcome, CreateScheduleRequest, CreateTaskRequest, DeleteScheduleRequest,
    LockTaskRequest, MisfirePolicy, NoopQuarantineAlertSink, OverlapPolicy, PauseScheduleRequest,
    Promise, PromiseAuditEvent, PromiseConfig, PromiseDocument, PromiseId, PromisePayload,
    PromiseStatus, QuarantineAlertSink, QuarantineListQuery, QuarantinePage, QuarantineRecord,
    ReleaseLockRequest, RenewLeaseRequest, ResumeScheduleRequest, Schedule, ScheduleId,
    ScheduleListQuery, SchedulePage, ScheduleStatus, SettlePromiseRequest, SettleTaskRequest,
    SignedRequest, Task, TaskId, TaskStatus, TickSchedulesReport, UpdateDocumentRequest,
};
use core::future::Future;
use core::pin::Pin;
use core::task::{Context, Poll, Waker};
use foundation_compact::cron::CronSchedule;
use foundation_compact::crypto::{ActorPublicKey, SignatureVerifier};
use foundation_compact::time::unix_millis;
use foundation_context::sync::Mutex;
use foundation_context::Ctx;
use serde_json::json;
use std::collections::{BTreeMap, VecDeque};
use std::sync::Arc;
use tracing::{debug, info, warn};

#[derive(Clone)]
struct MemoryState {
    promises_by_id: BTreeMap<PromiseId, Promise>,
    ids_by_name: BTreeMap<String, PromiseId>,
    children_by_parent: BTreeMap<PromiseId, Vec<PromiseId>>,
    created_at_by_id: BTreeMap<PromiseId, u64>,
    waiters: BTreeMap<PromiseId, Vec<Waker>>,
    audit_events: Vec<PromiseAuditEvent>,
    next_audit_seq: u64,
    schedules_by_id: BTreeMap<ScheduleId, Schedule>,
    schedule_ids_by_name: BTreeMap<String, ScheduleId>,
}

impl Default for MemoryState {
    fn default() -> Self {
        Self {
            promises_by_id: BTreeMap::new(),
            ids_by_name: BTreeMap::new(),
            children_by_parent: BTreeMap::new(),
            created_at_by_id: BTreeMap::new(),
            waiters: BTreeMap::new(),
            audit_events: Vec::new(),
            next_audit_seq: 1,
            schedules_by_id: BTreeMap::new(),
            schedule_ids_by_name: BTreeMap::new(),
        }
    }
}

impl MemoryState {
    fn drain_waiters(&mut self, id: PromiseId, out: &mut Vec<Waker>) {
        if let Some(wakers) = self.waiters.remove(&id) {
            out.extend(wakers);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn record_audit_event(
        &mut self,
        promise_id: PromiseId,
        root_scope: String,
        task_id: Option<TaskId>,
        event_type: AuditEventType,
        actor_identity: Option<ActorPublicKey>,
        fence: Option<u64>,
        from_status: Option<&str>,
        to_status: &str,
        occurred_at: u64,
        details: serde_json::Value,
    ) {
        let seq = self.next_audit_seq;
        self.next_audit_seq = self.next_audit_seq.saturating_add(1);
        let event_id = PromiseAuditEvent::derive_event_id(promise_id, seq, event_type);
        self.audit_events.push(PromiseAuditEvent {
            seq,
            event_id,
            promise_id,
            root_scope,
            task_id,
            event_type,
            actor_identity,
            fence,
            from_status: from_status.map(str::to_owned),
            to_status: to_status.to_owned(),
            occurred_at,
            details,
        });
    }
}

const fn promise_status_str(status: PromiseStatus) -> &'static str {
    match status {
        PromiseStatus::Pending => "pending",
        PromiseStatus::Resolved => "resolved",
        PromiseStatus::RejectedFailed => "rejected_failed",
        PromiseStatus::RejectedTimeout => "rejected_timeout",
        PromiseStatus::RejectedCancelled => "rejected_cancelled",
    }
}

const fn task_status_str(status: TaskStatus) -> &'static str {
    match status {
        TaskStatus::Pending => "pending",
        TaskStatus::Locked => "locked",
        TaskStatus::Unlocked => "unlocked",
        TaskStatus::Blocked => "blocked",
        TaskStatus::Fulfilled => "fulfilled",
        TaskStatus::Failed => "failed",
        TaskStatus::Expired => "expired",
        TaskStatus::Cancelled => "cancelled",
    }
}

fn document_content_hash_hex(doc: &PromiseDocument) -> Option<String> {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let hash = match doc {
        PromiseDocument::None => None,
        PromiseDocument::External(meta) | PromiseDocument::Inline { metadata: meta, .. } => {
            meta.content_hash.as_ref()
        }
    }?;
    let mut out = String::with_capacity(64);
    for &byte in hash {
        out.push(HEX[(byte >> 4) as usize] as char);
        out.push(HEX[(byte & 0x0f) as usize] as char);
    }
    Some(out)
}

fn wake_all(wakers: Vec<Waker>) {
    for waker in wakers {
        waker.wake();
    }
}

struct WaitSettledFuture<'a> {
    store: &'a MemoryPromiseStore,
    id: PromiseId,
}

impl Future for WaitSettledFuture<'_> {
    type Output = Result<Promise, PromiseStoreError>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let mut state = match self.store.lock_state() {
            Ok(guard) => guard,
            Err(err) => return Poll::Ready(Err(err)),
        };
        let Some(promise) = state.promises_by_id.get(&self.id) else {
            return Poll::Ready(Err(PromiseStoreError::NotFound));
        };
        if promise.status.is_terminal() {
            return Poll::Ready(Ok(promise.clone()));
        }
        let entry = state.waiters.entry(self.id).or_default();
        if !entry.iter().any(|existing| existing.will_wake(cx.waker())) {
            entry.push(cx.waker().clone());
        }
        Poll::Pending
    }
}

struct CreateSpec {
    actor: ActorPublicKey,
    unique_name: String,
    root_scope: String,
    parent: Option<PromiseId>,
    parent_fence: Option<u64>,
    detached: bool,
    action_name: String,
    version: String,
    data: PromisePayload,
    metadata: BTreeMap<String, String>,
    start_at: Option<u64>,
    deadline: Option<u64>,
    document: PromiseDocument,
    is_task: bool,
}

/// In-memory durable promise and task store.
///
/// Uses the clock from [`Ctx`] for all deadline and lease calculations.
pub struct MemoryPromiseStore {
    ctx: Ctx,
    verifier: Arc<dyn SignatureVerifier>,
    config: PromiseConfig,
    name_limits: NameLimits,
    state: Mutex<MemoryState>,
    alert_sink: Arc<dyn QuarantineAlertSink>,
}

impl MemoryPromiseStore {
    /// Builds a new empty in-memory promise store.
    #[must_use]
    pub fn new(ctx: &Ctx, verifier: Arc<dyn SignatureVerifier>, config: PromiseConfig) -> Self {
        Self {
            ctx: ctx.fork(),
            verifier,
            config,
            name_limits: NameLimits::in_memory_default(),
            state: Mutex::new(MemoryState::default()),
            alert_sink: Arc::new(NoopQuarantineAlertSink),
        }
    }

    /// Attaches a custom [`QuarantineAlertSink`] to receive quarantine notifications.
    #[must_use]
    pub fn with_quarantine_alert_sink(mut self, sink: Arc<dyn QuarantineAlertSink>) -> Self {
        self.alert_sink = sink;
        self
    }

    /// Borrows the configured [`QuarantineAlertSink`].
    #[must_use]
    pub fn quarantine_alert_sink(&self) -> &Arc<dyn QuarantineAlertSink> {
        &self.alert_sink
    }

    /// Builds a new empty in-memory promise store with custom [`NameLimits`].
    ///
    /// # Errors
    ///
    /// Returns [`PromiseStoreError::InvalidNameLimits`] when `name_limits` is invalid.
    pub fn with_name_limits(
        ctx: &Ctx,
        verifier: Arc<dyn SignatureVerifier>,
        config: PromiseConfig,
        name_limits: NameLimits,
    ) -> Result<Self, PromiseStoreError> {
        name_limits.validate()?;
        Ok(Self {
            ctx: ctx.fork(),
            verifier,
            config,
            name_limits,
            state: Mutex::new(MemoryState::default()),
            alert_sink: Arc::new(NoopQuarantineAlertSink),
        })
    }

    /// Clones stored records into a new store instance with different [`NameLimits`].
    ///
    /// Models restarting a backend with tighter limits without mutating this store.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseStoreError::InvalidNameLimits`] when `name_limits` is invalid,
    /// or [`PromiseStoreError::Storage`] when the state lock is poisoned.
    pub fn clone_with_name_limits(
        &self,
        name_limits: NameLimits,
    ) -> Result<Self, PromiseStoreError> {
        name_limits.validate()?;
        let mut snapshot = self.lock_state()?.clone();
        snapshot.waiters.clear();
        Ok(Self {
            ctx: self.ctx.fork(),
            verifier: Arc::clone(&self.verifier),
            config: self.config.clone(),
            name_limits,
            state: Mutex::new(snapshot),
            alert_sink: Arc::clone(&self.alert_sink),
        })
    }

    /// Returns the active store configuration.
    #[must_use]
    pub const fn config(&self) -> &PromiseConfig {
        &self.config
    }

    fn now_ms(&self) -> u64 {
        u64::try_from(unix_millis(self.ctx.clock().wall_now())).unwrap_or(0)
    }

    fn default_deadline_ms(&self) -> u64 {
        u64::try_from(self.config.default_deadline.as_millis()).unwrap_or(u64::MAX)
    }

    fn max_lease_ms(&self) -> u64 {
        u64::try_from(self.config.max_lease_duration.as_millis()).unwrap_or(u64::MAX)
    }

    fn lock_state(
        &self,
    ) -> Result<impl core::ops::DerefMut<Target = MemoryState> + '_, PromiseStoreError> {
        self.state
            .lock()
            .map_err(|_| PromiseStoreError::Storage(String::from("promise store mutex poisoned")))
    }

    fn validate_create_limits(&self, spec: &CreateSpec) -> Result<(), PromiseStoreError> {
        let max_name = self.config.max_name_bytes;
        if spec.unique_name.is_empty()
            || spec.unique_name.len() > max_name
            || spec.root_scope.is_empty()
            || spec.root_scope.len() > max_name
            || spec.action_name.is_empty()
            || spec.action_name.len() > max_name
            || spec.version.is_empty()
            || spec.version.len() > max_name
        {
            return Err(PromiseStoreError::LimitExceeded);
        }
        if spec.root_scope.contains('.') {
            return Err(PromiseStoreError::InvalidLineage);
        }
        if spec.data.encoded_byte_len() > self.config.max_data_bytes {
            return Err(PromiseStoreError::LimitExceeded);
        }
        let metadata_bytes: usize = spec
            .metadata
            .iter()
            .map(|(k, v)| k.len().saturating_add(v.len()))
            .sum();
        if metadata_bytes > self.config.max_metadata_bytes {
            return Err(PromiseStoreError::LimitExceeded);
        }
        Ok(())
    }

    fn validate_result_limit(
        &self,
        result: Option<&PromisePayload>,
    ) -> Result<(), PromiseStoreError> {
        if let Some(payload) = result {
            if payload.encoded_byte_len() > self.config.max_result_bytes {
                return Err(PromiseStoreError::LimitExceeded);
            }
        }
        Ok(())
    }

    fn compute_lock_expiry(
        &self,
        now: u64,
        lease_duration_ms: i64,
        deadline: u64,
    ) -> Result<u64, PromiseStoreError> {
        if lease_duration_ms <= 0 {
            return Err(PromiseStoreError::InvalidLeaseDuration);
        }
        let requested_ms = u64::try_from(lease_duration_ms)
            .map_err(|_| PromiseStoreError::InvalidLeaseDuration)?;
        let effective_ms = requested_ms.min(self.max_lease_ms());
        Ok(now.saturating_add(effective_ms).min(deadline))
    }

    fn resolve_create_deadline(
        &self,
        spec: &CreateSpec,
        now: u64,
    ) -> Result<u64, PromiseStoreError> {
        let effective_start = spec.start_at.unwrap_or(now);
        let deadline = spec
            .deadline
            .unwrap_or_else(|| effective_start.saturating_add(self.default_deadline_ms()));
        if deadline > effective_start.saturating_add(self.config.max_deadline_duration_ms) {
            return Err(PromiseStoreError::InvalidDeadline);
        }
        if spec.is_task && spec.start_at.is_some_and(|t| t > now) && deadline <= effective_start {
            return Err(PromiseStoreError::InvalidDeadline);
        }
        Ok(deadline)
    }

    fn create_inner(&self, mut spec: CreateSpec) -> Result<CreateOutcome, PromiseStoreError> {
        // Step 2: parse and normalize unique_name against backend NameLimits.
        let parsed = PromiseName::parse(&spec.unique_name, self.name_limits)?;
        parsed.as_str().clone_into(&mut spec.unique_name);
        spec.root_scope = spec.root_scope.to_lowercase();

        let mut state = self.lock_state()?;
        let now = self.now_ms();
        let data_hash = spec.data.compute_blake3_hash()?;
        let promise_id = parsed.promise_id();

        // Step 3: verify lineage consistency (root_scope, parent existence, parent_name).
        let root_id = validate_lineage_for_create(&state, &spec, &parsed, promise_id)?;

        // Step 4: idempotent lookup on canonical lowercase unique_name.
        if let Some(existing) = lookup_idempotent(&state, &spec, data_hash)? {
            return Ok(CreateOutcome::Existing(existing));
        }

        // Step 5: enforce remaining limits, validate document, verify parent task lock, check deadline, and persist.
        self.validate_create_limits(&spec)?;
        let (document, _, _) =
            validate_and_normalize_document(std::mem::take(&mut spec.document), &self.config)?;

        if let Some(parent_id) = spec.parent {
            let mut wakers = Vec::new();
            if let Err(err) = validate_active_worker_lock(
                &mut state,
                parent_id,
                &spec.actor,
                spec.parent_fence,
                true,
                now,
                &mut wakers,
            ) {
                drop(state);
                wake_all(wakers);
                return Err(err);
            }
        }

        let deadline = self.resolve_create_deadline(&spec, now)?;

        let ancestors_to_expand = collect_ancestors_to_expand(
            &state,
            spec.parent,
            spec.detached,
            deadline,
            now,
            self.config.max_deadline_duration_ms,
        )?;

        let (status, task) = build_initial_state(&spec, deadline, now)?;

        let promise = Promise {
            id: promise_id,
            unique_name: parsed.as_str().to_owned(),
            root_scope: parsed.root_name().to_owned(),
            root: root_id,
            parent: spec.parent,
            detached: spec.detached,
            action_name: spec.action_name,
            version: spec.version,
            data: spec.data,
            data_hash,
            metadata: spec.metadata,
            requester_identity: spec.actor,
            settled_by: None,
            result: None,
            start_at: spec.start_at,
            deadline,
            status,
            task,
            document,
            document_version: 0,
            quarantine_policy: None,
        };

        expand_ancestors_and_audit(
            &mut state,
            &ancestors_to_expand,
            deadline,
            promise.id,
            &promise.requester_identity,
            now,
        );

        state.ids_by_name.insert(spec.unique_name, promise_id);
        state.promises_by_id.insert(promise_id, promise.clone());
        state.created_at_by_id.insert(promise_id, now);

        if let Some(parent_id) = spec.parent {
            link_child_and_maybe_block_parent(
                &mut state,
                parent_id,
                promise_id,
                status,
                spec.detached,
            );
        }

        record_created_audit(&mut state, &promise, now);

        info!(
            promise_id = %promise.id,
            unique_name = %promise.unique_name,
            is_task = spec.is_task,
            status = ?promise.status,
            "created durable promise"
        );
        Ok(CreateOutcome::Created(promise))
    }

    fn lock_task_inner(
        &self,
        req: SignedRequest<LockTaskRequest>,
    ) -> Result<Promise, PromiseStoreError> {
        req.verify(self.verifier.as_ref())?;
        if req.payload.lease_duration_ms <= 0 {
            return Err(PromiseStoreError::InvalidLeaseDuration);
        }

        let mut state = self.lock_state()?;
        let now = self.now_ms();
        let id = req.payload.promise_id;

        let (promise_status, start_at, deadline, task_status, locked_by_some, lock_expired) = {
            let promise = state
                .promises_by_id
                .get(&id)
                .ok_or(PromiseStoreError::NotFound)?;
            let task = promise.task.as_ref().ok_or(PromiseStoreError::NotFound)?;
            let lock_expired =
                task.locked_by.is_some() && task.lock_expires_at.is_some_and(|exp| now >= exp);
            (
                promise.status,
                promise.start_at,
                promise.deadline,
                task.status,
                task.locked_by.is_some(),
                lock_expired,
            )
        };

        // L7: deadline expiry takes precedence over all mutations.
        if promise_status == PromiseStatus::Pending && now >= deadline {
            let mut wakers = Vec::new();
            expire_deadline_inner(&mut state, id, now, &mut wakers);
            drop(state);
            wake_all(wakers);
            return Err(PromiseStoreError::DeadlineExpired);
        }
        if promise_status == PromiseStatus::RejectedTimeout {
            return Err(PromiseStoreError::DeadlineExpired);
        }
        if promise_status.is_terminal() {
            let existing = state
                .promises_by_id
                .get(&id)
                .cloned()
                .ok_or(PromiseStoreError::NotFound)?;
            return Err(PromiseStoreError::AlreadySettled(Box::new(existing)));
        }

        if let Some(scheduled_start) = start_at {
            if scheduled_start > now {
                return Err(PromiseStoreError::NotReadyYet {
                    start_at: scheduled_start,
                });
            }
        }

        // Lazily expire an overdue lease on a Locked or Blocked task before checking lockability.
        let (effective_status, is_currently_owned) = if lock_expired {
            match task_status {
                TaskStatus::Locked => {
                    expire_lease_inner(&mut state, id, now);
                    (TaskStatus::Unlocked, false)
                }
                TaskStatus::Blocked => {
                    expire_lease_inner(&mut state, id, now);
                    (TaskStatus::Blocked, false)
                }
                other => (other, locked_by_some),
            }
        } else {
            (task_status, locked_by_some)
        };

        let target_status = match effective_status {
            TaskStatus::Pending | TaskStatus::Unlocked => TaskStatus::Locked,
            TaskStatus::Blocked => {
                if is_currently_owned || has_pending_non_detached_task_child(&state, id) {
                    return Err(PromiseStoreError::BlockedByPendingChildren);
                }
                TaskStatus::Blocked
            }
            TaskStatus::Locked => return Err(PromiseStoreError::NotOwner),
            TaskStatus::Fulfilled
            | TaskStatus::Failed
            | TaskStatus::Expired
            | TaskStatus::Cancelled => {
                let existing = state
                    .promises_by_id
                    .get(&id)
                    .cloned()
                    .ok_or(PromiseStoreError::NotFound)?;
                return Err(PromiseStoreError::AlreadySettled(Box::new(existing)));
            }
        };

        let lock_expires_at =
            self.compute_lock_expiry(now, req.payload.lease_duration_ms, deadline)?;
        apply_task_lock_and_audit(
            &mut state,
            id,
            effective_status,
            target_status,
            req.actor,
            lock_expires_at,
            now,
        )
    }

    fn renew_lease_inner(
        &self,
        req: &SignedRequest<RenewLeaseRequest>,
    ) -> Result<Promise, PromiseStoreError> {
        req.verify(self.verifier.as_ref())?;
        if req.payload.lease_duration_ms <= 0 {
            return Err(PromiseStoreError::InvalidLeaseDuration);
        }

        let mut state = self.lock_state()?;
        let now = self.now_ms();
        let id = req.payload.promise_id;

        let mut wakers = Vec::new();
        if let Err(err) = validate_active_worker_lock(
            &mut state,
            id,
            &req.actor,
            Some(req.payload.fence),
            true,
            now,
            &mut wakers,
        ) {
            drop(state);
            wake_all(wakers);
            return Err(err);
        }

        let deadline = state
            .promises_by_id
            .get(&id)
            .ok_or(PromiseStoreError::NotFound)?
            .deadline;
        let new_exp = self.compute_lock_expiry(now, req.payload.lease_duration_ms, deadline)?;

        let (updated, root_scope, task_id, task_status, fence) = {
            let promise = state
                .promises_by_id
                .get_mut(&id)
                .ok_or(PromiseStoreError::NotFound)?;
            let (task_id, task_status, fence) = {
                let task = promise.task.as_mut().ok_or(PromiseStoreError::NotLocked)?;
                task.lock_expires_at = Some(new_exp);
                (task.id, task.status, task.fence)
            };
            (
                promise.clone(),
                promise.root_scope.clone(),
                task_id,
                task_status,
                fence,
            )
        };
        if self.config.audit_heartbeats {
            let status_str = task_status_str(task_status);
            state.record_audit_event(
                id,
                root_scope,
                Some(task_id),
                AuditEventType::Heartbeated,
                Some(req.actor.clone()),
                Some(fence),
                Some(status_str),
                status_str,
                now,
                json!({ "lock_expires_at": new_exp }),
            );
        }
        debug!(
            promise_id = %id,
            fence,
            lock_expires_at = new_exp,
            "worker renewed task lease"
        );
        Ok(updated)
    }

    fn release_lock_inner(
        &self,
        req: &SignedRequest<ReleaseLockRequest>,
    ) -> Result<Promise, PromiseStoreError> {
        req.verify(self.verifier.as_ref())?;

        let mut state = self.lock_state()?;
        let now = self.now_ms();
        let id = req.payload.promise_id;

        let mut wakers = Vec::new();
        if let Err(err) = validate_active_worker_lock(
            &mut state,
            id,
            &req.actor,
            Some(req.payload.fence),
            true,
            now,
            &mut wakers,
        ) {
            drop(state);
            wake_all(wakers);
            return Err(err);
        }

        let (updated, root_scope, task_id, prior_status, new_status, new_fence) = {
            let promise = state
                .promises_by_id
                .get_mut(&id)
                .ok_or(PromiseStoreError::NotFound)?;
            let (task_id, prior_status, new_status, new_fence) = {
                let task = promise.task.as_mut().ok_or(PromiseStoreError::NotLocked)?;
                let prior_status = task.status;
                task.locked_by = None;
                task.lock_expires_at = None;
                task.fence = task.fence.saturating_add(1);
                if task.status == TaskStatus::Locked {
                    task.status = TaskStatus::Unlocked;
                }
                (task.id, prior_status, task.status, task.fence)
            };
            (
                promise.clone(),
                promise.root_scope.clone(),
                task_id,
                prior_status,
                new_status,
                new_fence,
            )
        };
        state.record_audit_event(
            id,
            root_scope,
            Some(task_id),
            AuditEventType::Unlocked,
            Some(req.actor.clone()),
            Some(new_fence),
            Some(task_status_str(prior_status)),
            task_status_str(new_status),
            now,
            json!({}),
        );
        debug!(
            promise_id = %id,
            status = ?new_status,
            fence = new_fence,
            "worker released task lock"
        );
        Ok(updated)
    }

    fn expire_lease_op(&self, id: PromiseId) -> Result<Promise, PromiseStoreError> {
        let mut state = self.lock_state()?;
        let now = self.now_ms();

        let (promise_status, deadline, should_expire_lease) = {
            let promise = state
                .promises_by_id
                .get(&id)
                .ok_or(PromiseStoreError::NotFound)?;
            let should_expire = promise.task.as_ref().is_some_and(|task| {
                task.locked_by.is_some() && task.lock_expires_at.is_some_and(|exp| now >= exp)
            });
            (promise.status, promise.deadline, should_expire)
        };

        if promise_status == PromiseStatus::Pending && now >= deadline {
            let mut wakers = Vec::new();
            expire_deadline_inner(&mut state, id, now, &mut wakers);
            drop(state);
            wake_all(wakers);
            return Err(PromiseStoreError::DeadlineExpired);
        }
        if promise_status.is_terminal() {
            let existing = state
                .promises_by_id
                .get(&id)
                .cloned()
                .ok_or(PromiseStoreError::NotFound)?;
            return Err(PromiseStoreError::AlreadySettled(Box::new(existing)));
        }

        if should_expire_lease {
            expire_lease_inner(&mut state, id, now);
        }

        state
            .promises_by_id
            .get(&id)
            .cloned()
            .ok_or(PromiseStoreError::NotFound)
    }

    fn settle_promise_inner(
        &self,
        req: SignedRequest<SettlePromiseRequest>,
    ) -> Result<Promise, PromiseStoreError> {
        req.verify(self.verifier.as_ref())?;
        self.validate_result_limit(req.payload.result.as_ref())?;

        let mut state = self.lock_state()?;
        let now = self.now_ms();
        let id = req.payload.promise_id;

        let (promise_status, deadline, has_task, stored_version) = {
            let promise = state
                .promises_by_id
                .get(&id)
                .ok_or(PromiseStoreError::NotFound)?;
            (
                promise.status,
                promise.deadline,
                promise.task.is_some(),
                promise.version.clone(),
            )
        };

        // L5: terminal promises never change.
        if promise_status.is_terminal() {
            let existing = state
                .promises_by_id
                .get(&id)
                .cloned()
                .ok_or(PromiseStoreError::NotFound)?;
            return Err(PromiseStoreError::AlreadySettled(Box::new(existing)));
        }

        // L7: overdue promises time out on any mutation.
        if now >= deadline {
            let mut wakers = Vec::new();
            expire_deadline_inner(&mut state, id, now, &mut wakers);
            drop(state);
            wake_all(wakers);
            return Err(PromiseStoreError::DeadlineExpired);
        }

        // L6: task-backed promises reject direct taskless settlement.
        if has_task {
            return Err(PromiseStoreError::DirectTasklessSettleForbidden);
        }

        // L7: client can only set Resolved or RejectedFailed.
        if !matches!(
            req.payload.status,
            PromiseStatus::Resolved | PromiseStatus::RejectedFailed
        ) {
            return Err(PromiseStoreError::InvalidSettlementStatus);
        }

        if stored_version != req.payload.version {
            return Err(PromiseStoreError::VersionMismatch);
        }

        let (updated, parent_id, detached) = {
            let promise = state
                .promises_by_id
                .get_mut(&id)
                .ok_or(PromiseStoreError::NotFound)?;
            promise.status = req.payload.status;
            promise.settled_by = Some(req.actor);
            promise.result = req.payload.result;
            (promise.clone(), promise.parent, promise.detached)
        };

        state.record_audit_event(
            id,
            updated.root_scope.clone(),
            None,
            AuditEventType::Settled,
            updated.settled_by.clone(),
            None,
            Some("pending"),
            promise_status_str(updated.status),
            now,
            json!({}),
        );

        if !detached {
            if let Some(pid) = parent_id {
                unblock_parent_if_ready(&mut state, pid, now);
            }
        }

        let mut wakers = Vec::new();
        state.drain_waiters(id, &mut wakers);
        drop(state);
        wake_all(wakers);

        info!(
            promise_id = %id,
            status = ?updated.status,
            "settled taskless promise"
        );
        Ok(updated)
    }

    fn settle_task_inner(
        &self,
        req: SignedRequest<SettleTaskRequest>,
    ) -> Result<Promise, PromiseStoreError> {
        req.verify(self.verifier.as_ref())?;
        self.validate_result_limit(req.payload.result.as_ref())?;

        let mut state = self.lock_state()?;
        let now = self.now_ms();
        let id = req.payload.promise_id;

        let mut wakers = Vec::new();
        if let Err(err) = validate_active_worker_lock(
            &mut state,
            id,
            &req.actor,
            Some(req.payload.fence),
            false,
            now,
            &mut wakers,
        ) {
            drop(state);
            wake_all(wakers);
            return Err(err);
        }

        let (task_status, promise_status) = match req.payload.status {
            TaskStatus::Fulfilled => (TaskStatus::Fulfilled, PromiseStatus::Resolved),
            TaskStatus::Failed => (TaskStatus::Failed, PromiseStatus::RejectedFailed),
            _ => return Err(PromiseStoreError::InvalidSettlementStatus),
        };

        let stored_version = state
            .promises_by_id
            .get(&id)
            .ok_or(PromiseStoreError::NotFound)?
            .version
            .clone();
        if stored_version != req.payload.version {
            return Err(PromiseStoreError::VersionMismatch);
        }

        let (updated, parent_id, detached) = {
            let promise = state
                .promises_by_id
                .get_mut(&id)
                .ok_or(PromiseStoreError::NotFound)?;
            let task = promise.task.as_mut().ok_or(PromiseStoreError::NotLocked)?;
            task.status = task_status;
            task.locked_by = None;
            task.lock_expires_at = None;
            task.settled_by = Some(req.actor.clone());
            promise.status = promise_status;
            promise.settled_by = Some(req.actor);
            promise.result = req.payload.result;
            (promise.clone(), promise.parent, promise.detached)
        };

        state.record_audit_event(
            id,
            updated.root_scope.clone(),
            updated.task.as_ref().map(|t| t.id),
            AuditEventType::Settled,
            updated.settled_by.clone(),
            updated.task.as_ref().map(|t| t.fence),
            Some("pending"),
            promise_status_str(updated.status),
            now,
            json!({}),
        );

        if !detached {
            if let Some(pid) = parent_id {
                unblock_parent_if_ready(&mut state, pid, now);
            }
        }

        state.drain_waiters(id, &mut wakers);
        drop(state);
        wake_all(wakers);

        info!(
            promise_id = %id,
            promise_status = ?updated.status,
            task_status = ?task_status,
            "settled task and linked promise"
        );
        Ok(updated)
    }

    fn cancel_inner(
        &self,
        req: &SignedRequest<CancelPromiseRequest>,
    ) -> Result<Promise, PromiseStoreError> {
        req.verify(self.verifier.as_ref())?;
        self.validate_result_limit(req.payload.result.as_ref())?;

        let mut state = self.lock_state()?;
        let now = self.now_ms();
        let id = req.payload.promise_id;

        let (promise_status, deadline, is_requester, root_id) = {
            let promise = state
                .promises_by_id
                .get(&id)
                .ok_or(PromiseStoreError::NotFound)?;
            (
                promise.status,
                promise.deadline,
                promise.requester_identity == req.actor,
                promise.root,
            )
        };

        // L5: already settled promises return AlreadySettled unchanged.
        if promise_status.is_terminal() {
            let existing = state
                .promises_by_id
                .get(&id)
                .cloned()
                .ok_or(PromiseStoreError::NotFound)?;
            return Err(PromiseStoreError::AlreadySettled(Box::new(existing)));
        }

        // L7: overdue promises time out on any mutation.
        if now >= deadline {
            let mut wakers = Vec::new();
            expire_deadline_inner(&mut state, id, now, &mut wakers);
            drop(state);
            wake_all(wakers);
            return Err(PromiseStoreError::DeadlineExpired);
        }

        let is_root_requester = root_id.is_some_and(|rid| {
            state
                .promises_by_id
                .get(&rid)
                .is_some_and(|root| root.requester_identity == req.actor)
        });

        // L8: only requester (direct or root) or owning active worker can cancel.
        if !is_requester && !is_root_requester {
            let worker_check = state
                .promises_by_id
                .get(&id)
                .and_then(|p| p.task.as_ref())
                .map(|task| {
                    let is_owner = task.locked_by.as_ref() == Some(&req.actor);
                    let expired = task.lock_expires_at.is_some_and(|exp| now >= exp);
                    let active_state =
                        matches!(task.status, TaskStatus::Locked | TaskStatus::Blocked);
                    (is_owner, expired, active_state, task.fence)
                });
            match worker_check {
                Some((true, true, _, _)) => {
                    expire_lease_inner(&mut state, id, now);
                    return Err(PromiseStoreError::LeaseExpired);
                }
                Some((true, false, true, current_fence)) => {
                    if req.payload.fence != Some(current_fence) {
                        return Err(PromiseStoreError::FenceMismatch);
                    }
                }
                _ => return Err(PromiseStoreError::UnauthorizedCancel),
            }
        }

        // Cascade cancellation downward to the target and all still-pending descendants.
        let mut wakers = Vec::new();
        cascade_cancel_subtree(
            &mut state,
            id,
            &req.actor,
            req.payload.result.as_ref(),
            now,
            &json!({}),
            &mut wakers,
        );

        let (cancelled, parent_id, detached) = {
            let promise = state
                .promises_by_id
                .get(&id)
                .ok_or(PromiseStoreError::NotFound)?;
            (promise.clone(), promise.parent, promise.detached)
        };

        if !detached {
            if let Some(pid) = parent_id {
                unblock_parent_if_ready(&mut state, pid, now);
            }
        }

        drop(state);
        wake_all(wakers);

        info!(
            promise_id = %id,
            "cancelled promise and pending descendants"
        );
        Ok(cancelled)
    }

    fn expire_deadline_op(&self, id: PromiseId) -> Result<Promise, PromiseStoreError> {
        let mut state = self.lock_state()?;
        let now = self.now_ms();

        let (promise_status, deadline) = {
            let promise = state
                .promises_by_id
                .get(&id)
                .ok_or(PromiseStoreError::NotFound)?;
            (promise.status, promise.deadline)
        };

        if promise_status.is_terminal() {
            let existing = state
                .promises_by_id
                .get(&id)
                .cloned()
                .ok_or(PromiseStoreError::NotFound)?;
            return Err(PromiseStoreError::AlreadySettled(Box::new(existing)));
        }

        let mut wakers = Vec::new();
        if now >= deadline {
            expire_deadline_inner(&mut state, id, now, &mut wakers);
        }

        let result = state
            .promises_by_id
            .get(&id)
            .cloned()
            .ok_or(PromiseStoreError::NotFound);
        drop(state);
        wake_all(wakers);
        result
    }

    fn update_document_inner(
        &self,
        req: SignedRequest<UpdateDocumentRequest>,
    ) -> Result<Promise, PromiseStoreError> {
        // Step 1: verify actor signature before any state access.
        req.verify(self.verifier.as_ref())?;

        let mut state = self.lock_state()?;
        let now = self.now_ms();
        let id = req.payload.promise_id;

        // Step 2: load promise by identifier.
        let (promise_status, deadline, requester_identity, doc_version, task_snapshot) = {
            let promise = state
                .promises_by_id
                .get(&id)
                .ok_or(PromiseStoreError::NotFound)?;
            // Step 3: return AlreadySettled before checking deadline.
            if promise.status.is_terminal() {
                return Err(PromiseStoreError::AlreadySettled(Box::new(promise.clone())));
            }
            let task_snap = promise
                .task
                .as_ref()
                .map(|task| (task.fence, task.locked_by.clone(), task.lock_expires_at));
            (
                promise.status,
                promise.deadline,
                promise.requester_identity.clone(),
                promise.document_version,
                task_snap,
            )
        };
        let _ = promise_status;

        // Step 4: verify actor authority and expected_fence presence before lazy expiry.
        let expected_task_fence = match task_snapshot.as_ref() {
            None => {
                if req.actor != requester_identity {
                    return Err(PromiseStoreError::NotOwner);
                }
                if req.payload.expected_fence.is_some() {
                    return Err(PromiseStoreError::FenceMismatch);
                }
                None
            }
            Some((_, locked_by, _)) => {
                if locked_by.as_ref() != Some(&req.actor) {
                    return Err(PromiseStoreError::NotOwner);
                }
                let Some(expected_fence) = req.payload.expected_fence else {
                    return Err(PromiseStoreError::FenceMismatch);
                };
                Some(expected_fence)
            }
        };

        // Step 5: check deadline and expire if overdue.
        if now >= deadline {
            let mut wakers = Vec::new();
            expire_deadline_inner(&mut state, id, now, &mut wakers);
            drop(state);
            wake_all(wakers);
            return Err(PromiseStoreError::DeadlineExpired);
        }

        // Step 6: for task-backed promises, check lease expiry and fence equality.
        if let Some((current_fence, _, lock_expires_at)) = task_snapshot {
            if lock_expires_at.is_some_and(|exp| now >= exp) {
                expire_lease_inner(&mut state, id, now);
                return Err(PromiseStoreError::LeaseExpired);
            }
            if expected_task_fence != Some(current_fence) {
                return Err(PromiseStoreError::FenceMismatch);
            }
        }

        // Step 7: check optimistic document_version.
        if doc_version != req.payload.expected_document_version {
            return Err(PromiseStoreError::DocumentVersionConflict {
                expected: req.payload.expected_document_version,
                actual: doc_version,
            });
        }

        // Step 8: validate and normalize the incoming document.
        let (normalized_doc, _, _) =
            validate_and_normalize_document(req.payload.document, &self.config)?;

        // Step 9: persist the document and increment document_version without changing task fields.
        let updated = {
            let promise = state
                .promises_by_id
                .get_mut(&id)
                .ok_or(PromiseStoreError::NotFound)?;
            promise.document = normalized_doc;
            promise.document_version = promise.document_version.saturating_add(1);
            promise.clone()
        };
        let content_hash = document_content_hash_hex(&updated.document);
        state.record_audit_event(
            id,
            updated.root_scope.clone(),
            updated.task.as_ref().map(|t| t.id),
            AuditEventType::DocumentUpdated,
            Some(req.actor),
            updated.task.as_ref().map(|t| t.fence),
            Some("pending"),
            "pending",
            now,
            json!({
                "document_version": updated.document_version,
                "content_hash": content_hash,
            }),
        );
        debug!(
            promise_id = %id,
            document_version = updated.document_version,
            "updated promise document"
        );
        Ok(updated)
    }

    fn list_audit_events_inner(
        &self,
        query: AuditEventQuery,
    ) -> Result<AuditEventPage, PromiseStoreError> {
        let effective_limit = query
            .limit
            .unwrap_or(self.config.max_audit_page_size)
            .min(self.config.max_audit_page_size);
        if effective_limit == 0 {
            return Ok(AuditEventPage {
                events: Vec::new(),
                next_after_seq: None,
            });
        }

        let normalized_scope = query.root_scope.map(|scope| scope.to_lowercase());
        let state = self.lock_state()?;
        let take_limit = effective_limit.saturating_add(1);
        let mut matched: Vec<PromiseAuditEvent> = state
            .audit_events
            .iter()
            .filter(|ev| {
                if let Some(pid) = query.promise_id {
                    if ev.promise_id != pid {
                        return false;
                    }
                }
                if let Some(ref scope) = normalized_scope {
                    if ev.root_scope != *scope {
                        return false;
                    }
                }
                if let Some(after) = query.after_seq {
                    if ev.seq <= after {
                        return false;
                    }
                }
                true
            })
            .take(take_limit)
            .cloned()
            .collect();

        let has_more = matched.len() > effective_limit;
        if has_more {
            matched.truncate(effective_limit);
        }
        let next_after_seq = if has_more {
            matched.last().map(|ev| ev.seq)
        } else {
            None
        };
        Ok(AuditEventPage {
            events: matched,
            next_after_seq,
        })
    }

    fn validate_schedule_request(
        &self,
        req: &CreateScheduleRequest,
    ) -> Result<(String, CronSchedule), PromiseStoreError> {
        let segment = NameSegment::parse(&req.unique_name, self.name_limits).map_err(|err| {
            PromiseStoreError::InvalidSchedule {
                reason: format!("invalid schedule name: {err}"),
            }
        })?;
        let normalized = segment.as_str().to_owned();
        let max_fired_name_len = format!("sched-{normalized}-{}", u64::MAX).len();
        if max_fired_name_len > self.name_limits.max_segment_bytes
            || max_fired_name_len > self.name_limits.max_name_bytes
            || max_fired_name_len > self.config.max_name_bytes
        {
            return Err(PromiseStoreError::InvalidSchedule {
                reason: String::from(
                    "schedule name leaves insufficient space for deterministic fire timestamp suffix",
                ),
            });
        }
        if req.action_name.is_empty()
            || req.action_name.len() > self.config.max_name_bytes
            || req.version.is_empty()
            || req.version.len() > self.config.max_name_bytes
        {
            return Err(PromiseStoreError::LimitExceeded);
        }
        if req.data.encoded_byte_len() > self.config.max_data_bytes {
            return Err(PromiseStoreError::LimitExceeded);
        }
        let metadata_bytes: usize = req
            .metadata
            .iter()
            .map(|(k, v)| k.len().saturating_add(v.len()))
            .sum();
        if metadata_bytes > self.config.max_metadata_bytes {
            return Err(PromiseStoreError::LimitExceeded);
        }
        if req.promise_timeout_ms == 0
            || req.promise_timeout_ms > self.config.max_deadline_duration_ms
        {
            return Err(PromiseStoreError::InvalidSchedule {
                reason: format!(
                    "promise_timeout_ms must be within 1..={}",
                    self.config.max_deadline_duration_ms
                ),
            });
        }
        let cron = CronSchedule::parse(&req.cron, &req.timezone).map_err(|err| {
            PromiseStoreError::InvalidSchedule {
                reason: err.to_string(),
            }
        })?;
        Ok((normalized, cron))
    }

    fn create_schedule_inner(
        &self,
        req: SignedRequest<CreateScheduleRequest>,
    ) -> Result<CreateScheduleOutcome, PromiseStoreError> {
        req.verify(self.verifier.as_ref())?;
        let (normalized_name, cron) = self.validate_schedule_request(&req.payload)?;
        let data_hash = req.payload.data.compute_blake3_hash()?;
        let schedule_id = ScheduleId::from_unique_name(&normalized_name);

        let mut state = self.lock_state()?;
        let now = self.now_ms();

        if let Some(&existing_id) = state.schedule_ids_by_name.get(&normalized_name) {
            if let Some(existing) = state.schedules_by_id.get(&existing_id) {
                let matches = existing.status != ScheduleStatus::Deleted
                    && existing.requester_identity == req.actor
                    && existing.cron == req.payload.cron
                    && existing.timezone == req.payload.timezone
                    && existing.action_name == req.payload.action_name
                    && existing.version == req.payload.version
                    && existing.data_hash == data_hash
                    && existing.promise_timeout_ms == req.payload.promise_timeout_ms
                    && existing.overlap_policy == req.payload.overlap_policy
                    && existing.misfire_policy == req.payload.misfire_policy;
                if matches {
                    return Ok(CreateScheduleOutcome::Existing(existing.clone()));
                }
                return Err(PromiseStoreError::ParameterConflict);
            }
        }

        let next_run_at =
            cron.next_after_ms(now)
                .map_err(|err| PromiseStoreError::InvalidSchedule {
                    reason: err.to_string(),
                })?;

        let schedule = Schedule {
            id: schedule_id,
            unique_name: normalized_name.clone(),
            cron: req.payload.cron,
            timezone: req.payload.timezone,
            action_name: req.payload.action_name,
            version: req.payload.version,
            data: req.payload.data,
            data_hash,
            metadata: req.payload.metadata,
            promise_timeout_ms: req.payload.promise_timeout_ms,
            overlap_policy: req.payload.overlap_policy,
            misfire_policy: req.payload.misfire_policy,
            status: ScheduleStatus::Active,
            next_run_at: Some(next_run_at),
            last_run_at: None,
            last_promise_id: None,
            requester_identity: req.actor,
            created_at: now,
            updated_at: now,
            retry_policy: None,
            quarantine_policy: None,
        };

        state
            .schedule_ids_by_name
            .insert(normalized_name, schedule_id);
        state.schedules_by_id.insert(schedule_id, schedule.clone());
        Ok(CreateScheduleOutcome::Created(schedule))
    }

    fn pause_schedule_inner(
        &self,
        req: &SignedRequest<PauseScheduleRequest>,
    ) -> Result<Schedule, PromiseStoreError> {
        req.verify(self.verifier.as_ref())?;
        let mut state = self.lock_state()?;
        let now = self.now_ms();
        let id = req.payload.schedule_id;
        let schedule = state
            .schedules_by_id
            .get_mut(&id)
            .ok_or(PromiseStoreError::ScheduleNotFound(id))?;
        if schedule.requester_identity != req.actor {
            return Err(PromiseStoreError::UnauthorizedScheduleAction);
        }
        if schedule.status == ScheduleStatus::Deleted {
            return Err(PromiseStoreError::InvalidSchedule {
                reason: String::from("cannot pause a deleted schedule"),
            });
        }
        if schedule.status == ScheduleStatus::Paused {
            return Ok(schedule.clone());
        }
        schedule.status = ScheduleStatus::Paused;
        schedule.next_run_at = None;
        schedule.updated_at = now;
        Ok(schedule.clone())
    }

    fn resume_schedule_inner(
        &self,
        req: &SignedRequest<ResumeScheduleRequest>,
    ) -> Result<Schedule, PromiseStoreError> {
        req.verify(self.verifier.as_ref())?;
        let mut state = self.lock_state()?;
        let now = self.now_ms();
        let id = req.payload.schedule_id;
        let schedule = state
            .schedules_by_id
            .get_mut(&id)
            .ok_or(PromiseStoreError::ScheduleNotFound(id))?;
        if schedule.requester_identity != req.actor {
            return Err(PromiseStoreError::UnauthorizedScheduleAction);
        }
        if schedule.status == ScheduleStatus::Deleted {
            return Err(PromiseStoreError::InvalidSchedule {
                reason: String::from("cannot resume a deleted schedule"),
            });
        }
        let cron = CronSchedule::parse(&schedule.cron, &schedule.timezone).map_err(|err| {
            PromiseStoreError::InvalidSchedule {
                reason: err.to_string(),
            }
        })?;
        let next_run_at =
            cron.next_after_ms(now)
                .map_err(|err| PromiseStoreError::InvalidSchedule {
                    reason: err.to_string(),
                })?;
        schedule.status = ScheduleStatus::Active;
        schedule.next_run_at = Some(next_run_at);
        schedule.updated_at = now;
        Ok(schedule.clone())
    }

    fn delete_schedule_inner(
        &self,
        req: &SignedRequest<DeleteScheduleRequest>,
    ) -> Result<Schedule, PromiseStoreError> {
        req.verify(self.verifier.as_ref())?;
        let mut state = self.lock_state()?;
        let now = self.now_ms();
        let id = req.payload.schedule_id;
        let schedule = state
            .schedules_by_id
            .get_mut(&id)
            .ok_or(PromiseStoreError::ScheduleNotFound(id))?;
        if schedule.requester_identity != req.actor {
            return Err(PromiseStoreError::UnauthorizedScheduleAction);
        }
        if schedule.status == ScheduleStatus::Deleted {
            return Ok(schedule.clone());
        }
        schedule.status = ScheduleStatus::Deleted;
        schedule.next_run_at = None;
        schedule.updated_at = now;
        Ok(schedule.clone())
    }

    fn list_schedules_inner(
        &self,
        query: ScheduleListQuery,
    ) -> Result<SchedulePage, PromiseStoreError> {
        let effective_limit = query
            .limit
            .unwrap_or(self.config.max_schedule_page_size)
            .min(self.config.max_schedule_page_size);
        if effective_limit == 0 {
            return Ok(SchedulePage {
                schedules: Vec::new(),
                next_after_name: None,
            });
        }

        let after_name = query.after_name.map(|name| name.to_lowercase());
        let state = self.lock_state()?;
        let take_limit = effective_limit.saturating_add(1);
        let mut matched: Vec<Schedule> = state
            .schedule_ids_by_name
            .iter()
            .filter_map(|(name, id)| {
                if let Some(ref cursor) = after_name {
                    if name <= cursor {
                        return None;
                    }
                }
                let sched = state.schedules_by_id.get(id)?;
                if let Some(status) = query.status {
                    if sched.status != status {
                        return None;
                    }
                }
                Some(sched.clone())
            })
            .take(take_limit)
            .collect();

        let has_more = matched.len() > effective_limit;
        if has_more {
            matched.truncate(effective_limit);
        }
        let next_after_name = if has_more {
            matched.last().map(|sched| sched.unique_name.clone())
        } else {
            None
        };
        Ok(SchedulePage {
            schedules: matched,
            next_after_name,
        })
    }

    fn tick_schedules_inner(&self) -> Result<TickSchedulesReport, PromiseStoreError> {
        let mut state = self.lock_state()?;
        let now = self.now_ms();
        let mut report = TickSchedulesReport::default();
        let mut wakers = Vec::new();

        let mut due_ids: Vec<(u64, ScheduleId)> = state
            .schedules_by_id
            .values()
            .filter_map(|sched| {
                if sched.status != ScheduleStatus::Active {
                    return None;
                }
                let next_run_at = sched.next_run_at?;
                if next_run_at <= now {
                    Some((next_run_at, sched.id))
                } else {
                    None
                }
            })
            .collect();
        due_ids.sort_unstable();

        for (first_due, sched_id) in due_ids {
            self.process_due_schedule_in_state(
                &mut state,
                sched_id,
                first_due,
                now,
                &mut report,
                &mut wakers,
            )?;
        }

        populate_ready_and_next_wake(&state, now, &mut report);
        drop(state);
        wake_all(wakers);
        Ok(report)
    }

    fn process_due_schedule_in_state(
        &self,
        state: &mut MemoryState,
        sched_id: ScheduleId,
        first_due: u64,
        now: u64,
        report: &mut TickSchedulesReport,
        wakers: &mut Vec<Waker>,
    ) -> Result<(), PromiseStoreError> {
        let Some(mut sched) = state.schedules_by_id.get(&sched_id).cloned() else {
            return Ok(());
        };
        let cron = CronSchedule::parse(&sched.cron, &sched.timezone).map_err(|err| {
            PromiseStoreError::InvalidSchedule {
                reason: err.to_string(),
            }
        })?;
        let next_future =
            cron.next_after_ms(now)
                .map_err(|err| PromiseStoreError::InvalidSchedule {
                    reason: err.to_string(),
                })?;

        let slots = select_misfire_slots(
            &cron,
            first_due,
            now,
            sched.misfire_policy,
            self.config.max_schedule_catch_up_runs,
        )?;

        for fire_ts in slots {
            if !apply_overlap_in_state(state, &sched, fire_ts, now, report, wakers) {
                break;
            }
            let (promise_id, created) =
                spawn_scheduled_task_in_state(state, &sched, fire_ts, now, self.name_limits)?;
            if created {
                report.fired_promise_ids.push(promise_id);
            }
            sched.last_run_at = Some(fire_ts);
            sched.last_promise_id = Some(promise_id);
        }

        sched.next_run_at = Some(next_future);
        sched.updated_at = now;
        state.schedules_by_id.insert(sched_id, sched);
        Ok(())
    }
}

fn apply_overlap_in_state(
    state: &mut MemoryState,
    sched: &Schedule,
    fire_ts: u64,
    now: u64,
    report: &mut TickSchedulesReport,
    wakers: &mut Vec<Waker>,
) -> bool {
    let Some(last_id) = sched.last_promise_id else {
        return true;
    };
    let last_snap = state
        .promises_by_id
        .get(&last_id)
        .map(|p| (p.status, p.deadline));
    let Some((PromiseStatus::Pending, last_deadline)) = last_snap else {
        return true;
    };
    if now >= last_deadline {
        expire_deadline_inner(state, last_id, now, wakers);
        return true;
    }
    match sched.overlap_policy {
        OverlapPolicy::Skip => {
            report.skipped_schedule_ids.push(sched.id);
            false
        }
        OverlapPolicy::Allow => true,
        OverlapPolicy::CancelPrevious => {
            let cancel_details = json!({
                "schedule_id": sched.id.to_string(),
                "fire_ts": fire_ts,
                "reason": "overlap_cancel_previous",
            });
            cascade_cancel_subtree(
                state,
                last_id,
                &sched.requester_identity,
                None,
                now,
                &cancel_details,
                wakers,
            );
            report.cancelled_promise_ids.push(last_id);
            true
        }
    }
}

fn populate_ready_and_next_wake(state: &MemoryState, now: u64, report: &mut TickSchedulesReport) {
    let mut ready_delayed: Vec<(u64, PromiseId)> = state
        .promises_by_id
        .values()
        .filter_map(|promise| {
            if promise.status != PromiseStatus::Pending || promise.deadline <= now {
                return None;
            }
            let start_at = promise.start_at?;
            if start_at > now {
                return None;
            }
            let task = promise.task.as_ref()?;
            if !matches!(task.status, TaskStatus::Pending | TaskStatus::Unlocked) {
                return None;
            }
            Some((start_at, promise.id))
        })
        .collect();
    ready_delayed.sort_unstable();
    report.ready_delayed_promises = ready_delayed.into_iter().map(|(_, id)| id).collect();

    let min_sched = state
        .schedules_by_id
        .values()
        .filter(|sched| sched.status == ScheduleStatus::Active)
        .filter_map(|sched| sched.next_run_at)
        .filter(|&ts| ts > now)
        .min();
    let min_delayed = state
        .promises_by_id
        .values()
        .filter(|promise| promise.status == PromiseStatus::Pending && promise.task.is_some())
        .filter_map(|promise| promise.start_at)
        .filter(|&ts| ts > now)
        .min();
    report.next_wake_at = match (min_sched, min_delayed) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (Some(a), None) | (None, Some(a)) => Some(a),
        (None, None) => None,
    };
}

fn select_misfire_slots(
    cron: &CronSchedule,
    first_due: u64,
    now: u64,
    policy: MisfirePolicy,
    max_catch_up_runs: u32,
) -> Result<Vec<u64>, PromiseStoreError> {
    match policy {
        MisfirePolicy::SkipMissed => Ok(Vec::new()),
        MisfirePolicy::FireOnce => {
            let mut latest = first_due;
            while latest < now {
                match cron.next_after_ms(latest) {
                    Ok(next) if next <= now => latest = next,
                    Ok(_) => break,
                    Err(err) => {
                        return Err(PromiseStoreError::InvalidSchedule {
                            reason: err.to_string(),
                        });
                    }
                }
            }
            Ok(vec![latest])
        }
        MisfirePolicy::CatchUp { max_runs } => {
            let cap = usize::try_from(max_runs.min(max_catch_up_runs)).unwrap_or(0);
            if cap == 0 {
                return Ok(Vec::new());
            }
            let mut slots = Vec::with_capacity(cap);
            slots.push(first_due);
            if cap > 1 && first_due < now {
                let extra = cron
                    .fire_times_between(first_due, now, cap - 1)
                    .map_err(|err| PromiseStoreError::InvalidSchedule {
                        reason: err.to_string(),
                    })?;
                slots.extend(extra);
            }
            Ok(slots)
        }
    }
}

fn spawn_scheduled_task_in_state(
    state: &mut MemoryState,
    schedule: &Schedule,
    fire_ts: u64,
    now: u64,
    name_limits: NameLimits,
) -> Result<(PromiseId, bool), PromiseStoreError> {
    let raw_name = format!("sched-{}-{fire_ts}", schedule.unique_name);
    let parsed = PromiseName::parse(&raw_name, name_limits)?;
    let unique_name = parsed.as_str().to_owned();
    let promise_id = parsed.promise_id();

    if let Some(&existing_id) = state.ids_by_name.get(&unique_name) {
        return Ok((existing_id, false));
    }

    let deadline = fire_ts.saturating_add(schedule.promise_timeout_ms);
    let task = Task {
        id: TaskId::from_promise_name(&unique_name),
        task_name: TaskId::task_name_for(&unique_name),
        status: TaskStatus::Pending,
        fence: 0,
        locked_by: None,
        lock_expires_at: None,
        settled_by: None,
        attempt: 1,
        max_attempts: 1,
        retry_policy: None,
        last_error: None,
    };

    let promise = Promise {
        id: promise_id,
        unique_name: unique_name.clone(),
        root_scope: parsed.root_name().to_owned(),
        root: None,
        parent: None,
        detached: false,
        action_name: schedule.action_name.clone(),
        version: schedule.version.clone(),
        data: schedule.data.clone(),
        data_hash: schedule.data_hash,
        metadata: schedule.metadata.clone(),
        requester_identity: schedule.requester_identity.clone(),
        settled_by: None,
        result: None,
        start_at: None,
        deadline,
        status: PromiseStatus::Pending,
        task: Some(task),
        document: PromiseDocument::None,
        document_version: 0,
        quarantine_policy: None,
    };

    state.ids_by_name.insert(unique_name, promise_id);
    state.promises_by_id.insert(promise_id, promise.clone());
    state.created_at_by_id.insert(promise_id, now);
    state.record_audit_event(
        promise.id,
        promise.root_scope.clone(),
        promise.task.as_ref().map(|t| t.id),
        AuditEventType::Created,
        Some(promise.requester_identity.clone()),
        promise.task.as_ref().map(|t| t.fence),
        None,
        promise_status_str(promise.status),
        now,
        json!({
            "detached": false,
            "has_task": true,
            "schedule_id": schedule.id.to_string(),
            "fire_ts": fire_ts,
        }),
    );

    Ok((promise_id, true))
}

fn record_created_audit(state: &mut MemoryState, promise: &Promise, now: u64) {
    state.record_audit_event(
        promise.id,
        promise.root_scope.clone(),
        promise.task.as_ref().map(|t| t.id),
        AuditEventType::Created,
        Some(promise.requester_identity.clone()),
        promise.task.as_ref().map(|t| t.fence),
        None,
        promise_status_str(promise.status),
        now,
        json!({
            "detached": promise.detached,
            "has_task": promise.task.is_some(),
        }),
    );
}

fn expand_ancestors_and_audit(
    state: &mut MemoryState,
    ancestors_to_expand: &[PromiseId],
    new_deadline: u64,
    trigger_child_id: PromiseId,
    actor: &ActorPublicKey,
    now: u64,
) {
    let child_id_str = trigger_child_id.to_string();
    for &anc_id in ancestors_to_expand {
        let expanded = if let Some(anc) = state.promises_by_id.get_mut(&anc_id) {
            let old_deadline = anc.deadline;
            anc.deadline = new_deadline;
            Some((
                anc.root_scope.clone(),
                anc.task.as_ref().map(|t| t.id),
                anc.task.as_ref().map(|t| t.fence),
                promise_status_str(anc.status),
                old_deadline,
            ))
        } else {
            None
        };
        if let Some((root_scope, task_id, fence, status_str, old_deadline)) = expanded {
            state.record_audit_event(
                anc_id,
                root_scope,
                task_id,
                AuditEventType::DeadlineExpanded,
                Some(actor.clone()),
                fence,
                Some(status_str),
                status_str,
                now,
                json!({
                    "old_deadline": old_deadline,
                    "new_deadline": new_deadline,
                    "trigger_child_id": child_id_str,
                }),
            );
        }
    }
}

fn apply_task_lock_and_audit(
    state: &mut MemoryState,
    id: PromiseId,
    effective_status: TaskStatus,
    target_status: TaskStatus,
    actor: ActorPublicKey,
    lock_expires_at: u64,
    now: u64,
) -> Result<Promise, PromiseStoreError> {
    let (updated, root_scope, task_id, new_fence) = {
        let promise = state
            .promises_by_id
            .get_mut(&id)
            .ok_or(PromiseStoreError::NotFound)?;
        let (task_id, new_fence) = {
            let task = promise.task.as_mut().ok_or(PromiseStoreError::NotFound)?;
            task.status = target_status;
            task.locked_by = Some(actor.clone());
            task.lock_expires_at = Some(lock_expires_at);
            task.fence = task.fence.saturating_add(1);
            (task.id, task.fence)
        };
        (
            promise.clone(),
            promise.root_scope.clone(),
            task_id,
            new_fence,
        )
    };
    state.record_audit_event(
        id,
        root_scope,
        Some(task_id),
        AuditEventType::Locked,
        Some(actor),
        Some(new_fence),
        Some(task_status_str(effective_status)),
        task_status_str(target_status),
        now,
        json!({ "lock_expires_at": lock_expires_at }),
    );
    debug!(
        promise_id = %id,
        status = ?target_status,
        fence = new_fence,
        lock_expires_at,
        "worker locked task"
    );
    Ok(updated)
}

fn lookup_idempotent(
    state: &MemoryState,
    spec: &CreateSpec,
    data_hash: [u8; 32],
) -> Result<Option<Promise>, PromiseStoreError> {
    // L1: lookup by unique_name runs first.
    if let Some(&existing_id) = state.ids_by_name.get(&spec.unique_name) {
        if let Some(existing) = state.promises_by_id.get(&existing_id) {
            let matches = existing.action_name == spec.action_name
                && existing.version == spec.version
                && existing.task.is_some() == spec.is_task
                && existing.data_hash == data_hash
                && existing.start_at == spec.start_at;
            if matches {
                debug!(
                    promise_id = %existing.id,
                    unique_name = %existing.unique_name,
                    "idempotent replay returns existing promise"
                );
                return Ok(Some(existing.clone()));
            }
            warn!(
                promise_id = %existing.id,
                unique_name = %existing.unique_name,
                "duplicate unique_name conflicts with existing parameters"
            );
            return Err(PromiseStoreError::ParameterConflict);
        }
    }
    Ok(None)
}

fn validate_lineage_for_create(
    state: &MemoryState,
    spec: &CreateSpec,
    parsed: &PromiseName,
    promise_id: PromiseId,
) -> Result<Option<PromiseId>, PromiseStoreError> {
    if parsed.root_name() != spec.root_scope {
        return Err(PromiseStoreError::InvalidLineage);
    }

    let Some(parent_id) = spec.parent else {
        if parsed.parent_name().is_some() {
            return Err(PromiseStoreError::InvalidLineage);
        }
        return Ok(None);
    };

    if parent_id == promise_id {
        return Err(PromiseStoreError::InvalidLineage);
    }

    let parent = state
        .promises_by_id
        .get(&parent_id)
        .ok_or(PromiseStoreError::NotFound)?;

    if parent.root_scope != spec.root_scope {
        return Err(PromiseStoreError::InvalidLineage);
    }

    if parsed.parent_name() != Some(parent.unique_name.as_str()) {
        return Err(PromiseStoreError::InvalidLineage);
    }

    let mut cursor = parent.parent;
    while let Some(anc_id) = cursor {
        if anc_id == promise_id {
            return Err(PromiseStoreError::InvalidLineage);
        }
        cursor = state.promises_by_id.get(&anc_id).and_then(|p| p.parent);
    }

    Ok(Some(parent.root.unwrap_or(parent.id)))
}

fn collect_ancestors_to_expand(
    state: &MemoryState,
    parent: Option<PromiseId>,
    detached: bool,
    deadline: u64,
    now: u64,
    max_deadline_duration_ms: u64,
) -> Result<Vec<PromiseId>, PromiseStoreError> {
    let mut ancestors_to_expand = Vec::new();
    if detached {
        return Ok(ancestors_to_expand);
    }
    let mut cursor = parent;
    while let Some(anc_id) = cursor {
        let Some(anc) = state.promises_by_id.get(&anc_id) else {
            break;
        };
        if anc.deadline < deadline {
            let anc_created_at = state.created_at_by_id.get(&anc_id).copied().unwrap_or(now);
            let anc_effective_start = anc.start_at.unwrap_or(anc_created_at);
            if deadline > anc_effective_start.saturating_add(max_deadline_duration_ms) {
                return Err(PromiseStoreError::InvalidDeadline);
            }
            ancestors_to_expand.push(anc_id);
        }
        if anc.detached {
            break;
        }
        cursor = anc.parent;
    }
    Ok(ancestors_to_expand)
}

fn build_initial_state(
    spec: &CreateSpec,
    deadline: u64,
    now: u64,
) -> Result<(PromiseStatus, Option<Task>), PromiseStoreError> {
    // L2: check past deadline for new records.
    if spec.is_task {
        if deadline <= now {
            warn!(
                unique_name = %spec.unique_name,
                deadline,
                now,
                "rejecting new task with past deadline"
            );
            return Err(PromiseStoreError::PastDeadline);
        }
        let task = Task {
            id: TaskId::from_promise_name(&spec.unique_name),
            task_name: TaskId::task_name_for(&spec.unique_name),
            status: TaskStatus::Pending,
            fence: 0,
            locked_by: None,
            lock_expires_at: None,
            settled_by: None,
            attempt: 1,
            max_attempts: 1,
            retry_policy: None,
            last_error: None,
        };
        Ok((PromiseStatus::Pending, Some(task)))
    } else if deadline <= now {
        Ok((PromiseStatus::Resolved, None))
    } else {
        Ok((PromiseStatus::Pending, None))
    }
}

fn link_child_and_maybe_block_parent(
    state: &mut MemoryState,
    parent_id: PromiseId,
    child_id: PromiseId,
    child_status: PromiseStatus,
    detached: bool,
) {
    state
        .children_by_parent
        .entry(parent_id)
        .or_default()
        .push(child_id);

    // L9: a pending non-detached child blocks its parent while keeping the parent's lock.
    if child_status == PromiseStatus::Pending && !detached {
        if let Some(parent) = state.promises_by_id.get_mut(&parent_id) {
            if let Some(ref mut parent_task) = parent.task {
                if parent_task.status == TaskStatus::Locked {
                    parent_task.status = TaskStatus::Blocked;
                    debug!(
                        parent_id = %parent_id,
                        child_id = %child_id,
                        "parent task entered blocked state"
                    );
                }
            }
        }
    }
}

fn validate_active_worker_lock(
    state: &mut MemoryState,
    id: PromiseId,
    actor: &ActorPublicKey,
    expected_fence: Option<u64>,
    allow_blocked: bool,
    now: u64,
    wakers: &mut Vec<Waker>,
) -> Result<(), PromiseStoreError> {
    let (promise_status, deadline, task_snapshot) = {
        let promise = state
            .promises_by_id
            .get(&id)
            .ok_or(PromiseStoreError::NotFound)?;
        let snapshot = promise.task.as_ref().map(|task| {
            (
                task.status,
                task.fence,
                task.locked_by.clone(),
                task.lock_expires_at,
            )
        });
        (promise.status, promise.deadline, snapshot)
    };

    // L7: deadline expiry precedes all worker writes.
    if promise_status == PromiseStatus::Pending && now >= deadline {
        expire_deadline_inner(state, id, now, wakers);
        return Err(PromiseStoreError::DeadlineExpired);
    }
    if promise_status == PromiseStatus::RejectedTimeout {
        return Err(PromiseStoreError::DeadlineExpired);
    }
    if promise_status.is_terminal() {
        let existing = state
            .promises_by_id
            .get(&id)
            .cloned()
            .ok_or(PromiseStoreError::NotFound)?;
        return Err(PromiseStoreError::AlreadySettled(Box::new(existing)));
    }

    let (task_status, current_fence, locked_by, lock_expires_at) =
        task_snapshot.ok_or(PromiseStoreError::NotLocked)?;

    // L4: lazily expire lease once lock_expires_at passes.
    if locked_by.is_some() && lock_expires_at.is_some_and(|exp| now >= exp) {
        expire_lease_inner(state, id, now);
        return Err(PromiseStoreError::LeaseExpired);
    }

    if task_status == TaskStatus::Blocked && !allow_blocked {
        return Err(PromiseStoreError::BlockedByPendingChildren);
    }
    if !matches!(task_status, TaskStatus::Locked | TaskStatus::Blocked) {
        return Err(PromiseStoreError::NotLocked);
    }

    match locked_by.as_ref() {
        None => return Err(PromiseStoreError::NotLocked),
        Some(owner) if owner != actor => return Err(PromiseStoreError::NotOwner),
        Some(_) => {}
    }

    if expected_fence != Some(current_fence) {
        return Err(PromiseStoreError::FenceMismatch);
    }

    Ok(())
}

fn cascade_cancel_subtree(
    state: &mut MemoryState,
    root_id: PromiseId,
    settled_by: &ActorPublicKey,
    result: Option<&PromisePayload>,
    now: u64,
    details: &serde_json::Value,
    wakers: &mut Vec<Waker>,
) {
    let mut queue = VecDeque::new();
    queue.push_back(root_id);
    while let Some(current_id) = queue.pop_front() {
        if let Some(mut children) = state.children_by_parent.get(&current_id).cloned() {
            children.sort_by(|a, b| {
                let ca = state.created_at_by_id.get(a).copied().unwrap_or(0);
                let cb = state.created_at_by_id.get(b).copied().unwrap_or(0);
                ca.cmp(&cb).then_with(|| a.to_string().cmp(&b.to_string()))
            });
            for child_id in children {
                queue.push_back(child_id);
            }
        }
        let cancelled_meta = if let Some(current) = state.promises_by_id.get_mut(&current_id) {
            if current.status == PromiseStatus::Pending {
                current.status = PromiseStatus::RejectedCancelled;
                current.settled_by = Some(settled_by.clone());
                current.result = result.cloned();
                if let Some(ref mut task) = current.task {
                    task.status = TaskStatus::Cancelled;
                    task.locked_by = None;
                    task.lock_expires_at = None;
                    task.settled_by = Some(settled_by.clone());
                    task.fence = task.fence.saturating_add(1);
                }
                Some((
                    current.root_scope.clone(),
                    current.task.as_ref().map(|t| t.id),
                    current.task.as_ref().map(|t| t.fence),
                ))
            } else {
                None
            }
        } else {
            None
        };
        if let Some((root_scope, task_id, fence)) = cancelled_meta {
            state.record_audit_event(
                current_id,
                root_scope,
                task_id,
                AuditEventType::Cancelled,
                Some(settled_by.clone()),
                fence,
                Some("pending"),
                "rejected_cancelled",
                now,
                details.clone(),
            );
            state.drain_waiters(current_id, wakers);
        }
    }
}

fn expire_lease_inner(state: &mut MemoryState, id: PromiseId, now: u64) {
    let expired_meta = if let Some(promise) = state.promises_by_id.get_mut(&id) {
        if let Some(ref mut task) = promise.task {
            let prior_status = task.status;
            task.locked_by = None;
            task.lock_expires_at = None;
            task.fence = task.fence.saturating_add(1);
            if task.status == TaskStatus::Locked {
                task.status = TaskStatus::Unlocked;
            }
            debug!(
                promise_id = %id,
                status = ?task.status,
                fence = task.fence,
                "expired task lease"
            );
            Some((
                promise.root_scope.clone(),
                task.id,
                task.fence,
                prior_status,
                task.status,
            ))
        } else {
            None
        }
    } else {
        None
    };
    if let Some((root_scope, task_id, fence, prior_status, new_status)) = expired_meta {
        state.record_audit_event(
            id,
            root_scope,
            Some(task_id),
            AuditEventType::LeaseExpired,
            None,
            Some(fence),
            Some(task_status_str(prior_status)),
            task_status_str(new_status),
            now,
            json!({}),
        );
    }
}

fn expire_deadline_inner(
    state: &mut MemoryState,
    id: PromiseId,
    now: u64,
    wakers: &mut Vec<Waker>,
) {
    let (parent_id, detached, root_scope, task_id, fence) = {
        let Some(promise) = state.promises_by_id.get_mut(&id) else {
            return;
        };
        if promise.status.is_terminal() {
            return;
        }
        promise.status = PromiseStatus::RejectedTimeout;
        promise.result = None;
        if let Some(ref mut task) = promise.task {
            task.status = TaskStatus::Expired;
            task.locked_by = None;
            task.lock_expires_at = None;
            task.fence = task.fence.saturating_add(1);
        }
        info!(
            promise_id = %id,
            "expired overdue promise and task"
        );
        (
            promise.parent,
            promise.detached,
            promise.root_scope.clone(),
            promise.task.as_ref().map(|t| t.id),
            promise.task.as_ref().map(|t| t.fence),
        )
    };

    state.record_audit_event(
        id,
        root_scope,
        task_id,
        AuditEventType::Expired,
        None,
        fence,
        Some("pending"),
        "rejected_timeout",
        now,
        json!({}),
    );
    state.drain_waiters(id, wakers);

    if !detached {
        if let Some(pid) = parent_id {
            unblock_parent_if_ready(state, pid, now);
        }
    }
}

fn has_pending_non_detached_task_child(state: &MemoryState, parent_id: PromiseId) -> bool {
    state
        .children_by_parent
        .get(&parent_id)
        .is_some_and(|children| {
            children.iter().any(|child_id| {
                state.promises_by_id.get(child_id).is_some_and(|child| {
                    !child.detached
                        && child.status == PromiseStatus::Pending
                        && child.task.is_some()
                })
            })
        })
}

fn unblock_parent_if_ready(state: &mut MemoryState, parent_id: PromiseId, now: u64) {
    let parent_is_blocked = state.promises_by_id.get(&parent_id).is_some_and(|parent| {
        !parent.status.is_terminal()
            && parent
                .task
                .as_ref()
                .is_some_and(|task| task.status == TaskStatus::Blocked)
    });
    if !parent_is_blocked {
        return;
    }

    let has_pending_non_detached_child =
        state
            .children_by_parent
            .get(&parent_id)
            .is_some_and(|children| {
                children.iter().any(|child_id| {
                    state.promises_by_id.get(child_id).is_some_and(|child| {
                        !child.detached && child.status == PromiseStatus::Pending
                    })
                })
            });

    if has_pending_non_detached_child {
        return;
    }

    if let Some(parent) = state.promises_by_id.get_mut(&parent_id) {
        if let Some(ref mut task) = parent.task {
            let has_live_lock =
                task.locked_by.is_some() && task.lock_expires_at.is_some_and(|exp| now < exp);
            if has_live_lock {
                task.status = TaskStatus::Locked;
            } else {
                task.locked_by = None;
                task.lock_expires_at = None;
                task.status = TaskStatus::Pending;
                task.fence = task.fence.saturating_add(1);
            }
            debug!(
                parent_id = %parent_id,
                status = ?task.status,
                fence = task.fence,
                "unblocked parent task after last child settled"
            );
        }
    }
}

impl PromiseStore for MemoryPromiseStore {
    fn name_limits(&self) -> NameLimits {
        self.name_limits
    }

    fn create_promise(
        &self,
        req: SignedRequest<CreatePromiseRequest>,
    ) -> PromiseFuture<'_, CreateOutcome> {
        Box::pin(async move {
            req.verify(self.verifier.as_ref())?;
            let version = req
                .payload
                .version
                .unwrap_or_else(|| self.config.default_taskless_version.clone());
            self.create_inner(CreateSpec {
                actor: req.actor,
                unique_name: req.payload.unique_name,
                root_scope: req.payload.root_scope,
                parent: req.payload.parent,
                parent_fence: req.payload.parent_fence,
                detached: req.payload.detached,
                action_name: req.payload.action_name,
                version,
                data: req.payload.data,
                metadata: req.payload.metadata,
                start_at: req.payload.start_at,
                deadline: req.payload.deadline,
                document: req.payload.document,
                is_task: false,
            })
        })
    }

    fn create_task(
        &self,
        req: SignedRequest<CreateTaskRequest>,
    ) -> PromiseFuture<'_, CreateOutcome> {
        Box::pin(async move {
            req.verify(self.verifier.as_ref())?;
            self.create_inner(CreateSpec {
                actor: req.actor,
                unique_name: req.payload.unique_name,
                root_scope: req.payload.root_scope,
                parent: req.payload.parent,
                parent_fence: req.payload.parent_fence,
                detached: req.payload.detached,
                action_name: req.payload.action_name,
                version: req.payload.version,
                data: req.payload.data,
                metadata: req.payload.metadata,
                start_at: req.payload.start_at,
                deadline: req.payload.deadline,
                document: req.payload.document,
                is_task: true,
            })
        })
    }

    fn wait_settled(&self, id: PromiseId) -> PromiseFuture<'_, Promise> {
        Box::pin(WaitSettledFuture { store: self, id })
    }

    fn get_by_name<'a>(&'a self, unique_name: &'a str) -> PromiseFuture<'a, Option<Promise>> {
        Box::pin(async move {
            let normalized = unique_name.to_lowercase();
            let state = self.lock_state()?;
            let found = state
                .ids_by_name
                .get(&normalized)
                .and_then(|id| state.promises_by_id.get(id))
                .cloned();
            Ok(found)
        })
    }

    fn get_by_id(&self, id: PromiseId) -> PromiseFuture<'_, Option<Promise>> {
        Box::pin(async move {
            let state = self.lock_state()?;
            Ok(state.promises_by_id.get(&id).cloned())
        })
    }

    fn lock_task(&self, req: SignedRequest<LockTaskRequest>) -> PromiseFuture<'_, Promise> {
        Box::pin(async move { self.lock_task_inner(req) })
    }

    fn renew_lease(&self, req: SignedRequest<RenewLeaseRequest>) -> PromiseFuture<'_, Promise> {
        Box::pin(async move { self.renew_lease_inner(&req) })
    }

    fn release_lock(&self, req: SignedRequest<ReleaseLockRequest>) -> PromiseFuture<'_, Promise> {
        Box::pin(async move { self.release_lock_inner(&req) })
    }

    fn expire_lease(&self, id: PromiseId) -> PromiseFuture<'_, Promise> {
        Box::pin(async move { self.expire_lease_op(id) })
    }

    fn settle_promise(
        &self,
        req: SignedRequest<SettlePromiseRequest>,
    ) -> PromiseFuture<'_, Promise> {
        Box::pin(async move { self.settle_promise_inner(req) })
    }

    fn settle_task(&self, req: SignedRequest<SettleTaskRequest>) -> PromiseFuture<'_, Promise> {
        Box::pin(async move { self.settle_task_inner(req) })
    }

    fn cancel(&self, req: SignedRequest<CancelPromiseRequest>) -> PromiseFuture<'_, Promise> {
        Box::pin(async move { self.cancel_inner(&req) })
    }

    fn expire_deadline(&self, id: PromiseId) -> PromiseFuture<'_, Promise> {
        Box::pin(async move { self.expire_deadline_op(id) })
    }

    fn update_document(
        &self,
        req: SignedRequest<UpdateDocumentRequest>,
    ) -> PromiseFuture<'_, Promise> {
        Box::pin(async move { self.update_document_inner(req) })
    }

    fn list_audit_events(&self, query: AuditEventQuery) -> PromiseFuture<'_, AuditEventPage> {
        Box::pin(async move { self.list_audit_events_inner(query) })
    }

    fn poll_pending_task(
        &self,
        capabilities: &[(String, String)],
    ) -> PromiseFuture<'_, Option<Promise>> {
        let capabilities = capabilities.to_vec();
        Box::pin(async move {
            if capabilities.is_empty() {
                return Ok(None);
            }
            let state = self.lock_state()?;
            let now = self.now_ms();
            let mut best: Option<(u64, PromiseId, &Promise)> = None;
            for promise in state.promises_by_id.values() {
                if promise.status != PromiseStatus::Pending
                    || promise.deadline <= now
                    || promise.start_at.is_some_and(|t| t > now)
                {
                    continue;
                }
                let Some(task) = promise.task.as_ref() else {
                    continue;
                };
                if !matches!(task.status, TaskStatus::Pending | TaskStatus::Unlocked) {
                    continue;
                }
                let matches_capability = capabilities.iter().any(|(action, version)| {
                    action == &promise.action_name && version == &promise.version
                });
                if !matches_capability {
                    continue;
                }
                let created_at = state
                    .created_at_by_id
                    .get(&promise.id)
                    .copied()
                    .unwrap_or(0);
                let replace = match best {
                    None => true,
                    Some((best_created, best_id, _)) => {
                        (created_at, promise.id) < (best_created, best_id)
                    }
                };
                if replace {
                    best = Some((created_at, promise.id, promise));
                }
            }
            Ok(best.map(|(_, _, promise)| promise.clone()))
        })
    }

    fn create_schedule(
        &self,
        req: SignedRequest<CreateScheduleRequest>,
    ) -> PromiseFuture<'_, CreateScheduleOutcome> {
        Box::pin(async move { self.create_schedule_inner(req) })
    }

    fn get_schedule_by_id(&self, id: ScheduleId) -> PromiseFuture<'_, Option<Schedule>> {
        Box::pin(async move {
            let state = self.lock_state()?;
            Ok(state.schedules_by_id.get(&id).cloned())
        })
    }

    fn get_schedule_by_name<'a>(
        &'a self,
        unique_name: &'a str,
    ) -> PromiseFuture<'a, Option<Schedule>> {
        Box::pin(async move {
            let normalized = unique_name.to_lowercase();
            let state = self.lock_state()?;
            let found = state
                .schedule_ids_by_name
                .get(&normalized)
                .and_then(|id| state.schedules_by_id.get(id))
                .cloned();
            Ok(found)
        })
    }

    fn pause_schedule(
        &self,
        req: SignedRequest<PauseScheduleRequest>,
    ) -> PromiseFuture<'_, Schedule> {
        Box::pin(async move { self.pause_schedule_inner(&req) })
    }

    fn resume_schedule(
        &self,
        req: SignedRequest<ResumeScheduleRequest>,
    ) -> PromiseFuture<'_, Schedule> {
        Box::pin(async move { self.resume_schedule_inner(&req) })
    }

    fn delete_schedule(
        &self,
        req: SignedRequest<DeleteScheduleRequest>,
    ) -> PromiseFuture<'_, Schedule> {
        Box::pin(async move { self.delete_schedule_inner(&req) })
    }

    fn list_schedules(&self, query: ScheduleListQuery) -> PromiseFuture<'_, SchedulePage> {
        Box::pin(async move { self.list_schedules_inner(query) })
    }

    fn tick_schedules(&self) -> PromiseFuture<'_, TickSchedulesReport> {
        Box::pin(async move { self.tick_schedules_inner() })
    }

    fn get_quarantine<'a>(
        &'a self,
        _action_name: &'a str,
        _version: &'a str,
        _scope_key: &'a str,
    ) -> PromiseFuture<'a, Option<QuarantineRecord>> {
        Box::pin(async move { todo!("Story 9 Step 2") })
    }

    fn list_quarantines(&self, _query: QuarantineListQuery) -> PromiseFuture<'_, QuarantinePage> {
        Box::pin(async move { todo!("Story 9 Step 2") })
    }

    fn clear_quarantine(
        &self,
        _req: SignedRequest<ClearQuarantineRequest>,
    ) -> PromiseFuture<'_, Option<QuarantineRecord>> {
        Box::pin(async move { todo!("Story 9 Step 2") })
    }
}
