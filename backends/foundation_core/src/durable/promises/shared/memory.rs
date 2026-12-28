//! In-memory [`PromiseStore`] implementation backed by a mutex-guarded state map.

use crate::durable::promises::shared::error::PromiseStoreError;
use crate::durable::promises::shared::naming::{NameLimits, PromiseName};
use crate::durable::promises::shared::store::{PromiseFuture, PromiseStore};
use crate::durable::promises::shared::types::{
    validate_and_normalize_document, AuditEventPage, AuditEventQuery, CancelPromiseRequest,
    CreateOutcome, CreatePromiseRequest, CreateTaskRequest, LockTaskRequest, Promise,
    PromiseConfig, PromiseDocument, PromiseId, PromisePayload, PromiseStatus, ReleaseLockRequest,
    RenewLeaseRequest, SettlePromiseRequest, SettleTaskRequest, SignedRequest, Task, TaskId,
    TaskStatus, UpdateDocumentRequest,
};
use core::future::Future;
use core::pin::Pin;
use core::task::{Context, Poll, Waker};
use foundation_compact::crypto::{ActorPublicKey, SignatureVerifier};
use foundation_compact::time::unix_millis;
use foundation_context::sync::Mutex;
use foundation_context::Ctx;
use std::collections::{BTreeMap, VecDeque};
use std::sync::Arc;
use tracing::{debug, info, warn};

#[derive(Clone, Default)]
struct MemoryState {
    promises_by_id: BTreeMap<PromiseId, Promise>,
    ids_by_name: BTreeMap<String, PromiseId>,
    children_by_parent: BTreeMap<PromiseId, Vec<PromiseId>>,
    created_at_by_id: BTreeMap<PromiseId, u64>,
    waiters: BTreeMap<PromiseId, Vec<Waker>>,
}

impl MemoryState {
    fn drain_waiters(&mut self, id: PromiseId, out: &mut Vec<Waker>) {
        if let Some(wakers) = self.waiters.remove(&id) {
            out.extend(wakers);
        }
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

        let deadline = spec
            .deadline
            .unwrap_or_else(|| now.saturating_add(self.default_deadline_ms()));
        if deadline > now.saturating_add(self.config.max_deadline_duration_ms) {
            return Err(PromiseStoreError::InvalidDeadline);
        }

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
            deadline,
            status,
            task,
            document,
            document_version: 0,
        };

        for anc_id in ancestors_to_expand {
            if let Some(anc) = state.promises_by_id.get_mut(&anc_id) {
                anc.deadline = deadline;
            }
        }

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

        let (promise_status, deadline, task_status, locked_by_some, lock_expired) = {
            let promise = state
                .promises_by_id
                .get(&id)
                .ok_or(PromiseStoreError::NotFound)?;
            let task = promise.task.as_ref().ok_or(PromiseStoreError::NotFound)?;
            let lock_expired =
                task.locked_by.is_some() && task.lock_expires_at.is_some_and(|exp| now >= exp);
            (
                promise.status,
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

        // Lazily expire an overdue lease on a Locked or Blocked task before checking lockability.
        let (effective_status, is_currently_owned) = if lock_expired {
            match task_status {
                TaskStatus::Locked => {
                    expire_lease_inner(&mut state, id);
                    (TaskStatus::Unlocked, false)
                }
                TaskStatus::Blocked => {
                    expire_lease_inner(&mut state, id);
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
        let promise = state
            .promises_by_id
            .get_mut(&id)
            .ok_or(PromiseStoreError::NotFound)?;
        let task = promise.task.as_mut().ok_or(PromiseStoreError::NotFound)?;
        task.status = target_status;
        task.locked_by = Some(req.actor);
        task.lock_expires_at = Some(lock_expires_at);
        task.fence = task.fence.saturating_add(1);
        debug!(
            promise_id = %id,
            status = ?task.status,
            fence = task.fence,
            lock_expires_at,
            "worker locked task"
        );
        Ok(promise.clone())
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

        let promise = state
            .promises_by_id
            .get_mut(&id)
            .ok_or(PromiseStoreError::NotFound)?;
        let task = promise.task.as_mut().ok_or(PromiseStoreError::NotLocked)?;
        task.lock_expires_at = Some(new_exp);
        debug!(
            promise_id = %id,
            fence = task.fence,
            lock_expires_at = new_exp,
            "worker renewed task lease"
        );
        Ok(promise.clone())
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

        let promise = state
            .promises_by_id
            .get_mut(&id)
            .ok_or(PromiseStoreError::NotFound)?;
        let task = promise.task.as_mut().ok_or(PromiseStoreError::NotLocked)?;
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
            "worker released task lock"
        );
        Ok(promise.clone())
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
            expire_lease_inner(&mut state, id);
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
                    expire_lease_inner(&mut state, id);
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
                expire_lease_inner(&mut state, id);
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
        let promise = state
            .promises_by_id
            .get_mut(&id)
            .ok_or(PromiseStoreError::NotFound)?;
        promise.document = normalized_doc;
        promise.document_version = promise.document_version.saturating_add(1);
        debug!(
            promise_id = %id,
            document_version = promise.document_version,
            "updated promise document"
        );
        Ok(promise.clone())
    }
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
                && existing.data_hash == data_hash;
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
            if deadline > anc_created_at.saturating_add(max_deadline_duration_ms) {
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
        expire_lease_inner(state, id);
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
    wakers: &mut Vec<Waker>,
) {
    let mut queue = VecDeque::new();
    queue.push_back(root_id);
    while let Some(current_id) = queue.pop_front() {
        if let Some(children) = state.children_by_parent.get(&current_id).cloned() {
            for child_id in children {
                queue.push_back(child_id);
            }
        }
        let transitioned = if let Some(current) = state.promises_by_id.get_mut(&current_id) {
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
                true
            } else {
                false
            }
        } else {
            false
        };
        if transitioned {
            state.drain_waiters(current_id, wakers);
        }
    }
}

fn expire_lease_inner(state: &mut MemoryState, id: PromiseId) {
    if let Some(promise) = state.promises_by_id.get_mut(&id) {
        if let Some(ref mut task) = promise.task {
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
        }
    }
}

fn expire_deadline_inner(
    state: &mut MemoryState,
    id: PromiseId,
    now: u64,
    wakers: &mut Vec<Waker>,
) {
    let (parent_id, detached) = {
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
        (promise.parent, promise.detached)
    };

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

    fn list_audit_events(&self, _query: AuditEventQuery) -> PromiseFuture<'_, AuditEventPage> {
        Box::pin(async { todo!("Story 6 Step 2") })
    }
}
