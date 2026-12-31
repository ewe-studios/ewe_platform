//! In-memory [`PromiseStore`] implementation backed by a mutex-guarded state map.

use crate::durable::promises::shared::error::PromiseStoreError;
use crate::durable::promises::shared::naming::{NameLimits, NameSegment, PromiseName};
use crate::durable::promises::shared::scope::{
    is_scope_equal_or_narrower, normalize_and_validate_action_scope, scope_matches_filter,
};
use crate::durable::promises::shared::store::{PromiseFuture, PromiseStore};
use crate::durable::promises::shared::types::{
    decode_quarantine_cursor, encode_quarantine_cursor, normalize_ancestry_group_id,
    validate_and_normalize_document, ActionFailureCount, AncestrySnapshot, ApprovalDecision,
    ApprovalRequest, ApprovalStatus, AuditDeleteFilter, AuditEntryId, AuditEventPage,
    AuditEventQuery, AuditEventType, AuditStreamFilter, CancelPromiseRequest,
    ClearQuarantineRequest, ConsumeApprovalRequest, CreateOutcome, CreatePromiseRequest,
    CreateScheduleOutcome, CreateScheduleRequest, CreateTaskRequest, DeadLetterPage,
    DeadLetterQuery, DeleteScheduleRequest, GuardAuditEntry, GuardAuditStatus, LockTaskRequest,
    MisfirePolicy, NoopQuarantineAlertSink, OperationalMetrics, OperationalMetricsQuery,
    OverlapPolicy, PauseScheduleRequest, Promise, PromiseAuditEvent, PromiseConfig,
    PromiseDocument, PromiseId, PromisePage, PromisePayload, PromiseStatus, PromiseStreamFilter,
    QuarantineAlert, QuarantineAlertKind, QuarantineAlertSink, QuarantineListQuery, QuarantinePage,
    QuarantinePolicy, QuarantineRecord, QuarantineStatus, ReleaseLockRequest, RenewLeaseRequest,
    ResumeScheduleRequest, RetryPolicy, Schedule, ScheduleId, ScheduleListQuery, SchedulePage,
    ScheduleStatus, SettlePromiseRequest, SettleTaskRequest, SignedRequest, Task, TaskId,
    TaskStatus, TickSchedulesReport, TriggerOutcome, TriggerPromiseRequest, TriggerTarget,
    UpdateDocumentRequest,
};
use core::future::Future;
use core::pin::Pin;
use core::task::{Context, Poll, Waker};
use foundation_compact::cron::{CronSchedule, HolidayCalendar, HolidayPolicy};
use foundation_compact::crypto::{ActorPublicKey, SignatureVerifier};
use foundation_compact::time::unix_millis;
use foundation_compact::uuid::UuidV8;
use foundation_context::sync::Mutex;
use foundation_context::Ctx;
use serde_json::{json, Value as JsonValue};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::Arc;
use tracing::{debug, info, warn};

#[derive(Clone)]
struct MemoryState {
    promises_by_id: BTreeMap<PromiseId, Promise>,
    ids_by_name: BTreeMap<String, PromiseId>,
    children_by_parent: BTreeMap<PromiseId, Vec<PromiseId>>,
    created_at_by_id: BTreeMap<PromiseId, u64>,
    settled_at_by_id: BTreeMap<PromiseId, u64>,
    waiters: BTreeMap<PromiseId, Vec<Waker>>,
    audit_events: Vec<PromiseAuditEvent>,
    next_audit_seq: u64,
    schedules_by_id: BTreeMap<ScheduleId, Schedule>,
    schedule_ids_by_name: BTreeMap<String, ScheduleId>,
    quarantines: BTreeMap<(String, String, String), QuarantineRecord>,
    approvals_by_id: BTreeMap<String, ApprovalRequest>,
    guard_audit_entries: BTreeMap<String, GuardAuditEntry>,
}

