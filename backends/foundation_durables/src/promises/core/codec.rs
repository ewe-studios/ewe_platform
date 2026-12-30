//! Wire conversion helpers between `foundation_core` domain types and generated Protobuf types.

use crate::promises::core::config::{
    PromiseServerError, RegisterWorkerPayload, WorkerRegistration,
};
use crate::promises::proto::v1;
use buffa::{EnumValue, Message, MessageField};
use foundation_auth::{AuthPrincipal, PrincipalKind};
use foundation_compact::crypto::{ActorPublicKey, RequestSignature};
use foundation_compact::uuid::UuidV8;
use foundation_connectrpc::{Code, ConnectError, ErrorDetail};
use foundation_core::durable::promises::shared::{
    ActionFailureCount, AncestrySnapshot, ApprovalDecision, ApprovalRequest, ApprovalStatus,
    AuditEventPage, AuditEventQuery, AuditEventType, BackoffStrategy, CalendarDate,
    CancelPromiseRequest, CasDigest, CasDocumentRef, ClearQuarantineRequest, CreateOutcome,
    CreatePromiseRequest, CreateScheduleOutcome, CreateScheduleRequest, CreateTaskRequest,
    DateRange, DeadLetterPage, DeadLetterQuery, DeleteScheduleRequest, DocumentMetadata,
    HolidayCalendar, HolidayPolicy, HolidayRule, LockTaskRequest, MetricsTimeFilter, MisfirePolicy,
    ObservedRule, OperationalMetrics, OperationalMetricsQuery, OverlapPolicy, PauseScheduleRequest,
    Promise, PromiseAuditEvent, PromiseDocument, PromiseId, PromisePayload, PromiseStatus,
    PromiseStoreError, QuarantineListQuery, QuarantinePage, QuarantinePolicy, QuarantineRecord,
    QuarantineStatus, ReleaseLockRequest, RenewLeaseRequest, ResumeScheduleRequest, RetryPolicy,
    Schedule, ScheduleId, ScheduleListQuery, SchedulePage, ScheduleStatus, SettlePromiseRequest,
    SettleTaskRequest, SignedRequest, Task, TaskId, TaskStatus, TickSchedulesReport,
    TriggerOutcome, TriggerPromiseRequest, TriggerTarget, UpdateDocumentRequest, Weekday,
};
use std::collections::BTreeMap;
use std::hash::BuildHasher;
use std::str::FromStr;

/// Fully qualified Protobuf `Any` type URL for [`v1::PromiseErrorDetail`].
pub const PROMISE_ERROR_DETAIL_TYPE_URL: &str =
    "type.googleapis.com/ewe.promise.v1.PromiseErrorDetail";

const PROMISE_ERROR_DETAIL_TYPE_NAME: &str = "ewe.promise.v1.PromiseErrorDetail";

// ── Identifier helpers ──────────────────────────────────────────────────────

/// Parses a [`PromiseId`] from its canonical UUID string.
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when `raw` is not a valid `UUIDv8`.
pub fn parse_promise_id(raw: &str) -> Result<PromiseId, PromiseServerError> {
    UuidV8::from_str(raw)
        .map(PromiseId::from_uuid)
        .map_err(|err| PromiseServerError::InvalidRequest(format!("invalid promise_id: {err}")))
}

/// Parses a [`ScheduleId`] from its canonical UUID string.
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when `raw` is not a valid `UUIDv8`.
pub fn parse_schedule_id(raw: &str) -> Result<ScheduleId, PromiseServerError> {
    UuidV8::from_str(raw)
        .map(ScheduleId::from_uuid)
        .map_err(|err| PromiseServerError::InvalidRequest(format!("invalid schedule_id: {err}")))
}

fn parse_task_id(raw: &str) -> Result<TaskId, PromiseServerError> {
    UuidV8::from_str(raw)
        .map(TaskId::from_uuid)
        .map_err(|err| PromiseServerError::InvalidRequest(format!("invalid task_id: {err}")))
}

fn parse_uuid_v8(raw: &str, field: &str) -> Result<UuidV8, PromiseServerError> {
    UuidV8::from_str(raw)
        .map_err(|err| PromiseServerError::InvalidRequest(format!("invalid {field}: {err}")))
}

fn decode_hash32(bytes: &[u8], field: &str) -> Result<[u8; 32], PromiseServerError> {
    bytes.try_into().map_err(|_| {
        PromiseServerError::InvalidRequest(format!(
            "expected 32 bytes for {field}, got {}",
            bytes.len()
        ))
    })
}

fn btree_to_hash<S: BuildHasher + Default>(
    map: &BTreeMap<String, String>,
) -> std::collections::HashMap<String, String, S> {
    map.iter().map(|(k, v)| (k.clone(), v.clone())).collect()
}

fn hash_to_btree<S: BuildHasher>(
    map: std::collections::HashMap<String, String, S>,
) -> BTreeMap<String, String> {
    map.into_iter().collect()
}

// ── Enum conversions ────────────────────────────────────────────────────────

/// Converts a domain [`PromiseStatus`] to its wire enum value.
#[must_use]
pub fn encode_promise_status(status: PromiseStatus) -> EnumValue<v1::PromiseStatus> {
    EnumValue::from(match status {
        PromiseStatus::Pending => v1::PromiseStatus::Pending,
        PromiseStatus::Resolved => v1::PromiseStatus::Resolved,
        PromiseStatus::RejectedFailed => v1::PromiseStatus::RejectedFailed,
        PromiseStatus::RejectedTimeout => v1::PromiseStatus::RejectedTimeout,
        PromiseStatus::RejectedCancelled => v1::PromiseStatus::RejectedCancelled,
    })
}

/// Converts a wire [`v1::PromiseStatus`] to a domain [`PromiseStatus`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when the status is unspecified or unknown.
pub fn decode_promise_status(
    value: EnumValue<v1::PromiseStatus>,
) -> Result<PromiseStatus, PromiseServerError> {
    match value.as_known() {
        Some(v1::PromiseStatus::Pending) => Ok(PromiseStatus::Pending),
        Some(v1::PromiseStatus::Resolved) => Ok(PromiseStatus::Resolved),
        Some(v1::PromiseStatus::RejectedFailed) => Ok(PromiseStatus::RejectedFailed),
        Some(v1::PromiseStatus::RejectedTimeout) => Ok(PromiseStatus::RejectedTimeout),
        Some(v1::PromiseStatus::RejectedCancelled) => Ok(PromiseStatus::RejectedCancelled),
        Some(v1::PromiseStatus::Unspecified) | None => Err(PromiseServerError::InvalidRequest(
            String::from("missing or unknown promise status"),
        )),
    }
}

/// Converts a domain [`TaskStatus`] to its wire enum value.
#[must_use]
pub fn encode_task_status(status: TaskStatus) -> EnumValue<v1::TaskStatus> {
    EnumValue::from(match status {
        TaskStatus::Pending => v1::TaskStatus::Pending,
        TaskStatus::Locked => v1::TaskStatus::Locked,
        TaskStatus::Unlocked => v1::TaskStatus::Unlocked,
        TaskStatus::Blocked => v1::TaskStatus::Blocked,
        TaskStatus::Fulfilled => v1::TaskStatus::Fulfilled,
        TaskStatus::Failed => v1::TaskStatus::Failed,
        TaskStatus::Expired => v1::TaskStatus::Expired,
        TaskStatus::Cancelled => v1::TaskStatus::Cancelled,
    })
}

/// Converts a wire [`v1::TaskStatus`] to a domain [`TaskStatus`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when the status is unspecified or unknown.
pub fn decode_task_status(
    value: EnumValue<v1::TaskStatus>,
) -> Result<TaskStatus, PromiseServerError> {
    match value.as_known() {
        Some(v1::TaskStatus::Pending) => Ok(TaskStatus::Pending),
        Some(v1::TaskStatus::Locked) => Ok(TaskStatus::Locked),
        Some(v1::TaskStatus::Unlocked) => Ok(TaskStatus::Unlocked),
        Some(v1::TaskStatus::Blocked) => Ok(TaskStatus::Blocked),
        Some(v1::TaskStatus::Fulfilled) => Ok(TaskStatus::Fulfilled),
        Some(v1::TaskStatus::Failed) => Ok(TaskStatus::Failed),
        Some(v1::TaskStatus::Expired) => Ok(TaskStatus::Expired),
        Some(v1::TaskStatus::Cancelled) => Ok(TaskStatus::Cancelled),
        Some(v1::TaskStatus::Unspecified) | None => Err(PromiseServerError::InvalidRequest(
            String::from("missing or unknown task status"),
        )),
    }
}

/// Converts a domain [`AuditEventType`] to its wire enum value.
#[must_use]
pub fn encode_audit_event_type(event_type: AuditEventType) -> EnumValue<v1::AuditEventType> {
    EnumValue::from(match event_type {
        AuditEventType::Created => v1::AuditEventType::Created,
        AuditEventType::Locked => v1::AuditEventType::Locked,
        AuditEventType::Heartbeated => v1::AuditEventType::Heartbeated,
        AuditEventType::Unlocked => v1::AuditEventType::Unlocked,
        AuditEventType::LeaseExpired => v1::AuditEventType::LeaseExpired,
        AuditEventType::DocumentUpdated => v1::AuditEventType::DocumentUpdated,
        AuditEventType::DeadlineExpanded => v1::AuditEventType::DeadlineExpanded,
        AuditEventType::Settled => v1::AuditEventType::Settled,
        AuditEventType::Cancelled => v1::AuditEventType::Cancelled,
        AuditEventType::Expired => v1::AuditEventType::Expired,
        AuditEventType::RetryScheduled => v1::AuditEventType::RetryScheduled,
        AuditEventType::QuarantineEntered => v1::AuditEventType::QuarantineEntered,
        AuditEventType::QuarantineRelapsed => v1::AuditEventType::QuarantineRelapsed,
        AuditEventType::QuarantineCleared => v1::AuditEventType::QuarantineCleared,
        AuditEventType::PromiseTriggered => v1::AuditEventType::PromiseTriggered,
        AuditEventType::ApprovalRequested => v1::AuditEventType::ApprovalRequested,
        AuditEventType::ApprovalGranted => v1::AuditEventType::ApprovalGranted,
        AuditEventType::ApprovalDenied => v1::AuditEventType::ApprovalDenied,
        AuditEventType::AuthorizationDenied => v1::AuditEventType::AuthorizationDenied,
    })
}

/// Converts a wire [`v1::AuditEventType`] to a domain [`AuditEventType`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when the event type is unspecified or unknown.
pub fn decode_audit_event_type(
    value: EnumValue<v1::AuditEventType>,
) -> Result<AuditEventType, PromiseServerError> {
    match value.as_known() {
        Some(v1::AuditEventType::Created) => Ok(AuditEventType::Created),
        Some(v1::AuditEventType::Locked) => Ok(AuditEventType::Locked),
        Some(v1::AuditEventType::Heartbeated) => Ok(AuditEventType::Heartbeated),
        Some(v1::AuditEventType::Unlocked) => Ok(AuditEventType::Unlocked),
        Some(v1::AuditEventType::LeaseExpired) => Ok(AuditEventType::LeaseExpired),
        Some(v1::AuditEventType::DocumentUpdated) => Ok(AuditEventType::DocumentUpdated),
        Some(v1::AuditEventType::DeadlineExpanded) => Ok(AuditEventType::DeadlineExpanded),
        Some(v1::AuditEventType::Settled) => Ok(AuditEventType::Settled),
        Some(v1::AuditEventType::Cancelled) => Ok(AuditEventType::Cancelled),
        Some(v1::AuditEventType::Expired) => Ok(AuditEventType::Expired),
        Some(v1::AuditEventType::RetryScheduled) => Ok(AuditEventType::RetryScheduled),
        Some(v1::AuditEventType::QuarantineEntered) => Ok(AuditEventType::QuarantineEntered),
        Some(v1::AuditEventType::QuarantineRelapsed) => Ok(AuditEventType::QuarantineRelapsed),
        Some(v1::AuditEventType::QuarantineCleared) => Ok(AuditEventType::QuarantineCleared),
        Some(v1::AuditEventType::PromiseTriggered) => Ok(AuditEventType::PromiseTriggered),
        Some(v1::AuditEventType::ApprovalRequested) => Ok(AuditEventType::ApprovalRequested),
        Some(v1::AuditEventType::ApprovalGranted) => Ok(AuditEventType::ApprovalGranted),
        Some(v1::AuditEventType::ApprovalDenied) => Ok(AuditEventType::ApprovalDenied),
        Some(v1::AuditEventType::AuthorizationDenied) => Ok(AuditEventType::AuthorizationDenied),
        Some(v1::AuditEventType::Unspecified) | None => Err(PromiseServerError::InvalidRequest(
            String::from("missing or unknown audit event type"),
        )),
    }
}

// ── Retry and quarantine policy conversions ────────────────────────────────

/// Converts a domain [`BackoffStrategy`] to a wire [`v1::BackoffStrategy`].
#[must_use]
pub fn encode_backoff_strategy(strategy: BackoffStrategy) -> v1::BackoffStrategy {
    let kind = match strategy {
        BackoffStrategy::Fixed { delay_ms } => v1::backoff_strategy::Kind::from(v1::FixedBackoff {
            delay_ms,
            ..Default::default()
        }),
        BackoffStrategy::Exponential {
            initial_delay_ms,
            multiplier_bps,
            max_delay_ms,
        } => v1::backoff_strategy::Kind::from(v1::ExponentialBackoff {
            initial_delay_ms,
            multiplier_bps,
            max_delay_ms,
            ..Default::default()
        }),
    };
    v1::BackoffStrategy {
        kind: Some(kind),
        ..Default::default()
    }
}

/// Converts a wire [`v1::BackoffStrategy`] to a domain [`BackoffStrategy`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when the backoff strategy kind is missing.
pub fn decode_backoff_strategy(
    wire: v1::BackoffStrategy,
) -> Result<BackoffStrategy, PromiseServerError> {
    match wire.kind {
        Some(v1::backoff_strategy::Kind::Fixed(inner)) => Ok(BackoffStrategy::Fixed {
            delay_ms: inner.delay_ms,
        }),
        Some(v1::backoff_strategy::Kind::Exponential(inner)) => Ok(BackoffStrategy::Exponential {
            initial_delay_ms: inner.initial_delay_ms,
            multiplier_bps: inner.multiplier_bps,
            max_delay_ms: inner.max_delay_ms,
        }),
        None => Err(PromiseServerError::InvalidRequest(String::from(
            "missing backoff strategy kind",
        ))),
    }
}

/// Converts a domain [`RetryPolicy`] to a wire [`v1::RetryPolicy`].
#[must_use]
pub fn encode_retry_policy(policy: RetryPolicy) -> v1::RetryPolicy {
    v1::RetryPolicy {
        max_attempts: policy.max_attempts,
        backoff: MessageField::some(encode_backoff_strategy(policy.backoff)),
        jitter_bps: policy.jitter_bps,
        ..Default::default()
    }
}

/// Converts a wire [`v1::RetryPolicy`] to a domain [`RetryPolicy`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when the backoff strategy is missing or invalid.
pub fn decode_retry_policy(wire: v1::RetryPolicy) -> Result<RetryPolicy, PromiseServerError> {
    let backoff_wire = wire.backoff.into_option().ok_or_else(|| {
        PromiseServerError::InvalidRequest(String::from("retry policy missing backoff strategy"))
    })?;
    Ok(RetryPolicy {
        max_attempts: wire.max_attempts,
        backoff: decode_backoff_strategy(backoff_wire)?,
        jitter_bps: wire.jitter_bps,
    })
}

/// Converts a domain [`QuarantinePolicy`] to a wire [`v1::QuarantinePolicy`].
#[must_use]
pub fn encode_quarantine_policy(policy: QuarantinePolicy) -> v1::QuarantinePolicy {
    v1::QuarantinePolicy {
        failure_threshold: policy.failure_threshold,
        probe_every_n: policy.probe_every_n,
        recovery_successes: policy.recovery_successes,
        window_ms: policy.window_ms,
        ..Default::default()
    }
}

/// Converts a wire [`v1::QuarantinePolicy`] to a domain [`QuarantinePolicy`].
#[must_use]
pub const fn decode_quarantine_policy(wire: &v1::QuarantinePolicy) -> QuarantinePolicy {
    QuarantinePolicy {
        failure_threshold: wire.failure_threshold,
        probe_every_n: wire.probe_every_n,
        recovery_successes: wire.recovery_successes,
        window_ms: wire.window_ms,
    }
}

/// Converts a domain [`QuarantineStatus`] to its wire enum value.
#[must_use]
pub fn encode_quarantine_status(status: QuarantineStatus) -> EnumValue<v1::QuarantineStatus> {
    EnumValue::from(match status {
        QuarantineStatus::Active => v1::QuarantineStatus::Active,
        QuarantineStatus::Quarantined => v1::QuarantineStatus::Quarantined,
    })
}

