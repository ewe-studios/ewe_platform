//! Plain Hypertext Transfer Protocol (HTTP) and JavaScript Object Notation (JSON) router.

use crate::promises::core::codec::{parse_promise_id, parse_schedule_id};
use crate::promises::core::config::{PromiseServerError, RegisterWorkerPayload};
use crate::promises::core::server::PromiseServer;
use foundation_auth::{AuthPrincipal, PrincipalKind};
use foundation_core::durable::promises::shared::{
    ApprovalDecision, AuditEventQuery, CalendarDate, CancelPromiseRequest, ClearQuarantineRequest,
    CreatePromiseRequest, CreateScheduleRequest, CreateTaskRequest, DeadLetterQuery,
    DeleteScheduleRequest, LockTaskRequest, MetricsTimeFilter, OperationalMetricsQuery,
    PauseScheduleRequest, PromiseId, PromiseStore, PromiseStoreError, QuarantineListQuery,
    QuarantineStatus, ReleaseLockRequest, RenewLeaseRequest, ResumeScheduleRequest,
    ScheduleListQuery, ScheduleStatus, SettlePromiseRequest, SettleTaskRequest, SignedRequest,
    TriggerPromiseRequest, TriggerTarget, UpdateDocumentRequest,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::str::FromStr;
use std::sync::Arc;

const CONTENT_TYPE_JSON: &str = "application/json";

/// All plain HTTP/JSON route templates using `foundation_http`'s `:param` syntax.
pub const HTTP_JSON_ROUTES: &[&str] = &[
    "/healthz",
    "/v1/promises",
    "/v1/promises/by-name/:unique_name",
    "/v1/promises/by-name/:unique_name/trigger",
    "/v1/promises/:id",
    "/v1/promises/:id/trigger",
    "/v1/promises/:id/settle",
    "/v1/promises/:id/cancel",
    "/v1/promises/:id/expire-deadline",
    "/v1/promises/:id/document",
    "/v1/tasks",
    "/v1/tasks/poll",
    "/v1/tasks/:id/lock",
    "/v1/tasks/:id/heartbeat",
    "/v1/tasks/:id/unlock",
    "/v1/tasks/:id/expire-lease",
    "/v1/tasks/:id/settle",
    "/v1/workers/register",
    "/v1/workers",
    "/v1/audit",
    "/v1/schedules",
    "/v1/schedules/by-name/:unique_name",
    "/v1/schedules/tick",
    "/v1/schedules/:id",
    "/v1/schedules/:id/pause",
    "/v1/schedules/:id/resume",
    "/v1/schedules/:id/delete",
    "/v1/quarantines",
    "/v1/quarantines/clear",
    "/v1/quarantines/:action_name/:version/:scope_key",
    "/v1/ancestry/:group_id",
    "/v1/metrics/operations",
    "/v1/dead-letters",
    "/v1/approvals/:id",
    "/v1/approvals/:id/decide",
];

/// Structured response returned by [`PromiseJsonRouter::handle_request`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HttpJsonResponse {
    /// HTTP status code (for example `200`, `400`, `404`, `409`, `413`).
    pub status: u16,
    /// Response `Content-Type` header value.
    pub content_type: String,
    /// Encoded JSON response body bytes.
    pub body: Vec<u8>,
}

impl HttpJsonResponse {
    fn ok_json<T: Serialize>(value: &T) -> Self {
        match serde_json::to_vec(value) {
            Ok(body) => Self {
                status: 200,
                content_type: String::from(CONTENT_TYPE_JSON),
                body,
            },
            Err(err) => Self::error_json(
                500,
                "internal",
                &format!("response serialization failed: {err}"),
                &serde_json::Value::Null,
            ),
        }
    }

    fn error_json(status: u16, code: &str, message: &str, detail: &serde_json::Value) -> Self {
        let payload = json!({
            "code": code,
            "message": message,
            "detail": detail,
        });
        let body = serde_json::to_vec(&payload).unwrap_or_else(|_| b"{}".to_vec());
        Self {
            status,
            content_type: String::from(CONTENT_TYPE_JSON),
            body,
        }
    }

