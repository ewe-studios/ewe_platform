//! Pure shared domain helpers, row decoders, and parameter encoders for durable promises.
//!
//! This module contains no Structured Query Language (SQL) strings and no dialect branching.

use core::future::Future;
use core::pin::Pin;
use core::sync::atomic::{AtomicU64, Ordering};
use core::task::{Context, Poll, Waker};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::{Arc, Mutex};

use foundation_compact::cron::CronSchedule;
use foundation_compact::crypto::ActorPublicKey;
use foundation_compact::time::unix_millis;
use foundation_compact::uuid::UuidV8;
use foundation_context::Ctx;
use foundation_core::durable::promises::shared::{
    decode_quarantine_cursor, decode_stored_document, encode_quarantine_cursor,
    is_scope_equal_or_narrower, normalize_ancestry_group_id, normalize_and_validate_action_scope,
    ApprovalDecision, ApprovalRequest, ApprovalStatus, AuditEntryId, AuditEventType,
    AuditStreamFilter, ConsumeApprovalRequest, CreateScheduleRequest, DeadLetterQuery,
    GuardAuditEntry, GuardAuditStatus, HolidayCalendar, HolidayPolicy, MisfirePolicy, NameLimits,
    NameSegment, OverlapPolicy, Promise, PromiseAuditEvent, PromiseConfig, PromiseDocument,
    PromiseId, PromisePayload, PromiseStatus, PromiseStoreError, PromiseStreamFilter,
    QuarantineAlert, QuarantineAlertKind, QuarantineListQuery, QuarantinePolicy, QuarantineRecord,
    QuarantineStatus, RetryPolicy, Schedule, ScheduleId, ScheduleStatus, Task, TaskId, TaskStatus,
};
use serde_json::{json, Value as JsonValue};
use tracing::warn;

use crate::core::errors::StorageError;
use crate::core::storage_provider::{DataValue, SqlRow};

/// Ancestor promise row whose deadline expands to cover a new non-detached child.
pub struct ExpandedAncestor {
    pub id: PromiseId,
    pub root_scope: String,
    pub status: PromiseStatus,
    pub task_id: Option<TaskId>,
    pub fence: Option<u64>,
    pub old_deadline: u64,
}

/// Ancestor deadline projection loaded during non-detached child creation.
pub struct AncestorDeadlineRow {
    pub parent: Option<PromiseId>,
    pub detached: bool,
    pub deadline: u64,
    pub created_at: u64,
    pub start_at: Option<u64>,
    pub root_scope: String,
    pub status: PromiseStatus,
    pub task_id: Option<TaskId>,
    pub fence: Option<u64>,
}

/// Normalized creation parameters shared by taskless promises and tasks.
pub struct CreateSpec {
    pub actor: ActorPublicKey,
    pub unique_name: String,
    pub root_scope: String,
    pub parent: Option<PromiseId>,
    pub parent_fence: Option<u64>,
    pub detached: bool,
    pub action_name: String,
    pub version: String,
    pub data: PromisePayload,
    pub metadata: BTreeMap<String, String>,
    pub start_at: Option<u64>,
    pub deadline: Option<u64>,
    pub document: PromiseDocument,
    pub retry_policy: Option<RetryPolicy>,
    pub quarantine_policy: Option<QuarantinePolicy>,
    pub ancestry_group_id: Option<String>,
    pub awaiting_trigger: bool,
    pub scope: Option<String>,
    pub is_task: bool,
}

/// Optional worker scope enforcement mode for task locking.
#[derive(Clone, Copy)]
pub enum ScopeFilter<'a> {
    /// Legacy unfiltered lock path with no scope check.
    Unfiltered,
    /// Enforces worker scope isolation (`None` = unscoped worker, `Some(ws)` = scoped worker).
    Enforce(Option<&'a str>),
}

/// Outcome of validating an [`ApprovalDecision`] against a loaded [`ApprovalRequest`].
pub enum ApprovalDecisionCheck {
    /// The request passed its expiry timestamp and must be marked `Expired`.
    MarkExpired,
    /// The decision is valid and produces this updated [`ApprovalRequest`].
    Apply(Box<ApprovalRequest>),
}

/// Outcome of validating a [`ConsumeApprovalRequest`] against a loaded [`ApprovalRequest`].
pub enum ApprovalConsumeCheck {
    /// The approved request passed its granted expiry and must be marked `Expired`.
    MarkExpired,
    /// The consumption is valid and produces this updated [`ApprovalRequest`].
    Consume {
        updated: Box<ApprovalRequest>,
        normalized_scope: String,
    },
}

/// In-process waiter registry that wakes futures parked on [`PromiseId`] settlement.
#[derive(Clone, Default)]
pub struct WaiterRegistry {
    waiters: Arc<Mutex<HashMap<PromiseId, Vec<Waker>>>>,
    notify_seq: Arc<AtomicU64>,
}

impl WaiterRegistry {
    /// Creates an empty waiter registry.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the current monotonic notification sequence number.
    #[must_use]
    pub fn current_seq(&self) -> u64 {
        self.notify_seq.load(Ordering::SeqCst)
    }

    /// Wakes all futures registered for any identifier in `ids`.
    pub fn wake_ids(&self, ids: &[PromiseId]) {
        if ids.is_empty() {
            return;
        }
        let mut to_wake = Vec::new();
        if let Ok(mut guard) = self.waiters.lock() {
            self.notify_seq.fetch_add(1, Ordering::SeqCst);
            for id in ids {
                if let Some(wakers) = guard.remove(id) {
                    to_wake.extend(wakers);
                }
            }
        }
        for waker in to_wake {
            waker.wake();
        }
    }

    /// Returns a future that resolves once the notification sequence advances past `seen_seq`.
    #[must_use]
    pub fn wait_for_change(&self, id: PromiseId, seen_seq: u64) -> WaitForSeq {
        WaitForSeq {
            waiters: Arc::clone(&self.waiters),
            notify_seq: Arc::clone(&self.notify_seq),
            id,
            seen_seq,
        }
    }
}

/// Future that parks until a promise settlement advances the registry sequence number.
pub struct WaitForSeq {
    waiters: Arc<Mutex<HashMap<PromiseId, Vec<Waker>>>>,
    notify_seq: Arc<AtomicU64>,
    id: PromiseId,
    seen_seq: u64,
}

impl Future for WaitForSeq {
    type Output = Result<(), PromiseStoreError>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let Ok(mut guard) = self.waiters.lock() else {
            return Poll::Ready(Err(PromiseStoreError::Storage(String::from(
                "promise waiter mutex poisoned",
            ))));
        };
        if self.notify_seq.load(Ordering::SeqCst) != self.seen_seq {
            return Poll::Ready(Ok(()));
        }
        let entry = guard.entry(self.id).or_default();
        if !entry.iter().any(|existing| existing.will_wake(cx.waker())) {
            entry.push(cx.waker().clone());
        }
        Poll::Pending
    }
}

/// Reads the current wall-clock time in Unix milliseconds from `ctx`.
#[must_use]
pub fn now_ms(ctx: &Ctx) -> u64 {
    u64::try_from(unix_millis(ctx.clock().wall_now())).unwrap_or(0)
}

/// Returns the default deadline duration in milliseconds from `config`.
#[must_use]
pub fn default_deadline_ms(config: &PromiseConfig) -> u64 {
    u64::try_from(config.default_deadline.as_millis()).unwrap_or(u64::MAX)
}

/// Returns the maximum task lease duration in milliseconds from `config`.
#[must_use]
pub fn max_lease_ms(config: &PromiseConfig) -> u64 {
    u64::try_from(config.max_lease_duration.as_millis()).unwrap_or(u64::MAX)
}

/// Validates string lengths, payload size, and metadata size for a new promise or task.
///
/// # Errors
///
/// Returns [`PromiseStoreError::LimitExceeded`] or [`PromiseStoreError::InvalidLineage`]
/// when any field violates `config`.
pub fn validate_create_limits(
    config: &PromiseConfig,
    spec: &CreateSpec,
) -> Result<(), PromiseStoreError> {
    let max_name = config.max_name_bytes;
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
    if spec.data.encoded_byte_len() > config.max_data_bytes {
        return Err(PromiseStoreError::LimitExceeded);
    }
    let metadata_bytes: usize = spec
        .metadata
        .iter()
        .map(|(k, v)| k.len().saturating_add(v.len()))
        .sum();
    if metadata_bytes > config.max_metadata_bytes {
        return Err(PromiseStoreError::LimitExceeded);
    }
    Ok(())
}

/// Validates that an optional settlement result payload fits within `config.max_result_bytes`.
///
/// # Errors
///
/// Returns [`PromiseStoreError::LimitExceeded`] when the encoded payload exceeds the limit.
pub fn validate_result_limit(
    config: &PromiseConfig,
    result: Option<&PromisePayload>,
) -> Result<(), PromiseStoreError> {
    if let Some(payload) = result {
        if payload.encoded_byte_len() > config.max_result_bytes {
            return Err(PromiseStoreError::LimitExceeded);
        }
    }
    Ok(())
}

/// Computes the clamped lease expiration timestamp in milliseconds.
///
/// # Errors
///
/// Returns [`PromiseStoreError::InvalidLeaseDuration`] when `lease_duration_ms` is not positive.
pub fn compute_lock_expiry(
    config: &PromiseConfig,
    now: u64,
    lease_duration_ms: i64,
    deadline: u64,
) -> Result<u64, PromiseStoreError> {
    if lease_duration_ms <= 0 {
        return Err(PromiseStoreError::InvalidLeaseDuration);
    }
    let requested_ms =
        u64::try_from(lease_duration_ms).map_err(|_| PromiseStoreError::InvalidLeaseDuration)?;
    let effective_ms = requested_ms.min(max_lease_ms(config));
    Ok(now.saturating_add(effective_ms).min(deadline))
}

