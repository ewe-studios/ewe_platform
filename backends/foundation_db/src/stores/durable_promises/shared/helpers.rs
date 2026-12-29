//! Pure shared domain helpers, row decoders, and parameter encoders for durable promises.
//!
//! This module contains no Structured Query Language (SQL) strings and no dialect branching.

use core::future::Future;
use core::pin::Pin;
use core::sync::atomic::{AtomicU64, Ordering};
use core::task::{Context, Poll, Waker};
use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex};

use foundation_compact::cron::CronSchedule;
use foundation_compact::crypto::ActorPublicKey;
use foundation_compact::time::unix_millis;
use foundation_compact::uuid::UuidV8;
use foundation_context::Ctx;
use foundation_core::durable::promises::shared::{
    decode_stored_document, AuditEventType, CreateScheduleRequest, MisfirePolicy, NameLimits,
    NameSegment, OverlapPolicy, Promise, PromiseAuditEvent, PromiseConfig, PromiseDocument,
    PromiseId, PromisePayload, PromiseStatus, PromiseStoreError, Schedule, ScheduleId,
    ScheduleStatus, Task, TaskId, TaskStatus,
};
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
    pub is_task: bool,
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
pub fn matches_idempotent_spec(existing: &Promise, spec: &CreateSpec, data_hash: [u8; 32]) -> bool {
    existing.action_name == spec.action_name
        && existing.version == spec.version
        && existing.task.is_some() == spec.is_task
        && existing.data_hash == data_hash
        && existing.start_at == spec.start_at
}

/// Validates a [`CreateScheduleRequest`] and returns the normalized name and parsed [`CronSchedule`].
///
/// # Errors
///
/// Returns [`PromiseStoreError::InvalidSchedule`] or [`PromiseStoreError::LimitExceeded`]
/// when any field fails validation.
pub fn validate_schedule_request(
    config: &PromiseConfig,
    name_limits: NameLimits,
    req: &CreateScheduleRequest,
) -> Result<(String, CronSchedule), PromiseStoreError> {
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
    let cron = CronSchedule::parse(&req.cron, &req.timezone).map_err(|err| {
        PromiseStoreError::InvalidSchedule {
            reason: err.to_string(),
        }
    })?;
    Ok((normalized, cron))
}

/// Checks whether an existing schedule matches an idempotent `create_schedule` replay.
#[must_use]
pub fn matches_idempotent_schedule(
    existing: &Schedule,
    actor: &ActorPublicKey,
    req: &CreateScheduleRequest,
    data_hash: [u8; 32],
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
}

/// Computes the due fire timestamps to execute for a schedule according to its [`MisfirePolicy`].
///
/// # Errors
///
/// Returns [`PromiseStoreError::InvalidSchedule`] if cron evaluation fails.
pub fn select_misfire_slots(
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
    let hash = match doc {
        PromiseDocument::None => None,
        PromiseDocument::External(meta) | PromiseDocument::Inline { metadata: meta, .. } => {
            meta.content_hash.as_ref()
        }
    }?;
    Some(hex::encode(hash))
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
    Ok(Some(Task {
        id: task_id,
        task_name,
        status: task_status,
        fence,
        locked_by,
        lock_expires_at,
        settled_by,
        attempt: 1,
        max_attempts: 1,
        retry_policy: None,
        last_error: None,
    }))
}

/// Decodes a full [`Promise`] (and optional joined [`Task`]) from a 28-column query row.
///
/// # Errors
///
/// Returns [`PromiseStoreError`] when any column fails type conversion or validation.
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
        quarantine_policy: None,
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

/// Decodes a 20-column [`Schedule`] row from `durable_schedules`.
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
        retry_policy: None,
        quarantine_policy: None,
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