/// Converts a wire [`v1::QuarantineStatus`] to a domain [`QuarantineStatus`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when the status is unspecified or unknown.
pub fn decode_quarantine_status(
    value: EnumValue<v1::QuarantineStatus>,
) -> Result<QuarantineStatus, PromiseServerError> {
    match value.as_known() {
        Some(v1::QuarantineStatus::Active) => Ok(QuarantineStatus::Active),
        Some(v1::QuarantineStatus::Quarantined) => Ok(QuarantineStatus::Quarantined),
        Some(v1::QuarantineStatus::Unspecified) | None => Err(PromiseServerError::InvalidRequest(
            String::from("missing or unknown quarantine status"),
        )),
    }
}

/// Encodes [`QuarantineRecord`] into [`v1::QuarantineRecord`].
#[must_use]
pub fn encode_quarantine_record(record: &QuarantineRecord) -> v1::QuarantineRecord {
    v1::QuarantineRecord {
        action_name: record.action_name.clone(),
        version: record.version.clone(),
        scope_key: record.scope_key.clone(),
        status: encode_quarantine_status(record.status),
        policy: MessageField::some(encode_quarantine_policy(record.policy)),
        consecutive_failures: record.consecutive_failures,
        quarantine_level: record.quarantine_level,
        requests_since_probe: record.requests_since_probe,
        requests_rejected: record.requests_rejected,
        probe_in_flight: record.probe_in_flight,
        probe_promise_id: record.probe_promise_id.map(|id| id.to_string()),
        last_failure_at: record.last_failure_at,
        quarantined_at: record.quarantined_at,
        updated_at: record.updated_at,
        ..Default::default()
    }
}

/// Decodes [`v1::QuarantineRecord`] into [`QuarantineRecord`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when required fields are missing or malformed.
pub fn decode_quarantine_record(
    wire: v1::QuarantineRecord,
) -> Result<QuarantineRecord, PromiseServerError> {
    let policy_wire = wire.policy.into_option().ok_or_else(|| {
        PromiseServerError::InvalidRequest(String::from("quarantine record missing policy"))
    })?;
    Ok(QuarantineRecord {
        action_name: wire.action_name,
        version: wire.version,
        scope_key: wire.scope_key,
        status: decode_quarantine_status(wire.status)?,
        policy: decode_quarantine_policy(&policy_wire),
        consecutive_failures: wire.consecutive_failures,
        quarantine_level: wire.quarantine_level,
        requests_since_probe: wire.requests_since_probe,
        requests_rejected: wire.requests_rejected,
        probe_in_flight: wire.probe_in_flight,
        probe_promise_id: wire
            .probe_promise_id
            .as_deref()
            .map(parse_promise_id)
            .transpose()?,
        last_failure_at: wire.last_failure_at,
        quarantined_at: wire.quarantined_at,
        updated_at: wire.updated_at,
    })
}

/// Encodes [`QuarantineListQuery`] into [`v1::ListQuarantinesRequest`].
#[must_use]
pub fn encode_quarantine_list_query(query: &QuarantineListQuery) -> v1::ListQuarantinesRequest {
    v1::ListQuarantinesRequest {
        status: query.status.map(encode_quarantine_status),
        action_name: query.action_name.clone(),
        scope_key: query.scope_key.clone(),
        limit: query.limit.map(|n| u64::try_from(n).unwrap_or(u64::MAX)),
        cursor: query.cursor.clone(),
        ..Default::default()
    }
}

/// Decodes [`v1::ListQuarantinesRequest`] into [`QuarantineListQuery`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when `status` or `limit` is invalid.
pub fn decode_quarantine_list_query(
    wire: v1::ListQuarantinesRequest,
) -> Result<QuarantineListQuery, PromiseServerError> {
    let status = wire.status.map(decode_quarantine_status).transpose()?;
    let limit = wire
        .limit
        .map(|n| {
            usize::try_from(n)
                .map_err(|_| PromiseServerError::InvalidRequest(String::from("limit out of range")))
        })
        .transpose()?;
    Ok(QuarantineListQuery {
        status,
        action_name: wire.action_name,
        scope_key: wire.scope_key,
        limit,
        cursor: wire.cursor,
    })
}

/// Encodes [`QuarantinePage`] into [`v1::ListQuarantinesResponse`].
#[must_use]
pub fn encode_quarantine_page(page: &QuarantinePage) -> v1::ListQuarantinesResponse {
    v1::ListQuarantinesResponse {
        records: page.records.iter().map(encode_quarantine_record).collect(),
        next_cursor: page.next_cursor.clone(),
        ..Default::default()
    }
}

/// Decodes [`v1::ListQuarantinesResponse`] into [`QuarantinePage`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when any record fails to decode.
pub fn decode_quarantine_page(
    wire: v1::ListQuarantinesResponse,
) -> Result<QuarantinePage, PromiseServerError> {
    let records = wire
        .records
        .into_iter()
        .map(decode_quarantine_record)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(QuarantinePage {
        records,
        next_cursor: wire.next_cursor,
    })
}

/// Encodes a signed [`ClearQuarantineRequest`] into [`v1::ClearQuarantineRequest`].
#[must_use]
pub fn encode_clear_quarantine_req(
    req: &SignedRequest<ClearQuarantineRequest>,
) -> v1::ClearQuarantineRequest {
    v1::ClearQuarantineRequest {
        envelope: encode_envelope(req),
        action_name: req.payload.action_name.clone(),
        version: req.payload.version.clone(),
        scope_key: req.payload.scope_key.clone(),
        ..Default::default()
    }
}

/// Decodes a [`v1::ClearQuarantineRequest`] into a signed [`ClearQuarantineRequest`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when the signed envelope is missing.
pub fn decode_clear_quarantine_req(
    wire: v1::ClearQuarantineRequest,
) -> Result<SignedRequest<ClearQuarantineRequest>, PromiseServerError> {
    let (actor, signature) = decode_envelope(wire.envelope)?;
    Ok(SignedRequest {
        actor,
        signature,
        payload: ClearQuarantineRequest {
            action_name: wire.action_name,
            version: wire.version,
            scope_key: wire.scope_key,
        },
    })
}

// ── Payload and document conversions ────────────────────────────────────────

/// Encodes a domain [`PromisePayload`] into a wire [`v1::PromisePayload`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] if JSON serialization fails.
pub fn encode_payload(payload: &PromisePayload) -> Result<v1::PromisePayload, PromiseServerError> {
    let kind = match payload {
        PromisePayload::Json { value, metadata } => {
            let raw_json = serde_json::to_string(value).map_err(|err| {
                PromiseServerError::InvalidRequest(format!("json payload encode failed: {err}"))
            })?;
            v1::promise_payload::Kind::from(v1::JsonPayload {
                raw_json,
                metadata: btree_to_hash(metadata),
                ..Default::default()
            })
        }
        PromisePayload::Text {
            value,
            content_type,
            metadata,
        } => v1::promise_payload::Kind::from(v1::TextPayload {
            value: value.clone(),
            content_type: content_type.clone(),
            metadata: btree_to_hash(metadata),
            ..Default::default()
        }),
        PromisePayload::Binary {
            data,
            content_type,
            metadata,
        } => v1::promise_payload::Kind::from(v1::BinaryPayload {
            data: data.clone(),
            content_type: content_type.clone(),
            metadata: btree_to_hash(metadata),
            ..Default::default()
        }),
        PromisePayload::Protobuf {
            schema,
            data,
            metadata,
        } => v1::promise_payload::Kind::from(v1::ProtobufPayload {
            schema: schema.clone(),
            data: data.clone(),
            metadata: btree_to_hash(metadata),
            ..Default::default()
        }),
        PromisePayload::Flatbuffers {
            schema,
            data,
            metadata,
        } => v1::promise_payload::Kind::from(v1::FlatbuffersPayload {
            schema: schema.clone(),
            data: data.clone(),
            metadata: btree_to_hash(metadata),
            ..Default::default()
        }),
        PromisePayload::Arrow {
            schema,
            data,
            metadata,
        } => v1::promise_payload::Kind::from(v1::ArrowPayload {
            schema: schema.clone(),
            data: data.clone(),
            metadata: btree_to_hash(metadata),
            ..Default::default()
        }),
    };
    Ok(v1::PromisePayload {
        kind: Some(kind),
        ..Default::default()
    })
}

/// Decodes a wire [`v1::PromisePayload`] into a domain [`PromisePayload`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when the payload kind is missing or invalid JSON.
pub fn decode_payload(wire: v1::PromisePayload) -> Result<PromisePayload, PromiseServerError> {
    match wire.kind {
        Some(v1::promise_payload::Kind::Json(inner)) => {
            let value = serde_json::from_str(&inner.raw_json).map_err(|err| {
                PromiseServerError::InvalidRequest(format!("json payload decode failed: {err}"))
            })?;
            Ok(PromisePayload::Json {
                value,
                metadata: hash_to_btree(inner.metadata),
            })
        }
        Some(v1::promise_payload::Kind::Text(inner)) => Ok(PromisePayload::Text {
            value: inner.value,
            content_type: inner.content_type,
            metadata: hash_to_btree(inner.metadata),
        }),
        Some(v1::promise_payload::Kind::Binary(inner)) => Ok(PromisePayload::Binary {
            data: inner.data,
            content_type: inner.content_type,
            metadata: hash_to_btree(inner.metadata),
        }),
        Some(v1::promise_payload::Kind::Protobuf(inner)) => Ok(PromisePayload::Protobuf {
            schema: inner.schema,
            data: inner.data,
            metadata: hash_to_btree(inner.metadata),
        }),
        Some(v1::promise_payload::Kind::Flatbuffers(inner)) => Ok(PromisePayload::Flatbuffers {
            schema: inner.schema,
            data: inner.data,
            metadata: hash_to_btree(inner.metadata),
        }),
        Some(v1::promise_payload::Kind::Arrow(inner)) => Ok(PromisePayload::Arrow {
            schema: inner.schema,
            data: inner.data,
            metadata: hash_to_btree(inner.metadata),
        }),
        None => Err(PromiseServerError::InvalidRequest(String::from(
            "missing promise payload kind",
        ))),
    }
}

/// Encodes [`DocumentMetadata`] into [`v1::DocumentMetadata`].
#[must_use]
pub fn encode_document_metadata(meta: &DocumentMetadata) -> v1::DocumentMetadata {
    v1::DocumentMetadata {
        content_type: meta.content_type.clone(),
        byte_length: meta.byte_length,
        content_hash: meta.content_hash.map(|h| h.to_vec()),
        storage_uri: meta.storage_uri.clone(),
        attributes: btree_to_hash(&meta.attributes),
        ..Default::default()
    }
}

/// Decodes [`v1::DocumentMetadata`] into [`DocumentMetadata`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when `content_hash` is not 32 bytes.
pub fn decode_document_metadata(
    wire: v1::DocumentMetadata,
) -> Result<DocumentMetadata, PromiseServerError> {
    let content_hash = wire
        .content_hash
        .as_deref()
        .map(|bytes| decode_hash32(bytes, "content_hash"))
        .transpose()?;
    Ok(DocumentMetadata {
        content_type: wire.content_type,
        byte_length: wire.byte_length,
        content_hash,
        storage_uri: wire.storage_uri,
        attributes: hash_to_btree(wire.attributes),
    })
}

/// Encodes [`CasDocumentRef`] into [`v1::CasDocumentRef`].
#[must_use]
pub fn encode_cas_document_ref(cas_ref: &CasDocumentRef) -> v1::CasDocumentRef {
    v1::CasDocumentRef {
        manifest_digest: cas_ref.manifest_digest.as_bytes().to_vec(),
        content_digest: cas_ref.content_digest.as_bytes().to_vec(),
        total_bytes: cas_ref.total_bytes,
        chunk_count: cas_ref.chunk_count,
        content_type: cas_ref.content_type.clone(),
        namespace: cas_ref.namespace.clone(),
        attributes: btree_to_hash(&cas_ref.attributes),
        ..Default::default()
    }
}

/// Decodes [`v1::CasDocumentRef`] into [`CasDocumentRef`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when either digest is not 32 bytes.
pub fn decode_cas_document_ref(
    wire: v1::CasDocumentRef,
) -> Result<CasDocumentRef, PromiseServerError> {
    let manifest_digest =
        CasDigest::from_bytes(decode_hash32(&wire.manifest_digest, "cas.manifest_digest")?);
    let content_digest =
        CasDigest::from_bytes(decode_hash32(&wire.content_digest, "cas.content_digest")?);
    Ok(CasDocumentRef {
        manifest_digest,
        content_digest,
        total_bytes: wire.total_bytes,
        chunk_count: wire.chunk_count,
        content_type: wire.content_type,
        namespace: wire.namespace,
        attributes: hash_to_btree(wire.attributes),
    })
}

/// Encodes [`PromiseDocument`] into [`v1::PromiseDocument`].
#[must_use]
pub fn encode_document(doc: &PromiseDocument) -> v1::PromiseDocument {
    let kind = match doc {
        PromiseDocument::None => v1::promise_document::Kind::from(v1::EmptyDocument::default()),
        PromiseDocument::External(meta) => {
            v1::promise_document::Kind::from(encode_document_metadata(meta))
        }
        PromiseDocument::Inline { blob, metadata } => {
            v1::promise_document::Kind::from(v1::InlineDocument {
                blob: blob.clone(),
                metadata: MessageField::some(encode_document_metadata(metadata)),
                ..Default::default()
            })
        }
        PromiseDocument::Cas(cas_ref) => {
            v1::promise_document::Kind::from(encode_cas_document_ref(cas_ref))
        }
    };
    v1::PromiseDocument {
        kind: Some(kind),
        ..Default::default()
    }
}

/// Decodes [`v1::PromiseDocument`] into [`PromiseDocument`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when inline metadata or CAS digests are invalid.
pub fn decode_document(wire: v1::PromiseDocument) -> Result<PromiseDocument, PromiseServerError> {
    match wire.kind {
        None | Some(v1::promise_document::Kind::None(_)) => Ok(PromiseDocument::None),
        Some(v1::promise_document::Kind::External(meta)) => {
            Ok(PromiseDocument::External(decode_document_metadata(*meta)?))
        }
        Some(v1::promise_document::Kind::Inline(inline)) => {
            let meta_wire = inline.metadata.into_option().ok_or_else(|| {
                PromiseServerError::InvalidRequest(String::from("inline document missing metadata"))
            })?;
            Ok(PromiseDocument::Inline {
                blob: inline.blob,
                metadata: decode_document_metadata(meta_wire)?,
            })
        }
        Some(v1::promise_document::Kind::Cas(cas_ref)) => {
            Ok(PromiseDocument::Cas(decode_cas_document_ref(*cas_ref)?))
        }
    }
}

// ── Task, Promise, Audit, Worker conversions ────────────────────────────────

/// Encodes [`Task`] into [`v1::Task`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] if `last_error` payload encoding fails.
pub fn encode_task(task: &Task) -> Result<v1::Task, PromiseServerError> {
    let retry_policy = task
        .retry_policy
        .map(encode_retry_policy)
        .map_or_else(MessageField::none, MessageField::some);
    let last_error = task
        .last_error
        .as_ref()
        .map(encode_payload)
        .transpose()?
        .map_or_else(MessageField::none, MessageField::some);
    Ok(v1::Task {
        id: task.id.to_string(),
        task_name: task.task_name.clone(),
        status: encode_task_status(task.status),
        fence: task.fence,
        locked_by: task.locked_by.as_ref().map(|k| k.as_bytes().to_vec()),
        lock_expires_at: task.lock_expires_at,
        settled_by: task.settled_by.as_ref().map(|k| k.as_bytes().to_vec()),
        attempt: task.attempt,
        max_attempts: task.max_attempts,
        retry_policy,
        last_error,
        ..Default::default()
    })
}

/// Decodes [`v1::Task`] into [`Task`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when `id`, `status`, or retry fields are invalid.
pub fn decode_task(wire: v1::Task) -> Result<Task, PromiseServerError> {
    let retry_policy = wire
        .retry_policy
        .into_option()
        .map(decode_retry_policy)
        .transpose()?;
    let last_error = wire
        .last_error
        .into_option()
        .map(decode_payload)
        .transpose()?;
    Ok(Task {
        id: parse_task_id(&wire.id)?,
        task_name: wire.task_name,
        status: decode_task_status(wire.status)?,
        fence: wire.fence,
        locked_by: wire.locked_by.map(ActorPublicKey::new),
        lock_expires_at: wire.lock_expires_at,
        settled_by: wire.settled_by.map(ActorPublicKey::new),
        attempt: wire.attempt.max(1),
        max_attempts: wire.max_attempts.max(1),
        retry_policy,
        last_error,
    })
}