impl Default for MemoryState {
    fn default() -> Self {
        Self {
            promises_by_id: BTreeMap::new(),
            ids_by_name: BTreeMap::new(),
            children_by_parent: BTreeMap::new(),
            created_at_by_id: BTreeMap::new(),
            settled_at_by_id: BTreeMap::new(),
            waiters: BTreeMap::new(),
            audit_events: Vec::new(),
            next_audit_seq: 1,
            schedules_by_id: BTreeMap::new(),
            schedule_ids_by_name: BTreeMap::new(),
            quarantines: BTreeMap::new(),
            approvals_by_id: BTreeMap::new(),
            guard_audit_entries: BTreeMap::new(),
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
    match doc {
        PromiseDocument::None => None,
        PromiseDocument::External(meta) | PromiseDocument::Inline { metadata: meta, .. } => {
            let hash = meta.content_hash.as_ref()?;
            let mut out = String::with_capacity(64);
            for &byte in hash {
                out.push(HEX[(byte >> 4) as usize] as char);
                out.push(HEX[(byte & 0x0f) as usize] as char);
            }
            Some(out)
        }
        PromiseDocument::Cas(cas_ref) => Some(cas_ref.content_digest.to_hex()),
    }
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
    retry_policy: Option<RetryPolicy>,
    quarantine_policy: Option<QuarantinePolicy>,
    ancestry_group_id: Option<String>,
    awaiting_trigger: bool,
    scope: Option<String>,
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

#[derive(Clone, Copy)]
enum ScopeFilter<'a> {
    Unfiltered,
    Enforce(Option<&'a str>),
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

    fn emit_alerts(&self, alerts: Vec<QuarantineAlert>) {
        for alert in alerts {
            self.alert_sink.on_alert(alert);
        }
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

    #[allow(clippy::too_many_lines)]
    fn create_inner(&self, mut spec: CreateSpec) -> Result<CreateOutcome, PromiseStoreError> {
        // Step 1: validate retry policy, quarantine policy, and ancestry_group_id before accessing state.
        if let Some(policy) = spec.retry_policy {
            policy.validate(self.config.max_retry_attempts)?;
        }
        let effective_quarantine_policy = spec
            .quarantine_policy
            .or(self.config.default_quarantine_policy);
        if let Some(policy) = effective_quarantine_policy {
            policy.validate()?;
        }
        spec.ancestry_group_id = spec
            .ancestry_group_id
            .as_deref()
            .map(|raw| normalize_ancestry_group_id(raw, self.config.max_ancestry_group_id_bytes))
            .transpose()?;
        spec.scope = spec
            .scope
            .as_deref()
            .map(|raw| normalize_and_validate_action_scope(raw, self.config.max_scope_bytes))
            .transpose()?;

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
        if let Some(existing) =
            lookup_idempotent(&state, &spec, data_hash, effective_quarantine_policy)?
        {
            let ancestry = existing
                .ancestry_group_id
                .as_deref()
                .map(|group_id| compute_ancestry_snapshot(&state, group_id, Some(existing.id)));
            return Ok(CreateOutcome::existing(existing, ancestry));
        }

        // Step 5: enforce remaining limits, validate document, verify parent task lock, check deadline, and persist.
        self.validate_create_limits(&spec)?;
        let (document, _, _) =
            validate_and_normalize_document(std::mem::take(&mut spec.document), &self.config)?;

        if let Some(parent_id) = spec.parent {
            let mut wakers = Vec::new();
            let mut alerts = Vec::new();
            if let Err(err) = validate_active_worker_lock(
                &mut state,
                parent_id,
                &spec.actor,
                spec.parent_fence,
                true,
                now,
                self.config.default_quarantine_policy,
                &mut wakers,
                &mut alerts,
            ) {
                drop(state);
                wake_all(wakers);
                self.emit_alerts(alerts);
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

        // Step 6: enforce quarantine gating for new promises and tasks.
        let q_key = (
            spec.action_name.clone(),
            spec.version.clone(),
            spec.root_scope.clone(),
        );
        if let Some(record) = state.quarantines.get_mut(&q_key) {
            if record.status == QuarantineStatus::Quarantined && record.quarantine_level > 0 {
                let effective_every = record.policy.effective_probe_every(record.quarantine_level);
                if !record.probe_in_flight
                    && record.requests_since_probe.saturating_add(1) >= effective_every
                {
                    record.probe_in_flight = true;
                    record.probe_promise_id = Some(promise_id);
                    record.requests_since_probe = 0;
                    record.updated_at = now;
                } else {
                    record.requests_since_probe = record.requests_since_probe.saturating_add(1);
                    record.requests_rejected = record.requests_rejected.saturating_add(1);
                    record.updated_at = now;
                    let alert = QuarantineAlert {
                        kind: QuarantineAlertKind::Rejected,
                        action_name: record.action_name.clone(),
                        version: record.version.clone(),
                        scope_key: record.scope_key.clone(),
                        quarantine_level: record.quarantine_level,
                        consecutive_failures: record.consecutive_failures,
                        requests_rejected: record.requests_rejected,
                        occurred_at: now,
                    };
                    let err = PromiseStoreError::Quarantined {
                        action_name: record.action_name.clone(),
                        version: record.version.clone(),
                        scope_key: record.scope_key.clone(),
                        quarantine_level: record.quarantine_level,
                        requests_rejected: record.requests_rejected,
                    };
                    drop(state);
                    self.alert_sink.on_alert(alert);
                    return Err(err);
                }
            }
        }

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
            quarantine_policy: effective_quarantine_policy,
            ancestry_group_id: spec.ancestry_group_id,
            awaiting_trigger: spec.awaiting_trigger,
            trigger_payload: None,
            triggered_at: None,
            scope: spec.scope,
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
        if status.is_terminal() {
            state.settled_at_by_id.insert(promise_id, now);
        }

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

        let ancestry = promise
            .ancestry_group_id
            .as_deref()
            .map(|group_id| compute_ancestry_snapshot(&state, group_id, Some(promise.id)));

        info!(
            promise_id = %promise.id,
            unique_name = %promise.unique_name,
            is_task = spec.is_task,
            status = ?promise.status,
            "created durable promise"
        );
        Ok(CreateOutcome::created(promise, ancestry))
    }

    #[allow(clippy::too_many_lines)]
    fn lock_task_inner(
        &self,
        req: SignedRequest<LockTaskRequest>,
        scope_filter: ScopeFilter<'_>,
    ) -> Result<Promise, PromiseStoreError> {
        if let ScopeFilter::Enforce(Some(ws)) = scope_filter {
            normalize_and_validate_action_scope(ws, self.config.max_scope_bytes)?;
        }
        req.verify(self.verifier.as_ref())?;
        if req.payload.lease_duration_ms <= 0 {
            return Err(PromiseStoreError::InvalidLeaseDuration);
        }

        let mut state = self.lock_state()?;
        let now = self.now_ms();
        let id = req.payload.promise_id;

        let (
            promise_status,
            awaiting_trigger,
            start_at,
            deadline,
            task_status,
            locked_by_some,
            lock_expired,
        ) = {
            let promise = state
                .promises_by_id
                .get(&id)
                .ok_or(PromiseStoreError::NotFound)?;
            if let ScopeFilter::Enforce(worker_scope) = scope_filter {
                if !scope_matches_filter(promise.scope.as_deref(), worker_scope) {
                    return Err(PromiseStoreError::ScopeMismatch);
                }
            }
            let task = promise.task.as_ref().ok_or(PromiseStoreError::NotFound)?;
            let lock_expired =
                task.locked_by.is_some() && task.lock_expires_at.is_some_and(|exp| now >= exp);
            (
                promise.status,
                promise.awaiting_trigger,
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
            let mut alerts = Vec::new();
            expire_deadline_inner(
                &mut state,
                id,
                now,
                self.config.default_quarantine_policy,
                &mut wakers,
                &mut alerts,
            );
            drop(state);
            wake_all(wakers);
            self.emit_alerts(alerts);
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

        if awaiting_trigger {
            if start_at.is_none_or(|scheduled| scheduled > now) {
                return Err(PromiseStoreError::AwaitingTrigger { start_at });
            }
        } else if let Some(scheduled_start) = start_at {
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
        let mut alerts = Vec::new();
        if let Err(err) = validate_active_worker_lock(
            &mut state,
            id,
            &req.actor,
            Some(req.payload.fence),
            true,
            now,
            self.config.default_quarantine_policy,
            &mut wakers,
            &mut alerts,
        ) {
            drop(state);
            wake_all(wakers);
            self.emit_alerts(alerts);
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
        let mut alerts = Vec::new();
        if let Err(err) = validate_active_worker_lock(
            &mut state,
            id,
            &req.actor,
            Some(req.payload.fence),
            true,
            now,
            self.config.default_quarantine_policy,
            &mut wakers,
            &mut alerts,
        ) {
            drop(state);
            wake_all(wakers);
            self.emit_alerts(alerts);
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
            let mut alerts = Vec::new();
            expire_deadline_inner(
                &mut state,
                id,
                now,
                self.config.default_quarantine_policy,
                &mut wakers,
                &mut alerts,
            );
            drop(state);
            wake_all(wakers);
            self.emit_alerts(alerts);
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

    #[allow(clippy::too_many_lines)]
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
            let mut alerts = Vec::new();
            expire_deadline_inner(
                &mut state,
                id,
                now,
                self.config.default_quarantine_policy,
                &mut wakers,
                &mut alerts,
            );
            drop(state);
            wake_all(wakers);
            self.emit_alerts(alerts);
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
        state.settled_at_by_id.insert(id, now);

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

        let mut alerts = Vec::new();
        apply_quarantine_settlement_in_state(
            &mut state,
            id,
            &updated.action_name,
            &updated.version,
            &updated.root_scope,
            None,
            None,
            updated.status,
            updated
                .quarantine_policy
                .or(self.config.default_quarantine_policy),
            now,
            &mut alerts,
        );

        let mut wakers = Vec::new();
        state.drain_waiters(id, &mut wakers);
        drop(state);
        wake_all(wakers);
        self.emit_alerts(alerts);

        info!(
            promise_id = %id,
            status = ?updated.status,
            "settled taskless promise"
        );
        Ok(updated)
    }

    #[allow(clippy::too_many_lines)]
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
        let mut alerts = Vec::new();
        if let Err(err) = validate_active_worker_lock(
            &mut state,
            id,
            &req.actor,
            Some(req.payload.fence),
            false,
            now,
            self.config.default_quarantine_policy,
            &mut wakers,
            &mut alerts,
        ) {
            drop(state);
            wake_all(wakers);
            self.emit_alerts(alerts);
            return Err(err);
        }

        let (task_status, promise_status) = match req.payload.status {
            TaskStatus::Fulfilled => (TaskStatus::Fulfilled, PromiseStatus::Resolved),
            TaskStatus::Failed => (TaskStatus::Failed, PromiseStatus::RejectedFailed),
            _ => return Err(PromiseStoreError::InvalidSettlementStatus),
        };

        let (stored_version, deadline, attempt, max_attempts, retry_policy) = {
            let promise = state
                .promises_by_id
                .get(&id)
                .ok_or(PromiseStoreError::NotFound)?;
            let task = promise.task.as_ref().ok_or(PromiseStoreError::NotLocked)?;
            (
                promise.version.clone(),
                promise.deadline,
                task.attempt,
                task.max_attempts,
                task.retry_policy,
            )
        };
        if stored_version != req.payload.version {
            return Err(PromiseStoreError::VersionMismatch);
        }

        // Reschedule retryable failures within attempt budget and deadline.
        if req.payload.status == TaskStatus::Failed
            && req.payload.retryable
            && attempt < max_attempts
        {
            if let Some(policy) = retry_policy {
                let delay_ms = {
                    let rng = self.ctx.rng();
                    let mut guard = rng.lock().map_err(|_| {
                        PromiseStoreError::Storage(String::from("context rng lock poisoned"))
                    })?;
                    policy.compute_delay_ms(attempt, &mut *guard)
                };
                let next_attempt_at = now.saturating_add(delay_ms);
                if next_attempt_at < deadline {
                    let (updated, task_id, new_fence, new_attempt) = {
                        let promise = state
                            .promises_by_id
                            .get_mut(&id)
                            .ok_or(PromiseStoreError::NotFound)?;
                        let (task_id, new_fence, new_attempt) = {
                            let task = promise.task.as_mut().ok_or(PromiseStoreError::NotLocked)?;
                            task.status = TaskStatus::Unlocked;
                            task.locked_by = None;
                            task.lock_expires_at = None;
                            task.fence = task.fence.saturating_add(1);
                            task.attempt = task.attempt.saturating_add(1);
                            task.last_error = req.payload.result;
                            (task.id, task.fence, task.attempt)
                        };
                        promise.start_at = Some(next_attempt_at);
                        (promise.clone(), task_id, new_fence, new_attempt)
                    };

                    state.record_audit_event(
                        id,
                        updated.root_scope.clone(),
                        Some(task_id),
                        AuditEventType::RetryScheduled,
                        Some(req.actor),
                        Some(new_fence),
                        Some("locked"),
                        "unlocked",
                        now,
                        json!({
                            "attempt": new_attempt,
                            "max_attempts": max_attempts,
                            "next_attempt_at": next_attempt_at,
                            "delay_ms": delay_ms,
                        }),
                    );

                    info!(
                        promise_id = %id,
                        attempt = new_attempt,
                        max_attempts,
                        next_attempt_at,
                        delay_ms,
                        "scheduled retry for task"
                    );
                    return Ok(updated);
                }
            }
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
        state.settled_at_by_id.insert(id, now);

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

        apply_quarantine_settlement_in_state(
            &mut state,
            id,
            &updated.action_name,
            &updated.version,
            &updated.root_scope,
            updated.task.as_ref().map(|t| t.id),
            updated.task.as_ref().map(|t| t.fence),
            updated.status,
            updated
                .quarantine_policy
                .or(self.config.default_quarantine_policy),
            now,
            &mut alerts,
        );

        state.drain_waiters(id, &mut wakers);
        drop(state);
        wake_all(wakers);
        self.emit_alerts(alerts);

        info!(
            promise_id = %id,
            promise_status = ?updated.status,
            task_status = ?task_status,
            "settled task and linked promise"
        );
        Ok(updated)
    }

    #[allow(clippy::too_many_lines)]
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
            let mut alerts = Vec::new();
            expire_deadline_inner(
                &mut state,
                id,
                now,
                self.config.default_quarantine_policy,
                &mut wakers,
                &mut alerts,
            );
            drop(state);
            wake_all(wakers);
            self.emit_alerts(alerts);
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
        let mut alerts = Vec::new();
        if now >= deadline {
            expire_deadline_inner(
                &mut state,
                id,
                now,
                self.config.default_quarantine_policy,
                &mut wakers,
                &mut alerts,
            );
        }

        let result = state
            .promises_by_id
            .get(&id)
            .cloned()
            .ok_or(PromiseStoreError::NotFound);
        drop(state);
        wake_all(wakers);
        self.emit_alerts(alerts);
        result
    }

    #[allow(clippy::too_many_lines)]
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
            let mut alerts = Vec::new();
            expire_deadline_inner(
                &mut state,
                id,
                now,
                self.config.default_quarantine_policy,
                &mut wakers,
                &mut alerts,
            );
            drop(state);
            wake_all(wakers);
            self.emit_alerts(alerts);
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
    ) -> Result<(String, CronSchedule, Option<String>), PromiseStoreError> {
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
        if let Some(policy) = req.retry_policy {
            policy.validate(self.config.max_retry_attempts)?;
        }
        if let Some(policy) = req.quarantine_policy {
            policy.validate()?;
        }
        let normalized_ancestry_group_id = req
            .ancestry_group_id
            .as_deref()
            .map(|raw| normalize_ancestry_group_id(raw, self.config.max_ancestry_group_id_bytes))
            .transpose()?;
        if let Some(ref cal) = req.calendar {
            cal.validate()
                .map_err(|err| PromiseStoreError::InvalidSchedule {
                    reason: err.to_string(),
                })?;
            if cal.rules.len() > self.config.max_calendar_rules {
                return Err(PromiseStoreError::LimitExceeded);
            }
            if cal.active_windows.len() > self.config.max_calendar_active_windows {
                return Err(PromiseStoreError::LimitExceeded);
            }
            let json = serde_json::to_string(cal).map_err(|err| {
                PromiseStoreError::Storage(format!("calendar serialization failed: {err}"))
            })?;
            if json.len() > self.config.max_calendar_json_bytes {
                return Err(PromiseStoreError::LimitExceeded);
            }
        }
        let cron = CronSchedule::parse(&req.cron, &req.timezone).map_err(|err| {
            PromiseStoreError::InvalidSchedule {
                reason: err.to_string(),
            }
        })?;
        Ok((normalized, cron, normalized_ancestry_group_id))
    }

    fn create_schedule_inner(
        &self,
        req: SignedRequest<CreateScheduleRequest>,
    ) -> Result<CreateScheduleOutcome, PromiseStoreError> {
        req.verify(self.verifier.as_ref())?;
        let (normalized_name, cron, normalized_ancestry_group_id) =
            self.validate_schedule_request(&req.payload)?;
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
                    && existing.misfire_policy == req.payload.misfire_policy
                    && existing.retry_policy == req.payload.retry_policy
                    && existing.quarantine_policy == req.payload.quarantine_policy
                    && existing.ancestry_group_id == normalized_ancestry_group_id
                    && existing.calendar == req.payload.calendar
                    && existing.holiday_policy == req.payload.holiday_policy;
                if matches {
                    return Ok(CreateScheduleOutcome::Existing(existing.clone()));
                }
                return Err(PromiseStoreError::ParameterConflict);
            }
        }

        let next_run_at = next_schedule_fire_time(
            &cron,
            now,
            req.payload.calendar.as_ref(),
            req.payload.holiday_policy,
            self.config.max_calendar_search_days,
        )?
        .ok_or_else(|| PromiseStoreError::InvalidSchedule {
            reason: String::from("no matching fire time within max_calendar_search_days"),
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
            retry_policy: req.payload.retry_policy,
            quarantine_policy: req.payload.quarantine_policy,
            ancestry_group_id: normalized_ancestry_group_id,
            calendar: req.payload.calendar,
            holiday_policy: req.payload.holiday_policy,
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
        let next_run_at = next_schedule_fire_time(
            &cron,
            now,
            schedule.calendar.as_ref(),
            schedule.holiday_policy,
            self.config.max_calendar_search_days,
        )?
        .ok_or_else(|| PromiseStoreError::InvalidSchedule {
            reason: String::from("no matching fire time within max_calendar_search_days"),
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
        let mut alerts = Vec::new();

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
                &mut alerts,
            )?;
        }

        populate_ready_and_next_wake(&state, now, &mut report);
        drop(state);
        wake_all(wakers);
        self.emit_alerts(alerts);
        Ok(report)
    }

    #[allow(clippy::too_many_arguments)]
    fn process_due_schedule_in_state(
        &self,
        state: &mut MemoryState,
        sched_id: ScheduleId,
        first_due: u64,
        now: u64,
        report: &mut TickSchedulesReport,
        wakers: &mut Vec<Waker>,
        alerts: &mut Vec<QuarantineAlert>,
    ) -> Result<(), PromiseStoreError> {
        let Some(mut sched) = state.schedules_by_id.get(&sched_id).cloned() else {
            return Ok(());
        };
        let cron = CronSchedule::parse(&sched.cron, &sched.timezone).map_err(|err| {
            PromiseStoreError::InvalidSchedule {
                reason: err.to_string(),
            }
        })?;
        let next_future = next_schedule_fire_time(
            &cron,
            now,
            sched.calendar.as_ref(),
            sched.holiday_policy,
            self.config.max_calendar_search_days,
        )?;

        let slots = select_misfire_slots(
            &cron,
            first_due,
            now,
            sched.misfire_policy,
            self.config.max_schedule_catch_up_runs,
            sched.calendar.as_ref(),
            sched.holiday_policy,
            self.config.max_calendar_search_days,
        )?;

        for fire_ts in slots {
            if !apply_overlap_in_state(
                state,
                &sched,
                fire_ts,
                now,
                self.config.default_quarantine_policy,
                report,
                wakers,
                alerts,
            ) {
                break;
            }
            let (promise_id, created) = spawn_scheduled_task_in_state(
                state,
                &sched,
                fire_ts,
                now,
                self.name_limits,
                self.config.default_quarantine_policy,
            )?;
            if created {
                report.fired_promise_ids.push(promise_id);
            }
            sched.last_run_at = Some(fire_ts);
            sched.last_promise_id = Some(promise_id);
        }

        sched.next_run_at = next_future;
        sched.updated_at = now;
        state.schedules_by_id.insert(sched_id, sched);
        Ok(())
    }
}

#[allow(clippy::too_many_arguments)]
fn apply_overlap_in_state(
    state: &mut MemoryState,
    sched: &Schedule,
    fire_ts: u64,
    now: u64,
    default_quarantine_policy: Option<QuarantinePolicy>,
    report: &mut TickSchedulesReport,
    wakers: &mut Vec<Waker>,
    alerts: &mut Vec<QuarantineAlert>,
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
        expire_deadline_inner(
            state,
            last_id,
            now,
            default_quarantine_policy,
            wakers,
            alerts,
        );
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

fn next_schedule_fire_time(
    cron: &CronSchedule,
    after_ms: u64,
    calendar: Option<&HolidayCalendar>,
    holiday_policy: HolidayPolicy,
    max_search_days: u32,
) -> Result<Option<u64>, PromiseStoreError> {
    match calendar {
        Some(cal) => cron
            .next_after_ms_with_calendar(after_ms, cal, holiday_policy, max_search_days)
            .map_err(|err| PromiseStoreError::InvalidSchedule {
                reason: err.to_string(),
            }),
        None => cron.next_after_ms(after_ms).map(Some).map_err(|err| {
            PromiseStoreError::InvalidSchedule {
                reason: err.to_string(),
            }
        }),
    }
}

#[allow(clippy::too_many_arguments)]
fn select_misfire_slots(
    cron: &CronSchedule,
    first_due: u64,
    now: u64,
    policy: MisfirePolicy,
    max_catch_up_runs: u32,
    calendar: Option<&HolidayCalendar>,
    holiday_policy: HolidayPolicy,
    max_calendar_search_days: u32,
) -> Result<Vec<u64>, PromiseStoreError> {
    match policy {
        MisfirePolicy::SkipMissed => Ok(Vec::new()),
        MisfirePolicy::FireOnce => {
            let mut latest = first_due;
            while latest < now {
                match next_schedule_fire_time(
                    cron,
                    latest,
                    calendar,
                    holiday_policy,
                    max_calendar_search_days,
                )? {
                    Some(next) if next <= now => latest = next,
                    Some(_) | None => break,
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
                let extra = match calendar {
                    Some(cal) => cron
                        .fire_times_between_with_calendar(
                            first_due,
                            now,
                            cal,
                            holiday_policy,
                            max_calendar_search_days,
                            cap - 1,
                        )
                        .map_err(|err| PromiseStoreError::InvalidSchedule {
                            reason: err.to_string(),
                        })?,
                    None => cron
                        .fire_times_between(first_due, now, cap - 1)
                        .map_err(|err| PromiseStoreError::InvalidSchedule {
                            reason: err.to_string(),
                        })?,
                };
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
    default_quarantine_policy: Option<QuarantinePolicy>,
) -> Result<(PromiseId, bool), PromiseStoreError> {
    let raw_name = format!("sched-{}-{fire_ts}", schedule.unique_name);
    let parsed = PromiseName::parse(&raw_name, name_limits)?;
    let unique_name = parsed.as_str().to_owned();
    let promise_id = parsed.promise_id();

    if let Some(&existing_id) = state.ids_by_name.get(&unique_name) {
        return Ok((existing_id, false));
    }

    let deadline = fire_ts.saturating_add(schedule.promise_timeout_ms);
    let max_attempts = schedule
        .retry_policy
        .map_or(1, |policy| policy.max_attempts);
    let task = Task {
        id: TaskId::from_promise_name(&unique_name),
        task_name: TaskId::task_name_for(&unique_name),
        status: TaskStatus::Pending,
        fence: 0,
        locked_by: None,
        lock_expires_at: None,
        settled_by: None,
        attempt: 1,
        max_attempts,
        retry_policy: schedule.retry_policy,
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
        quarantine_policy: schedule.quarantine_policy.or(default_quarantine_policy),
        ancestry_group_id: schedule.ancestry_group_id.clone(),
        awaiting_trigger: false,
        trigger_payload: None,
        triggered_at: None,
        scope: None,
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
        // Clear the trigger gate when claiming a fallback-ready task so a late trigger cannot mutate it.
        if promise.awaiting_trigger {
            promise.awaiting_trigger = false;
        }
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

fn compute_ancestry_snapshot(
    state: &MemoryState,
    normalized_group_id: &str,
    exclude_promise_id: Option<PromiseId>,
) -> AncestrySnapshot {
    let mut best_latest: Option<(u64, PromiseId, &Promise)> = None;
    let mut best_resolved: Option<(Option<u64>, u64, PromiseId, &Promise)> = None;

    for promise in state.promises_by_id.values() {
        if promise.ancestry_group_id.as_deref() != Some(normalized_group_id) {
            continue;
        }
        if exclude_promise_id == Some(promise.id) {
            continue;
        }
        let created_at = state
            .created_at_by_id
            .get(&promise.id)
            .copied()
            .unwrap_or(0);
        let replace_latest = match best_latest {
            None => true,
            Some((best_created, best_id, _)) => (created_at, promise.id) > (best_created, best_id),
        };
        if replace_latest {
            best_latest = Some((created_at, promise.id, promise));
        }

        if promise.status == PromiseStatus::Resolved {
            let settled_at = state.settled_at_by_id.get(&promise.id).copied();
            let replace_resolved = match best_resolved {
                None => true,
                Some((best_settled, best_created, best_id, _)) => {
                    (settled_at, created_at, promise.id) > (best_settled, best_created, best_id)
                }
            };
            if replace_resolved {
                best_resolved = Some((settled_at, created_at, promise.id, promise));
            }
        }
    }

    AncestrySnapshot {
        latest: best_latest.map(|(_, _, promise)| promise.clone()),
        latest_resolved: best_resolved.map(|(_, _, _, promise)| promise.clone()),
    }
}

fn lookup_idempotent(
    state: &MemoryState,
    spec: &CreateSpec,
    data_hash: [u8; 32],
    effective_quarantine_policy: Option<QuarantinePolicy>,
) -> Result<Option<Promise>, PromiseStoreError> {
    // L1: lookup by unique_name runs first.
    if let Some(&existing_id) = state.ids_by_name.get(&spec.unique_name) {
        if let Some(existing) = state.promises_by_id.get(&existing_id) {
            let matches = existing.action_name == spec.action_name
                && existing.version == spec.version
                && existing.task.is_some() == spec.is_task
                && existing.data_hash == data_hash
                && existing.start_at == spec.start_at
                && existing.task.as_ref().and_then(|t| t.retry_policy) == spec.retry_policy
                && existing.quarantine_policy == effective_quarantine_policy
                && existing.ancestry_group_id == spec.ancestry_group_id
                && existing.awaiting_trigger == spec.awaiting_trigger
                && existing.scope == spec.scope;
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
        let max_attempts = spec.retry_policy.map_or(1, |policy| policy.max_attempts);
        let task = Task {
            id: TaskId::from_promise_name(&spec.unique_name),
            task_name: TaskId::task_name_for(&spec.unique_name),
            status: TaskStatus::Pending,
            fence: 0,
            locked_by: None,
            lock_expires_at: None,
            settled_by: None,
            attempt: 1,
            max_attempts,
            retry_policy: spec.retry_policy,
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

#[allow(clippy::too_many_arguments)]
fn validate_active_worker_lock(
    state: &mut MemoryState,
    id: PromiseId,
    actor: &ActorPublicKey,
    expected_fence: Option<u64>,
    allow_blocked: bool,
    now: u64,
    default_quarantine_policy: Option<QuarantinePolicy>,
    wakers: &mut Vec<Waker>,
    alerts: &mut Vec<QuarantineAlert>,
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
        expire_deadline_inner(state, id, now, default_quarantine_policy, wakers, alerts);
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
                    current.action_name.clone(),
                    current.version.clone(),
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
        if let Some((action_name, version, root_scope, task_id, fence)) = cancelled_meta {
            state.settled_at_by_id.insert(current_id, now);
            state.record_audit_event(
                current_id,
                root_scope.clone(),
                task_id,
                AuditEventType::Cancelled,
                Some(settled_by.clone()),
                fence,
                Some("pending"),
                "rejected_cancelled",
                now,
                details.clone(),
            );
            apply_quarantine_cancel_in_state(
                state,
                current_id,
                &action_name,
                &version,
                &root_scope,
                now,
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
    default_quarantine_policy: Option<QuarantinePolicy>,
    wakers: &mut Vec<Waker>,
    alerts: &mut Vec<QuarantineAlert>,
) {
    let (parent_id, detached, action_name, version, root_scope, task_id, fence, quarantine_policy) = {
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
            promise.action_name.clone(),
            promise.version.clone(),
            promise.root_scope.clone(),
            promise.task.as_ref().map(|t| t.id),
            promise.task.as_ref().map(|t| t.fence),
            promise.quarantine_policy,
        )
    };

    state.settled_at_by_id.insert(id, now);
    state.record_audit_event(
        id,
        root_scope.clone(),
        task_id,
        AuditEventType::Expired,
        None,
        fence,
        Some("pending"),
        "rejected_timeout",
        now,
        json!({}),
    );

    apply_quarantine_settlement_in_state(
        state,
        id,
        &action_name,
        &version,
        &root_scope,
        task_id,
        fence,
        PromiseStatus::RejectedTimeout,
        quarantine_policy.or(default_quarantine_policy),
        now,
        alerts,
    );

    state.drain_waiters(id, wakers);

    if !detached {
        if let Some(pid) = parent_id {
            unblock_parent_if_ready(state, pid, now);
        }
    }
}

fn apply_quarantine_cancel_in_state(
    state: &mut MemoryState,
    promise_id: PromiseId,
    action_name: &str,
    version: &str,
    scope_key: &str,
    now: u64,
) {
    let key = (
        action_name.to_owned(),
        version.to_owned(),
        scope_key.to_lowercase(),
    );
    if let Some(record) = state.quarantines.get_mut(&key) {
        if record.probe_promise_id == Some(promise_id) {
            record.probe_in_flight = false;
            record.probe_promise_id = None;
            record.updated_at = now;
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
fn apply_quarantine_settlement_in_state(
    state: &mut MemoryState,
    promise_id: PromiseId,
    action_name: &str,
    version: &str,
    scope_key: &str,
    task_id: Option<TaskId>,
    fence: Option<u64>,
    status: PromiseStatus,
    effective_policy: Option<QuarantinePolicy>,
    now: u64,
    alerts: &mut Vec<QuarantineAlert>,
) {
    let normalized_scope = scope_key.to_lowercase();
    let key = (
        action_name.to_owned(),
        version.to_owned(),
        normalized_scope.clone(),
    );

    match status {
        PromiseStatus::RejectedCancelled => {
            apply_quarantine_cancel_in_state(
                state,
                promise_id,
                action_name,
                version,
                scope_key,
                now,
            );
        }
        PromiseStatus::RejectedFailed | PromiseStatus::RejectedTimeout => {
            if !state.quarantines.contains_key(&key) {
                let Some(policy) = effective_policy else {
                    return;
                };
                state.quarantines.insert(
                    key.clone(),
                    QuarantineRecord {
                        action_name: action_name.to_owned(),
                        version: version.to_owned(),
                        scope_key: normalized_scope.clone(),
                        status: QuarantineStatus::Active,
                        policy,
                        consecutive_failures: 0,
                        quarantine_level: 0,
                        requests_since_probe: 0,
                        requests_rejected: 0,
                        probe_in_flight: false,
                        probe_promise_id: None,
                        last_failure_at: None,
                        quarantined_at: None,
                        updated_at: now,
                    },
                );
            }

            let audit_action = {
                let Some(record) = state.quarantines.get_mut(&key) else {
                    return;
                };
                if record.status == QuarantineStatus::Active {
                    if let Some(policy) = effective_policy {
                        record.policy = policy;
                    }
                }
                if let Some(window_ms) = record.policy.window_ms {
                    if record
                        .last_failure_at
                        .is_some_and(|last| now.saturating_sub(last) > window_ms)
                    {
                        record.consecutive_failures = 0;
                    }
                }
                record.consecutive_failures = record.consecutive_failures.saturating_add(1);
                record.last_failure_at = Some(now);
                record.updated_at = now;

                if record.status == QuarantineStatus::Quarantined {
                    if record.probe_promise_id == Some(promise_id) {
                        record.probe_in_flight = false;
                        record.probe_promise_id = None;
                    }
                    record.quarantine_level = record.policy.recovery_successes;
                    record.requests_since_probe = 0;
                    alerts.push(QuarantineAlert {
                        kind: QuarantineAlertKind::Relapsed,
                        action_name: record.action_name.clone(),
                        version: record.version.clone(),
                        scope_key: record.scope_key.clone(),
                        quarantine_level: record.quarantine_level,
                        consecutive_failures: record.consecutive_failures,
                        requests_rejected: record.requests_rejected,
                        occurred_at: now,
                    });
                    Some((
                        AuditEventType::QuarantineRelapsed,
                        "quarantined",
                        "quarantined",
                        record.quarantine_level,
                        record.consecutive_failures,
                    ))
                } else if record.consecutive_failures >= record.policy.failure_threshold {
                    record.status = QuarantineStatus::Quarantined;
                    record.quarantine_level = record.policy.recovery_successes;
                    record.requests_since_probe = 0;
                    record.requests_rejected = 0;
                    record.probe_in_flight = false;
                    record.probe_promise_id = None;
                    record.quarantined_at = Some(now);
                    alerts.push(QuarantineAlert {
                        kind: QuarantineAlertKind::Entered,
                        action_name: record.action_name.clone(),
                        version: record.version.clone(),
                        scope_key: record.scope_key.clone(),
                        quarantine_level: record.quarantine_level,
                        consecutive_failures: record.consecutive_failures,
                        requests_rejected: record.requests_rejected,
                        occurred_at: now,
                    });
                    Some((
                        AuditEventType::QuarantineEntered,
                        "active",
                        "quarantined",
                        record.quarantine_level,
                        record.consecutive_failures,
                    ))
                } else {
                    None
                }
            };

            if let Some((
                event_type,
                from_status,
                to_status,
                quarantine_level,
                consecutive_failures,
            )) = audit_action
            {
                state.record_audit_event(
                    promise_id,
                    normalized_scope,
                    task_id,
                    event_type,
                    None,
                    fence,
                    Some(from_status),
                    to_status,
                    now,
                    json!({
                        "action_name": action_name,
                        "version": version,
                        "quarantine_level": quarantine_level,
                        "consecutive_failures": consecutive_failures,
                    }),
                );
            }
        }
        PromiseStatus::Resolved => {
            let cleared = {
                let Some(record) = state.quarantines.get_mut(&key) else {
                    return;
                };
                if record.probe_promise_id == Some(promise_id) {
                    record.probe_in_flight = false;
                    record.probe_promise_id = None;
                }
                record.consecutive_failures = 0;
                record.updated_at = now;

                if record.status == QuarantineStatus::Quarantined {
                    record.quarantine_level = record.quarantine_level.saturating_sub(1);
                    if record.quarantine_level == 0 {
                        record.status = QuarantineStatus::Active;
                        record.quarantined_at = None;
                        record.requests_since_probe = 0;
                        alerts.push(QuarantineAlert {
                            kind: QuarantineAlertKind::Cleared,
                            action_name: record.action_name.clone(),
                            version: record.version.clone(),
                            scope_key: record.scope_key.clone(),
                            quarantine_level: 0,
                            consecutive_failures: 0,
                            requests_rejected: record.requests_rejected,
                            occurred_at: now,
                        });
                        true
                    } else {
                        false
                    }
                } else {
                    false
                }
            };

            if cleared {
                state.record_audit_event(
                    promise_id,
                    normalized_scope,
                    task_id,
                    AuditEventType::QuarantineCleared,
                    None,
                    fence,
                    Some("quarantined"),
                    "active",
                    now,
                    json!({
                        "action_name": action_name,
                        "version": version,
                    }),
                );
            }
        }
        PromiseStatus::Pending => {}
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
                retry_policy: None,
                quarantine_policy: req.payload.quarantine_policy,
                ancestry_group_id: req.payload.ancestry_group_id,
                awaiting_trigger: req.payload.awaiting_trigger,
                scope: req.payload.scope,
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
                retry_policy: req.payload.retry_policy,
                quarantine_policy: req.payload.quarantine_policy,
                ancestry_group_id: req.payload.ancestry_group_id,
                awaiting_trigger: req.payload.awaiting_trigger,
                scope: req.payload.scope,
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
        Box::pin(async move { self.lock_task_inner(req, ScopeFilter::Unfiltered) })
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
                let gate_open = if promise.awaiting_trigger {
                    promise.start_at.is_some_and(|t| t <= now)
                } else {
                    promise.start_at.is_none_or(|t| t <= now)
                };
                if promise.status != PromiseStatus::Pending || promise.deadline <= now || !gate_open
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
        action_name: &'a str,
        version: &'a str,
        scope_key: &'a str,
    ) -> PromiseFuture<'a, Option<QuarantineRecord>> {
        Box::pin(async move {
            let key = (
                action_name.to_owned(),
                version.to_owned(),
                scope_key.to_lowercase(),
            );
            let state = self.lock_state()?;
            Ok(state.quarantines.get(&key).cloned())
        })
    }

    fn list_quarantines(&self, query: QuarantineListQuery) -> PromiseFuture<'_, QuarantinePage> {
        Box::pin(async move {
            let parsed_cursor = query
                .cursor
                .as_deref()
                .map(decode_quarantine_cursor)
                .transpose()?;
            let effective_limit = query
                .limit
                .unwrap_or(self.config.max_quarantine_page_size)
                .min(self.config.max_quarantine_page_size);
            if effective_limit == 0 {
                return Ok(QuarantinePage {
                    records: Vec::new(),
                    next_cursor: None,
                });
            }
            let normalized_scope = query.scope_key.map(|scope| scope.to_lowercase());
            let fetch_limit = effective_limit.saturating_add(1);
            let state = self.lock_state()?;
            let mut records: Vec<QuarantineRecord> = state
                .quarantines
                .values()
                .filter(|record| {
                    if let Some(status) = query.status {
                        if record.status != status {
                            return false;
                        }
                    }
                    if let Some(ref action) = query.action_name {
                        if record.action_name != *action {
                            return false;
                        }
                    }
                    if let Some(ref scope) = normalized_scope {
                        if record.scope_key != *scope {
                            return false;
                        }
                    }
                    if let Some((ref c_action, ref c_version, ref c_scope)) = parsed_cursor {
                        let key = (&record.action_name, &record.version, &record.scope_key);
                        let cursor_key = (c_action, c_version, c_scope);
                        if key <= cursor_key {
                            return false;
                        }
                    }
                    true
                })
                .take(fetch_limit)
                .cloned()
                .collect();
            let has_more = records.len() > effective_limit;
            records.truncate(effective_limit);
            let next_cursor = if has_more {
                records.last().map(|record| {
                    encode_quarantine_cursor(
                        &record.action_name,
                        &record.version,
                        &record.scope_key,
                    )
                })
            } else {
                None
            };
            Ok(QuarantinePage {
                records,
                next_cursor,
            })
        })
    }

    fn clear_quarantine(
        &self,
        req: SignedRequest<ClearQuarantineRequest>,
    ) -> PromiseFuture<'_, Option<QuarantineRecord>> {
        Box::pin(async move {
            req.verify(self.verifier.as_ref())?;
            let key = (
                req.payload.action_name,
                req.payload.version,
                req.payload.scope_key.to_lowercase(),
            );
            let mut state = self.lock_state()?;
            let now = self.now_ms();
            let Some(record) = state.quarantines.get_mut(&key) else {
                return Ok(None);
            };
            record.status = QuarantineStatus::Active;
            record.quarantine_level = 0;
            record.consecutive_failures = 0;
            record.requests_since_probe = 0;
            record.probe_in_flight = false;
            record.probe_promise_id = None;
            record.quarantined_at = None;
            record.updated_at = now;
            let updated = record.clone();
            let alert = QuarantineAlert {
                kind: QuarantineAlertKind::Cleared,
                action_name: updated.action_name.clone(),
                version: updated.version.clone(),
                scope_key: updated.scope_key.clone(),
                quarantine_level: 0,
                consecutive_failures: 0,
                requests_rejected: updated.requests_rejected,
                occurred_at: now,
            };
            drop(state);
            self.alert_sink.on_alert(alert);
            Ok(Some(updated))
        })
    }

    fn get_ancestry_latest<'a>(
        &'a self,
        ancestry_group_id: &'a str,
        exclude_promise_id: Option<PromiseId>,
    ) -> PromiseFuture<'a, AncestrySnapshot> {
        Box::pin(async move {
            let normalized = normalize_ancestry_group_id(
                ancestry_group_id,
                self.config.max_ancestry_group_id_bytes,
            )?;
            let state = self.lock_state()?;
            Ok(compute_ancestry_snapshot(
                &state,
                &normalized,
                exclude_promise_id,
            ))
        })
    }

    fn trigger_promise(
        &self,
        req: SignedRequest<TriggerPromiseRequest>,
    ) -> PromiseFuture<'_, TriggerOutcome> {
        Box::pin(async move { self.trigger_promise_inner(req) })
    }

    fn get_operational_metrics(
        &self,
        query: OperationalMetricsQuery,
    ) -> PromiseFuture<'_, OperationalMetrics> {
        Box::pin(async move { self.get_operational_metrics_inner(&query) })
    }

    fn list_dead_letters(&self, query: DeadLetterQuery) -> PromiseFuture<'_, DeadLetterPage> {
        Box::pin(async move { self.list_dead_letters_inner(&query) })
    }

    fn list_promises_page(
        &self,
        filter: PromiseStreamFilter,
        cursor: Option<String>,
    ) -> PromiseFuture<'_, PromisePage> {
        Box::pin(async move { self.list_promises_page_inner(&filter, cursor.as_deref()) })
    }

    fn list_audit_page(
        &self,
        filter: AuditStreamFilter,
        after_seq: Option<u64>,
    ) -> PromiseFuture<'_, AuditEventPage> {
        Box::pin(async move { self.list_audit_page_inner(&filter, after_seq) })
    }

    fn delete_audit_logs(&self, filter: AuditDeleteFilter) -> PromiseFuture<'_, u64> {
        Box::pin(async move { self.delete_audit_logs_inner(filter) })
    }

    fn poll_pending_task_scoped<'a>(
        &'a self,
        capabilities: &'a [(String, String)],
        worker_scope: Option<&'a str>,
    ) -> PromiseFuture<'a, Option<Promise>> {
        Box::pin(async move {
            if let Some(ws) = worker_scope {
                normalize_and_validate_action_scope(ws, self.config.max_scope_bytes)?;
            }
            if capabilities.is_empty() {
                return Ok(None);
            }
            let state = self.lock_state()?;
            let now = self.now_ms();
            let mut best: Option<(u64, PromiseId, &Promise)> = None;
            for promise in state.promises_by_id.values() {
                if !scope_matches_filter(promise.scope.as_deref(), worker_scope) {
                    continue;
                }
                let gate_open = if promise.awaiting_trigger {
                    promise.start_at.is_some_and(|t| t <= now)
                } else {
                    promise.start_at.is_none_or(|t| t <= now)
                };
                if promise.status != PromiseStatus::Pending || promise.deadline <= now || !gate_open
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

    fn get_by_id_scoped<'a>(
        &'a self,
        id: PromiseId,
        worker_scope: Option<&'a str>,
    ) -> PromiseFuture<'a, Option<Promise>> {
        Box::pin(async move {
            if let Some(ws) = worker_scope {
                normalize_and_validate_action_scope(ws, self.config.max_scope_bytes)?;
            }
            let state = self.lock_state()?;
            let Some(promise) = state.promises_by_id.get(&id) else {
                return Ok(None);
            };
            if !scope_matches_filter(promise.scope.as_deref(), worker_scope) {
                return Err(PromiseStoreError::ScopeMismatch);
            }
            Ok(Some(promise.clone()))
        })
    }

    fn get_by_name_scoped<'a>(
        &'a self,
        unique_name: &'a str,
        worker_scope: Option<&'a str>,
    ) -> PromiseFuture<'a, Option<Promise>> {
        Box::pin(async move {
            if let Some(ws) = worker_scope {
                normalize_and_validate_action_scope(ws, self.config.max_scope_bytes)?;
            }
            let normalized = unique_name.to_lowercase();
            let state = self.lock_state()?;
            let Some(promise) = state
                .ids_by_name
                .get(&normalized)
                .and_then(|id| state.promises_by_id.get(id))
            else {
                return Ok(None);
            };
            if !scope_matches_filter(promise.scope.as_deref(), worker_scope) {
                return Err(PromiseStoreError::ScopeMismatch);
            }
            Ok(Some(promise.clone()))
        })
    }

    fn lock_task_scoped<'a>(
        &'a self,
        req: SignedRequest<LockTaskRequest>,
        worker_scope: Option<&'a str>,
    ) -> PromiseFuture<'a, Promise> {
        Box::pin(async move { self.lock_task_inner(req, ScopeFilter::Enforce(worker_scope)) })
    }

    fn create_approval_request(&self, req: ApprovalRequest) -> PromiseFuture<'_, ApprovalRequest> {
        Box::pin(async move { self.create_approval_request_inner(req) })
    }

    fn delete_pending_approval_request<'a>(
        &'a self,
        approval_id: &'a str,
    ) -> PromiseFuture<'a, bool> {
        Box::pin(async move {
            let mut state = self.lock_state()?;
            let is_pending = state
                .approvals_by_id
                .get(approval_id)
                .is_some_and(|a| a.status == ApprovalStatus::Pending);
            if is_pending {
                state.approvals_by_id.remove(approval_id);
                Ok(true)
            } else {
                Ok(false)
            }
        })
    }

    fn get_approval_request<'a>(
        &'a self,
        approval_id: &'a str,
    ) -> PromiseFuture<'a, Option<ApprovalRequest>> {
        Box::pin(async move {
            let state = self.lock_state()?;
            Ok(state.approvals_by_id.get(approval_id).cloned())
        })
    }

    fn decide_approval<'a>(
        &'a self,
        approval_id: &'a str,
        decider_subject: &'a str,
        decision: ApprovalDecision,
        now_ms: u64,
    ) -> PromiseFuture<'a, ApprovalRequest> {
        Box::pin(async move {
            self.decide_approval_inner(approval_id, decider_subject, decision, now_ms)
        })
    }

    fn consume_approval(&self, req: ConsumeApprovalRequest) -> PromiseFuture<'_, ApprovalRequest> {
        Box::pin(async move { self.consume_approval_inner(req) })
    }

    fn record_guard_audit(&self, entry: GuardAuditEntry) -> PromiseFuture<'_, GuardAuditEntry> {
        Box::pin(async move { self.record_guard_audit_inner(entry) })
    }