/// Computes the initial [`PromiseStatus`] and optional [`Task`] for a new creation request.
///
/// # Errors
///
/// Returns [`PromiseStoreError::PastDeadline`] when a new task has a deadline at or before `now`.
pub fn build_initial_state(
    spec: &CreateSpec,
    deadline: u64,
    now: u64,
) -> Result<(PromiseStatus, Option<Task>), PromiseStoreError> {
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

/// Checks whether an actor may update the attached document of `promise`.
///
/// # Errors
///
/// Returns [`PromiseStoreError::NotOwner`] or [`PromiseStoreError::FenceMismatch`]
/// when the actor or fence does not match the promise state.
pub fn authorize_document_update(
    promise: &Promise,
    actor: &ActorPublicKey,
    expected_fence: Option<u64>,
) -> Result<Option<u64>, PromiseStoreError> {
    match promise.task.as_ref() {
        None => {
            if promise.requester_identity != *actor {
                return Err(PromiseStoreError::NotOwner);
            }
            if expected_fence.is_some() {
                return Err(PromiseStoreError::FenceMismatch);
            }
            Ok(None)
        }
        Some(task) => {
            if task.locked_by.as_ref() != Some(actor) {
                return Err(PromiseStoreError::NotOwner);
            }
            let Some(fence) = expected_fence else {
                return Err(PromiseStoreError::FenceMismatch);
            };
            Ok(Some(fence))
        }
    }
}

/// Checks whether an existing promise matches a creation replay request.
#[must_use]
pub fn matches_idempotent_spec(
    existing: &Promise,
    spec: &CreateSpec,
    data_hash: [u8; 32],
    effective_quarantine_policy: Option<QuarantinePolicy>,
) -> bool {
    existing.action_name == spec.action_name
        && existing.version == spec.version
        && existing.task.is_some() == spec.is_task
        && existing.data_hash == data_hash
        && existing.start_at == spec.start_at
        && existing.task.as_ref().and_then(|t| t.retry_policy) == spec.retry_policy
        && existing.quarantine_policy == effective_quarantine_policy
        && existing.ancestry_group_id == spec.ancestry_group_id
        && existing.awaiting_trigger == spec.awaiting_trigger
        && existing.scope == spec.scope
}

/// Encodes a dead-letter pagination cursor in URL-safe `"{settled_at}_{promise_id}"` format.
#[must_use]
pub fn encode_dead_letter_cursor(settled_at: u64, id: PromiseId) -> String {
    format!("{settled_at}_{id}")
}

/// Parses a dead-letter pagination cursor from `"{settled_at}_{promise_id}"` format.
///
/// # Errors
///
/// Returns [`PromiseStoreError::InvalidQuery`] when the cursor format, timestamp, or UUID is invalid.
pub fn decode_dead_letter_cursor(raw: &str) -> Result<(u64, String), PromiseStoreError> {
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

/// Encodes a promise stream pagination cursor in URL-safe `"{created_at}_{promise_id}"` format.
#[must_use]
pub fn encode_promise_stream_cursor(created_at: u64, id: PromiseId) -> String {
    format!("{created_at}_{id}")
}

/// Parses a promise stream pagination cursor from `"{created_at}_{promise_id}"` format.
///
/// # Errors
///
/// Returns [`PromiseStoreError::InvalidQuery`] when the cursor format, timestamp, or UUID is invalid.
pub fn decode_promise_stream_cursor(raw: &str) -> Result<(u64, String), PromiseStoreError> {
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

/// Validated, normalized parameters for paginated promise streaming.
pub struct ValidatedPromiseStreamFilter {
    /// Optional inclusive-start, exclusive-end UTC timestamp bounds on `created_at`.
    pub bounds: Option<(u64, u64)>,
    /// Optional exact promise status filter.
    pub status: Option<&'static str>,
    /// Optional exact action name filter.
    pub action_name: Option<String>,
    /// Optional lowercase root scope filter.
    pub root_scope: Option<String>,
    /// Optional normalized ancestry group identifier filter.
    pub ancestry_group_id: Option<String>,
    /// Optional parsed `(created_at, promise_id)` keyset cursor.
    pub cursor: Option<(u64, String)>,
    /// Clamped page size (`0` only when `config.max_list_limit == 0`).
    pub effective_limit: usize,
}

/// Validates and normalizes a [`PromiseStreamFilter`] and optional keyset cursor.
///
/// # Errors
///
/// Returns [`PromiseStoreError::InvalidQuery`] or [`PromiseStoreError::InvalidAncestryGroupId`]
/// when any filter field or cursor fails validation.
pub fn validate_promise_stream_filter(
    config: &PromiseConfig,
    filter: &PromiseStreamFilter,
    cursor: Option<&str>,
) -> Result<ValidatedPromiseStreamFilter, PromiseStoreError> {
    let bounds = filter.time_filter.resolve_bounds()?;
    let ancestry_group_id = filter
        .ancestry_group_id
        .as_deref()
        .map(|raw| normalize_ancestry_group_id(raw, config.max_ancestry_group_id_bytes))
        .transpose()?;
    let root_scope = filter.root_scope.as_deref().map(str::to_lowercase);
    let parsed_cursor = cursor.map(decode_promise_stream_cursor).transpose()?;
    let effective_limit = if config.max_list_limit == 0 {
        0
    } else {
        filter
            .page_size
            .unwrap_or(config.max_list_limit)
            .clamp(1, config.max_list_limit)
    };
    Ok(ValidatedPromiseStreamFilter {
        bounds,
        status: filter.status.map(promise_status_to_str),
        action_name: filter.action_name.clone(),
        root_scope,
        ancestry_group_id,
        cursor: parsed_cursor,
        effective_limit,
    })
}

/// Encodes a deterministic, URL-safe keyset cursor for [`QuarantineListQuery`].
#[must_use]
pub fn encode_quarantine_page_cursor(action_name: &str, version: &str, scope_key: &str) -> String {
    encode_quarantine_cursor(action_name, version, scope_key)
}

/// Validated, normalized parameters for paginated `list_quarantines` queries.
pub struct ValidatedQuarantineListQuery {
    /// Optional status filter string.
    pub status: Option<&'static str>,
    /// Optional exact action name filter.
    pub action_name: Option<String>,
    /// Optional lowercase root scope key filter.
    pub scope_key: Option<String>,
    /// Optional parsed `(action_name, version, scope_key)` keyset cursor.
    pub cursor: Option<(String, String, String)>,
    /// Clamped page size (`0` only when `query.limit == Some(0)` or `config.max_quarantine_page_size == 0`).
    pub effective_limit: usize,
}

/// Validates and normalizes a [`QuarantineListQuery`].
///
/// # Errors
///
/// Returns [`PromiseStoreError::InvalidQuery`] when `query.cursor` is malformed.
pub fn validate_quarantine_list_query(
    config: &PromiseConfig,
    query: &QuarantineListQuery,
) -> Result<ValidatedQuarantineListQuery, PromiseStoreError> {
    let cursor = query
        .cursor
        .as_deref()
        .map(decode_quarantine_cursor)
        .transpose()?;
    let effective_limit = query
        .limit
        .unwrap_or(config.max_quarantine_page_size)
        .min(config.max_quarantine_page_size);
    Ok(ValidatedQuarantineListQuery {
        status: query.status.as_ref().map(QuarantineStatus::as_str),
        action_name: query.action_name.clone(),
        scope_key: query.scope_key.as_deref().map(str::to_lowercase),
        cursor,
        effective_limit,
    })
}

/// Validated, normalized parameters for filtered audit streaming and pruning.
pub struct ValidatedAuditStreamFilter {
    /// Optional promise identifier filter.
    pub promise_id: Option<PromiseId>,
    /// Optional lowercase root scope filter.
    pub root_scope: Option<String>,
    /// Optional normalized ancestry group identifier filter.
    pub ancestry_group_id: Option<String>,
    /// Optional exact audit event type filter.
    pub event_type: Option<&'static str>,
    /// Optional inclusive-start, exclusive-end UTC timestamp bounds on `occurred_at`.
    pub bounds: Option<(u64, u64)>,
    /// Clamped page size (`0` only when `config.max_audit_page_size == 0`).
    pub effective_limit: usize,
}

/// Validates and normalizes an [`AuditStreamFilter`].
///
/// # Errors
///
/// Returns [`PromiseStoreError::InvalidQuery`] or [`PromiseStoreError::InvalidAncestryGroupId`]
/// when any filter field fails validation.
pub fn validate_audit_stream_filter(
    config: &PromiseConfig,
    filter: &AuditStreamFilter,
) -> Result<ValidatedAuditStreamFilter, PromiseStoreError> {
    let bounds = filter.time_filter.resolve_bounds()?;
    let ancestry_group_id = filter
        .ancestry_group_id
        .as_deref()
        .map(|raw| normalize_ancestry_group_id(raw, config.max_ancestry_group_id_bytes))
        .transpose()?;
    let root_scope = filter.root_scope.as_deref().map(str::to_lowercase);
    let effective_limit = if config.max_audit_page_size == 0 {
        0
    } else {
        filter
            .page_size
            .unwrap_or(config.max_audit_page_size)
            .clamp(1, config.max_audit_page_size)
    };
    Ok(ValidatedAuditStreamFilter {
        promise_id: filter.promise_id,
        root_scope,
        ancestry_group_id,
        event_type: filter.event_type.as_ref().map(AuditEventType::as_str),
        bounds,
        effective_limit,
    })
}

/// Deduplicates `ids` in deterministic order and splits them into batches of at most `batch_size`.
#[must_use]
pub fn chunk_audit_delete_ids(ids: &[AuditEntryId], batch_size: usize) -> Vec<Vec<AuditEntryId>> {
    if ids.is_empty() {
        return Vec::new();
    }
    let chunk_len = batch_size.max(1);
    let mut seen = BTreeSet::new();
    let mut unique = Vec::with_capacity(ids.len());
    for &id in ids {
        if seen.insert(id) {
            unique.push(id);
        }
    }
    unique
        .chunks(chunk_len)
        .map(<[AuditEntryId]>::to_vec)
        .collect()
}

/// Returns the list of stored promise status strings enabled by a [`DeadLetterQuery`].
#[must_use]
pub fn dead_letter_statuses(query: &DeadLetterQuery) -> Vec<&'static str> {
    let mut statuses = Vec::with_capacity(3);
    if query.include_failed {
        statuses.push(promise_status_to_str(PromiseStatus::RejectedFailed));
    }
    if query.include_timeout {
        statuses.push(promise_status_to_str(PromiseStatus::RejectedTimeout));
    }
    if query.include_cancelled {
        statuses.push(promise_status_to_str(PromiseStatus::RejectedCancelled));
    }
    statuses
}

/// Validates a [`CreateScheduleRequest`] and returns the normalized name, parsed
/// [`CronSchedule`], and normalized optional `ancestry_group_id`.
///
/// # Errors
///
/// Returns [`PromiseStoreError::InvalidSchedule`], [`PromiseStoreError::LimitExceeded`],
/// or [`PromiseStoreError::InvalidAncestryGroupId`] when any field fails validation.
pub fn validate_schedule_request(
    config: &PromiseConfig,
    name_limits: NameLimits,
    req: &CreateScheduleRequest,
) -> Result<(String, CronSchedule, Option<String>), PromiseStoreError> {
    let segment = NameSegment::parse(&req.unique_name, name_limits).map_err(|err| {
        PromiseStoreError::InvalidSchedule {
            reason: format!("invalid schedule name: {err}"),
        }
    })?;
    let normalized = segment.as_str().to_owned();
    let max_fired_name_len = format!("sched-{normalized}-{}", u64::MAX).len();
    if max_fired_name_len > name_limits.max_segment_bytes
        || max_fired_name_len > name_limits.max_name_bytes
        || max_fired_name_len > config.max_name_bytes
    {
        return Err(PromiseStoreError::InvalidSchedule {
            reason: String::from(
                "schedule name leaves insufficient space for deterministic fire timestamp suffix",
            ),
        });
    }
    if req.action_name.is_empty()
        || req.action_name.len() > config.max_name_bytes
        || req.version.is_empty()
        || req.version.len() > config.max_name_bytes
    {
        return Err(PromiseStoreError::LimitExceeded);
    }
    if req.data.encoded_byte_len() > config.max_data_bytes {
        return Err(PromiseStoreError::LimitExceeded);
    }
    let metadata_bytes: usize = req
        .metadata
        .iter()
        .map(|(k, v)| k.len().saturating_add(v.len()))
        .sum();
    if metadata_bytes > config.max_metadata_bytes {
        return Err(PromiseStoreError::LimitExceeded);
    }
    if req.promise_timeout_ms == 0 || req.promise_timeout_ms > config.max_deadline_duration_ms {
        return Err(PromiseStoreError::InvalidSchedule {
            reason: format!(
                "promise_timeout_ms must be within 1..={}",
                config.max_deadline_duration_ms
            ),
        });
    }
    if let Some(policy) = req.retry_policy {
        policy.validate(config.max_retry_attempts)?;
    }
    if let Some(policy) = req.quarantine_policy {
        policy.validate()?;
    }
    let normalized_ancestry_group_id = req
        .ancestry_group_id
        .as_deref()
        .map(|raw| normalize_ancestry_group_id(raw, config.max_ancestry_group_id_bytes))
        .transpose()?;
    if let Some(ref cal) = req.calendar {
        cal.validate()
            .map_err(|err| PromiseStoreError::InvalidSchedule {
                reason: err.to_string(),
            })?;
        if cal.rules.len() > config.max_calendar_rules {
            return Err(PromiseStoreError::LimitExceeded);
        }
        if cal.active_windows.len() > config.max_calendar_active_windows {
            return Err(PromiseStoreError::LimitExceeded);
        }
        let json = serde_json::to_string(cal).map_err(|err| {
            PromiseStoreError::Storage(format!("calendar serialization failed: {err}"))
        })?;
        if json.len() > config.max_calendar_json_bytes {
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

/// Checks whether an existing schedule matches an idempotent `create_schedule` replay.
#[must_use]
pub fn matches_idempotent_schedule(
    existing: &Schedule,
    actor: &ActorPublicKey,
    req: &CreateScheduleRequest,
    data_hash: [u8; 32],
    normalized_ancestry_group_id: Option<&str>,
) -> bool {
    existing.status != ScheduleStatus::Deleted
        && existing.requester_identity == *actor
        && existing.cron == req.cron
        && existing.timezone == req.timezone
        && existing.action_name == req.action_name
        && existing.version == req.version
        && existing.data_hash == data_hash
        && existing.promise_timeout_ms == req.promise_timeout_ms
        && existing.overlap_policy == req.overlap_policy
        && existing.misfire_policy == req.misfire_policy
        && existing.retry_policy == req.retry_policy
        && existing.quarantine_policy == req.quarantine_policy
        && existing.ancestry_group_id.as_deref() == normalized_ancestry_group_id
        && existing.calendar == req.calendar
        && existing.holiday_policy == req.holiday_policy
}

/// Computes the next schedule fire time after `after_ms`, honoring an optional [`HolidayCalendar`].
///
/// Returns `Ok(None)` when a holiday calendar has no valid working-day fire time within
/// `max_search_days`.
///
/// # Errors
///
/// Returns [`PromiseStoreError::InvalidSchedule`] if cron or calendar evaluation fails.
pub fn next_schedule_fire_time(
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

/// Computes the due fire timestamps to execute for a schedule according to its [`MisfirePolicy`].
///
/// # Errors
///
/// Returns [`PromiseStoreError::InvalidSchedule`] if cron or calendar evaluation fails.
#[allow(clippy::too_many_arguments)]
pub fn select_misfire_slots(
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

/// Serializes an optional [`HolidayCalendar`] into a JSON text or null [`DataValue`].
///
/// # Errors
///
/// Returns [`PromiseStoreError::Storage`] when JSON serialization fails.
pub fn opt_calendar_param(
    calendar: Option<&HolidayCalendar>,
) -> Result<DataValue, PromiseStoreError> {
    match calendar {
        Some(cal) => serde_json::to_string(cal)
            .map(DataValue::Text)
            .map_err(|err| {
                PromiseStoreError::Storage(format!("calendar serialization failed: {err}"))
            }),
        None => Ok(DataValue::Null),
    }
}

/// Decodes an optional [`HolidayCalendar`] from a JSON text column.
///
/// # Errors
///
/// Returns [`PromiseStoreError::Storage`] when JSON parsing fails.
pub fn decode_opt_calendar(
    raw: Option<&str>,
) -> Result<Option<HolidayCalendar>, PromiseStoreError> {
    raw.map(|text| {
        serde_json::from_str(text)
            .map_err(|err| PromiseStoreError::Storage(format!("invalid calendar_json: {err}")))
    })
    .transpose()
}

/// Decodes a [`HolidayPolicy`] from its canonical text column value.
///
/// # Errors
///
/// Returns [`PromiseStoreError::Storage`] when `raw` is not a recognized policy string.
pub fn decode_holiday_policy(raw: &str) -> Result<HolidayPolicy, PromiseStoreError> {
    HolidayPolicy::from_str_name(raw)
        .map_err(|err| PromiseStoreError::Storage(format!("invalid holiday_policy: {err}")))
}

/// Serializes a [`MisfirePolicy`] into canonical JSON text.
///
/// # Errors
///
/// Returns [`PromiseStoreError::Storage`] when serialization fails.
pub fn serialize_misfire_policy(policy: MisfirePolicy) -> Result<String, PromiseStoreError> {
    serde_json::to_string(&policy).map_err(|err| {
        PromiseStoreError::Storage(format!("misfire_policy serialization failed: {err}"))
    })
}

/// Encodes a [`ScheduleId`] as a text [`DataValue`].
#[must_use]
pub fn schedule_id_param(id: ScheduleId) -> DataValue {
    DataValue::Text(id.as_uuid().to_string())
}

/// Parses a [`ScheduleId`] from a UUID version 8 string column.
///
/// # Errors
///
/// Returns [`PromiseStoreError::Storage`] when `raw` fails to parse.
pub fn decode_schedule_id(raw: &str) -> Result<ScheduleId, PromiseStoreError> {
    decode_uuid_v8(raw).map(ScheduleId::from_uuid)
}

/// Serializes promise metadata into a JSON string.
///
/// # Errors
///
/// Returns [`PromiseStoreError::Storage`] when serialization fails.
pub fn serialize_metadata(
    metadata: &BTreeMap<String, String>,
) -> Result<String, PromiseStoreError> {
    serde_json::to_string(metadata)
        .map_err(|err| PromiseStoreError::Storage(format!("metadata serialization failed: {err}")))
}

/// Serializes audit event details into a JSON string.
///
/// # Errors
///
/// Returns [`PromiseStoreError::Storage`] when serialization fails.
pub fn serialize_audit_details(details: &serde_json::Value) -> Result<String, PromiseStoreError> {
    serde_json::to_string(details).map_err(|err| {
        PromiseStoreError::Storage(format!("audit details serialization failed: {err}"))
    })
}

/// Maps a low-level [`StorageError`] into [`PromiseStoreError::Storage`].
#[allow(clippy::needless_pass_by_value)]
#[must_use]
pub fn map_storage_err(err: StorageError) -> PromiseStoreError {
    PromiseStoreError::Storage(err.to_string())
}

/// Converts a `u64` value to `i64`, saturating at `i64::MAX`.
#[must_use]
pub fn u64_to_i64(value: u64) -> i64 {
    i64::try_from(value).unwrap_or(i64::MAX)
}

/// Converts an `i64` value to `u64`, clamping negative values to `0`.
#[must_use]
pub fn i64_to_u64(value: i64) -> u64 {
    u64::try_from(value).unwrap_or(0)
}

/// Converts an `i64` value to `u32`, clamping negative values to `0` and saturating at `u32::MAX`.
#[must_use]
pub fn i64_to_u32(value: i64) -> u32 {
    if value <= 0 {
        0
    } else {
        u32::try_from(value).unwrap_or(u32::MAX)
    }
}

/// Computes a deterministic retry delay in milliseconds using the injected [`Ctx`] RNG.
///
/// # Errors
///
/// Returns [`PromiseStoreError::Storage`] when the context RNG lock is poisoned.
pub fn compute_retry_delay_ms(
    ctx: &Ctx,
    policy: RetryPolicy,
    completed_attempt: u32,
) -> Result<u64, PromiseStoreError> {
    let rng = ctx.rng();
    let mut guard = rng
        .lock()
        .map_err(|_| PromiseStoreError::Storage(String::from("context rng lock poisoned")))?;
    Ok(policy.compute_delay_ms(completed_attempt, &mut *guard))
}

/// Serializes an optional [`RetryPolicy`] into a text or null [`DataValue`].
///
/// # Errors
///
/// Returns [`PromiseStoreError::Storage`] when JSON serialization fails.
pub fn opt_retry_policy_param(policy: Option<RetryPolicy>) -> Result<DataValue, PromiseStoreError> {
    match policy {
        Some(value) => serde_json::to_string(&value)
            .map(DataValue::Text)
            .map_err(|err| {
                PromiseStoreError::Storage(format!("retry_policy serialization failed: {err}"))
            }),
        None => Ok(DataValue::Null),
    }
}

/// Decodes an optional [`RetryPolicy`] from a JSON text column.
///
/// # Errors
///
/// Returns [`PromiseStoreError::Storage`] when JSON parsing fails.
pub fn decode_opt_retry_policy(
    raw: Option<String>,
) -> Result<Option<RetryPolicy>, PromiseStoreError> {
    raw.map(|text| {
        serde_json::from_str(&text)
            .map_err(|err| PromiseStoreError::Storage(format!("invalid retry_policy JSON: {err}")))
    })
    .transpose()
}

/// Serializes a [`QuarantinePolicy`] into canonical JSON text.
///
/// # Errors
///
/// Returns [`PromiseStoreError::Storage`] when JSON serialization fails.
pub fn serialize_quarantine_policy(policy: QuarantinePolicy) -> Result<String, PromiseStoreError> {
    serde_json::to_string(&policy).map_err(|err| {
        PromiseStoreError::Storage(format!("quarantine_policy serialization failed: {err}"))
    })
}

/// Serializes an optional [`QuarantinePolicy`] into a text or null [`DataValue`].
///
/// # Errors
///
/// Returns [`PromiseStoreError::Storage`] when JSON serialization fails.
pub fn opt_quarantine_policy_param(
    policy: Option<QuarantinePolicy>,
) -> Result<DataValue, PromiseStoreError> {
    match policy {
        Some(value) => serialize_quarantine_policy(value).map(DataValue::Text),
        None => Ok(DataValue::Null),
    }
}

/// Decodes a [`QuarantinePolicy`] from a JSON text column.
///
/// # Errors
///
/// Returns [`PromiseStoreError::Storage`] when JSON parsing fails.
pub fn decode_quarantine_policy(raw: &str) -> Result<QuarantinePolicy, PromiseStoreError> {
    serde_json::from_str(raw)
        .map_err(|err| PromiseStoreError::Storage(format!("invalid quarantine_policy JSON: {err}")))
}

/// Decodes an optional [`QuarantinePolicy`] from a JSON text column.
///
/// # Errors
///
/// Returns [`PromiseStoreError::Storage`] when JSON parsing fails.
pub fn decode_opt_quarantine_policy(
    raw: Option<&str>,
) -> Result<Option<QuarantinePolicy>, PromiseStoreError> {
    raw.map(decode_quarantine_policy).transpose()
}

/// Outcome of evaluating quarantine gating for a new promise or task creation request.
pub enum QuarantineGateOutcome {
    /// Key is not quarantined; allow the request normally.
    AllowNormal,
    /// Key is quarantined and admits this request as the single in-flight probe.
    AllowProbe(QuarantineRecord),
    /// Key is quarantined and rejects this request.
    Reject {
        updated: QuarantineRecord,
        alert: QuarantineAlert,
        error: PromiseStoreError,
    },
}

/// Evaluates whether a new promise creation should proceed, proceed as a probe, or be rejected.
#[must_use]
pub fn evaluate_quarantine_gate(
    record: &QuarantineRecord,
    promise_id: PromiseId,
    now: u64,
) -> QuarantineGateOutcome {
    if record.status != QuarantineStatus::Quarantined || record.quarantine_level == 0 {
        return QuarantineGateOutcome::AllowNormal;
    }
    let effective_every = record.policy.effective_probe_every(record.quarantine_level);
    let mut updated = record.clone();
    updated.updated_at = now;
    if !updated.probe_in_flight && updated.requests_since_probe.saturating_add(1) >= effective_every
    {
        updated.probe_in_flight = true;
        updated.probe_promise_id = Some(promise_id);
        updated.requests_since_probe = 0;
        QuarantineGateOutcome::AllowProbe(updated)
    } else {
        updated.requests_since_probe = updated.requests_since_probe.saturating_add(1);
        updated.requests_rejected = updated.requests_rejected.saturating_add(1);
        let alert = QuarantineAlert {
            kind: QuarantineAlertKind::Rejected,
            action_name: updated.action_name.clone(),
            version: updated.version.clone(),
            scope_key: updated.scope_key.clone(),
            quarantine_level: updated.quarantine_level,
            consecutive_failures: updated.consecutive_failures,
            requests_rejected: updated.requests_rejected,
            occurred_at: now,
        };
        let error = PromiseStoreError::Quarantined {
            action_name: updated.action_name.clone(),
            version: updated.version.clone(),
            scope_key: updated.scope_key.clone(),
            quarantine_level: updated.quarantine_level,
            requests_rejected: updated.requests_rejected,
        };
        QuarantineGateOutcome::Reject {
            updated,
            alert,
            error,
        }
    }
}

/// Outcome of applying a terminal promise settlement to a [`QuarantineRecord`].
pub struct QuarantineSettlementOutcome {
    /// Updated record to persist in `durable_quarantines`.
    pub updated: QuarantineRecord,
    /// Optional alert to deliver to `QuarantineAlertSink` after transaction commit.
    pub alert: Option<QuarantineAlert>,
    /// Optional audit event tuple `(event_type, from_status, to_status, details)`.
    pub audit: Option<(
        AuditEventType,
        &'static str,
        &'static str,
        serde_json::Value,
    )>,
}

/// Computes the next [`QuarantineRecord`] state for a terminal promise settlement.
///
/// Returns `None` when no quarantine record exists and no policy applies.
#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
#[must_use]
pub fn compute_quarantine_settlement(
    existing: Option<QuarantineRecord>,
    promise_id: PromiseId,
    action_name: &str,
    version: &str,
    scope_key: &str,
    status: PromiseStatus,
    effective_policy: Option<QuarantinePolicy>,
    now: u64,
) -> Option<QuarantineSettlementOutcome> {
    let normalized_scope = scope_key.to_lowercase();
    match status {
        PromiseStatus::RejectedCancelled => {
            let mut record = existing?;
            if record.probe_promise_id == Some(promise_id) {
                record.probe_in_flight = false;
                record.probe_promise_id = None;
                record.updated_at = now;
                Some(QuarantineSettlementOutcome {
                    updated: record,
                    alert: None,
                    audit: None,
                })
            } else {
                None
            }
        }
        PromiseStatus::RejectedFailed | PromiseStatus::RejectedTimeout => {
            let mut record = if let Some(mut rec) = existing {
                if rec.status == QuarantineStatus::Active {
                    if let Some(policy) = effective_policy {
                        rec.policy = policy;
                    }
                }
                rec
            } else {
                let policy = effective_policy?;
                QuarantineRecord {
                    action_name: action_name.to_owned(),
                    version: version.to_owned(),
                    scope_key: normalized_scope,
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
                }
            };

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
                let alert = QuarantineAlert {
                    kind: QuarantineAlertKind::Relapsed,
                    action_name: record.action_name.clone(),
                    version: record.version.clone(),
                    scope_key: record.scope_key.clone(),
                    quarantine_level: record.quarantine_level,
                    consecutive_failures: record.consecutive_failures,
                    requests_rejected: record.requests_rejected,
                    occurred_at: now,
                };
                let details = json!({
                    "action_name": record.action_name,
                    "version": record.version,
                    "quarantine_level": record.quarantine_level,
                    "consecutive_failures": record.consecutive_failures,
                });
                Some(QuarantineSettlementOutcome {
                    updated: record,
                    alert: Some(alert),
                    audit: Some((
                        AuditEventType::QuarantineRelapsed,
                        "quarantined",
                        "quarantined",
                        details,
                    )),
                })
            } else if record.consecutive_failures >= record.policy.failure_threshold {
                record.status = QuarantineStatus::Quarantined;
                record.quarantine_level = record.policy.recovery_successes;
                record.requests_since_probe = 0;
                record.requests_rejected = 0;
                record.probe_in_flight = false;
                record.probe_promise_id = None;
                record.quarantined_at = Some(now);
                let alert = QuarantineAlert {
                    kind: QuarantineAlertKind::Entered,
                    action_name: record.action_name.clone(),
                    version: record.version.clone(),
                    scope_key: record.scope_key.clone(),
                    quarantine_level: record.quarantine_level,
                    consecutive_failures: record.consecutive_failures,
                    requests_rejected: record.requests_rejected,
                    occurred_at: now,
                };
                let details = json!({
                    "action_name": record.action_name,
                    "version": record.version,
                    "quarantine_level": record.quarantine_level,
                    "consecutive_failures": record.consecutive_failures,
                });
                Some(QuarantineSettlementOutcome {
                    updated: record,
                    alert: Some(alert),
                    audit: Some((
                        AuditEventType::QuarantineEntered,
                        "active",
                        "quarantined",
                        details,
                    )),
                })
            } else {
                Some(QuarantineSettlementOutcome {
                    updated: record,
                    alert: None,
                    audit: None,
                })
            }
        }
        PromiseStatus::Resolved => {
            let mut record = existing?;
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
                    let alert = QuarantineAlert {
                        kind: QuarantineAlertKind::Cleared,
                        action_name: record.action_name.clone(),
                        version: record.version.clone(),
                        scope_key: record.scope_key.clone(),
                        quarantine_level: 0,
                        consecutive_failures: 0,
                        requests_rejected: record.requests_rejected,
                        occurred_at: now,
                    };
                    let details = json!({
                        "action_name": record.action_name,
                        "version": record.version,
                    });
                    return Some(QuarantineSettlementOutcome {
                        updated: record,
                        alert: Some(alert),
                        audit: Some((
                            AuditEventType::QuarantineCleared,
                            "quarantined",
                            "active",
                            details,
                        )),
                    });
                }
            }
            Some(QuarantineSettlementOutcome {
                updated: record,
                alert: None,
                audit: None,
            })
        }
        PromiseStatus::Pending => None,
    }
}

/// Encodes a [`PromiseId`] as a text [`DataValue`].
#[must_use]
pub fn promise_id_param(id: PromiseId) -> DataValue {
    DataValue::Text(id.as_uuid().to_string())
}

/// Encodes an optional [`PromiseId`] as a text or null [`DataValue`].
#[must_use]
pub fn opt_promise_id_param(id: Option<PromiseId>) -> DataValue {
    match id {
        Some(value) => promise_id_param(value),
        None => DataValue::Null,
    }
}

/// Encodes a [`TaskId`] as a text [`DataValue`].
#[must_use]
pub fn task_id_param(id: TaskId) -> DataValue {
    DataValue::Text(id.as_uuid().to_string())
}

/// Encodes an optional [`TaskId`] as a text or null [`DataValue`].
#[must_use]
pub fn opt_task_id_param(id: Option<TaskId>) -> DataValue {
    match id {
        Some(value) => task_id_param(value),
        None => DataValue::Null,
    }
}

/// Returns the lowercase hexadecimal content hash of an attached document, if present.
#[must_use]
pub fn document_content_hash_hex(doc: &PromiseDocument) -> Option<String> {
    match doc {
        PromiseDocument::None => None,
        PromiseDocument::External(meta) | PromiseDocument::Inline { metadata: meta, .. } => {
            meta.content_hash.as_ref().map(hex::encode)
        }
        PromiseDocument::Cas(cas_ref) => Some(cas_ref.content_digest.to_hex()),
    }
}

/// Encodes an [`ActorPublicKey`] as lowercase hexadecimal text.
#[must_use]
pub fn actor_param(actor: &ActorPublicKey) -> DataValue {
    DataValue::Text(hex::encode(actor.as_bytes()))
}

/// Encodes an optional [`ActorPublicKey`] as text or null.
#[must_use]
pub fn opt_actor_param(actor: Option<&ActorPublicKey>) -> DataValue {
    match actor {
        Some(key) => actor_param(key),
        None => DataValue::Null,
    }
}

/// Encodes an optional byte slice as a blob or null [`DataValue`].
#[must_use]
pub fn opt_blob_param(bytes: Option<&[u8]>) -> DataValue {
    match bytes {
        Some(data) => DataValue::Blob(data.to_vec()),
        None => DataValue::Null,
    }
}

/// Encodes an optional string as a text or null [`DataValue`].
#[must_use]
pub fn opt_text_param(value: Option<String>) -> DataValue {
    match value {
        Some(text) => DataValue::Text(text),
        None => DataValue::Null,
    }
}

/// Encodes an optional [`PromisePayload`] into its descriptor text and optional blob parameter.
///
/// # Errors
///
/// Returns [`PromiseStoreError`] when payload encoding fails.
pub fn encode_opt_payload_params(
    payload: Option<&PromisePayload>,
) -> Result<(DataValue, DataValue), PromiseStoreError> {
    match payload {
        Some(value) => {
            let (text, blob) = value.encode_for_storage()?;
            Ok((DataValue::Text(text), opt_blob_param(blob.as_deref())))
        }
        None => Ok((DataValue::Null, DataValue::Null)),
    }
}

/// Encodes an optional `u64` as an integer or null [`DataValue`].
#[must_use]
pub fn opt_u64_param(value: Option<u64>) -> DataValue {
    match value {
        Some(num) => DataValue::Integer(u64_to_i64(num)),
        None => DataValue::Null,
    }
}

/// Parses a UUID version 8 string column.
///
/// # Errors
///
/// Returns [`PromiseStoreError::Storage`] when `raw` is not a valid UUID version 8 string.
pub fn decode_uuid_v8(raw: &str) -> Result<UuidV8, PromiseStoreError> {
    raw.parse::<UuidV8>()
        .map_err(|err| PromiseStoreError::Storage(format!("invalid UUID v8 column '{raw}': {err}")))
}

/// Parses a [`PromiseId`] from a UUID version 8 string column.
///
/// # Errors
///
/// Returns [`PromiseStoreError::Storage`] when `raw` fails to parse.
pub fn decode_promise_id(raw: &str) -> Result<PromiseId, PromiseStoreError> {
    decode_uuid_v8(raw).map(PromiseId::from_uuid)
}

/// Parses a [`TaskId`] from a UUID version 8 string column.
///
/// # Errors
///
/// Returns [`PromiseStoreError::Storage`] when `raw` fails to parse.
pub fn decode_task_id(raw: &str) -> Result<TaskId, PromiseStoreError> {
    decode_uuid_v8(raw).map(TaskId::from_uuid)
}

/// Decodes a 32-byte BLAKE3 hash from a hexadecimal string column.
///
/// # Errors
///
/// Returns [`PromiseStoreError::Storage`] when `raw` is not valid 32-byte hexadecimal.
pub fn decode_data_hash(raw: &str) -> Result<[u8; 32], PromiseStoreError> {
    let bytes = hex::decode(raw).map_err(|err| {
        PromiseStoreError::Storage(format!("invalid hex in data_hash column: {err}"))
    })?;
    bytes.try_into().map_err(|bad: Vec<u8>| {
        PromiseStoreError::Storage(format!(
            "expected 32-byte data_hash column, got {} bytes",
            bad.len()
        ))
    })
}

/// Decodes an [`ActorPublicKey`] from a hexadecimal string column.
///
/// # Errors
///
/// Returns [`PromiseStoreError::Storage`] when `raw` is not valid hexadecimal.
pub fn decode_actor_key(raw: &str) -> Result<ActorPublicKey, PromiseStoreError> {
    let bytes = hex::decode(raw).map_err(|err| {
        PromiseStoreError::Storage(format!("invalid hex in actor key column: {err}"))
    })?;
    Ok(ActorPublicKey::new(bytes))
}

/// Converts a [`PromiseStatus`] to its stored wire string.
#[must_use]
pub const fn promise_status_to_str(status: PromiseStatus) -> &'static str {
    match status {
        PromiseStatus::Pending => "pending",
        PromiseStatus::Resolved => "resolved",
        PromiseStatus::RejectedFailed => "rejected_failed",
        PromiseStatus::RejectedTimeout => "rejected_timeout",
        PromiseStatus::RejectedCancelled => "rejected_cancelled",
    }
}

/// Parses a [`PromiseStatus`] from its stored wire string.
///
/// # Errors
///
/// Returns [`PromiseStoreError::Storage`] when `raw` is not a recognized status.
pub fn str_to_promise_status(raw: &str) -> Result<PromiseStatus, PromiseStoreError> {
    match raw {
        "pending" => Ok(PromiseStatus::Pending),
        "resolved" => Ok(PromiseStatus::Resolved),
        "rejected_failed" => Ok(PromiseStatus::RejectedFailed),
        "rejected_timeout" => Ok(PromiseStatus::RejectedTimeout),
        "rejected_cancelled" => Ok(PromiseStatus::RejectedCancelled),
        other => Err(PromiseStoreError::Storage(format!(
            "unknown promise status: {other}"
        ))),
    }
}

/// Converts a [`TaskStatus`] to its stored wire string.
#[must_use]
pub const fn task_status_to_str(status: TaskStatus) -> &'static str {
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

/// Parses a [`TaskStatus`] from its stored wire string.
///
/// # Errors
///
/// Returns [`PromiseStoreError::Storage`] when `raw` is not a recognized status.
pub fn str_to_task_status(raw: &str) -> Result<TaskStatus, PromiseStoreError> {
    match raw {
        "pending" => Ok(TaskStatus::Pending),
        "locked" => Ok(TaskStatus::Locked),
        "unlocked" => Ok(TaskStatus::Unlocked),
        "blocked" => Ok(TaskStatus::Blocked),
        "fulfilled" => Ok(TaskStatus::Fulfilled),
        "failed" => Ok(TaskStatus::Failed),
        "expired" => Ok(TaskStatus::Expired),
        "cancelled" => Ok(TaskStatus::Cancelled),
        other => Err(PromiseStoreError::Storage(format!(
            "unknown task status: {other}"
        ))),
    }
}

/// Decodes the optional joined [`Task`] columns (indices 21..=27) from a promise query row.
///
/// # Errors
///
/// Returns [`PromiseStoreError::Storage`] when any column is missing or malformed.
pub fn decode_optional_task(row: &SqlRow) -> Result<Option<Task>, PromiseStoreError> {
    let Some(task_id_raw) = row.get::<Option<String>>(21).map_err(map_storage_err)? else {
        return Ok(None);
    };
    let task_id = decode_task_id(&task_id_raw)?;
    let task_name = row
        .get::<Option<String>>(22)
        .map_err(map_storage_err)?
        .ok_or_else(|| PromiseStoreError::Storage(String::from("missing task_name")))?;
    let task_status_raw = row
        .get::<Option<String>>(23)
        .map_err(map_storage_err)?
        .ok_or_else(|| PromiseStoreError::Storage(String::from("missing task_status")))?;
    let task_status = str_to_task_status(&task_status_raw)?;
    let fence = i64_to_u64(
        row.get::<Option<i64>>(24)
            .map_err(map_storage_err)?
            .unwrap_or(0),
    );
    let locked_by = row
        .get::<Option<String>>(25)
        .map_err(map_storage_err)?
        .as_deref()
        .map(decode_actor_key)
        .transpose()?;
    let lock_expires_at = row
        .get::<Option<i64>>(26)
        .map_err(map_storage_err)?
        .map(i64_to_u64);
    let settled_by = row
        .get::<Option<String>>(27)
        .map_err(map_storage_err)?
        .as_deref()
        .map(decode_actor_key)
        .transpose()?;
    let attempt = i64_to_u32(
        row.get::<Option<i64>>(30)
            .map_err(map_storage_err)?
            .unwrap_or(1),
    )
    .max(1);
    let max_attempts = i64_to_u32(
        row.get::<Option<i64>>(31)
            .map_err(map_storage_err)?
            .unwrap_or(1),
    )
    .max(1);
    let retry_policy =
        decode_opt_retry_policy(row.get::<Option<String>>(32).map_err(map_storage_err)?)?;
    let last_error_text = row.get::<Option<String>>(33).map_err(map_storage_err)?;
    let last_error_blob = row.get::<Option<Vec<u8>>>(34).map_err(map_storage_err)?;
    let last_error = match (last_error_text, last_error_blob) {
        (None, None) => None,
        (Some(text), blob) => Some(PromisePayload::decode_from_storage(&text, blob)?),
        (None, Some(_)) => {
            return Err(PromiseStoreError::InvalidPayload(String::from(
                "last_error_blob is present without last_error descriptor",
            )));
        }
    };
    Ok(Some(Task {
        id: task_id,
        task_name,
        status: task_status,
        fence,
        locked_by,
        lock_expires_at,
        settled_by,
        attempt,
        max_attempts,
        retry_policy,
        last_error,
    }))
}

/// Decodes a full [`Promise`] (and optional joined [`Task`]) from a 40-column query row.
///
/// # Errors
///
/// Returns [`PromiseStoreError`] when any column fails type conversion or validation.
#[allow(clippy::too_many_lines)]
pub fn decode_promise_row(row: &SqlRow) -> Result<Promise, PromiseStoreError> {
    let id = decode_promise_id(&row.get::<String>(0).map_err(map_storage_err)?)?;
    let unique_name = row.get::<String>(1).map_err(map_storage_err)?;
    let root_scope = row.get::<String>(2).map_err(map_storage_err)?;
    let root = row
        .get::<Option<String>>(3)
        .map_err(map_storage_err)?
        .as_deref()
        .map(decode_promise_id)
        .transpose()?;
    let parent = row
        .get::<Option<String>>(4)
        .map_err(map_storage_err)?
        .as_deref()
        .map(decode_promise_id)
        .transpose()?;
    let detached = row.get::<i64>(5).map_err(map_storage_err)? != 0;
    let action_name = row.get::<String>(6).map_err(map_storage_err)?;
    let version = row.get::<String>(7).map_err(map_storage_err)?;
    let data_text = row.get::<String>(8).map_err(map_storage_err)?;
    let data_blob = row.get::<Option<Vec<u8>>>(9).map_err(map_storage_err)?;
    let data = PromisePayload::decode_from_storage(&data_text, data_blob)?;
    let data_hash = decode_data_hash(&row.get::<String>(10).map_err(map_storage_err)?)?;
    let metadata_json = row.get::<String>(11).map_err(map_storage_err)?;
    let metadata: BTreeMap<String, String> = serde_json::from_str(&metadata_json)
        .map_err(|err| PromiseStoreError::Storage(format!("invalid metadata JSON: {err}")))?;
    let requester_identity = decode_actor_key(&row.get::<String>(12).map_err(map_storage_err)?)?;
    let result_text = row.get::<Option<String>>(13).map_err(map_storage_err)?;
    let result_blob = row.get::<Option<Vec<u8>>>(14).map_err(map_storage_err)?;
    let result = match (result_text, result_blob) {
        (None, None) => None,
        (Some(text), blob) => Some(PromisePayload::decode_from_storage(&text, blob)?),
        (None, Some(_)) => {
            return Err(PromiseStoreError::InvalidPayload(String::from(
                "result_blob is present without result descriptor",
            )));
        }
    };
    let deadline = i64_to_u64(row.get::<i64>(15).map_err(map_storage_err)?);
    let status = str_to_promise_status(&row.get::<String>(16).map_err(map_storage_err)?)?;
    let document_blob = row.get::<Option<Vec<u8>>>(17).map_err(map_storage_err)?;
    let document_metadata = row.get::<Option<String>>(18).map_err(map_storage_err)?;
    let document_version = i64_to_u64(row.get::<i64>(19).map_err(map_storage_err)?);
    let settled_by = row
        .get::<Option<String>>(20)
        .map_err(map_storage_err)?
        .as_deref()
        .map(decode_actor_key)
        .transpose()?;
    let document = decode_stored_document(document_blob, document_metadata)?;
    let task = decode_optional_task(row)?;
    let start_at = row
        .get::<Option<i64>>(28)
        .map_err(map_storage_err)?
        .map(i64_to_u64);
    let quarantine_policy = decode_opt_quarantine_policy(
        row.get::<Option<String>>(29)
            .map_err(map_storage_err)?
            .as_deref(),
    )?;
    let ancestry_group_id = row.get::<Option<String>>(35).map_err(map_storage_err)?;
    let awaiting_trigger = row.get::<i64>(36).map_err(map_storage_err)? != 0;
    let trigger_payload_text = row.get::<Option<String>>(37).map_err(map_storage_err)?;
    let trigger_payload_blob = row.get::<Option<Vec<u8>>>(38).map_err(map_storage_err)?;
    let trigger_payload = match (trigger_payload_text, trigger_payload_blob) {
        (None, None) => None,
        (Some(text), blob) => Some(PromisePayload::decode_from_storage(&text, blob)?),
        (None, Some(_)) => {
            return Err(PromiseStoreError::InvalidPayload(String::from(
                "trigger_payload_blob is present without trigger_payload descriptor",
            )));
        }
    };
    let triggered_at = row
        .get::<Option<i64>>(39)
        .map_err(map_storage_err)?
        .map(i64_to_u64);
    let scope = row.get::<Option<String>>(40).map_err(map_storage_err)?;

    Ok(Promise {
        id,
        unique_name,
        root_scope,
        root,
        parent,
        detached,
        action_name,
        version,
        data,
        data_hash,
        metadata,
        requester_identity,
        settled_by,
        result,
        start_at,
        deadline,
        status,
        task,
        document,
        document_version,
        quarantine_policy,
        ancestry_group_id,
        awaiting_trigger,
        trigger_payload,
        triggered_at,
        scope,
    })
}

/// Decodes a 9-column [`AncestorDeadlineRow`] projection.
///
/// # Errors
///
/// Returns [`PromiseStoreError::Storage`] when any column fails decoding.
pub fn decode_ancestor_deadline_row(
    row: &SqlRow,
) -> Result<AncestorDeadlineRow, PromiseStoreError> {
    let parent = row
        .get::<Option<String>>(0)
        .map_err(map_storage_err)?
        .as_deref()
        .map(decode_promise_id)
        .transpose()?;
    let detached = row.get::<i64>(1).map_err(map_storage_err)? != 0;
    let deadline = i64_to_u64(row.get::<i64>(2).map_err(map_storage_err)?);
    let created_at = i64_to_u64(row.get::<i64>(3).map_err(map_storage_err)?);
    let root_scope = row.get::<String>(4).map_err(map_storage_err)?;
    let status = str_to_promise_status(&row.get::<String>(5).map_err(map_storage_err)?)?;
    let task_id = row
        .get::<Option<String>>(6)
        .map_err(map_storage_err)?
        .as_deref()
        .map(decode_task_id)
        .transpose()?;
    let fence = row
        .get::<Option<i64>>(7)
        .map_err(map_storage_err)?
        .map(i64_to_u64);
    let start_at = row
        .get::<Option<i64>>(8)
        .map_err(map_storage_err)?
        .map(i64_to_u64);
    Ok(AncestorDeadlineRow {
        parent,
        detached,
        deadline,
        created_at,
        start_at,
        root_scope,
        status,
        task_id,
        fence,
    })
}

/// Decodes a 25-column [`Schedule`] row from `durable_schedules`.
///
/// # Errors
///
/// Returns [`PromiseStoreError`] when any column fails type conversion or validation.
pub fn decode_schedule_row(row: &SqlRow) -> Result<Schedule, PromiseStoreError> {
    let id = decode_schedule_id(&row.get::<String>(0).map_err(map_storage_err)?)?;
    let unique_name = row.get::<String>(1).map_err(map_storage_err)?;
    let cron = row.get::<String>(2).map_err(map_storage_err)?;
    let timezone = row.get::<String>(3).map_err(map_storage_err)?;
    let action_name = row.get::<String>(4).map_err(map_storage_err)?;
    let version = row.get::<String>(5).map_err(map_storage_err)?;
    let data_text = row.get::<String>(6).map_err(map_storage_err)?;
    let data_blob = row.get::<Option<Vec<u8>>>(7).map_err(map_storage_err)?;
    let data = PromisePayload::decode_from_storage(&data_text, data_blob)?;
    let data_hash = decode_data_hash(&row.get::<String>(8).map_err(map_storage_err)?)?;
    let metadata_json = row.get::<String>(9).map_err(map_storage_err)?;
    let metadata: BTreeMap<String, String> =
        serde_json::from_str(&metadata_json).map_err(|err| {
            PromiseStoreError::Storage(format!("invalid schedule metadata JSON: {err}"))
        })?;
    let promise_timeout_ms = i64_to_u64(row.get::<i64>(10).map_err(map_storage_err)?);
    let overlap_policy =
        OverlapPolicy::from_str_name(&row.get::<String>(11).map_err(map_storage_err)?)?;
    let misfire_json = row.get::<String>(12).map_err(map_storage_err)?;
    let misfire_policy: MisfirePolicy = serde_json::from_str(&misfire_json).map_err(|err| {
        PromiseStoreError::Storage(format!("invalid schedule misfire_policy JSON: {err}"))
    })?;
    let status = ScheduleStatus::from_str_name(&row.get::<String>(13).map_err(map_storage_err)?)?;
    let next_run_at = row
        .get::<Option<i64>>(14)
        .map_err(map_storage_err)?
        .map(i64_to_u64);
    let last_run_at = row
        .get::<Option<i64>>(15)
        .map_err(map_storage_err)?
        .map(i64_to_u64);
    let last_promise_id = row
        .get::<Option<String>>(16)
        .map_err(map_storage_err)?
        .as_deref()
        .map(decode_promise_id)
        .transpose()?;
    let requester_identity = decode_actor_key(&row.get::<String>(17).map_err(map_storage_err)?)?;
    let created_at = i64_to_u64(row.get::<i64>(18).map_err(map_storage_err)?);
    let updated_at = i64_to_u64(row.get::<i64>(19).map_err(map_storage_err)?);
    let retry_policy =
        decode_opt_retry_policy(row.get::<Option<String>>(20).map_err(map_storage_err)?)?;
    let quarantine_policy = decode_opt_quarantine_policy(
        row.get::<Option<String>>(21)
            .map_err(map_storage_err)?
            .as_deref(),
    )?;
    let ancestry_group_id = row.get::<Option<String>>(22).map_err(map_storage_err)?;
    let calendar = decode_opt_calendar(
        row.get::<Option<String>>(23)
            .map_err(map_storage_err)?
            .as_deref(),
    )?;
    let holiday_policy = decode_holiday_policy(&row.get::<String>(24).map_err(map_storage_err)?)?;

    Ok(Schedule {
        id,
        unique_name,
        cron,
        timezone,
        action_name,
        version,
        data,
        data_hash,
        metadata,
        promise_timeout_ms,
        overlap_policy,
        misfire_policy,
        status,
        next_run_at,
        last_run_at,
        last_promise_id,
        requester_identity,
        created_at,
        updated_at,
        retry_policy,
        quarantine_policy,
        ancestry_group_id,
        calendar,
        holiday_policy,
    })
}

/// Decodes a 14-column [`QuarantineRecord`] row from `durable_quarantines`.
///
/// # Errors
///
/// Returns [`PromiseStoreError`] when any column fails type conversion or validation.
pub fn decode_quarantine_row(row: &SqlRow) -> Result<QuarantineRecord, PromiseStoreError> {
    let action_name = row.get::<String>(0).map_err(map_storage_err)?;
    let version = row.get::<String>(1).map_err(map_storage_err)?;
    let scope_key = row.get::<String>(2).map_err(map_storage_err)?;
    let status = QuarantineStatus::from_str_name(&row.get::<String>(3).map_err(map_storage_err)?)?;
    let policy = decode_quarantine_policy(&row.get::<String>(4).map_err(map_storage_err)?)?;
    let consecutive_failures = i64_to_u32(row.get::<i64>(5).map_err(map_storage_err)?);
    let quarantine_level = i64_to_u32(row.get::<i64>(6).map_err(map_storage_err)?);
    let requests_since_probe = i64_to_u32(row.get::<i64>(7).map_err(map_storage_err)?);
    let requests_rejected = i64_to_u64(row.get::<i64>(8).map_err(map_storage_err)?);
    let probe_in_flight = row.get::<i64>(9).map_err(map_storage_err)? != 0;
    let probe_promise_id = row
        .get::<Option<String>>(10)
        .map_err(map_storage_err)?
        .as_deref()
        .map(decode_promise_id)
        .transpose()?;
    let last_failure_at = row
        .get::<Option<i64>>(11)
        .map_err(map_storage_err)?
        .map(i64_to_u64);
    let quarantined_at = row
        .get::<Option<i64>>(12)
        .map_err(map_storage_err)?
        .map(i64_to_u64);
    let updated_at = i64_to_u64(row.get::<i64>(13).map_err(map_storage_err)?);

    Ok(QuarantineRecord {
        action_name,
        version,
        scope_key,
        status,
        policy,
        consecutive_failures,
        quarantine_level,
        requests_since_probe,
        requests_rejected,
        probe_in_flight,
        probe_promise_id,
        last_failure_at,
        quarantined_at,
        updated_at,
    })
}

/// Decodes a 12-column [`PromiseAuditEvent`] row.
///
/// # Errors
///
/// Returns [`PromiseStoreError`] when any column fails decoding.
pub fn decode_audit_event_row(row: &SqlRow) -> Result<PromiseAuditEvent, PromiseStoreError> {
    let seq = i64_to_u64(row.get::<i64>(0).map_err(map_storage_err)?);
    let event_id = decode_uuid_v8(&row.get::<String>(1).map_err(map_storage_err)?)?;
    let promise_id = decode_promise_id(&row.get::<String>(2).map_err(map_storage_err)?)?;
    let root_scope = row.get::<String>(3).map_err(map_storage_err)?;
    let task_id = row
        .get::<Option<String>>(4)
        .map_err(map_storage_err)?
        .as_deref()
        .map(decode_task_id)
        .transpose()?;
    let event_type =
        AuditEventType::from_str_name(&row.get::<String>(5).map_err(map_storage_err)?)?;
    let actor_identity = row
        .get::<Option<String>>(6)
        .map_err(map_storage_err)?
        .as_deref()
        .map(decode_actor_key)
        .transpose()?;
    let fence = row
        .get::<Option<i64>>(7)
        .map_err(map_storage_err)?
        .map(i64_to_u64);
    let from_status = row.get::<Option<String>>(8).map_err(map_storage_err)?;
    let to_status = row.get::<String>(9).map_err(map_storage_err)?;
    let occurred_at = i64_to_u64(row.get::<i64>(10).map_err(map_storage_err)?);
    let details_json = row.get::<String>(11).map_err(map_storage_err)?;
    let details = serde_json::from_str(&details_json)
        .map_err(|err| PromiseStoreError::Storage(format!("invalid audit details JSON: {err}")))?;

    Ok(PromiseAuditEvent {
        seq,
        event_id,
        promise_id,
        root_scope,
        task_id,
        event_type,
        actor_identity,
        fence,
        from_status,
        to_status,
        occurred_at,
        details,
    })
}

/// Validates and normalizes a new `Pending` [`ApprovalRequest`] before persistence.
///
/// # Errors
///
/// Returns [`PromiseStoreError::InvalidScope`] or [`PromiseStoreError::ApprovalInvalid`]
/// when any field fails validation.
pub fn validate_new_approval_request(
    mut req: ApprovalRequest,
    max_scope_bytes: usize,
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
    req.target_scope = normalize_and_validate_action_scope(&req.target_scope, max_scope_bytes)?;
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
    Ok(req)
}

/// Validates a human [`ApprovalDecision`] against a loaded [`ApprovalRequest`].
///
/// # Errors
///
/// Returns typed [`PromiseStoreError`] variants for expired, already-decided,
/// self-approved, or invalid decision inputs.
pub fn prepare_approval_decision(
    record: &ApprovalRequest,
    decider_subject: &str,
    decision: ApprovalDecision,
    now_ms: u64,
    max_scope_bytes: usize,
) -> Result<ApprovalDecisionCheck, PromiseStoreError> {
    match record.status {
        ApprovalStatus::Expired => {
            return Err(PromiseStoreError::ApprovalExpired(
                record.approval_id.clone(),
            ));
        }
        ApprovalStatus::Approved | ApprovalStatus::Denied | ApprovalStatus::Consumed => {
            return Err(PromiseStoreError::ApprovalAlreadyDecided(
                record.approval_id.clone(),
            ));
        }
        ApprovalStatus::Pending => {}
    }

    if now_ms >= record.expires_at_ms {
        return Ok(ApprovalDecisionCheck::MarkExpired);
    }

    if decider_subject == record.requester_subject {
        return Err(PromiseStoreError::SelfApprovalForbidden);
    }

    let mut updated = record.clone();
    match decision {
        ApprovalDecision::Approved {
            granted_scope,
            granted_expires_at_ms,
            reason,
        } => {
            let normalized_scope =
                normalize_and_validate_action_scope(&granted_scope, max_scope_bytes)?;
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
                    reason: String::from("granted_expires_at_ms must be greater than current time"),
                });
            }
            updated.status = ApprovalStatus::Approved;
            updated.granted_scope = Some(normalized_scope);
            updated.granted_expires_at_ms = Some(granted_expires_at_ms);
            updated.decided_by_subject = Some(decider_subject.to_owned());
            updated.decision_reason = reason;
            updated.updated_at_ms = now_ms;
        }
        ApprovalDecision::Denied { reason } => {
            if reason.trim().is_empty() {
                return Err(PromiseStoreError::ApprovalInvalid {
                    reason: String::from("denial reason must not be empty"),
                });
            }
            updated.status = ApprovalStatus::Denied;
            updated.decided_by_subject = Some(decider_subject.to_owned());
            updated.decision_reason = Some(reason);
            updated.updated_at_ms = now_ms;
        }
    }

    Ok(ApprovalDecisionCheck::Apply(Box::new(updated)))
}