/// Encodes [`Promise`] into [`v1::Promise`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] if payload encoding fails.
pub fn encode_promise(promise: &Promise) -> Result<v1::Promise, PromiseServerError> {
    let data = encode_payload(&promise.data)?;
    let result = promise
        .result
        .as_ref()
        .map(encode_payload)
        .transpose()?
        .map_or_else(MessageField::none, MessageField::some);
    let task = promise
        .task
        .as_ref()
        .map(encode_task)
        .transpose()?
        .map_or_else(MessageField::none, MessageField::some);
    let quarantine_policy = promise
        .quarantine_policy
        .map(encode_quarantine_policy)
        .map_or_else(MessageField::none, MessageField::some);
    let trigger_payload = promise
        .trigger_payload
        .as_ref()
        .map(encode_payload)
        .transpose()?
        .map_or_else(MessageField::none, MessageField::some);
    Ok(v1::Promise {
        id: promise.id.to_string(),
        unique_name: promise.unique_name.clone(),
        root_scope: promise.root_scope.clone(),
        root: promise.root.map(|id| id.to_string()),
        parent: promise.parent.map(|id| id.to_string()),
        detached: promise.detached,
        action_name: promise.action_name.clone(),
        version: promise.version.clone(),
        data: MessageField::some(data),
        data_hash: promise.data_hash.to_vec(),
        metadata: btree_to_hash(&promise.metadata),
        requester_identity: promise.requester_identity.as_bytes().to_vec(),
        settled_by: promise.settled_by.as_ref().map(|k| k.as_bytes().to_vec()),
        result,
        deadline: promise.deadline,
        status: encode_promise_status(promise.status),
        task,
        document: MessageField::some(encode_document(&promise.document)),
        document_version: promise.document_version,
        start_at: promise.start_at,
        quarantine_policy,
        ancestry_group_id: promise.ancestry_group_id.clone(),
        awaiting_trigger: promise.awaiting_trigger,
        trigger_payload,
        triggered_at: promise.triggered_at,
        scope: promise.scope.clone(),
        ..Default::default()
    })
}

/// Decodes [`v1::Promise`] into [`Promise`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when required fields are missing or malformed.
pub fn decode_promise(wire: v1::Promise) -> Result<Promise, PromiseServerError> {
    let data_wire = wire.data.into_option().ok_or_else(|| {
        PromiseServerError::InvalidRequest(String::from("promise missing data payload"))
    })?;
    let document = wire
        .document
        .into_option()
        .map(decode_document)
        .transpose()?
        .unwrap_or(PromiseDocument::None);
    let quarantine_policy = wire
        .quarantine_policy
        .into_option()
        .as_ref()
        .map(decode_quarantine_policy);
    Ok(Promise {
        id: parse_promise_id(&wire.id)?,
        unique_name: wire.unique_name,
        root_scope: wire.root_scope,
        root: wire.root.as_deref().map(parse_promise_id).transpose()?,
        parent: wire.parent.as_deref().map(parse_promise_id).transpose()?,
        detached: wire.detached,
        action_name: wire.action_name,
        version: wire.version,
        data: decode_payload(data_wire)?,
        data_hash: decode_hash32(&wire.data_hash, "data_hash")?,
        metadata: hash_to_btree(wire.metadata),
        requester_identity: ActorPublicKey::new(wire.requester_identity),
        settled_by: wire.settled_by.map(ActorPublicKey::new),
        result: wire.result.into_option().map(decode_payload).transpose()?,
        start_at: wire.start_at,
        deadline: wire.deadline,
        status: decode_promise_status(wire.status)?,
        task: wire.task.into_option().map(decode_task).transpose()?,
        document,
        document_version: wire.document_version,
        quarantine_policy,
        ancestry_group_id: wire.ancestry_group_id,
        awaiting_trigger: wire.awaiting_trigger,
        trigger_payload: wire
            .trigger_payload
            .into_option()
            .map(decode_payload)
            .transpose()?,
        triggered_at: wire.triggered_at,
        scope: wire.scope,
    })
}

/// Encodes [`AncestrySnapshot`] into [`v1::AncestrySnapshot`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] if promise encoding fails.
pub fn encode_ancestry_snapshot(
    snapshot: &AncestrySnapshot,
) -> Result<v1::AncestrySnapshot, PromiseServerError> {
    let latest = snapshot
        .latest
        .as_ref()
        .map(encode_promise)
        .transpose()?
        .map_or_else(MessageField::none, MessageField::some);
    let latest_resolved = snapshot
        .latest_resolved
        .as_ref()
        .map(encode_promise)
        .transpose()?
        .map_or_else(MessageField::none, MessageField::some);
    Ok(v1::AncestrySnapshot {
        latest,
        latest_resolved,
        ..Default::default()
    })
}

/// Decodes [`v1::AncestrySnapshot`] into [`AncestrySnapshot`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] if any contained promise is malformed.
pub fn decode_ancestry_snapshot(
    wire: v1::AncestrySnapshot,
) -> Result<AncestrySnapshot, PromiseServerError> {
    let latest = wire.latest.into_option().map(decode_promise).transpose()?;
    let latest_resolved = wire
        .latest_resolved
        .into_option()
        .map(decode_promise)
        .transpose()?;
    Ok(AncestrySnapshot {
        latest,
        latest_resolved,
    })
}

/// Encodes [`CreateOutcome`] into `(created, v1::Promise, Option<v1::AncestrySnapshot>)`.
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] if promise or ancestry encoding fails.
pub fn encode_create_outcome(
    outcome: &CreateOutcome,
) -> Result<(bool, v1::Promise, Option<v1::AncestrySnapshot>), PromiseServerError> {
    let ancestry = outcome
        .ancestry()
        .map(encode_ancestry_snapshot)
        .transpose()?;
    Ok((
        outcome.is_created(),
        encode_promise(outcome.promise())?,
        ancestry,
    ))
}

/// Decodes `(created, Option<v1::Promise>, Option<v1::AncestrySnapshot>)` into [`CreateOutcome`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when the promise is missing or malformed.
pub fn decode_create_outcome(
    created: bool,
    promise: Option<v1::Promise>,
    ancestry: Option<v1::AncestrySnapshot>,
) -> Result<CreateOutcome, PromiseServerError> {
    let wire = promise.ok_or_else(|| {
        PromiseServerError::InvalidRequest(String::from("create response missing promise"))
    })?;
    let domain = decode_promise(wire)?;
    let decoded_ancestry = ancestry.map(decode_ancestry_snapshot).transpose()?;
    Ok(if created {
        CreateOutcome::created(domain, decoded_ancestry)
    } else {
        CreateOutcome::existing(domain, decoded_ancestry)
    })
}

/// Encodes [`PromiseAuditEvent`] into [`v1::AuditEvent`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] if `details` serialization fails.
pub fn encode_audit_event(event: &PromiseAuditEvent) -> Result<v1::AuditEvent, PromiseServerError> {
    let details_json = serde_json::to_string(&event.details).map_err(|err| {
        PromiseServerError::InvalidRequest(format!("audit details encode failed: {err}"))
    })?;
    Ok(v1::AuditEvent {
        seq: event.seq,
        event_id: event.event_id.to_string(),
        promise_id: event.promise_id.to_string(),
        root_scope: event.root_scope.clone(),
        task_id: event.task_id.map(|id| id.to_string()),
        event_type: encode_audit_event_type(event.event_type),
        actor_identity: event.actor_identity.as_ref().map(|k| k.as_bytes().to_vec()),
        fence: event.fence,
        from_status: event.from_status.clone(),
        to_status: event.to_status.clone(),
        occurred_at: event.occurred_at,
        details_json,
        ..Default::default()
    })
}

/// Decodes [`v1::AuditEvent`] into [`PromiseAuditEvent`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when identifiers or JSON are invalid.
pub fn decode_audit_event(wire: v1::AuditEvent) -> Result<PromiseAuditEvent, PromiseServerError> {
    let details = serde_json::from_str(&wire.details_json).map_err(|err| {
        PromiseServerError::InvalidRequest(format!("audit details decode failed: {err}"))
    })?;
    Ok(PromiseAuditEvent {
        seq: wire.seq,
        event_id: parse_uuid_v8(&wire.event_id, "event_id")?,
        promise_id: parse_promise_id(&wire.promise_id)?,
        root_scope: wire.root_scope,
        task_id: wire.task_id.as_deref().map(parse_task_id).transpose()?,
        event_type: decode_audit_event_type(wire.event_type)?,
        actor_identity: wire.actor_identity.map(ActorPublicKey::new),
        fence: wire.fence,
        from_status: wire.from_status,
        to_status: wire.to_status,
        occurred_at: wire.occurred_at,
        details,
    })
}

/// Encodes [`AuditEventQuery`] into [`v1::ListAuditEventsRequest`].
#[must_use]
pub fn encode_audit_query(query: &AuditEventQuery) -> v1::ListAuditEventsRequest {
    v1::ListAuditEventsRequest {
        promise_id: query.promise_id.map(|id| id.to_string()),
        root_scope: query.root_scope.clone(),
        after_seq: query.after_seq,
        limit: query.limit.map(|n| u64::try_from(n).unwrap_or(u64::MAX)),
        ..Default::default()
    }
}

/// Decodes [`v1::ListAuditEventsRequest`] into [`AuditEventQuery`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when `promise_id` or `limit` is invalid.
pub fn decode_audit_query(
    wire: v1::ListAuditEventsRequest,
) -> Result<AuditEventQuery, PromiseServerError> {
    let promise_id = wire
        .promise_id
        .as_deref()
        .map(parse_promise_id)
        .transpose()?;
    let limit = wire
        .limit
        .map(|n| {
            usize::try_from(n)
                .map_err(|_| PromiseServerError::InvalidRequest(String::from("limit out of range")))
        })
        .transpose()?;
    Ok(AuditEventQuery {
        promise_id,
        root_scope: wire.root_scope,
        after_seq: wire.after_seq,
        limit,
    })
}

/// Encodes [`AuditEventPage`] into [`v1::ListAuditEventsResponse`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] if any event fails to encode.
pub fn encode_audit_page(
    page: &AuditEventPage,
) -> Result<v1::ListAuditEventsResponse, PromiseServerError> {
    let events = page
        .events
        .iter()
        .map(encode_audit_event)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(v1::ListAuditEventsResponse {
        events,
        next_after_seq: page.next_after_seq,
        ..Default::default()
    })
}

/// Decodes [`v1::ListAuditEventsResponse`] into [`AuditEventPage`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] if any event fails to decode.
pub fn decode_audit_page(
    wire: v1::ListAuditEventsResponse,
) -> Result<AuditEventPage, PromiseServerError> {
    let events = wire
        .events
        .into_iter()
        .map(decode_audit_event)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(AuditEventPage {
        events,
        next_after_seq: wire.next_after_seq,
    })
}

/// Encodes [`WorkerRegistration`] into [`v1::WorkerRegistration`].
#[must_use]
pub fn encode_worker_registration(reg: &WorkerRegistration) -> v1::WorkerRegistration {
    v1::WorkerRegistration {
        worker_id: reg.worker_id.clone(),
        actor_public_key: reg.actor_public_key.as_bytes().to_vec(),
        capabilities: reg
            .capabilities
            .iter()
            .map(|(action_name, version)| v1::WorkerCapability {
                action_name: action_name.clone(),
                version: version.clone(),
                ..Default::default()
            })
            .collect(),
        registered_at_ms: reg.registered_at_ms,
        expires_at_ms: reg.expires_at_ms,
        notify_endpoint: reg.notify_endpoint.clone(),
        scope: reg.scope.clone(),
        ..Default::default()
    }
}

/// Decodes [`v1::WorkerRegistration`] into [`WorkerRegistration`].
#[must_use]
pub fn decode_worker_registration(wire: v1::WorkerRegistration) -> WorkerRegistration {
    WorkerRegistration {
        worker_id: wire.worker_id,
        actor_public_key: ActorPublicKey::new(wire.actor_public_key),
        capabilities: wire
            .capabilities
            .into_iter()
            .map(|cap| (cap.action_name, cap.version))
            .collect(),
        registered_at_ms: wire.registered_at_ms,
        expires_at_ms: wire.expires_at_ms,
        notify_endpoint: wire.notify_endpoint,
        scope: wire.scope,
    }
}

// ── Signed envelope and request conversions ─────────────────────────────────

fn encode_envelope<T>(
    req: &SignedRequest<T>,
) -> MessageField<v1::SignedEnvelope, buffa::Inline<v1::SignedEnvelope>> {
    MessageField::some(v1::SignedEnvelope {
        actor_public_key: req.actor.as_bytes().to_vec(),
        signature: req.signature.as_bytes().to_vec(),
        ..Default::default()
    })
}

fn decode_envelope(
    envelope: MessageField<v1::SignedEnvelope, buffa::Inline<v1::SignedEnvelope>>,
) -> Result<(ActorPublicKey, RequestSignature), PromiseServerError> {
    let env = envelope.into_option().ok_or_else(|| {
        PromiseServerError::InvalidRequest(String::from("missing signed envelope"))
    })?;
    Ok((
        ActorPublicKey::new(env.actor_public_key),
        RequestSignature::new(env.signature),
    ))
}

/// Encodes a signed [`CreatePromiseRequest`] into [`v1::CreatePromiseRequest`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] if payload encoding fails.
pub fn encode_create_promise_req(
    req: &SignedRequest<CreatePromiseRequest>,
) -> Result<v1::CreatePromiseRequest, PromiseServerError> {
    Ok(v1::CreatePromiseRequest {
        envelope: encode_envelope(req),
        unique_name: req.payload.unique_name.clone(),
        root_scope: req.payload.root_scope.clone(),
        parent: req.payload.parent.map(|id| id.to_string()),
        parent_fence: req.payload.parent_fence,
        detached: req.payload.detached,
        action_name: req.payload.action_name.clone(),
        version: req.payload.version.clone(),
        data: MessageField::some(encode_payload(&req.payload.data)?),
        metadata: btree_to_hash(&req.payload.metadata),
        deadline: req.payload.deadline,
        document: MessageField::some(encode_document(&req.payload.document)),
        start_at: req.payload.start_at,
        quarantine_policy: req
            .payload
            .quarantine_policy
            .map(encode_quarantine_policy)
            .map_or_else(MessageField::none, MessageField::some),
        ancestry_group_id: req.payload.ancestry_group_id.clone(),
        awaiting_trigger: req.payload.awaiting_trigger,
        scope: req.payload.scope.clone(),
        ..Default::default()
    })
}

/// Decodes a [`v1::CreatePromiseRequest`] into a signed [`CreatePromiseRequest`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when required fields are missing or malformed.
pub fn decode_create_promise_req(
    wire: v1::CreatePromiseRequest,
) -> Result<SignedRequest<CreatePromiseRequest>, PromiseServerError> {
    let (actor, signature) = decode_envelope(wire.envelope)?;
    let data = wire
        .data
        .into_option()
        .map(decode_payload)
        .transpose()?
        .unwrap_or_else(PromisePayload::empty);
    let document = wire
        .document
        .into_option()
        .map(decode_document)
        .transpose()?
        .unwrap_or(PromiseDocument::None);
    let quarantine_policy = wire
        .quarantine_policy
        .into_option()
        .as_ref()
        .map(decode_quarantine_policy);
    Ok(SignedRequest {
        actor,
        signature,
        payload: CreatePromiseRequest {
            unique_name: wire.unique_name,
            root_scope: wire.root_scope,
            parent: wire.parent.as_deref().map(parse_promise_id).transpose()?,
            parent_fence: wire.parent_fence,
            detached: wire.detached,
            action_name: wire.action_name,
            version: wire.version,
            data,
            metadata: hash_to_btree(wire.metadata),
            start_at: wire.start_at,
            deadline: wire.deadline,
            document,
            quarantine_policy,
            ancestry_group_id: wire.ancestry_group_id,
            awaiting_trigger: wire.awaiting_trigger,
            scope: wire.scope,
        },
    })
}

/// Encodes a signed [`CreateTaskRequest`] into [`v1::CreateTaskRequest`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] if payload encoding fails.
pub fn encode_create_task_req(
    req: &SignedRequest<CreateTaskRequest>,
) -> Result<v1::CreateTaskRequest, PromiseServerError> {
    Ok(v1::CreateTaskRequest {
        envelope: encode_envelope(req),
        unique_name: req.payload.unique_name.clone(),
        root_scope: req.payload.root_scope.clone(),
        parent: req.payload.parent.map(|id| id.to_string()),
        parent_fence: req.payload.parent_fence,
        detached: req.payload.detached,
        action_name: req.payload.action_name.clone(),
        version: req.payload.version.clone(),
        data: MessageField::some(encode_payload(&req.payload.data)?),
        metadata: btree_to_hash(&req.payload.metadata),
        deadline: req.payload.deadline,
        document: MessageField::some(encode_document(&req.payload.document)),
        start_at: req.payload.start_at,
        retry_policy: req
            .payload
            .retry_policy
            .map(encode_retry_policy)
            .map_or_else(MessageField::none, MessageField::some),
        quarantine_policy: req
            .payload
            .quarantine_policy
            .map(encode_quarantine_policy)
            .map_or_else(MessageField::none, MessageField::some),
        ancestry_group_id: req.payload.ancestry_group_id.clone(),
        awaiting_trigger: req.payload.awaiting_trigger,
        scope: req.payload.scope.clone(),
        ..Default::default()
    })
}