    fn update_guard_audit_outcome<'a>(
        &'a self,
        audit_id: &'a str,
        status: GuardAuditStatus,
        reason: Option<String>,
        updated_at_ms: u64,
        details: JsonValue,
    ) -> PromiseFuture<'a, GuardAuditEntry> {
        Box::pin(async move {
            self.update_guard_audit_outcome_inner(audit_id, status, reason, updated_at_ms, details)
        })
    }

    fn list_guard_audit_entries(&self) -> PromiseFuture<'_, Vec<GuardAuditEntry>> {
        Box::pin(async move {
            let state = self.lock_state()?;
            let mut entries: Vec<GuardAuditEntry> =
                state.guard_audit_entries.values().cloned().collect();
            entries.sort_by(|a, b| {
                a.occurred_at_ms
                    .cmp(&b.occurred_at_ms)
                    .then_with(|| a.audit_id.cmp(&b.audit_id))
            });
            Ok(entries)
        })
    }
}

fn encode_dead_letter_cursor(settled_at: u64, id: PromiseId) -> String {
    format!("{settled_at}_{id}")
}

fn decode_dead_letter_cursor(raw: &str) -> Result<(u64, String), PromiseStoreError> {
    let Some((ts_str, id_str)) = raw.split_once('_') else {
        return Err(PromiseStoreError::InvalidQuery {
            reason: String::from("dead-letter cursor must use '{settled_at}_{promise_id}' format"),
        });
    };
    let settled_at = ts_str
        .parse::<u64>()
        .map_err(|_| PromiseStoreError::InvalidQuery {
            reason: String::from("dead-letter cursor timestamp is not a valid u64"),
        })?;
    let parsed_id = id_str
        .parse::<UuidV8>()
        .map(PromiseId::from_uuid)
        .map_err(|_| PromiseStoreError::InvalidQuery {
            reason: String::from("dead-letter cursor promise_id is not a valid UUID v8"),
        })?;
    Ok((settled_at, parsed_id.to_string()))
}