    #[allow(clippy::too_many_lines)]
    fn store_error_to_http(
        store_err: &PromiseStoreError,
    ) -> (u16, &'static str, serde_json::Value) {
        match store_err {
            PromiseStoreError::NotFound | PromiseStoreError::ApprovalNotFound(_) => {
                (404, "not_found", serde_json::Value::Null)
            }
            PromiseStoreError::InvalidSignature => {
                (403, "unauthenticated", serde_json::Value::Null)
            }
            PromiseStoreError::NotOwner
            | PromiseStoreError::UnauthorizedCancel
            | PromiseStoreError::ScopeMismatch
            | PromiseStoreError::AuthorizationDenied { .. }
            | PromiseStoreError::SelfApprovalForbidden
            | PromiseStoreError::RoutingMutationForbidden => {
                (403, "permission_denied", serde_json::Value::Null)
            }
            PromiseStoreError::ParameterConflict => {
                (409, "parameter_conflict", serde_json::Value::Null)
            }
            PromiseStoreError::AlreadySettled(promise) => (
                409,
                "already_settled",
                serde_json::to_value(promise).unwrap_or(serde_json::Value::Null),
            ),
            PromiseStoreError::DocumentVersionConflict { expected, actual } => (
                409,
                "document_version_conflict",
                json!({ "expected": expected, "actual": actual }),
            ),
            PromiseStoreError::NotReadyYet { start_at } => {
                (412, "not_ready_yet", json!({ "start_at": start_at }))
            }
            PromiseStoreError::AwaitingTrigger { start_at } => {
                (412, "awaiting_trigger", json!({ "start_at": start_at }))
            }
            PromiseStoreError::NotAwaitingTrigger => {
                (412, "not_awaiting_trigger", serde_json::Value::Null)
            }
            PromiseStoreError::InvalidQuery { .. } => {
                (400, "invalid_query", serde_json::Value::Null)
            }
            PromiseStoreError::ScheduleNotFound(id) => (
                404,
                "schedule_not_found",
                json!({ "schedule_id": id.to_string() }),
            ),
            PromiseStoreError::UnauthorizedScheduleAction => {
                (403, "unauthorized_schedule_action", serde_json::Value::Null)
            }
            PromiseStoreError::NotLocked
            | PromiseStoreError::FenceMismatch
            | PromiseStoreError::LeaseExpired
            | PromiseStoreError::DeadlineExpired
            | PromiseStoreError::BlockedByPendingChildren
            | PromiseStoreError::VersionMismatch
            | PromiseStoreError::DirectTasklessSettleForbidden => {
                (412, "failed_precondition", serde_json::Value::Null)
            }
            PromiseStoreError::LimitExceeded => (413, "limit_exceeded", serde_json::Value::Null),
            PromiseStoreError::Quarantined {
                action_name,
                version,
                scope_key,
                quarantine_level,
                requests_rejected,
            } => (
                429,
                "quarantined",
                json!({
                    "action_name": action_name,
                    "version": version,
                    "scope_key": scope_key,
                    "quarantine_level": quarantine_level,
                    "requests_rejected": requests_rejected,
                }),
            ),
            PromiseStoreError::ApprovalRequired {
                approval_id,
                target_scope,
                reason,
                expires_at_ms,
            } => (
                412,
                "approval_required",
                json!({
                    "approval_id": approval_id,
                    "target_scope": target_scope,
                    "reason": reason,
                    "expires_at_ms": expires_at_ms,
                }),
            ),
            PromiseStoreError::ApprovalExpired(_)
            | PromiseStoreError::ApprovalAlreadyDecided(_)
            | PromiseStoreError::ApprovalConsumed(_) => {
                (409, "failed_precondition", serde_json::Value::Null)
            }
            PromiseStoreError::MissingContext
            | PromiseStoreError::AuditFailure(_)
            | PromiseStoreError::Storage(_) => (500, "internal", serde_json::Value::Null),
            PromiseStoreError::InvalidScope { .. }
            | PromiseStoreError::ApprovalInvalid { .. }
            | PromiseStoreError::PastDeadline
            | PromiseStoreError::InvalidDeadline
            | PromiseStoreError::InvalidLeaseDuration
            | PromiseStoreError::InvalidLineage
            | PromiseStoreError::InvalidNameLimits
            | PromiseStoreError::ReservedTaskPrefix
            | PromiseStoreError::InvalidPromiseName
            | PromiseStoreError::InvalidSegment
            | PromiseStoreError::SegmentTooLong
            | PromiseStoreError::NameTooLong
            | PromiseStoreError::NestingDepthExceeded
            | PromiseStoreError::InvalidCompactIdLength
            | PromiseStoreError::InvalidSettlementStatus
            | PromiseStoreError::InvalidPayload(_)
            | PromiseStoreError::InvalidDocument { .. }
            | PromiseStoreError::InvalidSchedule { .. }
            | PromiseStoreError::InvalidRetryPolicy { .. }
            | PromiseStoreError::InvalidQuarantinePolicy { .. }
            | PromiseStoreError::InvalidAncestryGroupId { .. } => {
                (400, "invalid_argument", serde_json::Value::Null)
            }
        }
    }

    fn from_server_error(err: &PromiseServerError) -> Self {
        let (status, code, detail) = match err {
            PromiseServerError::Store(store_err) => Self::store_error_to_http(store_err),
            PromiseServerError::UnregisteredAction {
                action_name,
                version,
            } => (
                412,
                "unregistered_action",
                json!({ "action_name": action_name, "version": version }),
            ),
            PromiseServerError::WorkerLimitExceeded => {
                (413, "worker_limit_exceeded", serde_json::Value::Null)
            }
            PromiseServerError::InvalidRequest(_) => {
                (400, "invalid_request", serde_json::Value::Null)
            }
        };
        Self::error_json(status, code, &err.to_string(), &detail)
    }
}

#[derive(Deserialize)]
struct PollTaskJsonRequest {
    capabilities: Vec<(String, String)>,
    #[serde(default)]
    worker_scope: Option<String>,
}

#[derive(Deserialize)]
struct DecideApprovalJsonRequest {
    caller: AuthPrincipal,
    decision: ApprovalDecision,
}

fn parse_approval_caller_query(query: Option<&str>) -> Result<AuthPrincipal, PromiseServerError> {
    let mut kind = PrincipalKind::Human;
    let mut subject = String::from("http-caller");
    if let Some(raw) = query {
        for pair in raw.split('&').filter(|s| !s.is_empty()) {
            let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
            match k {
                "caller_kind" if !v.is_empty() => {
                    kind = PrincipalKind::from_str(v).map_err(|err| {
                        PromiseServerError::InvalidRequest(format!("invalid caller_kind: {err}"))
                    })?;
                }
                "caller_subject" if !v.is_empty() => {
                    v.clone_into(&mut subject);
                }
                _ => {}
            }
        }
    }
    Ok(AuthPrincipal::new(kind, subject))
}