/// Decodes a [`v1::CreateTaskRequest`] into a signed [`CreateTaskRequest`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when required fields are missing or malformed.
pub fn decode_create_task_req(
    wire: v1::CreateTaskRequest,
) -> Result<SignedRequest<CreateTaskRequest>, PromiseServerError> {
    let (actor, signature) = decode_envelope(wire.envelope)?;
    let data = wire
        .data
        .into_option()
        .map(decode_payload)
        .transpose()?
        .unwrap_or_else(PromisePayload::empty);
    let document = wire
        .document
        .into_option()
        .map(decode_document)
        .transpose()?
        .unwrap_or(PromiseDocument::None);
    let retry_policy = wire
        .retry_policy
        .into_option()
        .map(decode_retry_policy)
        .transpose()?;
    let quarantine_policy = wire
        .quarantine_policy
        .into_option()
        .as_ref()
        .map(decode_quarantine_policy);
    Ok(SignedRequest {
        actor,
        signature,
        payload: CreateTaskRequest {
            unique_name: wire.unique_name,
            root_scope: wire.root_scope,
            parent: wire.parent.as_deref().map(parse_promise_id).transpose()?,
            parent_fence: wire.parent_fence,
            detached: wire.detached,
            action_name: wire.action_name,
            version: wire.version,
            data,
            metadata: hash_to_btree(wire.metadata),
            start_at: wire.start_at,
            deadline: wire.deadline,
            document,
            retry_policy,
            quarantine_policy,
            ancestry_group_id: wire.ancestry_group_id,
            awaiting_trigger: wire.awaiting_trigger,
            scope: wire.scope,
        },
    })
}

/// Encodes a signed [`LockTaskRequest`] into [`v1::LockTaskRequest`].
#[must_use]
pub fn encode_lock_task_req(req: &SignedRequest<LockTaskRequest>) -> v1::LockTaskRequest {
    encode_lock_task_req_scoped(req, None)
}

/// Encodes a signed [`LockTaskRequest`] with an optional `worker_scope`.
#[must_use]
pub fn encode_lock_task_req_scoped(
    req: &SignedRequest<LockTaskRequest>,
    worker_scope: Option<&str>,
) -> v1::LockTaskRequest {
    v1::LockTaskRequest {
        envelope: encode_envelope(req),
        promise_id: req.payload.promise_id.to_string(),
        lease_duration_ms: req.payload.lease_duration_ms,
        worker_scope: worker_scope.map(str::to_owned),
        ..Default::default()
    }
}

/// Decodes a [`v1::LockTaskRequest`] into a signed [`LockTaskRequest`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when fields are missing or malformed.
pub fn decode_lock_task_req(
    wire: v1::LockTaskRequest,
) -> Result<SignedRequest<LockTaskRequest>, PromiseServerError> {
    let (actor, signature) = decode_envelope(wire.envelope)?;
    Ok(SignedRequest {
        actor,
        signature,
        payload: LockTaskRequest {
            promise_id: parse_promise_id(&wire.promise_id)?,
            lease_duration_ms: wire.lease_duration_ms,
        },
    })
}

/// Encodes a signed [`RenewLeaseRequest`] into [`v1::HeartbeatTaskRequest`].
#[must_use]
pub fn encode_heartbeat_task_req(
    req: &SignedRequest<RenewLeaseRequest>,
) -> v1::HeartbeatTaskRequest {
    v1::HeartbeatTaskRequest {
        envelope: encode_envelope(req),
        promise_id: req.payload.promise_id.to_string(),
        fence: req.payload.fence,
        lease_duration_ms: req.payload.lease_duration_ms,
        ..Default::default()
    }
}

/// Decodes a [`v1::HeartbeatTaskRequest`] into a signed [`RenewLeaseRequest`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when fields are missing or malformed.
pub fn decode_heartbeat_task_req(
    wire: v1::HeartbeatTaskRequest,
) -> Result<SignedRequest<RenewLeaseRequest>, PromiseServerError> {
    let (actor, signature) = decode_envelope(wire.envelope)?;
    Ok(SignedRequest {
        actor,
        signature,
        payload: RenewLeaseRequest {
            promise_id: parse_promise_id(&wire.promise_id)?,
            fence: wire.fence,
            lease_duration_ms: wire.lease_duration_ms,
        },
    })
}

/// Encodes a signed [`ReleaseLockRequest`] into [`v1::UnlockTaskRequest`].
#[must_use]
pub fn encode_unlock_task_req(req: &SignedRequest<ReleaseLockRequest>) -> v1::UnlockTaskRequest {
    v1::UnlockTaskRequest {
        envelope: encode_envelope(req),
        promise_id: req.payload.promise_id.to_string(),
        fence: req.payload.fence,
        ..Default::default()
    }
}

/// Decodes a [`v1::UnlockTaskRequest`] into a signed [`ReleaseLockRequest`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when fields are missing or malformed.
pub fn decode_unlock_task_req(
    wire: v1::UnlockTaskRequest,
) -> Result<SignedRequest<ReleaseLockRequest>, PromiseServerError> {
    let (actor, signature) = decode_envelope(wire.envelope)?;
    Ok(SignedRequest {
        actor,
        signature,
        payload: ReleaseLockRequest {
            promise_id: parse_promise_id(&wire.promise_id)?,
            fence: wire.fence,
        },
    })
}

/// Encodes a signed [`SettlePromiseRequest`] into [`v1::SettlePromiseRequest`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] if payload encoding fails.
pub fn encode_settle_promise_req(
    req: &SignedRequest<SettlePromiseRequest>,
) -> Result<v1::SettlePromiseRequest, PromiseServerError> {
    let result = req
        .payload
        .result
        .as_ref()
        .map(encode_payload)
        .transpose()?
        .map_or_else(MessageField::none, MessageField::some);
    Ok(v1::SettlePromiseRequest {
        envelope: encode_envelope(req),
        promise_id: req.payload.promise_id.to_string(),
        version: req.payload.version.clone(),
        status: encode_promise_status(req.payload.status),
        result,
        ..Default::default()
    })
}

/// Decodes a [`v1::SettlePromiseRequest`] into a signed [`SettlePromiseRequest`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when fields are missing or malformed.
pub fn decode_settle_promise_req(
    wire: v1::SettlePromiseRequest,
) -> Result<SignedRequest<SettlePromiseRequest>, PromiseServerError> {
    let (actor, signature) = decode_envelope(wire.envelope)?;
    Ok(SignedRequest {
        actor,
        signature,
        payload: SettlePromiseRequest {
            promise_id: parse_promise_id(&wire.promise_id)?,
            version: wire.version,
            status: decode_promise_status(wire.status)?,
            result: wire.result.into_option().map(decode_payload).transpose()?,
        },
    })
}

/// Encodes a signed [`SettleTaskRequest`] into [`v1::SettleTaskRequest`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] if payload encoding fails.
pub fn encode_settle_task_req(
    req: &SignedRequest<SettleTaskRequest>,
) -> Result<v1::SettleTaskRequest, PromiseServerError> {
    let result = req
        .payload
        .result
        .as_ref()
        .map(encode_payload)
        .transpose()?
        .map_or_else(MessageField::none, MessageField::some);
    Ok(v1::SettleTaskRequest {
        envelope: encode_envelope(req),
        promise_id: req.payload.promise_id.to_string(),
        fence: req.payload.fence,
        version: req.payload.version.clone(),
        status: encode_task_status(req.payload.status),
        result,
        retryable: req.payload.retryable,
        ..Default::default()
    })
}

/// Decodes a [`v1::SettleTaskRequest`] into a signed [`SettleTaskRequest`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when fields are missing or malformed.
pub fn decode_settle_task_req(
    wire: v1::SettleTaskRequest,
) -> Result<SignedRequest<SettleTaskRequest>, PromiseServerError> {
    let (actor, signature) = decode_envelope(wire.envelope)?;
    Ok(SignedRequest {
        actor,
        signature,
        payload: SettleTaskRequest {
            promise_id: parse_promise_id(&wire.promise_id)?,
            fence: wire.fence,
            version: wire.version,
            status: decode_task_status(wire.status)?,
            result: wire.result.into_option().map(decode_payload).transpose()?,
            retryable: wire.retryable,
        },
    })
}

/// Encodes a signed [`CancelPromiseRequest`] into [`v1::CancelPromiseRequest`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] if payload encoding fails.
pub fn encode_cancel_promise_req(
    req: &SignedRequest<CancelPromiseRequest>,
) -> Result<v1::CancelPromiseRequest, PromiseServerError> {
    let result = req
        .payload
        .result
        .as_ref()
        .map(encode_payload)
        .transpose()?
        .map_or_else(MessageField::none, MessageField::some);
    Ok(v1::CancelPromiseRequest {
        envelope: encode_envelope(req),
        promise_id: req.payload.promise_id.to_string(),
        fence: req.payload.fence,
        result,
        ..Default::default()
    })
}

/// Decodes a [`v1::CancelPromiseRequest`] into a signed [`CancelPromiseRequest`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when fields are missing or malformed.
pub fn decode_cancel_promise_req(
    wire: v1::CancelPromiseRequest,
) -> Result<SignedRequest<CancelPromiseRequest>, PromiseServerError> {
    let (actor, signature) = decode_envelope(wire.envelope)?;
    Ok(SignedRequest {
        actor,
        signature,
        payload: CancelPromiseRequest {
            promise_id: parse_promise_id(&wire.promise_id)?,
            fence: wire.fence,
            result: wire.result.into_option().map(decode_payload).transpose()?,
        },
    })
}

/// Encodes a signed [`UpdateDocumentRequest`] into [`v1::UpdateDocumentRequest`].
#[must_use]
pub fn encode_update_document_req(
    req: &SignedRequest<UpdateDocumentRequest>,
) -> v1::UpdateDocumentRequest {
    v1::UpdateDocumentRequest {
        envelope: encode_envelope(req),
        promise_id: req.payload.promise_id.to_string(),
        expected_fence: req.payload.expected_fence,
        expected_document_version: req.payload.expected_document_version,
        document: MessageField::some(encode_document(&req.payload.document)),
        ..Default::default()
    }
}

/// Decodes a [`v1::UpdateDocumentRequest`] into a signed [`UpdateDocumentRequest`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when fields are missing or malformed.
pub fn decode_update_document_req(
    wire: v1::UpdateDocumentRequest,
) -> Result<SignedRequest<UpdateDocumentRequest>, PromiseServerError> {
    let (actor, signature) = decode_envelope(wire.envelope)?;
    let document = wire
        .document
        .into_option()
        .map(decode_document)
        .transpose()?
        .unwrap_or(PromiseDocument::None);
    Ok(SignedRequest {
        actor,
        signature,
        payload: UpdateDocumentRequest {
            promise_id: parse_promise_id(&wire.promise_id)?,
            expected_fence: wire.expected_fence,
            expected_document_version: wire.expected_document_version,
            document,
        },
    })
}

/// Encodes a signed [`RegisterWorkerPayload`] into [`v1::RegisterWorkerRequest`].
#[must_use]
pub fn encode_register_worker_req(
    req: &SignedRequest<RegisterWorkerPayload>,
) -> v1::RegisterWorkerRequest {
    encode_register_worker_req_with_endpoint(req, None)
}

/// Encodes a signed [`RegisterWorkerPayload`] with an optional server-push wakeup endpoint.
#[must_use]
pub fn encode_register_worker_req_with_endpoint(
    req: &SignedRequest<RegisterWorkerPayload>,
    notify_endpoint: Option<String>,
) -> v1::RegisterWorkerRequest {
    v1::RegisterWorkerRequest {
        envelope: encode_envelope(req),
        worker_id: req.payload.worker_id.clone(),
        capabilities: req
            .payload
            .capabilities
            .iter()
            .map(|(action_name, version)| v1::WorkerCapability {
                action_name: action_name.clone(),
                version: version.clone(),
                ..Default::default()
            })
            .collect(),
        ttl_ms: req.payload.ttl_ms,
        notify_endpoint,
        ..Default::default()
    }
}

/// Decodes a [`v1::RegisterWorkerRequest`] into a signed [`RegisterWorkerPayload`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when the signed envelope is missing.
pub fn decode_register_worker_req(
    wire: v1::RegisterWorkerRequest,
) -> Result<SignedRequest<RegisterWorkerPayload>, PromiseServerError> {
    let (actor, signature) = decode_envelope(wire.envelope)?;
    Ok(SignedRequest {
        actor,
        signature,
        payload: RegisterWorkerPayload {
            worker_id: wire.worker_id,
            capabilities: wire
                .capabilities
                .into_iter()
                .map(|cap| (cap.action_name, cap.version))
                .collect(),
            ttl_ms: wire.ttl_ms,
        },
    })
}

// ── Schedule conversions ───────────────────────────────────────────────────

/// Converts a domain [`ScheduleStatus`] to its wire enum value.
#[must_use]
pub fn encode_schedule_status(status: ScheduleStatus) -> EnumValue<v1::ScheduleStatus> {
    EnumValue::from(match status {
        ScheduleStatus::Active => v1::ScheduleStatus::Active,
        ScheduleStatus::Paused => v1::ScheduleStatus::Paused,
        ScheduleStatus::Deleted => v1::ScheduleStatus::Deleted,
    })
}

/// Converts a wire [`v1::ScheduleStatus`] to a domain [`ScheduleStatus`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when the status is unspecified or unknown.
pub fn decode_schedule_status(
    value: EnumValue<v1::ScheduleStatus>,
) -> Result<ScheduleStatus, PromiseServerError> {
    match value.as_known() {
        Some(v1::ScheduleStatus::Active) => Ok(ScheduleStatus::Active),
        Some(v1::ScheduleStatus::Paused) => Ok(ScheduleStatus::Paused),
        Some(v1::ScheduleStatus::Deleted) => Ok(ScheduleStatus::Deleted),
        Some(v1::ScheduleStatus::Unspecified) | None => Err(PromiseServerError::InvalidRequest(
            String::from("missing or unknown schedule status"),
        )),
    }
}

/// Converts a domain [`OverlapPolicy`] to its wire enum value.
#[must_use]
pub fn encode_overlap_policy(policy: OverlapPolicy) -> EnumValue<v1::OverlapPolicy> {
    EnumValue::from(match policy {
        OverlapPolicy::Skip => v1::OverlapPolicy::Skip,
        OverlapPolicy::Allow => v1::OverlapPolicy::Allow,
        OverlapPolicy::CancelPrevious => v1::OverlapPolicy::CancelPrevious,
    })
}

/// Converts a wire [`v1::OverlapPolicy`] to a domain [`OverlapPolicy`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when the policy is unspecified or unknown.
pub fn decode_overlap_policy(
    value: EnumValue<v1::OverlapPolicy>,
) -> Result<OverlapPolicy, PromiseServerError> {
    match value.as_known() {
        Some(v1::OverlapPolicy::Skip) => Ok(OverlapPolicy::Skip),
        Some(v1::OverlapPolicy::Allow) => Ok(OverlapPolicy::Allow),
        Some(v1::OverlapPolicy::CancelPrevious) => Ok(OverlapPolicy::CancelPrevious),
        Some(v1::OverlapPolicy::Unspecified) | None => Err(PromiseServerError::InvalidRequest(
            String::from("missing or unknown overlap policy"),
        )),
    }
}

/// Converts a domain [`MisfirePolicy`] to a wire [`v1::MisfirePolicy`].
#[must_use]
pub fn encode_misfire_policy(policy: MisfirePolicy) -> v1::MisfirePolicy {
    let kind = match policy {
        MisfirePolicy::FireOnce => v1::misfire_policy::Kind::from(v1::FireOnceMisfire::default()),
        MisfirePolicy::SkipMissed => {
            v1::misfire_policy::Kind::from(v1::SkipMissedMisfire::default())
        }
        MisfirePolicy::CatchUp { max_runs } => v1::misfire_policy::Kind::from(v1::CatchUpMisfire {
            max_runs,
            ..Default::default()
        }),
    };
    v1::MisfirePolicy {
        kind: Some(kind),
        ..Default::default()
    }
}

/// Converts a wire [`v1::MisfirePolicy`] to a domain [`MisfirePolicy`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when the misfire policy kind is missing.
pub fn decode_misfire_policy(wire: v1::MisfirePolicy) -> Result<MisfirePolicy, PromiseServerError> {
    match wire.kind {
        Some(v1::misfire_policy::Kind::FireOnce(_)) => Ok(MisfirePolicy::FireOnce),
        Some(v1::misfire_policy::Kind::SkipMissed(_)) => Ok(MisfirePolicy::SkipMissed),
        Some(v1::misfire_policy::Kind::CatchUp(inner)) => Ok(MisfirePolicy::CatchUp {
            max_runs: inner.max_runs,
        }),
        None => Err(PromiseServerError::InvalidRequest(String::from(
            "missing misfire policy kind",
        ))),
    }
}