/// Validates a [`ConsumeApprovalRequest`] against a loaded [`ApprovalRequest`].
///
/// # Errors
///
/// Returns typed [`PromiseStoreError`] variants when the approval is consumed,
/// expired, not approved, or does not match requester, action, or scope.
pub fn prepare_approval_consumption(
    record: &ApprovalRequest,
    req: &ConsumeApprovalRequest,
    normalized_scope: &str,
) -> Result<ApprovalConsumeCheck, PromiseStoreError> {
    match record.status {
        ApprovalStatus::Consumed => {
            return Err(PromiseStoreError::ApprovalConsumed(
                record.approval_id.clone(),
            ));
        }
        ApprovalStatus::Expired => {
            return Err(PromiseStoreError::ApprovalExpired(
                record.approval_id.clone(),
            ));
        }
        ApprovalStatus::Pending | ApprovalStatus::Denied => {
            return Err(PromiseStoreError::ApprovalInvalid {
                reason: format!(
                    "approval {} is in status {} and cannot be consumed",
                    record.approval_id,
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
        return Ok(ApprovalConsumeCheck::MarkExpired);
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
    if !is_scope_equal_or_narrower(normalized_scope, granted_scope) {
        return Err(PromiseStoreError::ApprovalInvalid {
            reason: String::from("requested_scope must be equal to or narrower than granted_scope"),
        });
    }

    let mut updated = record.clone();
    updated.status = ApprovalStatus::Consumed;
    updated.updated_at_ms = req.now_ms;
    Ok(ApprovalConsumeCheck::Consume {
        updated: Box::new(updated),
        normalized_scope: normalized_scope.to_owned(),
    })
}

/// Decodes a 14-column `durable_approvals` row into an [`ApprovalRequest`].
///
/// # Errors
///
/// Returns [`PromiseStoreError::Storage`] when any column fails decoding.
pub fn decode_approval_row(row: &SqlRow) -> Result<ApprovalRequest, PromiseStoreError> {
    let approval_id = row.get::<String>(0).map_err(map_storage_err)?;
    let requester_kind = row.get::<String>(1).map_err(map_storage_err)?;
    let requester_subject = row.get::<String>(2).map_err(map_storage_err)?;
    let action_name = row.get::<String>(3).map_err(map_storage_err)?;
    let target_scope = row.get::<String>(4).map_err(map_storage_err)?;
    let reason = row.get::<String>(5).map_err(map_storage_err)?;
    let expires_at_ms = i64_to_u64(row.get::<i64>(6).map_err(map_storage_err)?);
    let status = ApprovalStatus::from_str_name(&row.get::<String>(7).map_err(map_storage_err)?)?;
    let granted_scope = row.get::<Option<String>>(8).map_err(map_storage_err)?;
    let granted_expires_at_ms = row
        .get::<Option<i64>>(9)
        .map_err(map_storage_err)?
        .map(i64_to_u64);
    let decided_by_subject = row.get::<Option<String>>(10).map_err(map_storage_err)?;
    let decision_reason = row.get::<Option<String>>(11).map_err(map_storage_err)?;
    let created_at_ms = i64_to_u64(row.get::<i64>(12).map_err(map_storage_err)?);
    let updated_at_ms = i64_to_u64(row.get::<i64>(13).map_err(map_storage_err)?);

    Ok(ApprovalRequest {
        approval_id,
        requester_kind,
        requester_subject,
        action_name,
        target_scope,
        reason,
        expires_at_ms,
        status,
        granted_scope,
        granted_expires_at_ms,
        decided_by_subject,
        decision_reason,
        created_at_ms,
        updated_at_ms,
    })
}

/// Validates and normalizes a new [`GuardAuditEntry`] before persistence.
///
/// # Errors
///
/// Returns [`PromiseStoreError::InvalidScope`] or [`PromiseStoreError::AuditFailure`]
/// when any field fails validation.
pub fn validate_new_guard_audit(
    mut entry: GuardAuditEntry,
    max_scope_bytes: usize,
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
        .map(|raw| normalize_and_validate_action_scope(raw, max_scope_bytes))
        .transpose()?;
    Ok(entry)
}

/// Validates that a guard audit outcome status is terminal (`Succeeded` or `Failed`).
///
/// # Errors
///
/// Returns [`PromiseStoreError::AuditFailure`] for non-terminal statuses.
pub fn validate_guard_audit_outcome_status(
    status: GuardAuditStatus,
) -> Result<(), PromiseStoreError> {
    if !matches!(
        status,
        GuardAuditStatus::Succeeded | GuardAuditStatus::Failed
    ) {
        return Err(PromiseStoreError::AuditFailure(String::from(
            "guard audit outcome status must be succeeded or failed",
        )));
    }
    Ok(())
}

/// Serializes guard audit `details` JSON to a UTF-8 string.
///
/// # Errors
///
/// Returns [`PromiseStoreError::AuditFailure`] when serialization fails.
pub fn serialize_guard_audit_details(details: &JsonValue) -> Result<String, PromiseStoreError> {
    serde_json::to_string(details)
        .map_err(|err| PromiseStoreError::AuditFailure(format!("failed to encode details: {err}")))
}

/// Decodes a 13-column `durable_guard_audit_entries` row into a [`GuardAuditEntry`].
///
/// # Errors
///
/// Returns [`PromiseStoreError::Storage`] when any column fails decoding.
pub fn decode_guard_audit_row(row: &SqlRow) -> Result<GuardAuditEntry, PromiseStoreError> {
    let audit_id = row.get::<String>(0).map_err(map_storage_err)?;
    let event_type = row.get::<String>(1).map_err(map_storage_err)?;
    let status = GuardAuditStatus::from_str_name(&row.get::<String>(2).map_err(map_storage_err)?)?;
    let principal_kind = row.get::<String>(3).map_err(map_storage_err)?;
    let principal_subject = row.get::<String>(4).map_err(map_storage_err)?;
    let action_name = row.get::<String>(5).map_err(map_storage_err)?;
    let action_kind = row.get::<String>(6).map_err(map_storage_err)?;
    let resource_scope = row.get::<Option<String>>(7).map_err(map_storage_err)?;
    let approval_id = row.get::<Option<String>>(8).map_err(map_storage_err)?;
    let reason = row.get::<Option<String>>(9).map_err(map_storage_err)?;
    let occurred_at_ms = i64_to_u64(row.get::<i64>(10).map_err(map_storage_err)?);
    let updated_at_ms = i64_to_u64(row.get::<i64>(11).map_err(map_storage_err)?);
    let details_json = row.get::<String>(12).map_err(map_storage_err)?;
    let details = serde_json::from_str(&details_json).map_err(|err| {
        PromiseStoreError::Storage(format!("invalid guard audit details JSON: {err}"))
    })?;

    Ok(GuardAuditEntry {
        audit_id,
        event_type,
        status,
        principal_kind,
        principal_subject,
        action_name,
        action_kind,
        resource_scope,
        approval_id,
        reason,
        occurred_at_ms,
        updated_at_ms,
        details,
    })
}