fn encode_promise_stream_cursor(created_at: u64, id: PromiseId) -> String {
    format!("{created_at}_{id}")
}

fn decode_promise_stream_cursor(raw: &str) -> Result<(u64, String), PromiseStoreError> {
    let Some((ts_str, id_str)) = raw.split_once('_') else {
        return Err(PromiseStoreError::InvalidQuery {
            reason: String::from("promise cursor must use '{created_at}_{promise_id}' format"),
        });
    };
    let created_at = ts_str
        .parse::<u64>()
        .map_err(|_| PromiseStoreError::InvalidQuery {
            reason: String::from("promise cursor timestamp is not a valid u64"),
        })?;
    let parsed_id = id_str
        .parse::<UuidV8>()
        .map(PromiseId::from_uuid)
        .map_err(|_| PromiseStoreError::InvalidQuery {
            reason: String::from("promise cursor promise_id is not a valid UUID v8"),
        })?;
    Ok((created_at, parsed_id.to_string()))
}

fn audit_event_matches_filter(
    event: &PromiseAuditEvent,
    promises_by_id: &BTreeMap<PromiseId, Promise>,
    filter: &AuditStreamFilter,
    root_scope_filter: Option<&str>,
    ancestry_filter: Option<&str>,
    bounds: Option<(u64, u64)>,
) -> bool {
    if let Some(promise_id) = filter.promise_id {
        if event.promise_id != promise_id {
            return false;
        }
    }
    if let Some(scope) = root_scope_filter {
        if event.root_scope != scope {
            return false;
        }
    }
    if let Some(group_id) = ancestry_filter {
        let promise_group = promises_by_id
            .get(&event.promise_id)
            .and_then(|promise| promise.ancestry_group_id.as_deref());
        if promise_group != Some(group_id) {
            return false;
        }
    }
    if let Some(event_type) = filter.event_type {
        if event.event_type != event_type {
            return false;
        }
    }
    if let Some((start_ms, end_ms)) = bounds {
        if event.occurred_at < start_ms || event.occurred_at >= end_ms {
            return false;
        }
    }
    true
}