/// Converts a domain [`HolidayPolicy`] to its wire enum value.
#[must_use]
pub fn encode_holiday_policy(policy: HolidayPolicy) -> EnumValue<v1::HolidayPolicy> {
    EnumValue::from(match policy {
        HolidayPolicy::Skip => v1::HolidayPolicy::Skip,
        HolidayPolicy::ShiftNextBusinessDay => v1::HolidayPolicy::ShiftNextBusinessDay,
        HolidayPolicy::ShiftPreviousBusinessDay => v1::HolidayPolicy::ShiftPreviousBusinessDay,
    })
}

/// Converts a wire [`v1::HolidayPolicy`] to a domain [`HolidayPolicy`].
///
/// Maps `HOLIDAY_POLICY_UNSPECIFIED` to [`HolidayPolicy::Skip`] for older clients.
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when the wire value is an unknown enum variant.
pub fn decode_holiday_policy(
    value: EnumValue<v1::HolidayPolicy>,
) -> Result<HolidayPolicy, PromiseServerError> {
    match value.as_known() {
        Some(v1::HolidayPolicy::Unspecified | v1::HolidayPolicy::Skip) => Ok(HolidayPolicy::Skip),
        Some(v1::HolidayPolicy::ShiftNextBusinessDay) => Ok(HolidayPolicy::ShiftNextBusinessDay),
        Some(v1::HolidayPolicy::ShiftPreviousBusinessDay) => {
            Ok(HolidayPolicy::ShiftPreviousBusinessDay)
        }
        None => Err(PromiseServerError::InvalidRequest(String::from(
            "unknown holiday policy",
        ))),
    }
}

/// Converts a domain [`ObservedRule`] to its wire enum value.
#[must_use]
pub fn encode_observed_rule(rule: ObservedRule) -> EnumValue<v1::ObservedRule> {
    EnumValue::from(match rule {
        ObservedRule::None => v1::ObservedRule::None,
        ObservedRule::NearestWeekday => v1::ObservedRule::NearestWeekday,
        ObservedRule::FollowingMonday => v1::ObservedRule::FollowingMonday,
    })
}

/// Converts a wire [`v1::ObservedRule`] to a domain [`ObservedRule`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when the observed rule is unspecified or unknown.
pub fn decode_observed_rule(
    value: EnumValue<v1::ObservedRule>,
) -> Result<ObservedRule, PromiseServerError> {
    match value.as_known() {
        Some(v1::ObservedRule::None) => Ok(ObservedRule::None),
        Some(v1::ObservedRule::NearestWeekday) => Ok(ObservedRule::NearestWeekday),
        Some(v1::ObservedRule::FollowingMonday) => Ok(ObservedRule::FollowingMonday),
        Some(v1::ObservedRule::Unspecified) | None => Err(PromiseServerError::InvalidRequest(
            String::from("missing or unknown observed rule"),
        )),
    }
}

/// Converts a domain [`Weekday`] to its wire enum value.
#[must_use]
pub fn encode_weekday(weekday: Weekday) -> EnumValue<v1::Weekday> {
    EnumValue::from(match weekday {
        Weekday::Monday => v1::Weekday::Monday,
        Weekday::Tuesday => v1::Weekday::Tuesday,
        Weekday::Wednesday => v1::Weekday::Wednesday,
        Weekday::Thursday => v1::Weekday::Thursday,
        Weekday::Friday => v1::Weekday::Friday,
        Weekday::Saturday => v1::Weekday::Saturday,
        Weekday::Sunday => v1::Weekday::Sunday,
    })
}

/// Converts a wire [`v1::Weekday`] to a domain [`Weekday`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when the weekday is unspecified or unknown.
pub fn decode_weekday(value: EnumValue<v1::Weekday>) -> Result<Weekday, PromiseServerError> {
    match value.as_known() {
        Some(v1::Weekday::Monday) => Ok(Weekday::Monday),
        Some(v1::Weekday::Tuesday) => Ok(Weekday::Tuesday),
        Some(v1::Weekday::Wednesday) => Ok(Weekday::Wednesday),
        Some(v1::Weekday::Thursday) => Ok(Weekday::Thursday),
        Some(v1::Weekday::Friday) => Ok(Weekday::Friday),
        Some(v1::Weekday::Saturday) => Ok(Weekday::Saturday),
        Some(v1::Weekday::Sunday) => Ok(Weekday::Sunday),
        Some(v1::Weekday::Unspecified) | None => Err(PromiseServerError::InvalidRequest(
            String::from("missing or unknown weekday"),
        )),
    }
}

/// Encodes [`CalendarDate`] into [`v1::CalendarDate`].
#[must_use]
pub fn encode_calendar_date(date: CalendarDate) -> v1::CalendarDate {
    v1::CalendarDate {
        year: i32::from(date.year),
        month: i32::from(date.month),
        day: i32::from(date.day),
        ..Default::default()
    }
}

/// Decodes [`v1::CalendarDate`] into [`CalendarDate`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when any field overflows its integer range.
pub fn decode_calendar_date(wire: &v1::CalendarDate) -> Result<CalendarDate, PromiseServerError> {
    let year = i16::try_from(wire.year).map_err(|_| {
        PromiseServerError::InvalidRequest(format!(
            "calendar date year out of range: {}",
            wire.year
        ))
    })?;
    let month = i8::try_from(wire.month).map_err(|_| {
        PromiseServerError::InvalidRequest(format!(
            "calendar date month out of range: {}",
            wire.month
        ))
    })?;
    let day = i8::try_from(wire.day).map_err(|_| {
        PromiseServerError::InvalidRequest(format!("calendar date day out of range: {}", wire.day))
    })?;
    Ok(CalendarDate { year, month, day })
}

/// Encodes [`DateRange`] into [`v1::DateRange`].
#[must_use]
pub fn encode_date_range(range: DateRange) -> v1::DateRange {
    v1::DateRange {
        start: MessageField::some(encode_calendar_date(range.start)),
        end: MessageField::some(encode_calendar_date(range.end)),
        ..Default::default()
    }
}

/// Decodes [`v1::DateRange`] into [`DateRange`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when `start` or `end` is missing or overflows.
pub fn decode_date_range(wire: v1::DateRange) -> Result<DateRange, PromiseServerError> {
    let start_wire = wire.start.into_option().ok_or_else(|| {
        PromiseServerError::InvalidRequest(String::from("date range missing start date"))
    })?;
    let end_wire = wire.end.into_option().ok_or_else(|| {
        PromiseServerError::InvalidRequest(String::from("date range missing end date"))
    })?;
    Ok(DateRange {
        start: decode_calendar_date(&start_wire)?,
        end: decode_calendar_date(&end_wire)?,
    })
}

/// Encodes [`HolidayRule`] into [`v1::HolidayRule`].
#[must_use]
pub fn encode_holiday_rule(rule: HolidayRule) -> v1::HolidayRule {
    let kind = match rule {
        HolidayRule::FixedDate {
            month,
            day,
            observed,
        } => v1::holiday_rule::Kind::from(v1::FixedDateRule {
            month: i32::from(month),
            day: i32::from(day),
            observed: encode_observed_rule(observed),
            ..Default::default()
        }),
        HolidayRule::NthWeekdayOfMonth {
            month,
            weekday,
            nth,
        } => v1::holiday_rule::Kind::from(v1::NthWeekdayOfMonthRule {
            month: i32::from(month),
            weekday: encode_weekday(weekday),
            nth: i32::from(nth),
            ..Default::default()
        }),
        HolidayRule::ExactDate(date) => v1::holiday_rule::Kind::from(encode_calendar_date(date)),
        HolidayRule::DateRange(range) => v1::holiday_rule::Kind::from(encode_date_range(range)),
    };
    v1::HolidayRule {
        kind: Some(kind),
        ..Default::default()
    }
}

/// Decodes [`v1::HolidayRule`] into [`HolidayRule`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when the rule kind or fields are invalid.
pub fn decode_holiday_rule(wire: v1::HolidayRule) -> Result<HolidayRule, PromiseServerError> {
    match wire.kind {
        Some(v1::holiday_rule::Kind::FixedDate(inner)) => {
            let month = i8::try_from(inner.month).map_err(|_| {
                PromiseServerError::InvalidRequest(format!(
                    "fixed date rule month out of range: {}",
                    inner.month
                ))
            })?;
            let day = i8::try_from(inner.day).map_err(|_| {
                PromiseServerError::InvalidRequest(format!(
                    "fixed date rule day out of range: {}",
                    inner.day
                ))
            })?;
            let observed = decode_observed_rule(inner.observed)?;
            Ok(HolidayRule::FixedDate {
                month,
                day,
                observed,
            })
        }
        Some(v1::holiday_rule::Kind::NthWeekdayOfMonth(inner)) => {
            let month = i8::try_from(inner.month).map_err(|_| {
                PromiseServerError::InvalidRequest(format!(
                    "nth weekday rule month out of range: {}",
                    inner.month
                ))
            })?;
            let weekday = decode_weekday(inner.weekday)?;
            let nth = i8::try_from(inner.nth).map_err(|_| {
                PromiseServerError::InvalidRequest(format!(
                    "nth weekday rule nth out of range: {}",
                    inner.nth
                ))
            })?;
            Ok(HolidayRule::NthWeekdayOfMonth {
                month,
                weekday,
                nth,
            })
        }
        Some(v1::holiday_rule::Kind::ExactDate(inner)) => {
            Ok(HolidayRule::ExactDate(decode_calendar_date(&inner)?))
        }
        Some(v1::holiday_rule::Kind::DateRange(inner)) => {
            Ok(HolidayRule::DateRange(decode_date_range(*inner)?))
        }
        None => Err(PromiseServerError::InvalidRequest(String::from(
            "missing holiday rule kind",
        ))),
    }
}

/// Encodes [`HolidayCalendar`] into [`v1::HolidayCalendar`].
#[must_use]
pub fn encode_holiday_calendar(calendar: &HolidayCalendar) -> v1::HolidayCalendar {
    v1::HolidayCalendar {
        name: calendar.name.clone(),
        rules: calendar
            .rules
            .iter()
            .copied()
            .map(encode_holiday_rule)
            .collect(),
        active_windows: calendar
            .active_windows
            .iter()
            .copied()
            .map(encode_date_range)
            .collect(),
        exclude_weekends: calendar.exclude_weekends,
        ..Default::default()
    }
}

/// Decodes [`v1::HolidayCalendar`] into [`HolidayCalendar`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when any rule or active window is malformed.
pub fn decode_holiday_calendar(
    wire: v1::HolidayCalendar,
) -> Result<HolidayCalendar, PromiseServerError> {
    let rules = wire
        .rules
        .into_iter()
        .map(decode_holiday_rule)
        .collect::<Result<Vec<_>, _>>()?;
    let active_windows = wire
        .active_windows
        .into_iter()
        .map(decode_date_range)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(HolidayCalendar {
        name: wire.name,
        rules,
        active_windows,
        exclude_weekends: wire.exclude_weekends,
    })
}

/// Encodes [`Schedule`] into [`v1::Schedule`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when payload encoding fails.
pub fn encode_schedule(schedule: &Schedule) -> Result<v1::Schedule, PromiseServerError> {
    let data = encode_payload(&schedule.data)?;
    Ok(v1::Schedule {
        id: schedule.id.to_string(),
        unique_name: schedule.unique_name.clone(),
        cron: schedule.cron.clone(),
        timezone: schedule.timezone.clone(),
        action_name: schedule.action_name.clone(),
        version: schedule.version.clone(),
        data: MessageField::some(data),
        data_hash: schedule.data_hash.to_vec(),
        metadata: btree_to_hash(&schedule.metadata),
        promise_timeout_ms: schedule.promise_timeout_ms,
        overlap_policy: encode_overlap_policy(schedule.overlap_policy),
        misfire_policy: MessageField::some(encode_misfire_policy(schedule.misfire_policy)),
        status: encode_schedule_status(schedule.status),
        next_run_at: schedule.next_run_at,
        last_run_at: schedule.last_run_at,
        last_promise_id: schedule.last_promise_id.map(|id| id.to_string()),
        requester_identity: schedule.requester_identity.as_bytes().to_vec(),
        created_at: schedule.created_at,
        updated_at: schedule.updated_at,
        retry_policy: schedule
            .retry_policy
            .map(encode_retry_policy)
            .map_or_else(MessageField::none, MessageField::some),
        quarantine_policy: schedule
            .quarantine_policy
            .map(encode_quarantine_policy)
            .map_or_else(MessageField::none, MessageField::some),
        ancestry_group_id: schedule.ancestry_group_id.clone(),
        calendar: schedule
            .calendar
            .as_ref()
            .map(encode_holiday_calendar)
            .map_or_else(MessageField::none, MessageField::some),
        holiday_policy: encode_holiday_policy(schedule.holiday_policy),
        ..Default::default()
    })
}

/// Decodes [`v1::Schedule`] into [`Schedule`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when required fields are missing or malformed.
pub fn decode_schedule(wire: v1::Schedule) -> Result<Schedule, PromiseServerError> {
    let data_wire = wire.data.into_option().ok_or_else(|| {
        PromiseServerError::InvalidRequest(String::from("schedule missing data payload"))
    })?;
    let misfire_wire = wire.misfire_policy.into_option().ok_or_else(|| {
        PromiseServerError::InvalidRequest(String::from("schedule missing misfire policy"))
    })?;
    let retry_policy = wire
        .retry_policy
        .into_option()
        .map(decode_retry_policy)
        .transpose()?;
    let quarantine_policy = wire
        .quarantine_policy
        .into_option()
        .as_ref()
        .map(decode_quarantine_policy);
    let calendar = wire
        .calendar
        .into_option()
        .map(decode_holiday_calendar)
        .transpose()?;
    let holiday_policy = decode_holiday_policy(wire.holiday_policy)?;
    Ok(Schedule {
        id: parse_schedule_id(&wire.id)?,
        unique_name: wire.unique_name,
        cron: wire.cron,
        timezone: wire.timezone,
        action_name: wire.action_name,
        version: wire.version,
        data: decode_payload(data_wire)?,
        data_hash: decode_hash32(&wire.data_hash, "data_hash")?,
        metadata: hash_to_btree(wire.metadata),
        promise_timeout_ms: wire.promise_timeout_ms,
        overlap_policy: decode_overlap_policy(wire.overlap_policy)?,
        misfire_policy: decode_misfire_policy(misfire_wire)?,
        status: decode_schedule_status(wire.status)?,
        next_run_at: wire.next_run_at,
        last_run_at: wire.last_run_at,
        last_promise_id: wire
            .last_promise_id
            .as_deref()
            .map(parse_promise_id)
            .transpose()?,
        requester_identity: ActorPublicKey::new(wire.requester_identity),
        created_at: wire.created_at,
        updated_at: wire.updated_at,
        retry_policy,
        quarantine_policy,
        ancestry_group_id: wire.ancestry_group_id,
        calendar,
        holiday_policy,
    })
}

/// Encodes [`CreateScheduleOutcome`] into `(created, v1::Schedule)`.
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when schedule encoding fails.
pub fn encode_create_schedule_outcome(
    outcome: &CreateScheduleOutcome,
) -> Result<(bool, v1::Schedule), PromiseServerError> {
    Ok((outcome.is_created(), encode_schedule(outcome.schedule())?))
}

/// Decodes `(created, Option<v1::Schedule>)` into [`CreateScheduleOutcome`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when the schedule is missing or malformed.
pub fn decode_create_schedule_outcome(
    created: bool,
    schedule: Option<v1::Schedule>,
) -> Result<CreateScheduleOutcome, PromiseServerError> {
    let wire = schedule.ok_or_else(|| {
        PromiseServerError::InvalidRequest(String::from(
            "create schedule response missing schedule",
        ))
    })?;
    let domain = decode_schedule(wire)?;
    Ok(if created {
        CreateScheduleOutcome::Created(domain)
    } else {
        CreateScheduleOutcome::Existing(domain)
    })
}

/// Encodes a signed [`CreateScheduleRequest`] into [`v1::CreateScheduleRequest`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when payload encoding fails.
pub fn encode_create_schedule_req(
    req: &SignedRequest<CreateScheduleRequest>,
) -> Result<v1::CreateScheduleRequest, PromiseServerError> {
    Ok(v1::CreateScheduleRequest {
        envelope: encode_envelope(req),
        unique_name: req.payload.unique_name.clone(),
        cron: req.payload.cron.clone(),
        timezone: req.payload.timezone.clone(),
        action_name: req.payload.action_name.clone(),
        version: req.payload.version.clone(),
        data: MessageField::some(encode_payload(&req.payload.data)?),
        metadata: btree_to_hash(&req.payload.metadata),
        promise_timeout_ms: req.payload.promise_timeout_ms,
        overlap_policy: encode_overlap_policy(req.payload.overlap_policy),
        misfire_policy: MessageField::some(encode_misfire_policy(req.payload.misfire_policy)),
        retry_policy: req
            .payload
            .retry_policy
            .map(encode_retry_policy)
            .map_or_else(MessageField::none, MessageField::some),
        quarantine_policy: req
            .payload
            .quarantine_policy
            .map(encode_quarantine_policy)
            .map_or_else(MessageField::none, MessageField::some),
        ancestry_group_id: req.payload.ancestry_group_id.clone(),
        calendar: req
            .payload
            .calendar
            .as_ref()
            .map(encode_holiday_calendar)
            .map_or_else(MessageField::none, MessageField::some),
        holiday_policy: encode_holiday_policy(req.payload.holiday_policy),
        ..Default::default()
    })
}