fn decode_json_body<T: for<'de> Deserialize<'de>>(body: &[u8]) -> Result<T, PromiseServerError> {
    serde_json::from_slice(body)
        .map_err(|err| PromiseServerError::InvalidRequest(format!("invalid JSON body: {err}")))
}

fn parse_audit_query(query: Option<&str>) -> Result<AuditEventQuery, PromiseServerError> {
    let mut parsed = AuditEventQuery::default();
    let Some(raw_query) = query else {
        return Ok(parsed);
    };
    for pair in raw_query.split('&').filter(|s| !s.is_empty()) {
        let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
        match key {
            "promise_id" if !value.is_empty() => {
                parsed.promise_id = Some(parse_promise_id(value)?);
            }
            "root_scope" if !value.is_empty() => {
                parsed.root_scope = Some(value.to_owned());
            }
            "after_seq" if !value.is_empty() => {
                let seq = value.parse::<u64>().map_err(|err| {
                    PromiseServerError::InvalidRequest(format!("invalid after_seq: {err}"))
                })?;
                parsed.after_seq = Some(seq);
            }
            "limit" if !value.is_empty() => {
                let limit = value.parse::<usize>().map_err(|err| {
                    PromiseServerError::InvalidRequest(format!("invalid limit: {err}"))
                })?;
                parsed.limit = Some(limit);
            }
            _ => {}
        }
    }
    Ok(parsed)
}

fn parse_schedule_list_query(query: Option<&str>) -> Result<ScheduleListQuery, PromiseServerError> {
    let mut parsed = ScheduleListQuery::default();
    let Some(raw_query) = query else {
        return Ok(parsed);
    };
    for pair in raw_query.split('&').filter(|s| !s.is_empty()) {
        let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
        match key {
            "status" if !value.is_empty() => {
                let status = ScheduleStatus::from_str_name(value).map_err(|err| {
                    PromiseServerError::InvalidRequest(format!("invalid status: {err}"))
                })?;
                parsed.status = Some(status);
            }
            "after_name" if !value.is_empty() => {
                parsed.after_name = Some(value.to_owned());
            }
            "limit" if !value.is_empty() => {
                let limit = value.parse::<usize>().map_err(|err| {
                    PromiseServerError::InvalidRequest(format!("invalid limit: {err}"))
                })?;
                parsed.limit = Some(limit);
            }
            _ => {}
        }
    }
    Ok(parsed)
}

fn parse_quarantine_list_query(
    query: Option<&str>,
) -> Result<QuarantineListQuery, PromiseServerError> {
    let mut parsed = QuarantineListQuery::default();
    let Some(raw_query) = query else {
        return Ok(parsed);
    };
    for pair in raw_query.split('&').filter(|s| !s.is_empty()) {
        let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
        match key {
            "status" if !value.is_empty() => {
                let status = QuarantineStatus::from_str_name(value).map_err(|err| {
                    PromiseServerError::InvalidRequest(format!("invalid status: {err}"))
                })?;
                parsed.status = Some(status);
            }
            "action_name" if !value.is_empty() => {
                parsed.action_name = Some(value.to_owned());
            }
            "scope_key" if !value.is_empty() => {
                parsed.scope_key = Some(value.to_owned());
            }
            "limit" if !value.is_empty() => {
                let limit = value.parse::<usize>().map_err(|err| {
                    PromiseServerError::InvalidRequest(format!("invalid limit: {err}"))
                })?;
                parsed.limit = Some(limit);
            }
            "cursor" if !value.is_empty() => {
                parsed.cursor = Some(value.to_owned());
            }
            _ => {}
        }
    }
    Ok(parsed)
}

fn parse_ancestry_exclude_query(
    query: Option<&str>,
) -> Result<Option<PromiseId>, PromiseServerError> {
    let Some(raw_query) = query else {
        return Ok(None);
    };
    for pair in raw_query.split('&').filter(|s| !s.is_empty()) {
        let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
        if key == "exclude_promise_id" && !value.is_empty() {
            return Ok(Some(parse_promise_id(value)?));
        }
    }
    Ok(None)
}

fn parse_bool_query_param(key: &str, value: &str) -> Result<bool, PromiseServerError> {
    match value {
        "true" | "1" => Ok(true),
        "false" | "0" => Ok(false),
        _ => Err(PromiseServerError::InvalidRequest(format!(
            "invalid {key}: expected true or false"
        ))),
    }
}

fn build_metrics_time_filter(
    date: Option<&str>,
    start_ms: Option<&str>,
    end_ms: Option<&str>,
) -> Result<MetricsTimeFilter, PromiseServerError> {
    if date.is_some() && (start_ms.is_some() || end_ms.is_some()) {
        return Err(PromiseServerError::InvalidRequest(String::from(
            "cannot combine date with start_ms or end_ms",
        )));
    }
    if let Some(raw_date) = date {
        let parsed = CalendarDate::parse(raw_date)
            .map_err(|err| PromiseServerError::InvalidRequest(format!("invalid date: {err}")))?;
        return Ok(MetricsTimeFilter::Date(parsed));
    }
    match (start_ms, end_ms) {
        (Some(start_raw), Some(end_raw)) => {
            let start = start_raw.parse::<u64>().map_err(|err| {
                PromiseServerError::InvalidRequest(format!("invalid start_ms: {err}"))
            })?;
            let end = end_raw.parse::<u64>().map_err(|err| {
                PromiseServerError::InvalidRequest(format!("invalid end_ms: {err}"))
            })?;
            Ok(MetricsTimeFilter::DateRange {
                start_ms: start,
                end_ms: end,
            })
        }
        (Some(_), None) | (None, Some(_)) => Err(PromiseServerError::InvalidRequest(String::from(
            "start_ms and end_ms must both be provided",
        ))),
        (None, None) => Ok(MetricsTimeFilter::All),
    }
}