impl MemoryPromiseStore {
    #[allow(clippy::too_many_lines)]
    fn trigger_promise_inner(
        &self,
        req: SignedRequest<TriggerPromiseRequest>,
    ) -> Result<TriggerOutcome, PromiseStoreError> {
        req.verify(self.verifier.as_ref())?;
        if let Some(ref payload) = req.payload.trigger_payload {
            if payload.encoded_byte_len() > self.config.max_data_bytes {
                return Err(PromiseStoreError::LimitExceeded);
            }
        }

        let mut state = self.lock_state()?;
        let now = self.now_ms();
        let id = match &req.payload.target {
            TriggerTarget::ById(id) => *id,
            TriggerTarget::ByName(name) => state
                .ids_by_name
                .get(&name.to_lowercase())
                .copied()
                .ok_or(PromiseStoreError::NotFound)?,
        };

        let (status, deadline, task_status, awaiting_trigger, triggered_at) = {
            let promise = state
                .promises_by_id
                .get(&id)
                .ok_or(PromiseStoreError::NotFound)?;
            (
                promise.status,
                promise.deadline,
                promise.task.as_ref().map(|t| t.status),
                promise.awaiting_trigger,
                promise.triggered_at,
            )
        };

        if status.is_terminal() {
            let existing = state
                .promises_by_id
                .get(&id)
                .cloned()
                .ok_or(PromiseStoreError::NotFound)?;
            return Err(PromiseStoreError::AlreadySettled(Box::new(existing)));
        }

        if now >= deadline {
            let mut wakers = Vec::new();
            let mut alerts = Vec::new();
            expire_deadline_inner(
                &mut state,
                id,
                now,
                self.config.default_quarantine_policy,
                &mut wakers,
                &mut alerts,
            );
            drop(state);
            wake_all(wakers);
            self.emit_alerts(alerts);
            return Err(PromiseStoreError::DeadlineExpired);
        }

        if matches!(task_status, Some(TaskStatus::Locked | TaskStatus::Blocked)) {
            return Err(PromiseStoreError::NotAwaitingTrigger);
        }

        if awaiting_trigger {
            let has_payload = req.payload.trigger_payload.is_some();
            let (updated, root_scope, task_id, fence) = {
                let promise = state
                    .promises_by_id
                    .get_mut(&id)
                    .ok_or(PromiseStoreError::NotFound)?;
                promise.awaiting_trigger = false;
                promise.trigger_payload = req.payload.trigger_payload;
                promise.triggered_at = Some(now);
                (
                    promise.clone(),
                    promise.root_scope.clone(),
                    promise.task.as_ref().map(|t| t.id),
                    promise.task.as_ref().map(|t| t.fence),
                )
            };
            state.record_audit_event(
                id,
                root_scope,
                task_id,
                AuditEventType::PromiseTriggered,
                Some(req.actor),
                fence,
                Some("pending"),
                "pending",
                now,
                json!({
                    "triggered_at": now,
                    "idempotency_key": req.payload.idempotency_key,
                    "has_payload": has_payload,
                }),
            );
            return Ok(TriggerOutcome::Triggered(updated));
        }

        if triggered_at.is_some() {
            let existing = state
                .promises_by_id
                .get(&id)
                .ok_or(PromiseStoreError::NotFound)?;
            if existing.trigger_payload == req.payload.trigger_payload {
                return Ok(TriggerOutcome::AlreadyTriggered(existing.clone()));
            }
            return Err(PromiseStoreError::ParameterConflict);
        }

        Err(PromiseStoreError::NotAwaitingTrigger)
    }