/// Decodes a [`v1::CreateScheduleRequest`] into a signed [`CreateScheduleRequest`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when required fields are missing or malformed.
pub fn decode_create_schedule_req(
    wire: v1::CreateScheduleRequest,
) -> Result<SignedRequest<CreateScheduleRequest>, PromiseServerError> {
    let (actor, signature) = decode_envelope(wire.envelope)?;
    let data = wire
        .data
        .into_option()
        .map(decode_payload)
        .transpose()?
        .unwrap_or_else(PromisePayload::empty);
    let misfire_policy = wire
        .misfire_policy
        .into_option()
        .map(decode_misfire_policy)
        .transpose()?
        .unwrap_or_default();
    let retry_policy = wire
        .retry_policy
        .into_option()
        .map(decode_retry_policy)
        .transpose()?;
    let quarantine_policy = wire
        .quarantine_policy
        .into_option()
        .as_ref()
        .map(decode_quarantine_policy);
    let calendar = wire
        .calendar
        .into_option()
        .map(decode_holiday_calendar)
        .transpose()?;
    let holiday_policy = decode_holiday_policy(wire.holiday_policy)?;
    Ok(SignedRequest {
        actor,
        signature,
        payload: CreateScheduleRequest {
            unique_name: wire.unique_name,
            cron: wire.cron,
            timezone: wire.timezone,
            action_name: wire.action_name,
            version: wire.version,
            data,
            metadata: hash_to_btree(wire.metadata),
            promise_timeout_ms: wire.promise_timeout_ms,
            overlap_policy: decode_overlap_policy(wire.overlap_policy)?,
            misfire_policy,
            retry_policy,
            quarantine_policy,
            ancestry_group_id: wire.ancestry_group_id,
            calendar,
            holiday_policy,
        },
    })
}

/// Encodes a signed [`PauseScheduleRequest`] into [`v1::PauseScheduleRequest`].
#[must_use]
pub fn encode_pause_schedule_req(
    req: &SignedRequest<PauseScheduleRequest>,
) -> v1::PauseScheduleRequest {
    v1::PauseScheduleRequest {
        envelope: encode_envelope(req),
        schedule_id: req.payload.schedule_id.to_string(),
        ..Default::default()
    }
}

/// Decodes a [`v1::PauseScheduleRequest`] into a signed [`PauseScheduleRequest`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when fields are missing or malformed.
pub fn decode_pause_schedule_req(
    wire: v1::PauseScheduleRequest,
) -> Result<SignedRequest<PauseScheduleRequest>, PromiseServerError> {
    let (actor, signature) = decode_envelope(wire.envelope)?;
    Ok(SignedRequest {
        actor,
        signature,
        payload: PauseScheduleRequest {
            schedule_id: parse_schedule_id(&wire.schedule_id)?,
        },
    })
}

/// Encodes a signed [`ResumeScheduleRequest`] into [`v1::ResumeScheduleRequest`].
#[must_use]
pub fn encode_resume_schedule_req(
    req: &SignedRequest<ResumeScheduleRequest>,
) -> v1::ResumeScheduleRequest {
    v1::ResumeScheduleRequest {
        envelope: encode_envelope(req),
        schedule_id: req.payload.schedule_id.to_string(),
        ..Default::default()
    }
}

/// Decodes a [`v1::ResumeScheduleRequest`] into a signed [`ResumeScheduleRequest`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when fields are missing or malformed.
pub fn decode_resume_schedule_req(
    wire: v1::ResumeScheduleRequest,
) -> Result<SignedRequest<ResumeScheduleRequest>, PromiseServerError> {
    let (actor, signature) = decode_envelope(wire.envelope)?;
    Ok(SignedRequest {
        actor,
        signature,
        payload: ResumeScheduleRequest {
            schedule_id: parse_schedule_id(&wire.schedule_id)?,
        },
    })
}

/// Encodes a signed [`DeleteScheduleRequest`] into [`v1::DeleteScheduleRequest`].
#[must_use]
pub fn encode_delete_schedule_req(
    req: &SignedRequest<DeleteScheduleRequest>,
) -> v1::DeleteScheduleRequest {
    v1::DeleteScheduleRequest {
        envelope: encode_envelope(req),
        schedule_id: req.payload.schedule_id.to_string(),
        ..Default::default()
    }
}

/// Decodes a [`v1::DeleteScheduleRequest`] into a signed [`DeleteScheduleRequest`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when fields are missing or malformed.
pub fn decode_delete_schedule_req(
    wire: v1::DeleteScheduleRequest,
) -> Result<SignedRequest<DeleteScheduleRequest>, PromiseServerError> {
    let (actor, signature) = decode_envelope(wire.envelope)?;
    Ok(SignedRequest {
        actor,
        signature,
        payload: DeleteScheduleRequest {
            schedule_id: parse_schedule_id(&wire.schedule_id)?,
        },
    })
}

/// Encodes [`ScheduleListQuery`] into [`v1::ListSchedulesRequest`].
#[must_use]
pub fn encode_schedule_list_query(query: &ScheduleListQuery) -> v1::ListSchedulesRequest {
    v1::ListSchedulesRequest {
        status: query.status.map(encode_schedule_status),
        after_name: query.after_name.clone(),
        limit: query.limit.map(|n| u64::try_from(n).unwrap_or(u64::MAX)),
        ..Default::default()
    }
}

/// Decodes [`v1::ListSchedulesRequest`] into [`ScheduleListQuery`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when `status` or `limit` is invalid.
pub fn decode_schedule_list_query(
    wire: v1::ListSchedulesRequest,
) -> Result<ScheduleListQuery, PromiseServerError> {
    let status = wire.status.map(decode_schedule_status).transpose()?;
    let limit = wire
        .limit
        .map(|n| {
            usize::try_from(n)
                .map_err(|_| PromiseServerError::InvalidRequest(String::from("limit out of range")))
        })
        .transpose()?;
    Ok(ScheduleListQuery {
        status,
        after_name: wire.after_name,
        limit,
    })
}

/// Encodes [`SchedulePage`] into [`v1::ListSchedulesResponse`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when any schedule fails to encode.
pub fn encode_schedule_page(
    page: &SchedulePage,
) -> Result<v1::ListSchedulesResponse, PromiseServerError> {
    let schedules = page
        .schedules
        .iter()
        .map(encode_schedule)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(v1::ListSchedulesResponse {
        schedules,
        next_after_name: page.next_after_name.clone(),
        ..Default::default()
    })
}

/// Decodes [`v1::ListSchedulesResponse`] into [`SchedulePage`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when any schedule fails to decode.
pub fn decode_schedule_page(
    wire: v1::ListSchedulesResponse,
) -> Result<SchedulePage, PromiseServerError> {
    let schedules = wire
        .schedules
        .into_iter()
        .map(decode_schedule)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(SchedulePage {
        schedules,
        next_after_name: wire.next_after_name,
    })
}

/// Encodes [`TickSchedulesReport`] into [`v1::TickSchedulesResponse`].
#[must_use]
pub fn encode_tick_schedules_report(report: &TickSchedulesReport) -> v1::TickSchedulesResponse {
    v1::TickSchedulesResponse {
        fired_promise_ids: report
            .fired_promise_ids
            .iter()
            .map(ToString::to_string)
            .collect(),
        skipped_schedule_ids: report
            .skipped_schedule_ids
            .iter()
            .map(ToString::to_string)
            .collect(),
        cancelled_promise_ids: report
            .cancelled_promise_ids
            .iter()
            .map(ToString::to_string)
            .collect(),
        ready_delayed_promises: report
            .ready_delayed_promises
            .iter()
            .map(ToString::to_string)
            .collect(),
        next_wake_at: report.next_wake_at,
        ..Default::default()
    }
}

/// Decodes [`v1::TickSchedulesResponse`] into [`TickSchedulesReport`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when any identifier is invalid.
pub fn decode_tick_schedules_report(
    wire: &v1::TickSchedulesResponse,
) -> Result<TickSchedulesReport, PromiseServerError> {
    let fired_promise_ids = wire
        .fired_promise_ids
        .iter()
        .map(|raw| parse_promise_id(raw))
        .collect::<Result<Vec<_>, _>>()?;
    let skipped_schedule_ids = wire
        .skipped_schedule_ids
        .iter()
        .map(|raw| parse_schedule_id(raw))
        .collect::<Result<Vec<_>, _>>()?;
    let cancelled_promise_ids = wire
        .cancelled_promise_ids
        .iter()
        .map(|raw| parse_promise_id(raw))
        .collect::<Result<Vec<_>, _>>()?;
    let ready_delayed_promises = wire
        .ready_delayed_promises
        .iter()
        .map(|raw| parse_promise_id(raw))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(TickSchedulesReport {
        fired_promise_ids,
        skipped_schedule_ids,
        cancelled_promise_ids,
        ready_delayed_promises,
        next_wake_at: wire.next_wake_at,
    })
}

// ── Lossless error mapping ──────────────────────────────────────────────────

#[allow(clippy::too_many_lines)]
fn encode_error_parts(err: &PromiseServerError) -> (Code, v1::PromiseErrorDetail) {
    let mut detail = v1::PromiseErrorDetail {
        message: err.to_string(),
        ..Default::default()
    };
    let (code, kind) = match err {
        PromiseServerError::Store(store_err) => match store_err {
            PromiseStoreError::ParameterConflict => {
                (Code::AlreadyExists, v1::PromiseErrorKind::ParameterConflict)
            }
            PromiseStoreError::PastDeadline => {
                (Code::InvalidArgument, v1::PromiseErrorKind::PastDeadline)
            }
            PromiseStoreError::InvalidDeadline => {
                (Code::InvalidArgument, v1::PromiseErrorKind::InvalidDeadline)
            }
            PromiseStoreError::InvalidLeaseDuration => (
                Code::InvalidArgument,
                v1::PromiseErrorKind::InvalidLeaseDuration,
            ),
            PromiseStoreError::NotFound => (Code::NotFound, v1::PromiseErrorKind::NotFound),
            PromiseStoreError::NotLocked => {
                (Code::FailedPrecondition, v1::PromiseErrorKind::NotLocked)
            }
            PromiseStoreError::NotOwner => (Code::PermissionDenied, v1::PromiseErrorKind::NotOwner),
            PromiseStoreError::FenceMismatch => (
                Code::FailedPrecondition,
                v1::PromiseErrorKind::FenceMismatch,
            ),
            PromiseStoreError::LeaseExpired => {
                (Code::FailedPrecondition, v1::PromiseErrorKind::LeaseExpired)
            }
            PromiseStoreError::DeadlineExpired => (
                Code::FailedPrecondition,
                v1::PromiseErrorKind::DeadlineExpired,
            ),
            PromiseStoreError::BlockedByPendingChildren => (
                Code::FailedPrecondition,
                v1::PromiseErrorKind::BlockedByPendingChildren,
            ),
            PromiseStoreError::VersionMismatch => (
                Code::FailedPrecondition,
                v1::PromiseErrorKind::VersionMismatch,
            ),
            PromiseStoreError::DirectTasklessSettleForbidden => (
                Code::FailedPrecondition,
                v1::PromiseErrorKind::DirectTasklessSettleForbidden,
            ),
            PromiseStoreError::AlreadySettled(promise) => {
                if let Ok(encoded) = encode_promise(promise) {
                    detail.settled_promise = MessageField::some(encoded);
                }
                (
                    Code::FailedPrecondition,
                    v1::PromiseErrorKind::AlreadySettled,
                )
            }
            PromiseStoreError::UnauthorizedCancel => (
                Code::PermissionDenied,
                v1::PromiseErrorKind::UnauthorizedCancel,
            ),
            PromiseStoreError::InvalidSignature => (
                Code::Unauthenticated,
                v1::PromiseErrorKind::InvalidSignature,
            ),
            PromiseStoreError::InvalidLineage => {
                (Code::InvalidArgument, v1::PromiseErrorKind::InvalidLineage)
            }
            PromiseStoreError::InvalidNameLimits => (
                Code::InvalidArgument,
                v1::PromiseErrorKind::InvalidNameLimits,
            ),
            PromiseStoreError::ReservedTaskPrefix => (
                Code::InvalidArgument,
                v1::PromiseErrorKind::ReservedTaskPrefix,
            ),
            PromiseStoreError::InvalidPromiseName => (
                Code::InvalidArgument,
                v1::PromiseErrorKind::InvalidPromiseName,
            ),
            PromiseStoreError::InvalidSegment => {
                (Code::InvalidArgument, v1::PromiseErrorKind::InvalidSegment)
            }
            PromiseStoreError::SegmentTooLong => {
                (Code::InvalidArgument, v1::PromiseErrorKind::SegmentTooLong)
            }
            PromiseStoreError::NameTooLong => {
                (Code::InvalidArgument, v1::PromiseErrorKind::NameTooLong)
            }
            PromiseStoreError::NestingDepthExceeded => (
                Code::InvalidArgument,
                v1::PromiseErrorKind::NestingDepthExceeded,
            ),
            PromiseStoreError::InvalidCompactIdLength => (
                Code::InvalidArgument,
                v1::PromiseErrorKind::InvalidCompactIdLength,
            ),
            PromiseStoreError::InvalidSettlementStatus => (
                Code::InvalidArgument,
                v1::PromiseErrorKind::InvalidSettlementStatus,
            ),
            PromiseStoreError::LimitExceeded => {
                (Code::ResourceExhausted, v1::PromiseErrorKind::LimitExceeded)
            }
            PromiseStoreError::InvalidPayload(msg) => {
                detail.message.clone_from(msg);
                (Code::InvalidArgument, v1::PromiseErrorKind::InvalidPayload)
            }
            PromiseStoreError::InvalidDocument { reason } => {
                detail.message.clone_from(reason);
                (Code::InvalidArgument, v1::PromiseErrorKind::InvalidDocument)
            }
            PromiseStoreError::DocumentVersionConflict { expected, actual } => {
                detail.expected_document_version = Some(*expected);
                detail.actual_document_version = Some(*actual);
                (
                    Code::FailedPrecondition,
                    v1::PromiseErrorKind::DocumentVersionConflict,
                )
            }
            PromiseStoreError::NotReadyYet { start_at } => {
                detail.not_ready_start_at = Some(*start_at);
                (Code::FailedPrecondition, v1::PromiseErrorKind::NotReadyYet)
            }
            PromiseStoreError::AwaitingTrigger { start_at } => {
                detail.not_ready_start_at = *start_at;
                (
                    Code::FailedPrecondition,
                    v1::PromiseErrorKind::AwaitingTrigger,
                )
            }
            PromiseStoreError::NotAwaitingTrigger => (
                Code::FailedPrecondition,
                v1::PromiseErrorKind::NotAwaitingTrigger,
            ),
            PromiseStoreError::InvalidQuery { reason } => {
                detail.message.clone_from(reason);
                (Code::InvalidArgument, v1::PromiseErrorKind::InvalidQuery)
            }
            PromiseStoreError::InvalidSchedule { reason } => {
                detail.message.clone_from(reason);
                (Code::InvalidArgument, v1::PromiseErrorKind::InvalidSchedule)
            }
            PromiseStoreError::ScheduleNotFound(id) => {
                detail.schedule_id = Some(id.to_string());
                (Code::NotFound, v1::PromiseErrorKind::ScheduleNotFound)
            }
            PromiseStoreError::UnauthorizedScheduleAction => (
                Code::PermissionDenied,
                v1::PromiseErrorKind::UnauthorizedScheduleAction,
            ),
            PromiseStoreError::InvalidRetryPolicy { reason } => {
                detail.message.clone_from(reason);
                (
                    Code::InvalidArgument,
                    v1::PromiseErrorKind::InvalidRetryPolicy,
                )
            }
            PromiseStoreError::InvalidQuarantinePolicy { reason } => {
                detail.message.clone_from(reason);
                (
                    Code::InvalidArgument,
                    v1::PromiseErrorKind::InvalidQuarantinePolicy,
                )
            }
            PromiseStoreError::InvalidAncestryGroupId { reason } => {
                detail.message.clone_from(reason);
                (
                    Code::InvalidArgument,
                    v1::PromiseErrorKind::InvalidAncestryGroupId,
                )
            }
            PromiseStoreError::Quarantined {
                action_name,
                version,
                scope_key,
                quarantine_level,
                requests_rejected,
            } => {
                detail.action_name = Some(action_name.clone());
                detail.version = Some(version.clone());
                detail.scope_key = Some(scope_key.clone());
                detail.quarantine_level = Some(*quarantine_level);
                detail.requests_rejected = Some(*requests_rejected);
                (Code::ResourceExhausted, v1::PromiseErrorKind::Quarantined)
            }
            PromiseStoreError::MissingContext => {
                (Code::Internal, v1::PromiseErrorKind::MissingContext)
            }
            PromiseStoreError::InvalidScope { reason } => {
                detail.message.clone_from(reason);
                (Code::InvalidArgument, v1::PromiseErrorKind::InvalidScope)
            }
            PromiseStoreError::ScopeMismatch => {
                (Code::PermissionDenied, v1::PromiseErrorKind::ScopeMismatch)
            }
            PromiseStoreError::AuthorizationDenied { reason } => {
                detail.message.clone_from(reason);
                (
                    Code::PermissionDenied,
                    v1::PromiseErrorKind::AuthorizationDenied,
                )
            }
            PromiseStoreError::ApprovalRequired {
                approval_id,
                target_scope,
                reason,
                expires_at_ms,
            } => {
                detail.approval_id = Some(approval_id.clone());
                detail.target_scope = Some(target_scope.clone());
                detail.approval_reason = Some(reason.clone());
                detail.approval_expires_at_ms = Some(*expires_at_ms);
                detail.message.clone_from(reason);
                (
                    Code::FailedPrecondition,
                    v1::PromiseErrorKind::ApprovalRequired,
                )
            }
            PromiseStoreError::ApprovalNotFound(id) => {
                detail.approval_id = Some(id.clone());
                detail.message.clone_from(id);
                (Code::NotFound, v1::PromiseErrorKind::ApprovalNotFound)
            }
            PromiseStoreError::ApprovalInvalid { reason } => {
                detail.message.clone_from(reason);
                (Code::InvalidArgument, v1::PromiseErrorKind::ApprovalInvalid)
            }
            PromiseStoreError::ApprovalExpired(id) => {
                detail.approval_id = Some(id.clone());
                detail.message.clone_from(id);
                (
                    Code::FailedPrecondition,
                    v1::PromiseErrorKind::ApprovalExpired,
                )
            }
            PromiseStoreError::ApprovalAlreadyDecided(id) => {
                detail.approval_id = Some(id.clone());
                detail.message.clone_from(id);
                (
                    Code::FailedPrecondition,
                    v1::PromiseErrorKind::ApprovalAlreadyDecided,
                )
            }
            PromiseStoreError::ApprovalConsumed(id) => {
                detail.approval_id = Some(id.clone());
                detail.message.clone_from(id);
                (
                    Code::FailedPrecondition,
                    v1::PromiseErrorKind::ApprovalConsumed,
                )
            }
            PromiseStoreError::SelfApprovalForbidden => (
                Code::PermissionDenied,
                v1::PromiseErrorKind::SelfApprovalForbidden,
            ),
            PromiseStoreError::RoutingMutationForbidden => (
                Code::PermissionDenied,
                v1::PromiseErrorKind::RoutingMutationForbidden,
            ),
            PromiseStoreError::AuditFailure(msg) => {
                detail.message.clone_from(msg);
                (Code::Internal, v1::PromiseErrorKind::AuditFailure)
            }
            PromiseStoreError::Storage(msg) => {
                detail.message.clone_from(msg);
                (Code::Internal, v1::PromiseErrorKind::Storage)
            }
        },
        PromiseServerError::UnregisteredAction {
            action_name,
            version,
        } => {
            detail.message = format!("{action_name}\0{version}");
            (
                Code::FailedPrecondition,
                v1::PromiseErrorKind::UnregisteredAction,
            )
        }
        PromiseServerError::WorkerLimitExceeded => (
            Code::ResourceExhausted,
            v1::PromiseErrorKind::WorkerLimitExceeded,
        ),
        PromiseServerError::InvalidRequest(msg) => {
            detail.message.clone_from(msg);
            (Code::InvalidArgument, v1::PromiseErrorKind::Unspecified)
        }
    };
    detail.kind = EnumValue::from(kind);
    (code, detail)
}