fn parse_operational_metrics_query(
    query: Option<&str>,
) -> Result<OperationalMetricsQuery, PromiseServerError> {
    let mut date: Option<&str> = None;
    let mut start_ms: Option<&str> = None;
    let mut end_ms: Option<&str> = None;
    let mut parsed = OperationalMetricsQuery::default();
    if let Some(raw_query) = query {
        for pair in raw_query.split('&').filter(|s| !s.is_empty()) {
            let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
            if value.is_empty() {
                continue;
            }
            match key {
                "date" => date = Some(value),
                "start_ms" => start_ms = Some(value),
                "end_ms" => end_ms = Some(value),
                "action_name" => parsed.action_name = Some(value.to_owned()),
                "root_scope" => parsed.root_scope = Some(value.to_owned()),
                "ancestry_group_id" => parsed.ancestry_group_id = Some(value.to_owned()),
                _ => {}
            }
        }
    }
    parsed.time_filter = build_metrics_time_filter(date, start_ms, end_ms)?;
    Ok(parsed)
}

fn parse_dead_letter_query(query: Option<&str>) -> Result<DeadLetterQuery, PromiseServerError> {
    let mut date: Option<&str> = None;
    let mut start_ms: Option<&str> = None;
    let mut end_ms: Option<&str> = None;
    let mut parsed = DeadLetterQuery::default();
    if let Some(raw_query) = query {
        for pair in raw_query.split('&').filter(|s| !s.is_empty()) {
            let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
            if value.is_empty() {
                continue;
            }
            match key {
                "date" => date = Some(value),
                "start_ms" => start_ms = Some(value),
                "end_ms" => end_ms = Some(value),
                "action_name" => parsed.action_name = Some(value.to_owned()),
                "root_scope" => parsed.root_scope = Some(value.to_owned()),
                "ancestry_group_id" => parsed.ancestry_group_id = Some(value.to_owned()),
                "include_failed" => {
                    parsed.include_failed = parse_bool_query_param("include_failed", value)?;
                }
                "include_timeout" => {
                    parsed.include_timeout = parse_bool_query_param("include_timeout", value)?;
                }
                "include_cancelled" => {
                    parsed.include_cancelled = parse_bool_query_param("include_cancelled", value)?;
                }
                "limit" => {
                    let limit = value.parse::<usize>().map_err(|err| {
                        PromiseServerError::InvalidRequest(format!("invalid limit: {err}"))
                    })?;
                    parsed.limit = limit;
                }
                "cursor" => parsed.cursor = Some(value.to_owned()),
                _ => {}
            }
        }
    }
    parsed.time_filter = build_metrics_time_filter(date, start_ms, end_ms)?;
    Ok(parsed)
}

/// Representational State Transfer (REST) JSON router backed by [`PromiseServer`].
pub struct PromiseJsonRouter<S: PromiseStore + 'static> {
    server: Arc<PromiseServer<S>>,
}