    #[allow(clippy::too_many_lines)]
    fn get_operational_metrics_inner(
        &self,
        query: &OperationalMetricsQuery,
    ) -> Result<OperationalMetrics, PromiseStoreError> {
        let bounds = query.time_filter.resolve_bounds()?;
        let root_scope_filter = query.root_scope.as_deref().map(str::to_lowercase);
        let ancestry_filter = query.ancestry_group_id.as_deref().map(str::to_lowercase);

        let state = self.lock_state()?;
        let mut metrics = OperationalMetrics::default();
        let mut by_action: BTreeMap<String, (u64, u64, u64)> = BTreeMap::new();

        for promise in state.promises_by_id.values() {
            if let Some(ref action) = query.action_name {
                if promise.action_name != *action {
                    continue;
                }
            }
            if let Some(ref scope) = root_scope_filter {
                if promise.root_scope != *scope {
                    continue;
                }
            }
            if let Some(ref group_id) = ancestry_filter {
                if promise.ancestry_group_id.as_deref() != Some(group_id.as_str()) {
                    continue;
                }
            }

            if promise.status == PromiseStatus::Pending {
                if let Some((start_ms, end_ms)) = bounds {
                    let created_at = state
                        .created_at_by_id
                        .get(&promise.id)
                        .copied()
                        .unwrap_or(0);
                    if created_at < start_ms || created_at >= end_ms {
                        continue;
                    }
                }
                metrics.pending = metrics.pending.saturating_add(1);
                if promise.awaiting_trigger {
                    metrics.awaiting_trigger = metrics.awaiting_trigger.saturating_add(1);
                }
                if promise
                    .task
                    .as_ref()
                    .is_some_and(|t| matches!(t.status, TaskStatus::Locked | TaskStatus::Blocked))
                {
                    metrics.locked = metrics.locked.saturating_add(1);
                }
            } else {
                if let Some((start_ms, end_ms)) = bounds {
                    let Some(settled_at) = state.settled_at_by_id.get(&promise.id).copied() else {
                        continue;
                    };
                    if settled_at < start_ms || settled_at >= end_ms {
                        continue;
                    }
                }
                match promise.status {
                    PromiseStatus::Resolved => {
                        metrics.resolved = metrics.resolved.saturating_add(1);
                    }
                    PromiseStatus::RejectedFailed => {
                        metrics.rejected_failed = metrics.rejected_failed.saturating_add(1);
                        let entry = by_action
                            .entry(promise.action_name.clone())
                            .or_insert((0, 0, 0));
                        entry.0 = entry.0.saturating_add(1);
                    }
                    PromiseStatus::RejectedTimeout => {
                        metrics.rejected_timeout = metrics.rejected_timeout.saturating_add(1);
                        let entry = by_action
                            .entry(promise.action_name.clone())
                            .or_insert((0, 0, 0));
                        entry.1 = entry.1.saturating_add(1);
                    }
                    PromiseStatus::RejectedCancelled => {
                        metrics.rejected_cancelled = metrics.rejected_cancelled.saturating_add(1);
                        let entry = by_action
                            .entry(promise.action_name.clone())
                            .or_insert((0, 0, 0));
                        entry.2 = entry.2.saturating_add(1);
                    }
                    PromiseStatus::Pending => {}
                }
            }
        }

        metrics.total_dead_letters = metrics
            .rejected_failed
            .saturating_add(metrics.rejected_timeout);
        metrics.by_action = by_action
            .into_iter()
            .map(
                |(action_name, (failed, timeout, cancelled))| ActionFailureCount {
                    action_name,
                    failed,
                    timeout,
                    cancelled,
                },
            )
            .collect();

        for record in state.quarantines.values() {
            if record.status != QuarantineStatus::Quarantined {
                continue;
            }
            if let Some(ref action) = query.action_name {
                if record.action_name != *action {
                    continue;
                }
            }
            if let Some(ref scope) = root_scope_filter {
                if record.scope_key != *scope {
                    continue;
                }
            }
            metrics.active_quarantines = metrics.active_quarantines.saturating_add(1);
        }

        Ok(metrics)
    }