/// Encodes a [`PromiseServerError`] into a `ConnectRPC` error with a lossless [`v1::PromiseErrorDetail`].
#[must_use]
#[allow(clippy::needless_pass_by_value)]
pub fn server_error_to_rpc(err: PromiseServerError) -> ConnectError {
    let message = err.to_string();
    let (code, detail) = encode_error_parts(&err);
    let mut rpc_err = ConnectError::new(code, message);
    rpc_err.add_detail(ErrorDetail::from_raw(
        PROMISE_ERROR_DETAIL_TYPE_URL,
        detail.encode_to_vec(),
    ));
    rpc_err
}

#[allow(clippy::too_many_lines)]
fn decode_error_detail(detail: v1::PromiseErrorDetail) -> PromiseServerError {
    match detail.kind.as_known() {
        Some(v1::PromiseErrorKind::ParameterConflict) => {
            PromiseServerError::Store(PromiseStoreError::ParameterConflict)
        }
        Some(v1::PromiseErrorKind::PastDeadline) => {
            PromiseServerError::Store(PromiseStoreError::PastDeadline)
        }
        Some(v1::PromiseErrorKind::InvalidDeadline) => {
            PromiseServerError::Store(PromiseStoreError::InvalidDeadline)
        }
        Some(v1::PromiseErrorKind::InvalidLeaseDuration) => {
            PromiseServerError::Store(PromiseStoreError::InvalidLeaseDuration)
        }
        Some(v1::PromiseErrorKind::NotFound) => {
            PromiseServerError::Store(PromiseStoreError::NotFound)
        }
        Some(v1::PromiseErrorKind::NotLocked) => {
            PromiseServerError::Store(PromiseStoreError::NotLocked)
        }
        Some(v1::PromiseErrorKind::NotOwner) => {
            PromiseServerError::Store(PromiseStoreError::NotOwner)
        }
        Some(v1::PromiseErrorKind::FenceMismatch) => {
            PromiseServerError::Store(PromiseStoreError::FenceMismatch)
        }
        Some(v1::PromiseErrorKind::LeaseExpired) => {
            PromiseServerError::Store(PromiseStoreError::LeaseExpired)
        }
        Some(v1::PromiseErrorKind::DeadlineExpired) => {
            PromiseServerError::Store(PromiseStoreError::DeadlineExpired)
        }
        Some(v1::PromiseErrorKind::BlockedByPendingChildren) => {
            PromiseServerError::Store(PromiseStoreError::BlockedByPendingChildren)
        }
        Some(v1::PromiseErrorKind::VersionMismatch) => {
            PromiseServerError::Store(PromiseStoreError::VersionMismatch)
        }
        Some(v1::PromiseErrorKind::DirectTasklessSettleForbidden) => {
            PromiseServerError::Store(PromiseStoreError::DirectTasklessSettleForbidden)
        }
        Some(v1::PromiseErrorKind::AlreadySettled) => {
            match detail
                .settled_promise
                .into_option()
                .map(decode_promise)
                .transpose()
            {
                Ok(Some(promise)) => {
                    PromiseServerError::Store(PromiseStoreError::AlreadySettled(Box::new(promise)))
                }
                Ok(None) => PromiseServerError::Store(PromiseStoreError::Storage(String::from(
                    "AlreadySettled error detail missing settled_promise",
                ))),
                Err(err) => PromiseServerError::Store(PromiseStoreError::Storage(format!(
                    "AlreadySettled error detail decode failed: {err}"
                ))),
            }
        }
        Some(v1::PromiseErrorKind::UnauthorizedCancel) => {
            PromiseServerError::Store(PromiseStoreError::UnauthorizedCancel)
        }
        Some(v1::PromiseErrorKind::InvalidSignature) => {
            PromiseServerError::Store(PromiseStoreError::InvalidSignature)
        }
        Some(v1::PromiseErrorKind::InvalidLineage) => {
            PromiseServerError::Store(PromiseStoreError::InvalidLineage)
        }
        Some(v1::PromiseErrorKind::InvalidNameLimits) => {
            PromiseServerError::Store(PromiseStoreError::InvalidNameLimits)
        }
        Some(v1::PromiseErrorKind::ReservedTaskPrefix) => {
            PromiseServerError::Store(PromiseStoreError::ReservedTaskPrefix)
        }
        Some(v1::PromiseErrorKind::InvalidPromiseName) => {
            PromiseServerError::Store(PromiseStoreError::InvalidPromiseName)
        }
        Some(v1::PromiseErrorKind::InvalidSegment) => {
            PromiseServerError::Store(PromiseStoreError::InvalidSegment)
        }
        Some(v1::PromiseErrorKind::SegmentTooLong) => {
            PromiseServerError::Store(PromiseStoreError::SegmentTooLong)
        }
        Some(v1::PromiseErrorKind::NameTooLong) => {
            PromiseServerError::Store(PromiseStoreError::NameTooLong)
        }
        Some(v1::PromiseErrorKind::NestingDepthExceeded) => {
            PromiseServerError::Store(PromiseStoreError::NestingDepthExceeded)
        }
        Some(v1::PromiseErrorKind::InvalidCompactIdLength) => {
            PromiseServerError::Store(PromiseStoreError::InvalidCompactIdLength)
        }
        Some(v1::PromiseErrorKind::InvalidSettlementStatus) => {
            PromiseServerError::Store(PromiseStoreError::InvalidSettlementStatus)
        }
        Some(v1::PromiseErrorKind::LimitExceeded) => {
            PromiseServerError::Store(PromiseStoreError::LimitExceeded)
        }
        Some(v1::PromiseErrorKind::InvalidPayload) => {
            PromiseServerError::Store(PromiseStoreError::InvalidPayload(detail.message))
        }
        Some(v1::PromiseErrorKind::InvalidDocument) => {
            PromiseServerError::Store(PromiseStoreError::InvalidDocument {
                reason: detail.message,
            })
        }
        Some(v1::PromiseErrorKind::DocumentVersionConflict) => {
            PromiseServerError::Store(PromiseStoreError::DocumentVersionConflict {
                expected: detail.expected_document_version.unwrap_or(0),
                actual: detail.actual_document_version.unwrap_or(0),
            })
        }
        Some(v1::PromiseErrorKind::MissingContext) => {
            PromiseServerError::Store(PromiseStoreError::MissingContext)
        }
        Some(v1::PromiseErrorKind::Storage) => {
            PromiseServerError::Store(PromiseStoreError::Storage(detail.message))
        }
        Some(v1::PromiseErrorKind::UnregisteredAction) => {
            let (action_name, version) = detail
                .message
                .split_once('\0')
                .map_or((detail.message.as_str(), ""), |(a, v)| (a, v));
            PromiseServerError::UnregisteredAction {
                action_name: action_name.to_owned(),
                version: version.to_owned(),
            }
        }
        Some(v1::PromiseErrorKind::WorkerLimitExceeded) => PromiseServerError::WorkerLimitExceeded,
        Some(v1::PromiseErrorKind::NotReadyYet) => {
            PromiseServerError::Store(PromiseStoreError::NotReadyYet {
                start_at: detail.not_ready_start_at.unwrap_or(0),
            })
        }
        Some(v1::PromiseErrorKind::AwaitingTrigger) => {
            PromiseServerError::Store(PromiseStoreError::AwaitingTrigger {
                start_at: detail.not_ready_start_at,
            })
        }
        Some(v1::PromiseErrorKind::NotAwaitingTrigger) => {
            PromiseServerError::Store(PromiseStoreError::NotAwaitingTrigger)
        }
        Some(v1::PromiseErrorKind::InvalidQuery) => {
            PromiseServerError::Store(PromiseStoreError::InvalidQuery {
                reason: detail.message,
            })
        }
        Some(v1::PromiseErrorKind::InvalidSchedule) => {
            PromiseServerError::Store(PromiseStoreError::InvalidSchedule {
                reason: detail.message,
            })
        }
        Some(v1::PromiseErrorKind::ScheduleNotFound) => match detail
            .schedule_id
            .as_deref()
            .map(parse_schedule_id)
            .transpose()
        {
            Ok(Some(id)) => PromiseServerError::Store(PromiseStoreError::ScheduleNotFound(id)),
            Ok(None) => PromiseServerError::Store(PromiseStoreError::Storage(String::from(
                "ScheduleNotFound error detail missing schedule_id",
            ))),
            Err(err) => PromiseServerError::Store(PromiseStoreError::Storage(format!(
                "ScheduleNotFound error detail decode failed: {err}"
            ))),
        },
        Some(v1::PromiseErrorKind::UnauthorizedScheduleAction) => {
            PromiseServerError::Store(PromiseStoreError::UnauthorizedScheduleAction)
        }
        Some(v1::PromiseErrorKind::InvalidRetryPolicy) => {
            PromiseServerError::Store(PromiseStoreError::InvalidRetryPolicy {
                reason: detail.message,
            })
        }
        Some(v1::PromiseErrorKind::InvalidQuarantinePolicy) => {
            PromiseServerError::Store(PromiseStoreError::InvalidQuarantinePolicy {
                reason: detail.message,
            })
        }
        Some(v1::PromiseErrorKind::InvalidAncestryGroupId) => {
            PromiseServerError::Store(PromiseStoreError::InvalidAncestryGroupId {
                reason: detail.message,
            })
        }
        Some(v1::PromiseErrorKind::Quarantined) => {
            PromiseServerError::Store(PromiseStoreError::Quarantined {
                action_name: detail.action_name.unwrap_or_default(),
                version: detail.version.unwrap_or_default(),
                scope_key: detail.scope_key.unwrap_or_default(),
                quarantine_level: detail.quarantine_level.unwrap_or(0),
                requests_rejected: detail.requests_rejected.unwrap_or(0),
            })
        }
        Some(v1::PromiseErrorKind::InvalidScope) => {
            PromiseServerError::Store(PromiseStoreError::InvalidScope {
                reason: detail.message,
            })
        }
        Some(v1::PromiseErrorKind::ScopeMismatch) => {
            PromiseServerError::Store(PromiseStoreError::ScopeMismatch)
        }
        Some(v1::PromiseErrorKind::AuthorizationDenied) => {
            PromiseServerError::Store(PromiseStoreError::AuthorizationDenied {
                reason: detail.message,
            })
        }
        Some(v1::PromiseErrorKind::ApprovalRequired) => {
            PromiseServerError::Store(PromiseStoreError::ApprovalRequired {
                approval_id: detail.approval_id.unwrap_or_default(),
                target_scope: detail.target_scope.unwrap_or_default(),
                reason: detail.approval_reason.unwrap_or(detail.message),
                expires_at_ms: detail.approval_expires_at_ms.unwrap_or(0),
            })
        }
        Some(v1::PromiseErrorKind::ApprovalNotFound) => PromiseServerError::Store(
            PromiseStoreError::ApprovalNotFound(detail.approval_id.unwrap_or(detail.message)),
        ),
        Some(v1::PromiseErrorKind::ApprovalInvalid) => {
            PromiseServerError::Store(PromiseStoreError::ApprovalInvalid {
                reason: detail.message,
            })
        }
        Some(v1::PromiseErrorKind::ApprovalExpired) => PromiseServerError::Store(
            PromiseStoreError::ApprovalExpired(detail.approval_id.unwrap_or(detail.message)),
        ),
        Some(v1::PromiseErrorKind::ApprovalAlreadyDecided) => PromiseServerError::Store(
            PromiseStoreError::ApprovalAlreadyDecided(detail.approval_id.unwrap_or(detail.message)),
        ),
        Some(v1::PromiseErrorKind::ApprovalConsumed) => PromiseServerError::Store(
            PromiseStoreError::ApprovalConsumed(detail.approval_id.unwrap_or(detail.message)),
        ),
        Some(v1::PromiseErrorKind::SelfApprovalForbidden) => {
            PromiseServerError::Store(PromiseStoreError::SelfApprovalForbidden)
        }
        Some(v1::PromiseErrorKind::RoutingMutationForbidden) => {
            PromiseServerError::Store(PromiseStoreError::RoutingMutationForbidden)
        }
        Some(v1::PromiseErrorKind::AuditFailure) => {
            PromiseServerError::Store(PromiseStoreError::AuditFailure(detail.message))
        }
        Some(v1::PromiseErrorKind::Unspecified) | None => {
            PromiseServerError::InvalidRequest(detail.message)
        }
    }
}

/// Decodes a `ConnectRPC` error back into a [`PromiseServerError`].
#[must_use]
pub fn rpc_error_to_server(err: &ConnectError) -> PromiseServerError {
    for detail in err.details() {
        if detail.type_url() == PROMISE_ERROR_DETAIL_TYPE_URL
            || detail.type_name() == PROMISE_ERROR_DETAIL_TYPE_NAME
        {
            if let Ok(decoded) = v1::PromiseErrorDetail::decode_from_slice(detail.value()) {
                return decode_error_detail(decoded);
            }
        }
    }
    PromiseServerError::Store(PromiseStoreError::Storage(err.to_string()))
}

/// Converts a [`PromiseServerError`] into a [`PromiseStoreError`] for [`PromiseTransport`] callers.
#[must_use]
pub fn server_error_to_store(err: PromiseServerError) -> PromiseStoreError {
    match err {
        PromiseServerError::Store(store_err) => store_err,
        PromiseServerError::UnregisteredAction {
            action_name,
            version,
        } => PromiseStoreError::InvalidPayload(format!(
            "no active worker registered for action {action_name} version {version}"
        )),
        PromiseServerError::WorkerLimitExceeded => PromiseStoreError::LimitExceeded,
        PromiseServerError::InvalidRequest(msg) => PromiseStoreError::InvalidPayload(msg),
    }
}