impl<S: PromiseStore + 'static> PromiseJsonRouter<S> {
    /// Builds a new [`PromiseJsonRouter`] backed by `server`.
    #[must_use]
    pub const fn new(server: Arc<PromiseServer<S>>) -> Self {
        Self { server }
    }

    /// Returns a shared reference to the underlying [`PromiseServer`].
    #[must_use]
    pub const fn server(&self) -> &Arc<PromiseServer<S>> {
        &self.server
    }

    /// Dispatches one HTTP/JSON request to the authoritative [`PromiseServer`].
    #[allow(clippy::too_many_lines)]
    pub async fn handle_request(
        &self,
        method: &str,
        path: &str,
        query: Option<&str>,
        body: &[u8],
    ) -> HttpJsonResponse {
        let max_bytes = self.server.config().max_json_body_bytes;
        if body.len() > max_bytes {
            return HttpJsonResponse::error_json(
                413,
                "payload_too_large",
                &format!("request body exceeds limit of {max_bytes} bytes"),
                &json!({ "max_json_body_bytes": max_bytes }),
            );
        }

        let clean_path = path.trim_end_matches('/');
        let segments: Vec<&str> = clean_path
            .trim_start_matches('/')
            .split('/')
            .filter(|s| !s.is_empty())
            .collect();

        match (method, segments.as_slice()) {
            ("GET", ["healthz"]) => HttpJsonResponse::ok_json(&json!({ "status": "ok" })),

            ("POST", ["v1", "promises"]) => {
                let req: SignedRequest<CreatePromiseRequest> = match decode_json_body(body) {
                    Ok(v) => v,
                    Err(err) => return HttpJsonResponse::from_server_error(&err),
                };
                match self.server.create_promise(req).await {
                    Ok(outcome) => {
                        let created = outcome.is_created();
                        let (promise, ancestry) = outcome.into_parts();
                        HttpJsonResponse::ok_json(&json!({
                            "created": created,
                            "promise": promise,
                            "ancestry": ancestry,
                        }))
                    }
                    Err(err) => HttpJsonResponse::from_server_error(&err),
                }
            }

            ("GET", ["v1", "promises", "by-name", unique_name]) => {
                match self.server.get_by_name(unique_name).await {
                    Ok(Some(promise)) => HttpJsonResponse::ok_json(&json!({ "promise": promise })),
                    Ok(None) => HttpJsonResponse::from_server_error(&PromiseServerError::Store(
                        PromiseStoreError::NotFound,
                    )),
                    Err(err) => HttpJsonResponse::from_server_error(&err),
                }
            }

            ("POST", ["v1", "promises", "by-name", unique_name, "trigger"]) => {
                let req: SignedRequest<TriggerPromiseRequest> = match decode_json_body(body) {
                    Ok(v) => v,
                    Err(err) => return HttpJsonResponse::from_server_error(&err),
                };
                let matches_target = matches!(
                    &req.payload.target,
                    TriggerTarget::ByName(name) if name.eq_ignore_ascii_case(unique_name)
                );
                if !matches_target {
                    return HttpJsonResponse::from_server_error(
                        &PromiseServerError::InvalidRequest(String::from(
                            "path unique_name does not match signed trigger target",
                        )),
                    );
                }
                match self.server.trigger_promise(req).await {
                    Ok(outcome) => HttpJsonResponse::ok_json(&json!({
                        "triggered": outcome.is_triggered(),
                        "promise": outcome.into_promise(),
                    })),
                    Err(err) => HttpJsonResponse::from_server_error(&err),
                }
            }

            ("GET", ["v1", "promises", id_raw]) => {
                let id = match parse_promise_id(id_raw) {
                    Ok(id) => id,
                    Err(err) => return HttpJsonResponse::from_server_error(&err),
                };
                match self.server.get_by_id(id).await {
                    Ok(Some(promise)) => HttpJsonResponse::ok_json(&json!({ "promise": promise })),
                    Ok(None) => HttpJsonResponse::from_server_error(&PromiseServerError::Store(
                        PromiseStoreError::NotFound,
                    )),
                    Err(err) => HttpJsonResponse::from_server_error(&err),
                }
            }

            ("POST", ["v1", "promises", id_raw, "trigger"]) => {
                let path_id = match parse_promise_id(id_raw) {
                    Ok(id) => id,
                    Err(err) => return HttpJsonResponse::from_server_error(&err),
                };
                let req: SignedRequest<TriggerPromiseRequest> = match decode_json_body(body) {
                    Ok(v) => v,
                    Err(err) => return HttpJsonResponse::from_server_error(&err),
                };
                if req.payload.target != TriggerTarget::ById(path_id) {
                    return HttpJsonResponse::from_server_error(
                        &PromiseServerError::InvalidRequest(String::from(
                            "path promise_id does not match signed trigger target",
                        )),
                    );
                }
                match self.server.trigger_promise(req).await {
                    Ok(outcome) => HttpJsonResponse::ok_json(&json!({
                        "triggered": outcome.is_triggered(),
                        "promise": outcome.into_promise(),
                    })),
                    Err(err) => HttpJsonResponse::from_server_error(&err),
                }
            }

            ("POST", ["v1", "promises", id_raw, "settle"]) => {
                let path_id = match parse_promise_id(id_raw) {
                    Ok(id) => id,
                    Err(err) => return HttpJsonResponse::from_server_error(&err),
                };
                let req: SignedRequest<SettlePromiseRequest> = match decode_json_body(body) {
                    Ok(v) => v,
                    Err(err) => return HttpJsonResponse::from_server_error(&err),
                };
                if req.payload.promise_id != path_id {
                    return HttpJsonResponse::from_server_error(
                        &PromiseServerError::InvalidRequest(String::from(
                            "path promise_id does not match signed payload",
                        )),
                    );
                }
                match self.server.settle_promise(req).await {
                    Ok(promise) => HttpJsonResponse::ok_json(&json!({ "promise": promise })),
                    Err(err) => HttpJsonResponse::from_server_error(&err),
                }
            }

            ("POST", ["v1", "promises", id_raw, "cancel"]) => {
                let path_id = match parse_promise_id(id_raw) {
                    Ok(id) => id,
                    Err(err) => return HttpJsonResponse::from_server_error(&err),
                };
                let req: SignedRequest<CancelPromiseRequest> = match decode_json_body(body) {
                    Ok(v) => v,
                    Err(err) => return HttpJsonResponse::from_server_error(&err),
                };
                if req.payload.promise_id != path_id {
                    return HttpJsonResponse::from_server_error(
                        &PromiseServerError::InvalidRequest(String::from(
                            "path promise_id does not match signed payload",
                        )),
                    );
                }
                match self.server.cancel(req).await {
                    Ok(promise) => HttpJsonResponse::ok_json(&json!({ "promise": promise })),
                    Err(err) => HttpJsonResponse::from_server_error(&err),
                }
            }

            ("POST", ["v1", "promises", id_raw, "expire-deadline"]) => {
                let id = match parse_promise_id(id_raw) {
                    Ok(id) => id,
                    Err(err) => return HttpJsonResponse::from_server_error(&err),
                };
                match self.server.expire_deadline(id).await {
                    Ok(promise) => HttpJsonResponse::ok_json(&json!({ "promise": promise })),
                    Err(err) => HttpJsonResponse::from_server_error(&err),
                }
            }

            ("PUT", ["v1", "promises", id_raw, "document"]) => {
                let path_id = match parse_promise_id(id_raw) {
                    Ok(id) => id,
                    Err(err) => return HttpJsonResponse::from_server_error(&err),
                };
                let req: SignedRequest<UpdateDocumentRequest> = match decode_json_body(body) {
                    Ok(v) => v,
                    Err(err) => return HttpJsonResponse::from_server_error(&err),
                };
                if req.payload.promise_id != path_id {
                    return HttpJsonResponse::from_server_error(
                        &PromiseServerError::InvalidRequest(String::from(
                            "path promise_id does not match signed payload",
                        )),
                    );
                }
                match self.server.update_document(req).await {
                    Ok(promise) => HttpJsonResponse::ok_json(&json!({ "promise": promise })),
                    Err(err) => HttpJsonResponse::from_server_error(&err),
                }
            }

            ("POST", ["v1", "tasks"]) => {
                let req: SignedRequest<CreateTaskRequest> = match decode_json_body(body) {
                    Ok(v) => v,
                    Err(err) => return HttpJsonResponse::from_server_error(&err),
                };
                match self.server.create_task(req).await {
                    Ok(outcome) => {
                        let created = outcome.is_created();
                        let (promise, ancestry) = outcome.into_parts();
                        HttpJsonResponse::ok_json(&json!({
                            "created": created,
                            "promise": promise,
                            "ancestry": ancestry,
                        }))
                    }
                    Err(err) => HttpJsonResponse::from_server_error(&err),
                }
            }

            ("POST", ["v1", "tasks", "poll"]) => {
                let req: PollTaskJsonRequest = match decode_json_body(body) {
                    Ok(v) => v,
                    Err(err) => return HttpJsonResponse::from_server_error(&err),
                };
                match self
                    .server
                    .poll_pending_task_scoped(&req.capabilities, req.worker_scope.as_deref())
                    .await
                {
                    Ok(promise) => HttpJsonResponse::ok_json(&json!({ "promise": promise })),
                    Err(err) => HttpJsonResponse::from_server_error(&err),
                }
            }

            ("POST", ["v1", "tasks", id_raw, "lock"]) => {
                let path_id = match parse_promise_id(id_raw) {
                    Ok(id) => id,
                    Err(err) => return HttpJsonResponse::from_server_error(&err),
                };
                let req: SignedRequest<LockTaskRequest> = match decode_json_body(body) {
                    Ok(v) => v,
                    Err(err) => return HttpJsonResponse::from_server_error(&err),
                };
                if req.payload.promise_id != path_id {
                    return HttpJsonResponse::from_server_error(
                        &PromiseServerError::InvalidRequest(String::from(
                            "path promise_id does not match signed payload",
                        )),
                    );
                }
                match self.server.lock_task(req).await {
                    Ok(promise) => HttpJsonResponse::ok_json(&json!({ "promise": promise })),
                    Err(err) => HttpJsonResponse::from_server_error(&err),
                }
            }

            ("POST", ["v1", "tasks", id_raw, "heartbeat"]) => {
                let path_id = match parse_promise_id(id_raw) {
                    Ok(id) => id,
                    Err(err) => return HttpJsonResponse::from_server_error(&err),
                };
                let req: SignedRequest<RenewLeaseRequest> = match decode_json_body(body) {
                    Ok(v) => v,
                    Err(err) => return HttpJsonResponse::from_server_error(&err),
                };
                if req.payload.promise_id != path_id {
                    return HttpJsonResponse::from_server_error(
                        &PromiseServerError::InvalidRequest(String::from(
                            "path promise_id does not match signed payload",
                        )),
                    );
                }
                match self.server.renew_lease(req).await {
                    Ok(promise) => HttpJsonResponse::ok_json(&json!({ "promise": promise })),
                    Err(err) => HttpJsonResponse::from_server_error(&err),
                }
            }

            ("POST", ["v1", "tasks", id_raw, "unlock"]) => {
                let path_id = match parse_promise_id(id_raw) {
                    Ok(id) => id,
                    Err(err) => return HttpJsonResponse::from_server_error(&err),
                };
                let req: SignedRequest<ReleaseLockRequest> = match decode_json_body(body) {
                    Ok(v) => v,
                    Err(err) => return HttpJsonResponse::from_server_error(&err),
                };
                if req.payload.promise_id != path_id {
                    return HttpJsonResponse::from_server_error(
                        &PromiseServerError::InvalidRequest(String::from(
                            "path promise_id does not match signed payload",
                        )),
                    );
                }
                match self.server.release_lock(req).await {
                    Ok(promise) => HttpJsonResponse::ok_json(&json!({ "promise": promise })),
                    Err(err) => HttpJsonResponse::from_server_error(&err),
                }
            }

            ("POST", ["v1", "tasks", id_raw, "expire-lease"]) => {
                let id = match parse_promise_id(id_raw) {
                    Ok(id) => id,
                    Err(err) => return HttpJsonResponse::from_server_error(&err),
                };
                match self.server.expire_lease(id).await {
                    Ok(promise) => HttpJsonResponse::ok_json(&json!({ "promise": promise })),
                    Err(err) => HttpJsonResponse::from_server_error(&err),
                }
            }

            ("POST", ["v1", "tasks", id_raw, "settle"]) => {
                let path_id = match parse_promise_id(id_raw) {
                    Ok(id) => id,
                    Err(err) => return HttpJsonResponse::from_server_error(&err),
                };
                let req: SignedRequest<SettleTaskRequest> = match decode_json_body(body) {
                    Ok(v) => v,
                    Err(err) => return HttpJsonResponse::from_server_error(&err),
                };
                if req.payload.promise_id != path_id {
                    return HttpJsonResponse::from_server_error(
                        &PromiseServerError::InvalidRequest(String::from(
                            "path promise_id does not match signed payload",
                        )),
                    );
                }
                match self.server.settle_task(req).await {
                    Ok(promise) => HttpJsonResponse::ok_json(&json!({ "promise": promise })),
                    Err(err) => HttpJsonResponse::from_server_error(&err),
                }
            }

            ("POST", ["v1", "workers", "register"]) => {
                let req: SignedRequest<RegisterWorkerPayload> = match decode_json_body(body) {
                    Ok(v) => v,
                    Err(err) => return HttpJsonResponse::from_server_error(&err),
                };
                match self.server.register_worker(req).await {
                    Ok(registration) => {
                        HttpJsonResponse::ok_json(&json!({ "registration": registration }))
                    }
                    Err(err) => HttpJsonResponse::from_server_error(&err),
                }
            }

            ("GET", ["v1", "workers"]) => match self.server.list_worker_capabilities().await {
                Ok(workers) => HttpJsonResponse::ok_json(&json!({ "workers": workers })),
                Err(err) => HttpJsonResponse::from_server_error(&err),
            },

            ("GET", ["v1", "audit"]) => {
                let parsed_query = match parse_audit_query(query) {
                    Ok(q) => q,
                    Err(err) => return HttpJsonResponse::from_server_error(&err),
                };
                match self.server.list_audit_events(parsed_query).await {
                    Ok(page) => HttpJsonResponse::ok_json(&page),
                    Err(err) => HttpJsonResponse::from_server_error(&err),
                }
            }

            ("POST", ["v1", "schedules"]) => {
                let req: SignedRequest<CreateScheduleRequest> = match decode_json_body(body) {
                    Ok(v) => v,
                    Err(err) => return HttpJsonResponse::from_server_error(&err),
                };
                match self.server.create_schedule(req).await {
                    Ok(outcome) => HttpJsonResponse::ok_json(&json!({
                        "created": outcome.is_created(),
                        "schedule": outcome.into_schedule(),
                    })),
                    Err(err) => HttpJsonResponse::from_server_error(&err),
                }
            }

            ("GET", ["v1", "schedules"]) => {
                let parsed_query = match parse_schedule_list_query(query) {
                    Ok(q) => q,
                    Err(err) => return HttpJsonResponse::from_server_error(&err),
                };
                match self.server.list_schedules(parsed_query).await {
                    Ok(page) => HttpJsonResponse::ok_json(&page),
                    Err(err) => HttpJsonResponse::from_server_error(&err),
                }
            }

            ("POST", ["v1", "schedules", "tick"]) => match self.server.tick_schedules().await {
                Ok(report) => HttpJsonResponse::ok_json(&report),
                Err(err) => HttpJsonResponse::from_server_error(&err),
            },

            ("GET", ["v1", "schedules", "by-name", unique_name]) => {
                match self.server.get_schedule_by_name(unique_name).await {
                    Ok(Some(schedule)) => {
                        HttpJsonResponse::ok_json(&json!({ "schedule": schedule }))
                    }
                    Ok(None) => HttpJsonResponse::from_server_error(&PromiseServerError::Store(
                        PromiseStoreError::NotFound,
                    )),
                    Err(err) => HttpJsonResponse::from_server_error(&err),
                }
            }

            ("GET", ["v1", "schedules", id_raw]) => {
                let id = match parse_schedule_id(id_raw) {
                    Ok(id) => id,
                    Err(err) => return HttpJsonResponse::from_server_error(&err),
                };
                match self.server.get_schedule_by_id(id).await {
                    Ok(Some(schedule)) => {
                        HttpJsonResponse::ok_json(&json!({ "schedule": schedule }))
                    }
                    Ok(None) => HttpJsonResponse::from_server_error(&PromiseServerError::Store(
                        PromiseStoreError::ScheduleNotFound(id),
                    )),
                    Err(err) => HttpJsonResponse::from_server_error(&err),
                }
            }

            ("POST", ["v1", "schedules", id_raw, "pause"]) => {
                let path_id = match parse_schedule_id(id_raw) {
                    Ok(id) => id,
                    Err(err) => return HttpJsonResponse::from_server_error(&err),
                };
                let req: SignedRequest<PauseScheduleRequest> = match decode_json_body(body) {
                    Ok(v) => v,
                    Err(err) => return HttpJsonResponse::from_server_error(&err),
                };
                if req.payload.schedule_id != path_id {
                    return HttpJsonResponse::from_server_error(
                        &PromiseServerError::InvalidRequest(String::from(
                            "path schedule_id does not match signed payload",
                        )),
                    );
                }
                match self.server.pause_schedule(req).await {
                    Ok(schedule) => HttpJsonResponse::ok_json(&json!({ "schedule": schedule })),
                    Err(err) => HttpJsonResponse::from_server_error(&err),
                }
            }

            ("POST", ["v1", "schedules", id_raw, "resume"]) => {
                let path_id = match parse_schedule_id(id_raw) {
                    Ok(id) => id,
                    Err(err) => return HttpJsonResponse::from_server_error(&err),
                };
                let req: SignedRequest<ResumeScheduleRequest> = match decode_json_body(body) {
                    Ok(v) => v,
                    Err(err) => return HttpJsonResponse::from_server_error(&err),
                };
                if req.payload.schedule_id != path_id {
                    return HttpJsonResponse::from_server_error(
                        &PromiseServerError::InvalidRequest(String::from(
                            "path schedule_id does not match signed payload",
                        )),
                    );
                }
                match self.server.resume_schedule(req).await {
                    Ok(schedule) => HttpJsonResponse::ok_json(&json!({ "schedule": schedule })),
                    Err(err) => HttpJsonResponse::from_server_error(&err),
                }
            }

            ("POST", ["v1", "schedules", id_raw, "delete"]) => {
                let path_id = match parse_schedule_id(id_raw) {
                    Ok(id) => id,
                    Err(err) => return HttpJsonResponse::from_server_error(&err),
                };
                let req: SignedRequest<DeleteScheduleRequest> = match decode_json_body(body) {
                    Ok(v) => v,
                    Err(err) => return HttpJsonResponse::from_server_error(&err),
                };
                if req.payload.schedule_id != path_id {
                    return HttpJsonResponse::from_server_error(
                        &PromiseServerError::InvalidRequest(String::from(
                            "path schedule_id does not match signed payload",
                        )),
                    );
                }
                match self.server.delete_schedule(req).await {
                    Ok(schedule) => HttpJsonResponse::ok_json(&json!({ "schedule": schedule })),
                    Err(err) => HttpJsonResponse::from_server_error(&err),
                }
            }

            ("GET", ["v1", "quarantines"]) => {
                let parsed_query = match parse_quarantine_list_query(query) {
                    Ok(q) => q,
                    Err(err) => return HttpJsonResponse::from_server_error(&err),
                };
                match self.server.list_quarantines(parsed_query).await {
                    Ok(page) => HttpJsonResponse::ok_json(&page),
                    Err(err) => HttpJsonResponse::from_server_error(&err),
                }
            }

            ("POST", ["v1", "quarantines", "clear"]) => {
                let req: SignedRequest<ClearQuarantineRequest> = match decode_json_body(body) {
                    Ok(v) => v,
                    Err(err) => return HttpJsonResponse::from_server_error(&err),
                };
                match self.server.clear_quarantine(req).await {
                    Ok(record) => HttpJsonResponse::ok_json(&json!({ "record": record })),
                    Err(err) => HttpJsonResponse::from_server_error(&err),
                }
            }

            ("GET", ["v1", "quarantines", action_name, version, scope_key]) => {
                match self
                    .server
                    .get_quarantine(action_name, version, scope_key)
                    .await
                {
                    Ok(Some(record)) => HttpJsonResponse::ok_json(&json!({ "record": record })),
                    Ok(None) => HttpJsonResponse::from_server_error(&PromiseServerError::Store(
                        PromiseStoreError::NotFound,
                    )),
                    Err(err) => HttpJsonResponse::from_server_error(&err),
                }
            }

            ("GET", ["v1", "ancestry", group_id]) => {
                let exclude_promise_id = match parse_ancestry_exclude_query(query) {
                    Ok(id) => id,
                    Err(err) => return HttpJsonResponse::from_server_error(&err),
                };
                match self
                    .server
                    .get_ancestry_latest(group_id, exclude_promise_id)
                    .await
                {
                    Ok(snapshot) => HttpJsonResponse::ok_json(&snapshot),
                    Err(err) => HttpJsonResponse::from_server_error(&err),
                }
            }

            ("GET", ["v1", "metrics", "operations"]) => {
                let parsed_query = match parse_operational_metrics_query(query) {
                    Ok(q) => q,
                    Err(err) => return HttpJsonResponse::from_server_error(&err),
                };
                match self.server.get_operational_metrics(parsed_query).await {
                    Ok(metrics) => HttpJsonResponse::ok_json(&metrics),
                    Err(err) => HttpJsonResponse::from_server_error(&err),
                }
            }

            ("GET", ["v1", "dead-letters"]) => {
                let parsed_query = match parse_dead_letter_query(query) {
                    Ok(q) => q,
                    Err(err) => return HttpJsonResponse::from_server_error(&err),
                };
                match self.server.list_dead_letters(parsed_query).await {
                    Ok(page) => HttpJsonResponse::ok_json(&page),
                    Err(err) => HttpJsonResponse::from_server_error(&err),
                }
            }

            ("GET", ["v1", "approvals", approval_id]) => {
                let caller = match parse_approval_caller_query(query) {
                    Ok(c) => c,
                    Err(err) => return HttpJsonResponse::from_server_error(&err),
                };
                match self.server.get_approval(&caller, approval_id).await {
                    Ok(approval) => HttpJsonResponse::ok_json(&json!({ "approval": approval })),
                    Err(err) => HttpJsonResponse::from_server_error(&err),
                }
            }

            ("POST", ["v1", "approvals", approval_id, "decide"]) => {
                let req: DecideApprovalJsonRequest = match decode_json_body(body) {
                    Ok(v) => v,
                    Err(err) => return HttpJsonResponse::from_server_error(&err),
                };
                match self
                    .server
                    .decide_approval(&req.caller, approval_id, req.decision)
                    .await
                {
                    Ok(approval) => HttpJsonResponse::ok_json(&json!({ "approval": approval })),
                    Err(err) => HttpJsonResponse::from_server_error(&err),
                }
            }

            _ => HttpJsonResponse::error_json(
                404,
                "not_found",
                &format!("no route for {method} {path}"),
                &serde_json::Value::Null,
            ),
        }
    }
}