    fn list_dead_letters_inner(
        &self,
        query: &DeadLetterQuery,
    ) -> Result<DeadLetterPage, PromiseStoreError> {
        let bounds = query.time_filter.resolve_bounds()?;
        let cursor = query
            .cursor
            .as_deref()
            .map(decode_dead_letter_cursor)
            .transpose()?;
        let effective_limit = query.limit.min(self.config.max_list_limit);
        if effective_limit == 0
            || (!query.include_failed && !query.include_timeout && !query.include_cancelled)
        {
            return Ok(DeadLetterPage::default());
        }

        let root_scope_filter = query.root_scope.as_deref().map(str::to_lowercase);
        let ancestry_filter = query.ancestry_group_id.as_deref().map(str::to_lowercase);

        let state = self.lock_state()?;
        let mut matched: Vec<(u64, String, &Promise)> = Vec::new();
        for promise in state.promises_by_id.values() {
            let status_ok = match promise.status {
                PromiseStatus::RejectedFailed => query.include_failed,
                PromiseStatus::RejectedTimeout => query.include_timeout,
                PromiseStatus::RejectedCancelled => query.include_cancelled,
                PromiseStatus::Pending | PromiseStatus::Resolved => false,
            };
            if !status_ok {
                continue;
            }
            let Some(settled_at) = state.settled_at_by_id.get(&promise.id).copied() else {
                continue;
            };
            if let Some((start_ms, end_ms)) = bounds {
                if settled_at < start_ms || settled_at >= end_ms {
                    continue;
                }
            }
            if let Some(ref action) = query.action_name {
                if promise.action_name != *action {
                    continue;
                }
            }
            if let Some(ref scope) = root_scope_filter {
                if promise.root_scope != *scope {
                    continue;
                }
            }
            if let Some(ref group_id) = ancestry_filter {
                if promise.ancestry_group_id.as_deref() != Some(group_id.as_str()) {
                    continue;
                }
            }
            let id_str = promise.id.to_string();
            if let Some((c_settled, ref c_id)) = cursor {
                let after_cursor =
                    settled_at < c_settled || (settled_at == c_settled && id_str < *c_id);
                if !after_cursor {
                    continue;
                }
            }
            matched.push((settled_at, id_str, promise));
        }

        matched.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| b.1.cmp(&a.1)));

        let has_more = matched.len() > effective_limit;
        matched.truncate(effective_limit);

        let next_cursor = if has_more {
            matched
                .last()
                .map(|(settled_at, _, promise)| encode_dead_letter_cursor(*settled_at, promise.id))
        } else {
            None
        };
        let items = matched
            .into_iter()
            .map(|(_, _, promise)| promise.clone())
            .collect();

        Ok(DeadLetterPage { items, next_cursor })
    }

    fn list_promises_page_inner(
        &self,
        filter: &PromiseStreamFilter,
        cursor: Option<&str>,
    ) -> Result<PromisePage, PromiseStoreError> {
        let bounds = filter.time_filter.resolve_bounds()?;
        let ancestry_filter = filter
            .ancestry_group_id
            .as_deref()
            .map(|raw| normalize_ancestry_group_id(raw, self.config.max_ancestry_group_id_bytes))
            .transpose()?;
        let root_scope_filter = filter.root_scope.as_deref().map(str::to_lowercase);
        let parsed_cursor = cursor.map(decode_promise_stream_cursor).transpose()?;

        if self.config.max_list_limit == 0 {
            return Ok(PromisePage::default());
        }
        let effective_limit = filter
            .page_size
            .unwrap_or(self.config.max_list_limit)
            .clamp(1, self.config.max_list_limit);

        let state = self.lock_state()?;
        let mut matched: Vec<(u64, String, &Promise)> = Vec::new();
        for promise in state.promises_by_id.values() {
            let created_at = state
                .created_at_by_id
                .get(&promise.id)
                .copied()
                .unwrap_or(0);
            if let Some((start_ms, end_ms)) = bounds {
                if created_at < start_ms || created_at >= end_ms {
                    continue;
                }
            }
            if let Some(status) = filter.status {
                if promise.status != status {
                    continue;
                }
            }
            if let Some(ref action) = filter.action_name {
                if promise.action_name != *action {
                    continue;
                }
            }
            if let Some(ref scope) = root_scope_filter {
                if promise.root_scope != *scope {
                    continue;
                }
            }
            if let Some(ref group_id) = ancestry_filter {
                if promise.ancestry_group_id.as_deref() != Some(group_id.as_str()) {
                    continue;
                }
            }
            let id_str = promise.id.to_string();
            if let Some((c_created_at, ref c_id)) = parsed_cursor {
                let after_cursor =
                    created_at > c_created_at || (created_at == c_created_at && id_str > *c_id);
                if !after_cursor {
                    continue;
                }
            }
            matched.push((created_at, id_str, promise));
        }

        matched.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));

        let has_more = matched.len() > effective_limit;
        matched.truncate(effective_limit);

        let next_cursor = if has_more {
            matched.last().map(|(created_at, _, promise)| {
                encode_promise_stream_cursor(*created_at, promise.id)
            })
        } else {
            None
        };
        let items = matched
            .into_iter()
            .map(|(_, _, promise)| promise.clone())
            .collect();

        Ok(PromisePage { items, next_cursor })
    }

    fn list_audit_page_inner(
        &self,
        filter: &AuditStreamFilter,
        after_seq: Option<u64>,
    ) -> Result<AuditEventPage, PromiseStoreError> {
        let bounds = filter.time_filter.resolve_bounds()?;
        let ancestry_filter = filter
            .ancestry_group_id
            .as_deref()
            .map(|raw| normalize_ancestry_group_id(raw, self.config.max_ancestry_group_id_bytes))
            .transpose()?;
        let root_scope_filter = filter.root_scope.as_deref().map(str::to_lowercase);

        if self.config.max_audit_page_size == 0 {
            return Ok(AuditEventPage {
                events: Vec::new(),
                next_after_seq: None,
            });
        }
        let effective_limit = filter
            .page_size
            .unwrap_or(self.config.max_audit_page_size)
            .clamp(1, self.config.max_audit_page_size);

        let state = self.lock_state()?;
        let mut events: Vec<PromiseAuditEvent> = state
            .audit_events
            .iter()
            .filter(|event| {
                if let Some(after) = after_seq {
                    if event.seq <= after {
                        return false;
                    }
                }
                audit_event_matches_filter(
                    event,
                    &state.promises_by_id,
                    filter,
                    root_scope_filter.as_deref(),
                    ancestry_filter.as_deref(),
                    bounds,
                )
            })
            .take(effective_limit.saturating_add(1))
            .cloned()
            .collect();

        let has_more = events.len() > effective_limit;
        if has_more {
            events.truncate(effective_limit);
        }
        let next_after_seq = if has_more {
            events.last().map(|event| event.seq)
        } else {
            None
        };

        Ok(AuditEventPage {
            events,
            next_after_seq,
        })
    }

    fn delete_audit_logs_inner(&self, filter: AuditDeleteFilter) -> Result<u64, PromiseStoreError> {
        match filter {
            AuditDeleteFilter::All => {
                let mut state = self.lock_state()?;
                let removed = u64::try_from(state.audit_events.len()).unwrap_or(u64::MAX);
                state.audit_events.clear();
                Ok(removed)
            }
            AuditDeleteFilter::ByIds(ids) => {
                if ids.is_empty() {
                    return Ok(0);
                }
                let id_set: BTreeSet<AuditEntryId> = ids.into_iter().collect();
                let mut state = self.lock_state()?;
                let before = state.audit_events.len();
                state
                    .audit_events
                    .retain(|event| !id_set.contains(&event.event_id));
                let removed = before.saturating_sub(state.audit_events.len());
                Ok(u64::try_from(removed).unwrap_or(u64::MAX))
            }
            AuditDeleteFilter::Matching(stream_filter) => {
                let bounds = stream_filter.time_filter.resolve_bounds()?;
                let ancestry_filter = stream_filter
                    .ancestry_group_id
                    .as_deref()
                    .map(|raw| {
                        normalize_ancestry_group_id(raw, self.config.max_ancestry_group_id_bytes)
                    })
                    .transpose()?;
                let root_scope_filter = stream_filter.root_scope.as_deref().map(str::to_lowercase);

                let mut guard = self.lock_state()?;
                let state = &mut *guard;
                let promises_by_id = &state.promises_by_id;
                let audit_events = &mut state.audit_events;
                let before = audit_events.len();
                audit_events.retain(|event| {
                    !audit_event_matches_filter(
                        event,
                        promises_by_id,
                        &stream_filter,
                        root_scope_filter.as_deref(),
                        ancestry_filter.as_deref(),
                        bounds,
                    )
                });
                let removed = before.saturating_sub(audit_events.len());
                Ok(u64::try_from(removed).unwrap_or(u64::MAX))
            }
        }
    }

    fn create_approval_request_inner(
        &self,
        mut req: ApprovalRequest,
    ) -> Result<ApprovalRequest, PromiseStoreError> {
        if req.approval_id.trim().is_empty() {
            return Err(PromiseStoreError::ApprovalInvalid {
                reason: String::from("approval_id must not be empty"),
            });
        }
        if !matches!(req.requester_kind.as_str(), "human" | "agent" | "worker") {
            return Err(PromiseStoreError::ApprovalInvalid {
                reason: format!("invalid requester_kind: {}", req.requester_kind),
            });
        }
        if req.requester_subject.trim().is_empty() {
            return Err(PromiseStoreError::ApprovalInvalid {
                reason: String::from("requester_subject must not be empty"),
            });
        }
        if req.action_name.trim().is_empty() {
            return Err(PromiseStoreError::ApprovalInvalid {
                reason: String::from("action_name must not be empty"),
            });
        }
        req.target_scope =
            normalize_and_validate_action_scope(&req.target_scope, self.config.max_scope_bytes)?;
        if req.reason.trim().is_empty() {
            return Err(PromiseStoreError::ApprovalInvalid {
                reason: String::from("reason must not be empty"),
            });
        }
        if req.expires_at_ms <= req.created_at_ms {
            return Err(PromiseStoreError::ApprovalInvalid {
                reason: String::from("expires_at_ms must be greater than created_at_ms"),
            });
        }
        if req.status != ApprovalStatus::Pending {
            return Err(PromiseStoreError::ApprovalInvalid {
                reason: String::from("new approval request must start in pending status"),
            });
        }

        let mut state = self.lock_state()?;
        if state.approvals_by_id.contains_key(&req.approval_id) {
            return Err(PromiseStoreError::ApprovalInvalid {
                reason: format!("approval_id already exists: {}", req.approval_id),
            });
        }
        state
            .approvals_by_id
            .insert(req.approval_id.clone(), req.clone());
        Ok(req)
    }

    fn decide_approval_inner(
        &self,
        approval_id: &str,
        decider_subject: &str,
        decision: ApprovalDecision,
        now_ms: u64,
    ) -> Result<ApprovalRequest, PromiseStoreError> {
        if decider_subject.trim().is_empty() {
            return Err(PromiseStoreError::ApprovalInvalid {
                reason: String::from("decider_subject must not be empty"),
            });
        }

        let mut state = self.lock_state()?;
        let record = state
            .approvals_by_id
            .get_mut(approval_id)
            .ok_or_else(|| PromiseStoreError::ApprovalNotFound(approval_id.to_owned()))?;

        match record.status {
            ApprovalStatus::Expired => {
                return Err(PromiseStoreError::ApprovalExpired(approval_id.to_owned()));
            }
            ApprovalStatus::Approved | ApprovalStatus::Denied | ApprovalStatus::Consumed => {
                return Err(PromiseStoreError::ApprovalAlreadyDecided(
                    approval_id.to_owned(),
                ));
            }
            ApprovalStatus::Pending => {}
        }

        if now_ms >= record.expires_at_ms {
            record.status = ApprovalStatus::Expired;
            record.updated_at_ms = now_ms;
            return Err(PromiseStoreError::ApprovalExpired(approval_id.to_owned()));
        }

        if decider_subject == record.requester_subject {
            return Err(PromiseStoreError::SelfApprovalForbidden);
        }

        match decision {
            ApprovalDecision::Approved {
                granted_scope,
                granted_expires_at_ms,
                reason,
            } => {
                let normalized_scope = normalize_and_validate_action_scope(
                    &granted_scope,
                    self.config.max_scope_bytes,
                )?;
                if !is_scope_equal_or_narrower(&normalized_scope, &record.target_scope) {
                    return Err(PromiseStoreError::ApprovalInvalid {
                        reason: String::from(
                            "granted_scope must be equal to or narrower than target_scope",
                        ),
                    });
                }
                if granted_expires_at_ms > record.expires_at_ms {
                    return Err(PromiseStoreError::ApprovalInvalid {
                        reason: String::from(
                            "granted_expires_at_ms must not exceed requested expires_at_ms",
                        ),
                    });
                }
                if granted_expires_at_ms <= now_ms {
                    return Err(PromiseStoreError::ApprovalInvalid {
                        reason: String::from(
                            "granted_expires_at_ms must be greater than current time",
                        ),
                    });
                }
                record.status = ApprovalStatus::Approved;
                record.granted_scope = Some(normalized_scope);
                record.granted_expires_at_ms = Some(granted_expires_at_ms);
                record.decided_by_subject = Some(decider_subject.to_owned());
                record.decision_reason = reason;
                record.updated_at_ms = now_ms;
            }
            ApprovalDecision::Denied { reason } => {
                if reason.trim().is_empty() {
                    return Err(PromiseStoreError::ApprovalInvalid {
                        reason: String::from("denial reason must not be empty"),
                    });
                }
                record.status = ApprovalStatus::Denied;
                record.decided_by_subject = Some(decider_subject.to_owned());
                record.decision_reason = Some(reason);
                record.updated_at_ms = now_ms;
            }
        }

        Ok(record.clone())
    }

    fn consume_approval_inner(
        &self,
        req: ConsumeApprovalRequest,
    ) -> Result<ApprovalRequest, PromiseStoreError> {
        let normalized_scope =
            normalize_and_validate_action_scope(&req.requested_scope, self.config.max_scope_bytes)?;

        let mut state = self.lock_state()?;
        let record = state
            .approvals_by_id
            .get_mut(&req.approval_id)
            .ok_or_else(|| PromiseStoreError::ApprovalNotFound(req.approval_id.clone()))?;

        match record.status {
            ApprovalStatus::Consumed => {
                return Err(PromiseStoreError::ApprovalConsumed(req.approval_id));
            }
            ApprovalStatus::Expired => {
                return Err(PromiseStoreError::ApprovalExpired(req.approval_id));
            }
            ApprovalStatus::Pending | ApprovalStatus::Denied => {
                return Err(PromiseStoreError::ApprovalInvalid {
                    reason: format!(
                        "approval {} is in status {} and cannot be consumed",
                        req.approval_id,
                        record.status.as_str()
                    ),
                });
            }
            ApprovalStatus::Approved => {}
        }

        let granted_expires_at_ms = record.granted_expires_at_ms.ok_or_else(|| {
            PromiseStoreError::Storage(String::from(
                "approved request missing granted_expires_at_ms",
            ))
        })?;
        if req.now_ms >= granted_expires_at_ms {
            record.status = ApprovalStatus::Expired;
            record.updated_at_ms = req.now_ms;
            return Err(PromiseStoreError::ApprovalExpired(req.approval_id));
        }

        if record.requester_kind != req.requester_kind
            || record.requester_subject != req.requester_subject
        {
            return Err(PromiseStoreError::ApprovalInvalid {
                reason: String::from("approval requester does not match caller"),
            });
        }

        if record.action_name != req.action_name {
            return Err(PromiseStoreError::ApprovalInvalid {
                reason: String::from("approval action_name does not match request"),
            });
        }

        let granted_scope = record.granted_scope.as_deref().ok_or_else(|| {
            PromiseStoreError::Storage(String::from("approved request missing granted_scope"))
        })?;
        if !is_scope_equal_or_narrower(&normalized_scope, granted_scope) {
            return Err(PromiseStoreError::ApprovalInvalid {
                reason: String::from(
                    "requested_scope must be equal to or narrower than granted_scope",
                ),
            });
        }

        record.status = ApprovalStatus::Consumed;
        record.updated_at_ms = req.now_ms;
        Ok(record.clone())
    }

    fn record_guard_audit_inner(
        &self,
        mut entry: GuardAuditEntry,
    ) -> Result<GuardAuditEntry, PromiseStoreError> {
        if entry.audit_id.trim().is_empty() {
            return Err(PromiseStoreError::AuditFailure(String::from(
                "audit_id must not be empty",
            )));
        }
        if entry.event_type.trim().is_empty() {
            return Err(PromiseStoreError::AuditFailure(String::from(
                "event_type must not be empty",
            )));
        }
        if !matches!(
            entry.principal_kind.as_str(),
            "human" | "agent" | "worker" | "anonymous"
        ) {
            return Err(PromiseStoreError::AuditFailure(format!(
                "invalid principal_kind: {}",
                entry.principal_kind
            )));
        }
        if !matches!(entry.action_kind.as_str(), "read" | "write" | "destructive") {
            return Err(PromiseStoreError::AuditFailure(format!(
                "invalid action_kind: {}",
                entry.action_kind
            )));
        }
        entry.resource_scope = entry
            .resource_scope
            .as_deref()
            .map(|raw| normalize_and_validate_action_scope(raw, self.config.max_scope_bytes))
            .transpose()?;

        let mut state = self.lock_state()?;
        if state.guard_audit_entries.contains_key(&entry.audit_id) {
            return Err(PromiseStoreError::AuditFailure(format!(
                "duplicate audit_id: {}",
                entry.audit_id
            )));
        }
        state
            .guard_audit_entries
            .insert(entry.audit_id.clone(), entry.clone());
        Ok(entry)
    }

    fn update_guard_audit_outcome_inner(
        &self,
        audit_id: &str,
        status: GuardAuditStatus,
        reason: Option<String>,
        updated_at_ms: u64,
        details: JsonValue,
    ) -> Result<GuardAuditEntry, PromiseStoreError> {
        if !matches!(
            status,
            GuardAuditStatus::Succeeded | GuardAuditStatus::Failed
        ) {
            return Err(PromiseStoreError::AuditFailure(String::from(
                "guard audit outcome status must be succeeded or failed",
            )));
        }
        let mut state = self.lock_state()?;
        let entry = state.guard_audit_entries.get_mut(audit_id).ok_or_else(|| {
            PromiseStoreError::AuditFailure(format!("guard audit entry not found: {audit_id}"))
        })?;
        if entry.status != GuardAuditStatus::Pending {
            return Err(PromiseStoreError::AuditFailure(format!(
                "guard audit entry {audit_id} is not pending"
            )));
        }
        entry.status = status;
        entry.reason = reason;
        entry.updated_at_ms = updated_at_ms;
        entry.details = details;
        Ok(entry.clone())
    }
}