/// Returns a default [`v1::PromiseErrorDetail`] value.
#[must_use]
pub fn empty_error_detail() -> v1::PromiseErrorDetail {
    v1::PromiseErrorDetail::default()
}

// ── External triggers, operational metrics, and dead-letter conversions ─────

/// Encodes a signed [`TriggerPromiseRequest`] into [`v1::TriggerPromiseRequest`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when payload encoding fails.
pub fn encode_trigger_promise_req(
    req: &SignedRequest<TriggerPromiseRequest>,
) -> Result<v1::TriggerPromiseRequest, PromiseServerError> {
    let target = match &req.payload.target {
        TriggerTarget::ById(id) => v1::trigger_promise_request::Target::PromiseId(id.to_string()),
        TriggerTarget::ByName(name) => {
            v1::trigger_promise_request::Target::UniqueName(name.clone())
        }
    };
    let trigger_payload = req
        .payload
        .trigger_payload
        .as_ref()
        .map(encode_payload)
        .transpose()?
        .map_or_else(MessageField::none, MessageField::some);
    Ok(v1::TriggerPromiseRequest {
        envelope: encode_envelope(req),
        target: Some(target),
        trigger_payload,
        idempotency_key: req.payload.idempotency_key.clone(),
        ..Default::default()
    })
}

/// Decodes a [`v1::TriggerPromiseRequest`] into a signed [`TriggerPromiseRequest`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when envelope, target, or payload is invalid.
pub fn decode_trigger_promise_req(
    wire: v1::TriggerPromiseRequest,
) -> Result<SignedRequest<TriggerPromiseRequest>, PromiseServerError> {
    let (actor, signature) = decode_envelope(wire.envelope)?;
    let target = match wire.target {
        Some(v1::trigger_promise_request::Target::PromiseId(raw)) => {
            TriggerTarget::ById(parse_promise_id(&raw)?)
        }
        Some(v1::trigger_promise_request::Target::UniqueName(name)) => TriggerTarget::ByName(name),
        None => {
            return Err(PromiseServerError::InvalidRequest(String::from(
                "trigger_promise request missing target",
            )));
        }
    };
    let trigger_payload = wire
        .trigger_payload
        .into_option()
        .map(decode_payload)
        .transpose()?;
    Ok(SignedRequest {
        actor,
        signature,
        payload: TriggerPromiseRequest {
            target,
            trigger_payload,
            idempotency_key: wire.idempotency_key,
        },
    })
}

/// Encodes [`TriggerOutcome`] into `(triggered, v1::Promise)`.
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when promise encoding fails.
pub fn encode_trigger_outcome(
    outcome: &TriggerOutcome,
) -> Result<(bool, v1::Promise), PromiseServerError> {
    Ok((outcome.is_triggered(), encode_promise(outcome.promise())?))
}

/// Decodes `(triggered, Option<v1::Promise>)` into [`TriggerOutcome`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when the promise is missing or malformed.
pub fn decode_trigger_outcome(
    triggered: bool,
    promise: Option<v1::Promise>,
) -> Result<TriggerOutcome, PromiseServerError> {
    let wire = promise.ok_or_else(|| {
        PromiseServerError::InvalidRequest(String::from("trigger response missing promise"))
    })?;
    let domain = decode_promise(wire)?;
    Ok(if triggered {
        TriggerOutcome::Triggered(domain)
    } else {
        TriggerOutcome::AlreadyTriggered(domain)
    })
}

/// Encodes [`MetricsTimeFilter`] into [`v1::MetricsTimeFilter`].
#[must_use]
pub fn encode_metrics_time_filter(filter: MetricsTimeFilter) -> v1::MetricsTimeFilter {
    let kind = match filter {
        MetricsTimeFilter::All => v1::metrics_time_filter::Kind::All(true),
        MetricsTimeFilter::Date(date) => {
            v1::metrics_time_filter::Kind::from(encode_calendar_date(date))
        }
        MetricsTimeFilter::DateRange { start_ms, end_ms } => {
            v1::metrics_time_filter::Kind::from(v1::MetricsDateRange {
                start_ms,
                end_ms,
                ..Default::default()
            })
        }
    };
    v1::MetricsTimeFilter {
        kind: Some(kind),
        ..Default::default()
    }
}

/// Decodes an optional [`v1::MetricsTimeFilter`] into [`MetricsTimeFilter`].
///
/// Defaults to [`MetricsTimeFilter::All`] when omitted or empty.
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when a calendar date overflows integer bounds.
pub fn decode_metrics_time_filter(
    wire: Option<v1::MetricsTimeFilter>,
) -> Result<MetricsTimeFilter, PromiseServerError> {
    let Some(filter) = wire else {
        return Ok(MetricsTimeFilter::All);
    };
    match filter.kind {
        None | Some(v1::metrics_time_filter::Kind::All(_)) => Ok(MetricsTimeFilter::All),
        Some(v1::metrics_time_filter::Kind::Date(date)) => {
            Ok(MetricsTimeFilter::Date(decode_calendar_date(&date)?))
        }
        Some(v1::metrics_time_filter::Kind::Range(range)) => Ok(MetricsTimeFilter::DateRange {
            start_ms: range.start_ms,
            end_ms: range.end_ms,
        }),
    }
}

/// Encodes [`OperationalMetricsQuery`] into [`v1::GetOperationalMetricsRequest`].
#[must_use]
pub fn encode_operational_metrics_query(
    query: &OperationalMetricsQuery,
) -> v1::GetOperationalMetricsRequest {
    v1::GetOperationalMetricsRequest {
        time_filter: MessageField::some(encode_metrics_time_filter(query.time_filter)),
        action_name: query.action_name.clone(),
        root_scope: query.root_scope.clone(),
        ancestry_group_id: query.ancestry_group_id.clone(),
        ..Default::default()
    }
}

/// Decodes [`v1::GetOperationalMetricsRequest`] into [`OperationalMetricsQuery`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when `time_filter` is malformed.
pub fn decode_operational_metrics_query(
    wire: v1::GetOperationalMetricsRequest,
) -> Result<OperationalMetricsQuery, PromiseServerError> {
    Ok(OperationalMetricsQuery {
        time_filter: decode_metrics_time_filter(wire.time_filter.into_option())?,
        action_name: wire.action_name,
        root_scope: wire.root_scope,
        ancestry_group_id: wire.ancestry_group_id,
    })
}

/// Encodes [`OperationalMetrics`] into [`v1::OperationalMetrics`].
#[must_use]
pub fn encode_operational_metrics(metrics: &OperationalMetrics) -> v1::OperationalMetrics {
    v1::OperationalMetrics {
        pending: metrics.pending,
        awaiting_trigger: metrics.awaiting_trigger,
        locked: metrics.locked,
        resolved: metrics.resolved,
        rejected_failed: metrics.rejected_failed,
        rejected_timeout: metrics.rejected_timeout,
        rejected_cancelled: metrics.rejected_cancelled,
        active_quarantines: metrics.active_quarantines,
        total_dead_letters: metrics.total_dead_letters,
        by_action: metrics
            .by_action
            .iter()
            .map(|item| v1::ActionFailureCount {
                action_name: item.action_name.clone(),
                failed: item.failed,
                timeout: item.timeout,
                cancelled: item.cancelled,
                ..Default::default()
            })
            .collect(),
        ..Default::default()
    }
}

/// Decodes [`v1::OperationalMetrics`] into [`OperationalMetrics`].
#[must_use]
pub fn decode_operational_metrics(wire: v1::OperationalMetrics) -> OperationalMetrics {
    OperationalMetrics {
        pending: wire.pending,
        awaiting_trigger: wire.awaiting_trigger,
        locked: wire.locked,
        resolved: wire.resolved,
        rejected_failed: wire.rejected_failed,
        rejected_timeout: wire.rejected_timeout,
        rejected_cancelled: wire.rejected_cancelled,
        active_quarantines: wire.active_quarantines,
        total_dead_letters: wire.total_dead_letters,
        by_action: wire
            .by_action
            .into_iter()
            .map(|item| ActionFailureCount {
                action_name: item.action_name,
                failed: item.failed,
                timeout: item.timeout,
                cancelled: item.cancelled,
            })
            .collect(),
    }
}

/// Encodes [`DeadLetterQuery`] into [`v1::ListDeadLettersRequest`].
#[must_use]
pub fn encode_dead_letter_query(query: &DeadLetterQuery) -> v1::ListDeadLettersRequest {
    v1::ListDeadLettersRequest {
        time_filter: MessageField::some(encode_metrics_time_filter(query.time_filter)),
        action_name: query.action_name.clone(),
        root_scope: query.root_scope.clone(),
        ancestry_group_id: query.ancestry_group_id.clone(),
        include_failed: query.include_failed,
        include_timeout: query.include_timeout,
        include_cancelled: query.include_cancelled,
        limit: Some(u64::try_from(query.limit).unwrap_or(u64::MAX)),
        cursor: query.cursor.clone(),
        ..Default::default()
    }
}

/// Decodes [`v1::ListDeadLettersRequest`] into [`DeadLetterQuery`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when `time_filter` or `limit` is invalid.
pub fn decode_dead_letter_query(
    wire: v1::ListDeadLettersRequest,
) -> Result<DeadLetterQuery, PromiseServerError> {
    let limit = match wire.limit {
        Some(n) => usize::try_from(n)
            .map_err(|_| PromiseServerError::InvalidRequest(String::from("limit out of range")))?,
        None => DeadLetterQuery::default().limit,
    };
    Ok(DeadLetterQuery {
        time_filter: decode_metrics_time_filter(wire.time_filter.into_option())?,
        action_name: wire.action_name,
        root_scope: wire.root_scope,
        ancestry_group_id: wire.ancestry_group_id,
        include_failed: wire.include_failed,
        include_timeout: wire.include_timeout,
        include_cancelled: wire.include_cancelled,
        limit,
        cursor: wire.cursor,
    })
}

/// Encodes [`DeadLetterPage`] into [`v1::ListDeadLettersResponse`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when any promise fails to encode.
pub fn encode_dead_letter_page(
    page: &DeadLetterPage,
) -> Result<v1::ListDeadLettersResponse, PromiseServerError> {
    let items = page
        .items
        .iter()
        .map(encode_promise)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(v1::ListDeadLettersResponse {
        items,
        next_cursor: page.next_cursor.clone(),
        ..Default::default()
    })
}

/// Decodes [`v1::ListDeadLettersResponse`] into [`DeadLetterPage`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when any promise fails to decode.
pub fn decode_dead_letter_page(
    wire: v1::ListDeadLettersResponse,
) -> Result<DeadLetterPage, PromiseServerError> {
    let items = wire
        .items
        .into_iter()
        .map(decode_promise)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(DeadLetterPage {
        items,
        next_cursor: wire.next_cursor,
    })
}

// ── Approval wire conversions ───────────────────────────────────────────────

/// Encodes [`ApprovalStatus`] into its wire enum value.
#[must_use]
pub fn encode_approval_status(status: ApprovalStatus) -> EnumValue<v1::ApprovalStatus> {
    EnumValue::from(match status {
        ApprovalStatus::Pending => v1::ApprovalStatus::Pending,
        ApprovalStatus::Approved => v1::ApprovalStatus::Approved,
        ApprovalStatus::Denied => v1::ApprovalStatus::Denied,
        ApprovalStatus::Consumed => v1::ApprovalStatus::Consumed,
        ApprovalStatus::Expired => v1::ApprovalStatus::Expired,
    })
}

/// Decodes a wire [`v1::ApprovalStatus`] into [`ApprovalStatus`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when the status is unspecified or unknown.
pub fn decode_approval_status(
    value: EnumValue<v1::ApprovalStatus>,
) -> Result<ApprovalStatus, PromiseServerError> {
    match value.as_known() {
        Some(v1::ApprovalStatus::Pending) => Ok(ApprovalStatus::Pending),
        Some(v1::ApprovalStatus::Approved) => Ok(ApprovalStatus::Approved),
        Some(v1::ApprovalStatus::Denied) => Ok(ApprovalStatus::Denied),
        Some(v1::ApprovalStatus::Consumed) => Ok(ApprovalStatus::Consumed),
        Some(v1::ApprovalStatus::Expired) => Ok(ApprovalStatus::Expired),
        Some(v1::ApprovalStatus::Unspecified) | None => Err(PromiseServerError::InvalidRequest(
            String::from("missing or unknown approval status"),
        )),
    }
}

/// Encodes [`ApprovalRequest`] into [`v1::ApprovalRequest`].
#[must_use]
pub fn encode_approval_request(approval: &ApprovalRequest) -> v1::ApprovalRequest {
    v1::ApprovalRequest {
        approval_id: approval.approval_id.clone(),
        requester_kind: approval.requester_kind.clone(),
        requester_subject: approval.requester_subject.clone(),
        action_name: approval.action_name.clone(),
        target_scope: approval.target_scope.clone(),
        reason: approval.reason.clone(),
        expires_at_ms: approval.expires_at_ms,
        status: encode_approval_status(approval.status),
        granted_scope: approval.granted_scope.clone(),
        granted_expires_at_ms: approval.granted_expires_at_ms,
        decided_by_subject: approval.decided_by_subject.clone(),
        decision_reason: approval.decision_reason.clone(),
        created_at_ms: approval.created_at_ms,
        updated_at_ms: approval.updated_at_ms,
        ..Default::default()
    }
}

/// Decodes [`v1::ApprovalRequest`] into [`ApprovalRequest`].
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when `status` is invalid.
pub fn decode_approval_request(
    wire: v1::ApprovalRequest,
) -> Result<ApprovalRequest, PromiseServerError> {
    Ok(ApprovalRequest {
        approval_id: wire.approval_id,
        requester_kind: wire.requester_kind,
        requester_subject: wire.requester_subject,
        action_name: wire.action_name,
        target_scope: wire.target_scope,
        reason: wire.reason,
        expires_at_ms: wire.expires_at_ms,
        status: decode_approval_status(wire.status)?,
        granted_scope: wire.granted_scope,
        granted_expires_at_ms: wire.granted_expires_at_ms,
        decided_by_subject: wire.decided_by_subject,
        decision_reason: wire.decision_reason,
        created_at_ms: wire.created_at_ms,
        updated_at_ms: wire.updated_at_ms,
    })
}

/// Encodes a [`DecideApprovalRequest`](v1::DecideApprovalRequest) from caller and [`ApprovalDecision`].
#[must_use]
pub fn encode_decide_approval_req(
    approval_id: &str,
    caller: &AuthPrincipal,
    decision: &ApprovalDecision,
) -> v1::DecideApprovalRequest {
    let wire_decision = match decision {
        ApprovalDecision::Approved {
            granted_scope,
            granted_expires_at_ms,
            reason,
        } => v1::decide_approval_request::Decision::from(v1::ApproveDecision {
            granted_scope: granted_scope.clone(),
            granted_expires_at_ms: *granted_expires_at_ms,
            reason: reason.clone(),
            ..Default::default()
        }),
        ApprovalDecision::Denied { reason } => {
            v1::decide_approval_request::Decision::from(v1::DenyDecision {
                reason: reason.clone(),
                ..Default::default()
            })
        }
    };
    v1::DecideApprovalRequest {
        approval_id: approval_id.to_owned(),
        caller_kind: caller.kind.as_str().to_owned(),
        caller_subject: caller.subject.clone(),
        decision: Some(wire_decision),
        ..Default::default()
    }
}

/// Decodes a [`v1::DecideApprovalRequest`] into `(approval_id, AuthPrincipal, ApprovalDecision)`.
///
/// # Errors
///
/// Returns [`PromiseServerError::InvalidRequest`] when `caller_kind` or `decision` is missing or invalid.
pub fn decode_decide_approval_req(
    wire: v1::DecideApprovalRequest,
) -> Result<(String, AuthPrincipal, ApprovalDecision), PromiseServerError> {
    let kind = PrincipalKind::from_str(&wire.caller_kind)
        .map_err(|err| PromiseServerError::InvalidRequest(format!("invalid caller_kind: {err}")))?;
    let caller = AuthPrincipal::new(kind, wire.caller_subject);
    let decision = match wire.decision {
        Some(v1::decide_approval_request::Decision::Approved(inner)) => {
            ApprovalDecision::Approved {
                granted_scope: inner.granted_scope,
                granted_expires_at_ms: inner.granted_expires_at_ms,
                reason: inner.reason,
            }
        }
        Some(v1::decide_approval_request::Decision::Denied(inner)) => ApprovalDecision::Denied {
            reason: inner.reason,
        },
        None => {
            return Err(PromiseServerError::InvalidRequest(String::from(
                "decide_approval request missing decision",
            )));
        }
    };
    Ok((wire.approval_id, caller, decision))
}
