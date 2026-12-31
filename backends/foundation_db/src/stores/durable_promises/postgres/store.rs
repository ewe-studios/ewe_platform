//! PostgreSQL implementation of [`PromiseStore`].
//!
//! Uses native PostgreSQL `$1, $2, ...` positional parameters, explicit `::jsonb` casts
//! for JSONB columns, and `BYTEA` binary columns.

use core::fmt::Write as _;
use std::collections::VecDeque;
use std::sync::Arc;

use foundation_compact::cron::CronSchedule;
use foundation_compact::crypto::{ActorPublicKey, SignatureVerifier};
use foundation_context::Ctx;
use foundation_core::durable::promises::shared::{
    normalize_ancestry_group_id, normalize_and_validate_action_scope, scope_matches_filter,
    validate_and_normalize_document, ActionFailureCount, AncestrySnapshot, ApprovalDecision,
    ApprovalRequest, ApprovalStatus, AuditDeleteFilter, AuditEventPage, AuditEventQuery,
    AuditEventType, AuditStreamFilter, CancelPromiseRequest, ClearQuarantineRequest,
    ConsumeApprovalRequest, CreateOutcome, CreatePromiseRequest, CreateScheduleOutcome,
    CreateScheduleRequest, CreateTaskRequest, DeadLetterPage, DeadLetterQuery,
    DeleteScheduleRequest, GuardAuditEntry, GuardAuditStatus, LockTaskRequest, NameLimits,
    NoopQuarantineAlertSink, OperationalMetrics, OperationalMetricsQuery, OverlapPolicy,
    PauseScheduleRequest, Promise, PromiseAuditEvent, PromiseConfig, PromiseDocument,
    PromiseFuture, PromiseId, PromiseName, PromisePage, PromiseStatus, PromiseStore,
    PromiseStoreError, PromiseStreamFilter, QuarantineAlert, QuarantineAlertKind,
    QuarantineAlertSink, QuarantineListQuery, QuarantinePage, QuarantinePolicy, QuarantineRecord,
    QuarantineStatus, ReleaseLockRequest, RenewLeaseRequest, ResumeScheduleRequest, Schedule,
    ScheduleId, ScheduleListQuery, SchedulePage, ScheduleStatus, SettlePromiseRequest,
    SettleTaskRequest, SignedRequest, Task, TaskId, TaskStatus, TickSchedulesReport,
    TriggerOutcome, TriggerPromiseRequest, TriggerTarget, UpdateDocumentRequest,
};
use foundation_vfs::EmptyFs;
use serde_json::{json, Value as JsonValue};
use tracing::{debug, info, warn};

use crate::core::errors::{StorageError, StorageResult};
use crate::core::schema::{MigrationConfig, MigrationRunner, RunSummary};
use crate::core::storage_provider::{DataValue, QueryStore};
use crate::stores::durable_promises::postgres::migrations::postgres_promise_migrations;
use crate::stores::durable_promises::shared::{
    actor_param, authorize_document_update, build_initial_state, chunk_audit_delete_ids,
    compute_lock_expiry, compute_quarantine_settlement, compute_retry_delay_ms,
    dead_letter_statuses, decode_ancestor_deadline_row, decode_approval_row,
    decode_audit_event_row, decode_dead_letter_cursor, decode_guard_audit_row, decode_promise_id,
    decode_promise_row, decode_quarantine_row, decode_schedule_row, default_deadline_ms,
    document_content_hash_hex, encode_dead_letter_cursor, encode_opt_payload_params,
    encode_promise_stream_cursor, encode_quarantine_page_cursor, evaluate_quarantine_gate,
    i64_to_u64, map_storage_err, matches_idempotent_schedule, matches_idempotent_spec,
    next_schedule_fire_time, now_ms, opt_actor_param, opt_blob_param, opt_calendar_param,
    opt_promise_id_param, opt_quarantine_policy_param, opt_retry_policy_param, opt_task_id_param,
    opt_text_param, opt_u64_param, prepare_approval_consumption, prepare_approval_decision,
    promise_id_param, promise_status_to_str, schedule_id_param, select_misfire_slots,
    serialize_audit_details, serialize_guard_audit_details, serialize_metadata,
    serialize_misfire_policy, serialize_quarantine_policy, task_id_param, task_status_to_str,
    u64_to_i64, validate_audit_stream_filter, validate_create_limits,
    validate_guard_audit_outcome_status, validate_new_approval_request, validate_new_guard_audit,
    validate_promise_stream_filter, validate_quarantine_list_query, validate_result_limit,
    validate_schedule_request, AncestorDeadlineRow, ApprovalConsumeCheck, ApprovalDecisionCheck,
    CreateSpec, ExpandedAncestor, QuarantineGateOutcome, ScopeFilter, WaiterRegistry,
};

const SELECT_PROMISE_COLUMNS: &str = "\
SELECT \
    p.id, \
    p.unique_name, \
    p.root_scope, \
    p.root_id, \
    p.parent_id, \
    p.detached, \
    p.action_name, \
    p.version, \
    p.data, \
    p.data_blob, \
    p.data_hash, \
    p.metadata, \
    p.requester_identity, \
    p.result, \
    p.result_blob, \
    p.deadline, \
    p.status, \
    p.document_blob, \
    p.document_metadata, \
    p.document_version, \
    p.settled_by, \
    t.task_id, \
    t.task_name, \
    t.status AS task_status, \
    t.fence, \
    t.locked_by, \
    t.lock_expires_at, \
    t.settled_by AS task_settled_by, \
    p.start_at, \
    p.quarantine_policy, \
    t.attempt, \
    t.max_attempts, \
    t.retry_policy, \
    t.last_error, \
    t.last_error_blob, \
    p.ancestry_group_id, \
    p.awaiting_trigger, \
    p.trigger_payload, \
    p.trigger_payload_blob, \
    p.triggered_at, \
    p.scope \
FROM durable_promises p \
LEFT JOIN durable_tasks t ON t.promise_id = p.id";

const SELECT_DEAD_LETTER_COLUMNS: &str = "\
SELECT \
    p.id, \
    p.unique_name, \
    p.root_scope, \
    p.root_id, \
    p.parent_id, \
    p.detached, \
    p.action_name, \
    p.version, \
    p.data, \
    p.data_blob, \
    p.data_hash, \
    p.metadata, \
    p.requester_identity, \
    p.result, \
    p.result_blob, \
    p.deadline, \
    p.status, \
    p.document_blob, \
    p.document_metadata, \
    p.document_version, \
    p.settled_by, \
    t.task_id, \
    t.task_name, \
    t.status AS task_status, \
    t.fence, \
    t.locked_by, \
    t.lock_expires_at, \
    t.settled_by AS task_settled_by, \
    p.start_at, \
    p.quarantine_policy, \
    t.attempt, \
    t.max_attempts, \
    t.retry_policy, \
    t.last_error, \
    t.last_error_blob, \
    p.ancestry_group_id, \
    p.awaiting_trigger, \
    p.trigger_payload, \
    p.trigger_payload_blob, \
    p.triggered_at, \
    p.scope, \
    p.settled_at \
FROM durable_promises p \
LEFT JOIN durable_tasks t ON t.promise_id = p.id";

const SELECT_PROMISE_PAGE_COLUMNS: &str = "\
SELECT \
    p.id, \
    p.unique_name, \
    p.root_scope, \
    p.root_id, \
    p.parent_id, \
    p.detached, \
    p.action_name, \
    p.version, \
    p.data, \
    p.data_blob, \
    p.data_hash, \
    p.metadata, \
    p.requester_identity, \
    p.result, \
    p.result_blob, \
    p.deadline, \
    p.status, \
    p.document_blob, \
    p.document_metadata, \
    p.document_version, \
    p.settled_by, \
    t.task_id, \
    t.task_name, \
    t.status AS task_status, \
    t.fence, \
    t.locked_by, \
    t.lock_expires_at, \
    t.settled_by AS task_settled_by, \
    p.start_at, \
    p.quarantine_policy, \
    t.attempt, \
    t.max_attempts, \
    t.retry_policy, \
    t.last_error, \
    t.last_error_blob, \
    p.ancestry_group_id, \
    p.awaiting_trigger, \
    p.trigger_payload, \
    p.trigger_payload_blob, \
    p.triggered_at, \
    p.scope, \
    p.created_at \
FROM durable_promises p \
LEFT JOIN durable_tasks t ON t.promise_id = p.id";

const SELECT_APPROVAL_COLUMNS: &str = "\
SELECT \
    approval_id, \
    requester_kind, \
    requester_subject, \
    action_name, \
    target_scope, \
    reason, \
    expires_at_ms, \
    status, \
    granted_scope, \
    granted_expires_at_ms, \
    decided_by_subject, \
    decision_reason, \
    created_at_ms, \
    updated_at_ms \
FROM durable_approvals";

const SELECT_GUARD_AUDIT_COLUMNS: &str = "\
SELECT \
    audit_id, \
    event_type, \
    status, \
    principal_kind, \
    principal_subject, \
    action_name, \
    action_kind, \
    resource_scope, \
    approval_id, \
    reason, \
    occurred_at_ms, \
    updated_at_ms, \
    details \
FROM durable_guard_audit_entries";

const SELECT_SCHEDULE_COLUMNS: &str = "\
SELECT \
    id, \
    unique_name, \
    cron, \
    timezone, \
    action_name, \
    version, \
    data, \
    data_blob, \
    data_hash, \
    metadata, \
    promise_timeout_ms, \
    overlap_policy, \
    misfire_policy, \
    status, \
    next_run_at, \
    last_run_at, \
    last_promise_id, \
    requester_identity, \
    created_at, \
    updated_at, \
    retry_policy, \
    quarantine_policy, \
    ancestry_group_id, \
    calendar_json, \
    holiday_policy \
FROM durable_schedules";

const SELECT_QUARANTINE_COLUMNS: &str = "\
SELECT \
    action_name, \
    version, \
    scope_key, \
    status, \
    policy, \
    consecutive_failures, \
    quarantine_level, \
    requests_since_probe, \
    requests_rejected, \
    probe_in_flight, \
    probe_promise_id, \
    last_failure_at, \
    quarantined_at, \
    updated_at \
FROM durable_quarantines";

/// Durable promise and task store backed by a PostgreSQL [`QueryStore`].
///
/// Uses the clock from [`Ctx`] for all deadline and lease checks.
pub struct PostgresPromiseStore<Q: QueryStore> {
    query_store: Arc<Q>,
    ctx: Ctx,
    verifier: Arc<dyn SignatureVerifier>,
    config: PromiseConfig,
    name_limits: NameLimits,
    write_lock: Arc<async_lock::Mutex<()>>,
    waiters: WaiterRegistry,
    alert_sink: Arc<dyn QuarantineAlertSink>,
}

impl<Q: QueryStore> Clone for PostgresPromiseStore<Q> {
    fn clone(&self) -> Self {
        Self {
            query_store: Arc::clone(&self.query_store),
            ctx: self.ctx.fork(),
            verifier: Arc::clone(&self.verifier),
            config: self.config.clone(),
            name_limits: self.name_limits,
            write_lock: Arc::clone(&self.write_lock),
            waiters: self.waiters.clone(),
            alert_sink: Arc::clone(&self.alert_sink),
        }
    }
}

impl<Q: QueryStore> PostgresPromiseStore<Q> {
    /// Builds a new [`PostgresPromiseStore`] with default [`NameLimits`].
    #[must_use]
    pub fn new(
        query_store: Arc<Q>,
        ctx: Ctx,
        verifier: Arc<dyn SignatureVerifier>,
        config: PromiseConfig,
    ) -> Self {
        Self {
            query_store,
            ctx,
            verifier,
            config,
            name_limits: NameLimits::default(),
            write_lock: Arc::new(async_lock::Mutex::new(())),
            waiters: WaiterRegistry::new(),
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

    /// Builds a new [`PostgresPromiseStore`] with custom [`NameLimits`].
    ///
    /// # Errors
    ///
    /// Returns [`PromiseStoreError::InvalidNameLimits`] when `name_limits` fails validation.
    pub fn with_name_limits(
        query_store: Arc<Q>,
        ctx: Ctx,
        verifier: Arc<dyn SignatureVerifier>,
        config: PromiseConfig,
        name_limits: NameLimits,
    ) -> Result<Self, PromiseStoreError> {
        name_limits.validate()?;
        Ok(Self {
            query_store,
            ctx,
            verifier,
            config,
            name_limits,
            write_lock: Arc::new(async_lock::Mutex::new(())),
            waiters: WaiterRegistry::new(),
            alert_sink: Arc::new(NoopQuarantineAlertSink),
        })
    }

    /// Clones this store handle with different [`NameLimits`] over the same database.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseStoreError::InvalidNameLimits`] when `name_limits` fails validation.
    pub fn clone_with_name_limits(
        &self,
        name_limits: NameLimits,
    ) -> Result<Self, PromiseStoreError> {
        name_limits.validate()?;
        Ok(Self {
            query_store: Arc::clone(&self.query_store),
            ctx: self.ctx.fork(),
            verifier: Arc::clone(&self.verifier),
            config: self.config.clone(),
            name_limits,
            write_lock: Arc::clone(&self.write_lock),
            waiters: self.waiters.clone(),
            alert_sink: Arc::clone(&self.alert_sink),
        })
    }

    /// Returns a shared reference to the underlying [`QueryStore`].
    #[must_use]
    pub const fn query_store(&self) -> &Arc<Q> {
        &self.query_store
    }

    /// Returns the active [`PromiseConfig`].
    #[must_use]
    pub const fn config(&self) -> &PromiseConfig {
        &self.config
    }

    /// Runs the PostgreSQL durable promise migrations on the underlying store.
    ///
    /// # Errors
    ///
    /// Returns [`StorageError`] when migration planning or execution fails.
    pub async fn migrate(&self) -> StorageResult<RunSummary> {
        let config = MigrationConfig::default().with_clock(self.ctx.clock());
        let runner =
            MigrationRunner::from_static(postgres_promise_migrations()).with_config(config);
        runner
            .run_async(&EmptyFs::new(), self.query_store.as_ref())
            .await
            .map_err(StorageError::from)
    }

    async fn fetch_promise_by_id(
        &self,
        id: PromiseId,
    ) -> Result<Option<Promise>, PromiseStoreError> {
        let sql = format!("{SELECT_PROMISE_COLUMNS} WHERE p.id = $1");
        let rows = self
            .query_store
            .query(&sql, &[promise_id_param(id)])
            .await
            .map_err(map_storage_err)?
            .collect_all()
            .await
            .map_err(map_storage_err)?;
        rows.first().map(decode_promise_row).transpose()
    }

    async fn fetch_promise_by_name(
        &self,
        unique_name: &str,
    ) -> Result<Option<Promise>, PromiseStoreError> {
        let sql = format!("{SELECT_PROMISE_COLUMNS} WHERE p.unique_name = $1");
        let rows = self
            .query_store
            .query(&sql, &[DataValue::Text(unique_name.to_owned())])
            .await
            .map_err(map_storage_err)?
            .collect_all()
            .await
            .map_err(map_storage_err)?;
        rows.first().map(decode_promise_row).transpose()
    }

    async fn fetch_max_audit_seq(&self) -> Result<u64, PromiseStoreError> {
        let seq_rows = self
            .query_store
            .query(
                "SELECT next_seq FROM durable_promise_audit_seq WHERE id = 1",
                &[],
            )
            .await
            .map_err(map_storage_err)?
            .collect_all()
            .await
            .map_err(map_storage_err)?;
        let next_from_seq_table = seq_rows
            .first()
            .map(|row| row.get::<i64>(0))
            .transpose()
            .map_err(map_storage_err)?
            .map_or(1, i64_to_u64);

        let sql = "SELECT COALESCE(MAX(seq), 0)::bigint FROM durable_promise_audit_events";
        let rows = self
            .query_store
            .query(sql, &[])
            .await
            .map_err(map_storage_err)?
            .collect_all()
            .await
            .map_err(map_storage_err)?;
        let max_seq = rows
            .first()
            .map(|row| row.get::<i64>(0))
            .transpose()
            .map_err(map_storage_err)?
            .unwrap_or(0);
        Ok(next_from_seq_table
            .saturating_sub(1)
            .max(i64_to_u64(max_seq)))
    }

    #[allow(clippy::too_many_arguments)]
    fn build_audit_insert_statements(
        next_seq: &mut u64,
        promise_id: PromiseId,
        root_scope: &str,
        task_id: Option<TaskId>,
        event_type: AuditEventType,
        actor_identity: Option<&ActorPublicKey>,
        fence: Option<u64>,
        from_status: Option<&str>,
        to_status: &str,
        occurred_at: u64,
        details: &serde_json::Value,
    ) -> Result<[(String, Vec<DataValue>); 2], PromiseStoreError> {
        let seq = *next_seq;
        let advanced_next_seq = next_seq.saturating_add(1);
        *next_seq = advanced_next_seq;
        let event_id = PromiseAuditEvent::derive_event_id(promise_id, seq, event_type);
        let details_json = serialize_audit_details(details)?;
        let insert_sql = String::from(
            "INSERT INTO durable_promise_audit_events (\
                seq, event_id, promise_id, root_scope, task_id, event_type, \
                actor_identity, fence, from_status, to_status, occurred_at, details\
            ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12::jsonb)",
        );
        let seq_sql = String::from(
            "UPDATE durable_promise_audit_seq SET next_seq = $1 WHERE id = 1 AND next_seq < $1",
        );
        let advanced_i64 = u64_to_i64(advanced_next_seq);
        Ok([
            (
                insert_sql,
                vec![
                    DataValue::Integer(u64_to_i64(seq)),
                    DataValue::Text(event_id.to_string()),
                    promise_id_param(promise_id),
                    DataValue::Text(root_scope.to_owned()),
                    opt_task_id_param(task_id),
                    DataValue::Text(event_type.as_str().to_owned()),
                    opt_actor_param(actor_identity),
                    opt_u64_param(fence),
                    opt_text_param(from_status.map(str::to_owned)),
                    DataValue::Text(to_status.to_owned()),
                    DataValue::Integer(u64_to_i64(occurred_at)),
                    DataValue::Text(details_json),
                ],
            ),
            (seq_sql, vec![DataValue::Integer(advanced_i64)]),
        ])
    }

    async fn fetch_ancestor_deadline_row(
        &self,
        id: PromiseId,
    ) -> Result<Option<AncestorDeadlineRow>, PromiseStoreError> {
        let sql = "SELECT p.parent_id, p.detached, p.deadline, p.created_at, \
                          p.root_scope, p.status, t.task_id, t.fence, p.start_at \
                   FROM durable_promises p \
                   LEFT JOIN durable_tasks t ON t.promise_id = p.id \
                   WHERE p.id = $1";
        let rows = self
            .query_store
            .query(sql, &[promise_id_param(id)])
            .await
            .map_err(map_storage_err)?
            .collect_all()
            .await
            .map_err(map_storage_err)?;
        rows.first().map(decode_ancestor_deadline_row).transpose()
    }

    async fn collect_ancestors_to_expand(
        &self,
        parent: Option<PromiseId>,
        detached: bool,
        deadline: u64,
    ) -> Result<Vec<ExpandedAncestor>, PromiseStoreError> {
        let mut ancestors_to_expand = Vec::new();
        if detached {
            return Ok(ancestors_to_expand);
        }
        let mut cursor = parent;
        while let Some(anc_id) = cursor {
            let Some(row) = self.fetch_ancestor_deadline_row(anc_id).await? else {
                break;
            };
            if row.deadline < deadline {
                let anc_effective_start = row.start_at.unwrap_or(row.created_at);
                let max_anc_deadline =
                    anc_effective_start.saturating_add(self.config.max_deadline_duration_ms);
                if deadline > max_anc_deadline {
                    return Err(PromiseStoreError::InvalidDeadline);
                }
                ancestors_to_expand.push(ExpandedAncestor {
                    id: anc_id,
                    root_scope: row.root_scope,
                    status: row.status,
                    task_id: row.task_id,
                    fence: row.fence,
                    old_deadline: row.deadline,
                });
            }
            if row.detached {
                break;
            }
            cursor = row.parent;
        }
        Ok(ancestors_to_expand)
    }

    async fn fetch_child_ids(
        &self,
        parent_id: PromiseId,
    ) -> Result<Vec<PromiseId>, PromiseStoreError> {
        let sql =
            "SELECT id FROM durable_promises WHERE parent_id = $1 ORDER BY created_at ASC, id ASC";
        let rows = self
            .query_store
            .query(sql, &[promise_id_param(parent_id)])
            .await
            .map_err(map_storage_err)?
            .collect_all()
            .await
            .map_err(map_storage_err)?;
        rows.iter()
            .map(|row| {
                let raw = row.get::<String>(0).map_err(map_storage_err)?;
                decode_promise_id(&raw)
            })
            .collect()
    }

    async fn has_pending_non_detached_task_child(
        &self,
        parent_id: PromiseId,
    ) -> Result<bool, PromiseStoreError> {
        let sql = "SELECT COUNT(*) FROM durable_promises p \
                   INNER JOIN durable_tasks t ON t.promise_id = p.id \
                   WHERE p.parent_id = $1 AND p.detached = 0 AND p.status = 'pending'";
        let rows = self
            .query_store
            .query(sql, &[promise_id_param(parent_id)])
            .await
            .map_err(map_storage_err)?
            .collect_all()
            .await
            .map_err(map_storage_err)?;
        let count = rows
            .first()
            .map(|row| row.get::<i64>(0))
            .transpose()
            .map_err(map_storage_err)?
            .unwrap_or(0);
        Ok(count > 0)
    }

    async fn count_other_pending_non_detached_children(
        &self,
        parent_id: PromiseId,
        excluding_id: PromiseId,
    ) -> Result<i64, PromiseStoreError> {
        let sql = "SELECT COUNT(*) FROM durable_promises \
                   WHERE parent_id = $1 AND detached = 0 AND status = 'pending' AND id <> $2";
        let rows = self
            .query_store
            .query(
                sql,
                &[promise_id_param(parent_id), promise_id_param(excluding_id)],
            )
            .await
            .map_err(map_storage_err)?
            .collect_all()
            .await
            .map_err(map_storage_err)?;
        let Some(row) = rows.first() else {
            return Ok(0);
        };
        row.get::<i64>(0).map_err(map_storage_err)
    }

    async fn build_parent_unblock_statement(
        &self,
        parent_id: PromiseId,
        excluding_id: PromiseId,
        now: u64,
    ) -> Result<Option<(String, Vec<DataValue>)>, PromiseStoreError> {
        let Some(parent) = self.fetch_promise_by_id(parent_id).await? else {
            return Ok(None);
        };
        if parent.status.is_terminal() {
            return Ok(None);
        }
        let Some(task) = parent.task.as_ref() else {
            return Ok(None);
        };
        if task.status != TaskStatus::Blocked {
            return Ok(None);
        }
        let remaining = self
            .count_other_pending_non_detached_children(parent_id, excluding_id)
            .await?;
        if remaining > 0 {
            return Ok(None);
        }

        let has_live_lock =
            task.locked_by.is_some() && task.lock_expires_at.is_some_and(|exp| now < exp);
        if has_live_lock {
            let sql = String::from("UPDATE durable_tasks SET status = $1 WHERE promise_id = $2");
            let params = vec![
                DataValue::Text(task_status_to_str(TaskStatus::Locked).to_owned()),
                promise_id_param(parent_id),
            ];
            Ok(Some((sql, params)))
        } else {
            let next_fence = task.fence.saturating_add(1);
            let sql = String::from(
                "UPDATE durable_tasks \
                 SET status = $1, locked_by = NULL, lock_expires_at = NULL, fence = $2 \
                 WHERE promise_id = $3",
            );
            let params = vec![
                DataValue::Text(task_status_to_str(TaskStatus::Pending).to_owned()),
                DataValue::Integer(u64_to_i64(next_fence)),
                promise_id_param(parent_id),
            ];
            Ok(Some((sql, params)))
        }
    }

    async fn expire_lease_db(
        &self,
        promise: &Promise,
        now: u64,
    ) -> Result<Promise, PromiseStoreError> {
        let mut updated = promise.clone();
        if let Some(ref mut task) = updated.task {
            let prior_status = task.status;
            task.locked_by = None;
            task.lock_expires_at = None;
            task.fence = task.fence.saturating_add(1);
            if task.status == TaskStatus::Locked {
                task.status = TaskStatus::Unlocked;
            }
            let mut next_seq = self.fetch_max_audit_seq().await?.saturating_add(1);
            let update_sql = String::from(
                "UPDATE durable_tasks \
                 SET status = $1, locked_by = NULL, lock_expires_at = NULL, fence = $2 \
                 WHERE promise_id = $3",
            );
            let audit_stmts = Self::build_audit_insert_statements(
                &mut next_seq,
                updated.id,
                &updated.root_scope,
                Some(task.id),
                AuditEventType::LeaseExpired,
                None,
                Some(task.fence),
                Some(task_status_to_str(prior_status)),
                task_status_to_str(task.status),
                now,
                &json!({}),
            )?;
            let mut statements = vec![(
                update_sql,
                vec![
                    DataValue::Text(task_status_to_str(task.status).to_owned()),
                    DataValue::Integer(u64_to_i64(task.fence)),
                    promise_id_param(updated.id),
                ],
            )];
            statements.extend(audit_stmts);
            self.query_store
                .execute_batch_statements(&statements)
                .await
                .map_err(map_storage_err)?;
            debug!(
                promise_id = %updated.id,
                status = ?task.status,
                fence = task.fence,
                "expired task lease"
            );
        }
        Ok(updated)
    }

    async fn fetch_quarantine(
        &self,
        action_name: &str,
        version: &str,
        scope_key: &str,
    ) -> Result<Option<QuarantineRecord>, PromiseStoreError> {
        let sql = format!(
            "{SELECT_QUARANTINE_COLUMNS} WHERE action_name = $1 AND version = $2 AND scope_key = $3"
        );
        let rows = self
            .query_store
            .query(
                &sql,
                &[
                    DataValue::Text(action_name.to_owned()),
                    DataValue::Text(version.to_owned()),
                    DataValue::Text(scope_key.to_lowercase()),
                ],
            )
            .await
            .map_err(map_storage_err)?
            .collect_all()
            .await
            .map_err(map_storage_err)?;
        rows.first().map(decode_quarantine_row).transpose()
    }

    fn build_upsert_quarantine_statement(
        record: &QuarantineRecord,
    ) -> Result<(String, Vec<DataValue>), PromiseStoreError> {
        let policy_json = serialize_quarantine_policy(record.policy)?;
        let sql = String::from(
            "INSERT INTO durable_quarantines (\
                action_name, version, scope_key, status, policy, \
                consecutive_failures, quarantine_level, requests_since_probe, \
                requests_rejected, probe_in_flight, probe_promise_id, \
                last_failure_at, quarantined_at, updated_at\
            ) VALUES (\
                $1, $2, $3, $4, $5::jsonb, $6, $7, $8, $9, $10, $11, $12, $13, $14\
            ) \
            ON CONFLICT(action_name, version, scope_key) DO UPDATE SET \
                status = EXCLUDED.status, \
                policy = EXCLUDED.policy, \
                consecutive_failures = EXCLUDED.consecutive_failures, \
                quarantine_level = EXCLUDED.quarantine_level, \
                requests_since_probe = EXCLUDED.requests_since_probe, \
                requests_rejected = EXCLUDED.requests_rejected, \
                probe_in_flight = EXCLUDED.probe_in_flight, \
                probe_promise_id = EXCLUDED.probe_promise_id, \
                last_failure_at = EXCLUDED.last_failure_at, \
                quarantined_at = EXCLUDED.quarantined_at, \
                updated_at = EXCLUDED.updated_at",
        );
        Ok((
            sql,
            vec![
                DataValue::Text(record.action_name.clone()),
                DataValue::Text(record.version.clone()),
                DataValue::Text(record.scope_key.to_lowercase()),
                DataValue::Text(record.status.as_str().to_owned()),
                DataValue::Text(policy_json),
                DataValue::Integer(i64::from(record.consecutive_failures)),
                DataValue::Integer(i64::from(record.quarantine_level)),
                DataValue::Integer(i64::from(record.requests_since_probe)),
                DataValue::Integer(u64_to_i64(record.requests_rejected)),
                DataValue::Integer(i64::from(record.probe_in_flight)),
                opt_promise_id_param(record.probe_promise_id),
                opt_u64_param(record.last_failure_at),
                opt_u64_param(record.quarantined_at),
                DataValue::Integer(u64_to_i64(record.updated_at)),
            ],
        ))
    }

    async fn push_quarantine_settlement_statements(
        &self,
        promise: &Promise,
        status: PromiseStatus,
        now: u64,
        next_seq: &mut u64,
        statements: &mut Vec<(String, Vec<DataValue>)>,
        alerts: &mut Vec<QuarantineAlert>,
    ) -> Result<(), PromiseStoreError> {
        let existing = self
            .fetch_quarantine(&promise.action_name, &promise.version, &promise.root_scope)
            .await?;
        let effective_policy = promise
            .quarantine_policy
            .or(self.config.default_quarantine_policy);
        let Some(outcome) = compute_quarantine_settlement(
            existing,
            promise.id,
            &promise.action_name,
            &promise.version,
            &promise.root_scope,
            status,
            effective_policy,
            now,
        ) else {
            return Ok(());
        };
        statements.push(Self::build_upsert_quarantine_statement(&outcome.updated)?);
        if let Some((event_type, from_status, to_status, details)) = outcome.audit {
            statements.extend(Self::build_audit_insert_statements(
                next_seq,
                promise.id,
                &promise.root_scope,
                promise.task.as_ref().map(|t| t.id),
                event_type,
                None,
                promise.task.as_ref().map(|t| t.fence),
                Some(from_status),
                to_status,
                now,
                &details,
            )?);
        }
        if let Some(alert) = outcome.alert {
            alerts.push(alert);
        }
        Ok(())
    }

    async fn expire_deadline_db(
        &self,
        promise: &Promise,
        now: u64,
        woken: &mut Vec<PromiseId>,
        alerts: &mut Vec<QuarantineAlert>,
    ) -> Result<Promise, PromiseStoreError> {
        if promise.status.is_terminal() {
            return Ok(promise.clone());
        }
        let mut updated = promise.clone();
        updated.status = PromiseStatus::RejectedTimeout;
        updated.result = None;

        let mut next_seq = self.fetch_max_audit_seq().await?.saturating_add(1);
        let mut statements = Vec::with_capacity(6);
        let update_promise_sql = String::from(
            "UPDATE durable_promises \
             SET status = $1, result = NULL, result_blob = NULL, settled_at = $2 \
             WHERE id = $3",
        );
        statements.push((
            update_promise_sql,
            vec![
                DataValue::Text(promise_status_to_str(PromiseStatus::RejectedTimeout).to_owned()),
                DataValue::Integer(u64_to_i64(now)),
                promise_id_param(updated.id),
            ],
        ));

        if let Some(ref mut task) = updated.task {
            task.status = TaskStatus::Expired;
            task.locked_by = None;
            task.lock_expires_at = None;
            task.fence = task.fence.saturating_add(1);
            let update_task_sql = String::from(
                "UPDATE durable_tasks \
                 SET status = $1, locked_by = NULL, lock_expires_at = NULL, fence = $2 \
                 WHERE promise_id = $3",
            );
            statements.push((
                update_task_sql,
                vec![
                    DataValue::Text(task_status_to_str(TaskStatus::Expired).to_owned()),
                    DataValue::Integer(u64_to_i64(task.fence)),
                    promise_id_param(updated.id),
                ],
            ));
        }

        if !updated.detached {
            if let Some(parent_id) = updated.parent {
                if let Some(stmt) = self
                    .build_parent_unblock_statement(parent_id, updated.id, now)
                    .await?
                {
                    statements.push(stmt);
                }
            }
        }

        statements.extend(Self::build_audit_insert_statements(
            &mut next_seq,
            updated.id,
            &updated.root_scope,
            updated.task.as_ref().map(|t| t.id),
            AuditEventType::Expired,
            None,
            updated.task.as_ref().map(|t| t.fence),
            Some("pending"),
            "rejected_timeout",
            now,
            &json!({}),
        )?);

        self.push_quarantine_settlement_statements(
            &updated,
            PromiseStatus::RejectedTimeout,
            now,
            &mut next_seq,
            &mut statements,
            alerts,
        )
        .await?;

        self.query_store
            .execute_batch_statements(&statements)
            .await
            .map_err(map_storage_err)?;
        woken.push(updated.id);
        info!(promise_id = %updated.id, "expired overdue promise and task");
        Ok(updated)
    }

    async fn validate_lineage_for_create(
        &self,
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

        let parent = self
            .fetch_promise_by_id(parent_id)
            .await?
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
            cursor = self
                .fetch_promise_by_id(anc_id)
                .await?
                .and_then(|anc| anc.parent);
        }

        Ok(Some(parent.root.unwrap_or(parent.id)))
    }

    #[allow(clippy::too_many_arguments)]
    async fn validate_active_worker_lock(
        &self,
        id: PromiseId,
        actor: &ActorPublicKey,
        expected_fence: Option<u64>,
        allow_blocked: bool,
        now: u64,
        woken: &mut Vec<PromiseId>,
        alerts: &mut Vec<QuarantineAlert>,
    ) -> Result<Promise, PromiseStoreError> {
        let promise = self
            .fetch_promise_by_id(id)
            .await?
            .ok_or(PromiseStoreError::NotFound)?;

        if promise.status == PromiseStatus::Pending && now >= promise.deadline {
            self.expire_deadline_db(&promise, now, woken, alerts)
                .await?;
            return Err(PromiseStoreError::DeadlineExpired);
        }
        if promise.status == PromiseStatus::RejectedTimeout {
            return Err(PromiseStoreError::DeadlineExpired);
        }
        if promise.status.is_terminal() {
            return Err(PromiseStoreError::AlreadySettled(Box::new(promise)));
        }
        if let Some(scheduled_start) = promise.start_at {
            if scheduled_start > now {
                return Err(PromiseStoreError::NotReadyYet {
                    start_at: scheduled_start,
                });
            }
        }

        let task = promise.task.as_ref().ok_or(PromiseStoreError::NotLocked)?;
        if task.locked_by.is_some() && task.lock_expires_at.is_some_and(|exp| now >= exp) {
            self.expire_lease_db(&promise, now).await?;
            return Err(PromiseStoreError::LeaseExpired);
        }

        if task.status == TaskStatus::Blocked && !allow_blocked {
            return Err(PromiseStoreError::BlockedByPendingChildren);
        }
        if !matches!(task.status, TaskStatus::Locked | TaskStatus::Blocked) {
            return Err(PromiseStoreError::NotLocked);
        }

        match task.locked_by.as_ref() {
            None => return Err(PromiseStoreError::NotLocked),
            Some(owner) if owner != actor => return Err(PromiseStoreError::NotOwner),
            Some(_) => {}
        }

        if expected_fence != Some(task.fence) {
            return Err(PromiseStoreError::FenceMismatch);
        }

        Ok(promise)
    }

    async fn lookup_idempotent(
        &self,
        spec: &CreateSpec,
        data_hash: [u8; 32],
        effective_quarantine_policy: Option<QuarantinePolicy>,
    ) -> Result<Option<Promise>, PromiseStoreError> {
        let Some(existing) = self.fetch_promise_by_name(&spec.unique_name).await? else {
            return Ok(None);
        };
        if matches_idempotent_spec(&existing, spec, data_hash, effective_quarantine_policy) {
            debug!(
                promise_id = %existing.id,
                unique_name = %existing.unique_name,
                "idempotent replay returns existing promise"
            );
            return Ok(Some(existing));
        }
        warn!(
            promise_id = %existing.id,
            unique_name = %existing.unique_name,
            "duplicate unique_name conflicts with existing parameters"
        );
        Err(PromiseStoreError::ParameterConflict)
    }

    async fn fetch_ancestry_snapshot(
        &self,
        normalized_group_id: &str,
        exclude_promise_id: Option<PromiseId>,
    ) -> Result<AncestrySnapshot, PromiseStoreError> {
        let (latest_sql, latest_params) = match exclude_promise_id {
            Some(exclude_id) => (
                format!(
                    "{SELECT_PROMISE_COLUMNS} \
                     WHERE p.ancestry_group_id = $1 AND p.id != $2 \
                     ORDER BY p.created_at DESC, p.id DESC \
                     LIMIT 1"
                ),
                vec![
                    DataValue::Text(normalized_group_id.to_owned()),
                    promise_id_param(exclude_id),
                ],
            ),
            None => (
                format!(
                    "{SELECT_PROMISE_COLUMNS} \
                     WHERE p.ancestry_group_id = $1 \
                     ORDER BY p.created_at DESC, p.id DESC \
                     LIMIT 1"
                ),
                vec![DataValue::Text(normalized_group_id.to_owned())],
            ),
        };
        let latest_rows = self
            .query_store
            .query(&latest_sql, &latest_params)
            .await
            .map_err(map_storage_err)?
            .collect_all()
            .await
            .map_err(map_storage_err)?;
        let latest = latest_rows.first().map(decode_promise_row).transpose()?;

        let (resolved_sql, resolved_params) = match exclude_promise_id {
            Some(exclude_id) => (
                format!(
                    "{SELECT_PROMISE_COLUMNS} \
                     WHERE p.ancestry_group_id = $1 AND p.status = 'resolved' AND p.id != $2 \
                     ORDER BY p.settled_at DESC NULLS LAST, p.created_at DESC, p.id DESC \
                     LIMIT 1"
                ),
                vec![
                    DataValue::Text(normalized_group_id.to_owned()),
                    promise_id_param(exclude_id),
                ],
            ),
            None => (
                format!(
                    "{SELECT_PROMISE_COLUMNS} \
                     WHERE p.ancestry_group_id = $1 AND p.status = 'resolved' \
                     ORDER BY p.settled_at DESC NULLS LAST, p.created_at DESC, p.id DESC \
                     LIMIT 1"
                ),
                vec![DataValue::Text(normalized_group_id.to_owned())],
            ),
        };
        let resolved_rows = self
            .query_store
            .query(&resolved_sql, &resolved_params)
            .await
            .map_err(map_storage_err)?
            .collect_all()
            .await
            .map_err(map_storage_err)?;
        let latest_resolved = resolved_rows.first().map(decode_promise_row).transpose()?;

        Ok(AncestrySnapshot {
            latest,
            latest_resolved,
        })
    }

    #[allow(clippy::too_many_lines)]
    async fn create_inner(&self, mut spec: CreateSpec) -> Result<CreateOutcome, PromiseStoreError> {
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

        let parsed = PromiseName::parse(&spec.unique_name, self.name_limits)?;
        parsed.as_str().clone_into(&mut spec.unique_name);
        spec.root_scope = spec.root_scope.to_lowercase();

        let guard = self.write_lock.lock().await;
        let now = now_ms(&self.ctx);
        let data_hash = spec.data.compute_blake3_hash()?;
        let promise_id = parsed.promise_id();

        let root_id = self
            .validate_lineage_for_create(&spec, &parsed, promise_id)
            .await?;

        if let Some(existing) = self
            .lookup_idempotent(&spec, data_hash, effective_quarantine_policy)
            .await?
        {
            let ancestry = match existing.ancestry_group_id.as_deref() {
                Some(group_id) => Some(
                    self.fetch_ancestry_snapshot(group_id, Some(existing.id))
                        .await?,
                ),
                None => None,
            };
            return Ok(CreateOutcome::existing(existing, ancestry));
        }

        validate_create_limits(&self.config, &spec)?;
        let (document, doc_blob, doc_meta_json) =
            validate_and_normalize_document(std::mem::take(&mut spec.document), &self.config)?;

        if let Some(parent_id) = spec.parent {
            let mut woken = Vec::new();
            let mut alerts = Vec::new();
            if let Err(err) = self
                .validate_active_worker_lock(
                    parent_id,
                    &spec.actor,
                    spec.parent_fence,
                    true,
                    now,
                    &mut woken,
                    &mut alerts,
                )
                .await
            {
                drop(guard);
                self.waiters.wake_ids(&woken);
                self.emit_alerts(alerts);
                return Err(err);
            }
        }

        let effective_start = spec.start_at.unwrap_or(now);
        let deadline = spec
            .deadline
            .unwrap_or_else(|| effective_start.saturating_add(default_deadline_ms(&self.config)));
        if deadline > effective_start.saturating_add(self.config.max_deadline_duration_ms) {
            return Err(PromiseStoreError::InvalidDeadline);
        }
        if spec.is_task && spec.start_at.is_some_and(|t| t > now) && deadline <= effective_start {
            return Err(PromiseStoreError::InvalidDeadline);
        }

        let ancestors_to_expand = self
            .collect_ancestors_to_expand(spec.parent, spec.detached, deadline)
            .await?;

        let (status, task) = build_initial_state(&spec, deadline, now)?;

        let mut probe_update_stmt = None;
        if let Some(existing_q) = self
            .fetch_quarantine(&spec.action_name, &spec.version, &spec.root_scope)
            .await?
        {
            match evaluate_quarantine_gate(&existing_q, promise_id, now) {
                QuarantineGateOutcome::AllowNormal => {}
                QuarantineGateOutcome::AllowProbe(updated_q) => {
                    probe_update_stmt = Some(Self::build_upsert_quarantine_statement(&updated_q)?);
                }
                QuarantineGateOutcome::Reject {
                    updated,
                    alert,
                    error,
                } => {
                    let stmt = Self::build_upsert_quarantine_statement(&updated)?;
                    self.query_store
                        .execute_batch_statements(&[stmt])
                        .await
                        .map_err(map_storage_err)?;
                    drop(guard);
                    self.alert_sink.on_alert(alert);
                    return Err(error);
                }
            }
        }

        let promise = Promise {
            id: promise_id,
            unique_name: spec.unique_name.clone(),
            root_scope: spec.root_scope,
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

        let mut next_seq = self.fetch_max_audit_seq().await?.saturating_add(1);
        let mut statements = Self::build_create_statements(
            &promise,
            doc_blob.as_deref(),
            doc_meta_json,
            &ancestors_to_expand,
            now,
            &mut next_seq,
        )?;
        if let Some(stmt) = probe_update_stmt {
            statements.push(stmt);
        }
        self.query_store
            .execute_batch_statements(&statements)
            .await
            .map_err(map_storage_err)?;
        let ancestry = match promise.ancestry_group_id.as_deref() {
            Some(group_id) => Some(
                self.fetch_ancestry_snapshot(group_id, Some(promise.id))
                    .await?,
            ),
            None => None,
        };
        drop(guard);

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
    fn build_create_statements(
        promise: &Promise,
        doc_blob: Option<&[u8]>,
        doc_meta_json: Option<String>,
        ancestors_to_expand: &[ExpandedAncestor],
        now: u64,
        next_seq: &mut u64,
    ) -> Result<Vec<(String, Vec<DataValue>)>, PromiseStoreError> {
        let metadata_json = serialize_metadata(&promise.metadata)?;
        let settled_at = if promise.status.is_terminal() {
            DataValue::Integer(u64_to_i64(now))
        } else {
            DataValue::Null
        };

        let (data_text, data_blob) = promise.data.encode_for_storage()?;
        let (result_text_param, result_blob_param) =
            encode_opt_payload_params(promise.result.as_ref())?;
        let quarantine_policy_param = opt_quarantine_policy_param(promise.quarantine_policy)?;

        let mut statements = Vec::with_capacity(4);
        let insert_promise_sql = String::from(
            "INSERT INTO durable_promises (\
                id, unique_name, root_scope, root_id, parent_id, detached, \
                action_name, version, data, data_blob, data_hash, metadata, \
                requester_identity, settled_by, result, result_blob, start_at, deadline, status, \
                created_at, settled_at, document_blob, document_metadata, document_version, \
                quarantine_policy, ancestry_group_id, awaiting_trigger, scope\
            ) VALUES (\
                $1, $2, $3, $4, $5, $6, $7, $8, $9::jsonb, $10, $11, $12::jsonb, \
                $13, $14, $15::jsonb, $16, $17, $18, $19, $20, $21, $22, $23::jsonb, $24, $25::jsonb, $26, $27, $28\
            )",
        );
        statements.push((
            insert_promise_sql,
            vec![
                promise_id_param(promise.id),
                DataValue::Text(promise.unique_name.clone()),
                DataValue::Text(promise.root_scope.clone()),
                opt_promise_id_param(promise.root),
                opt_promise_id_param(promise.parent),
                DataValue::Integer(i64::from(promise.detached)),
                DataValue::Text(promise.action_name.clone()),
                DataValue::Text(promise.version.clone()),
                DataValue::Text(data_text),
                opt_blob_param(data_blob.as_deref()),
                DataValue::Text(hex::encode(promise.data_hash)),
                DataValue::Text(metadata_json),
                actor_param(&promise.requester_identity),
                opt_actor_param(promise.settled_by.as_ref()),
                result_text_param,
                result_blob_param,
                opt_u64_param(promise.start_at),
                DataValue::Integer(u64_to_i64(promise.deadline)),
                DataValue::Text(promise_status_to_str(promise.status).to_owned()),
                DataValue::Integer(u64_to_i64(now)),
                settled_at,
                opt_blob_param(doc_blob),
                opt_text_param(doc_meta_json),
                DataValue::Integer(u64_to_i64(promise.document_version)),
                quarantine_policy_param,
                opt_text_param(promise.ancestry_group_id.clone()),
                DataValue::Integer(i64::from(promise.awaiting_trigger)),
                opt_text_param(promise.scope.clone()),
            ],
        ));

        if let Some(task) = promise.task.as_ref() {
            let retry_policy_param = opt_retry_policy_param(task.retry_policy)?;
            let (last_error_text, last_error_blob) =
                encode_opt_payload_params(task.last_error.as_ref())?;
            let insert_task_sql = String::from(
                "INSERT INTO durable_tasks (\
                    promise_id, task_id, task_name, action_name, version, \
                    fence, locked_by, lock_expires_at, settled_by, status, \
                    attempt, max_attempts, retry_policy, last_error, last_error_blob\
                ) VALUES (\
                    $1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13::jsonb, $14::jsonb, $15\
                )",
            );
            statements.push((
                insert_task_sql,
                vec![
                    promise_id_param(promise.id),
                    task_id_param(task.id),
                    DataValue::Text(task.task_name.clone()),
                    DataValue::Text(promise.action_name.clone()),
                    DataValue::Text(promise.version.clone()),
                    DataValue::Integer(u64_to_i64(task.fence)),
                    opt_actor_param(task.locked_by.as_ref()),
                    opt_u64_param(task.lock_expires_at),
                    opt_actor_param(task.settled_by.as_ref()),
                    DataValue::Text(task_status_to_str(task.status).to_owned()),
                    DataValue::Integer(i64::from(task.attempt)),
                    DataValue::Integer(i64::from(task.max_attempts)),
                    retry_policy_param,
                    last_error_text,
                    last_error_blob,
                ],
            ));
        }

        if let Some(parent_id) = promise.parent {
            if promise.status == PromiseStatus::Pending && !promise.detached {
                let block_parent_sql = String::from(
                    "UPDATE durable_tasks SET status = $1 WHERE promise_id = $2 AND status = $3",
                );
                statements.push((
                    block_parent_sql,
                    vec![
                        DataValue::Text(task_status_to_str(TaskStatus::Blocked).to_owned()),
                        promise_id_param(parent_id),
                        DataValue::Text(task_status_to_str(TaskStatus::Locked).to_owned()),
                    ],
                ));
            }
        }

        Self::push_create_expansion_and_audit_statements(
            promise,
            ancestors_to_expand,
            now,
            next_seq,
            &mut statements,
        )?;

        Ok(statements)
    }

    fn push_create_expansion_and_audit_statements(
        promise: &Promise,
        ancestors_to_expand: &[ExpandedAncestor],
        now: u64,
        next_seq: &mut u64,
        statements: &mut Vec<(String, Vec<DataValue>)>,
    ) -> Result<(), PromiseStoreError> {
        if !ancestors_to_expand.is_empty() {
            let expand_sql =
                String::from("UPDATE durable_promises SET deadline = $1 WHERE id = $2");
            let child_id_str = promise.id.to_string();
            for anc in ancestors_to_expand {
                statements.push((
                    expand_sql.clone(),
                    vec![
                        DataValue::Integer(u64_to_i64(promise.deadline)),
                        promise_id_param(anc.id),
                    ],
                ));
                let status_str = promise_status_to_str(anc.status);
                statements.extend(Self::build_audit_insert_statements(
                    next_seq,
                    anc.id,
                    &anc.root_scope,
                    anc.task_id,
                    AuditEventType::DeadlineExpanded,
                    Some(&promise.requester_identity),
                    anc.fence,
                    Some(status_str),
                    status_str,
                    now,
                    &json!({
                        "old_deadline": anc.old_deadline,
                        "new_deadline": promise.deadline,
                        "trigger_child_id": child_id_str,
                    }),
                )?);
            }
        }

        statements.extend(Self::build_audit_insert_statements(
            next_seq,
            promise.id,
            &promise.root_scope,
            promise.task.as_ref().map(|t| t.id),
            AuditEventType::Created,
            Some(&promise.requester_identity),
            promise.task.as_ref().map(|t| t.fence),
            None,
            promise_status_to_str(promise.status),
            now,
            &json!({
                "detached": promise.detached,
                "has_task": promise.task.is_some(),
            }),
        )?);
        Ok(())
    }

    #[allow(clippy::too_many_lines)]
    async fn lock_task_inner(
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

        let guard = self.write_lock.lock().await;
        let now = now_ms(&self.ctx);
        let id = req.payload.promise_id;

        let mut promise = self
            .fetch_promise_by_id(id)
            .await?
            .ok_or(PromiseStoreError::NotFound)?;
        if let ScopeFilter::Enforce(worker_scope) = scope_filter {
            if !scope_matches_filter(promise.scope.as_deref(), worker_scope) {
                return Err(PromiseStoreError::ScopeMismatch);
            }
        }
        let task = promise.task.as_ref().ok_or(PromiseStoreError::NotFound)?;

        if promise.status == PromiseStatus::Pending && now >= promise.deadline {
            let mut woken = Vec::new();
            let mut alerts = Vec::new();
            self.expire_deadline_db(&promise, now, &mut woken, &mut alerts)
                .await?;
            drop(guard);
            self.waiters.wake_ids(&woken);
            self.emit_alerts(alerts);
            return Err(PromiseStoreError::DeadlineExpired);
        }
        if promise.status == PromiseStatus::RejectedTimeout {
            return Err(PromiseStoreError::DeadlineExpired);
        }
        if promise.status.is_terminal() {
            return Err(PromiseStoreError::AlreadySettled(Box::new(promise)));
        }
        if promise.awaiting_trigger {
            if promise.start_at.is_none_or(|scheduled| scheduled > now) {
                return Err(PromiseStoreError::AwaitingTrigger {
                    start_at: promise.start_at,
                });
            }
        } else if let Some(scheduled_start) = promise.start_at {
            if scheduled_start > now {
                return Err(PromiseStoreError::NotReadyYet {
                    start_at: scheduled_start,
                });
            }
        }

        let lock_expired =
            task.locked_by.is_some() && task.lock_expires_at.is_some_and(|exp| now >= exp);
        let initial_status = task.status;
        let initial_owned = task.locked_by.is_some();
        let (effective_status, is_currently_owned) = if lock_expired {
            match initial_status {
                TaskStatus::Locked => {
                    promise = self.expire_lease_db(&promise, now).await?;
                    (TaskStatus::Unlocked, false)
                }
                TaskStatus::Blocked => {
                    promise = self.expire_lease_db(&promise, now).await?;
                    (TaskStatus::Blocked, false)
                }
                other => (other, initial_owned),
            }
        } else {
            (initial_status, initial_owned)
        };

        let target_status = match effective_status {
            TaskStatus::Pending | TaskStatus::Unlocked => TaskStatus::Locked,
            TaskStatus::Blocked => {
                if is_currently_owned || self.has_pending_non_detached_task_child(id).await? {
                    return Err(PromiseStoreError::BlockedByPendingChildren);
                }
                TaskStatus::Blocked
            }
            TaskStatus::Locked => return Err(PromiseStoreError::NotOwner),
            TaskStatus::Fulfilled
            | TaskStatus::Failed
            | TaskStatus::Expired
            | TaskStatus::Cancelled => {
                return Err(PromiseStoreError::AlreadySettled(Box::new(promise)));
            }
        };

        let lock_expires_at = compute_lock_expiry(
            &self.config,
            now,
            req.payload.lease_duration_ms,
            promise.deadline,
        )?;
        self.persist_task_lock_and_audit(
            &mut promise,
            effective_status,
            target_status,
            &req.actor,
            lock_expires_at,
            now,
        )
        .await?;
        Ok(promise)
    }

    async fn persist_task_lock_and_audit(
        &self,
        promise: &mut Promise,
        effective_status: TaskStatus,
        target_status: TaskStatus,
        actor: &ActorPublicKey,
        lock_expires_at: u64,
        now: u64,
    ) -> Result<(), PromiseStoreError> {
        let id = promise.id;
        let (task_id, new_fence) = {
            let task_mut = promise.task.as_mut().ok_or(PromiseStoreError::NotFound)?;
            task_mut.status = target_status;
            task_mut.locked_by = Some(actor.clone());
            task_mut.lock_expires_at = Some(lock_expires_at);
            task_mut.fence = task_mut.fence.saturating_add(1);
            (task_mut.id, task_mut.fence)
        };

        let mut next_seq = self.fetch_max_audit_seq().await?.saturating_add(1);
        let update_sql = String::from(
            "UPDATE durable_tasks \
             SET status = $1, locked_by = $2, lock_expires_at = $3, fence = $4 \
             WHERE promise_id = $5",
        );
        let audit_stmts = Self::build_audit_insert_statements(
            &mut next_seq,
            id,
            &promise.root_scope,
            Some(task_id),
            AuditEventType::Locked,
            Some(actor),
            Some(new_fence),
            Some(task_status_to_str(effective_status)),
            task_status_to_str(target_status),
            now,
            &json!({ "lock_expires_at": lock_expires_at }),
        )?;
        let mut statements = vec![(
            update_sql,
            vec![
                DataValue::Text(task_status_to_str(target_status).to_owned()),
                actor_param(actor),
                DataValue::Integer(u64_to_i64(lock_expires_at)),
                DataValue::Integer(u64_to_i64(new_fence)),
                promise_id_param(id),
            ],
        )];
        statements.extend(audit_stmts);
        if promise.awaiting_trigger {
            promise.awaiting_trigger = false;
            statements.push((
                String::from("UPDATE durable_promises SET awaiting_trigger = 0 WHERE id = $1"),
                vec![promise_id_param(id)],
            ));
        }
        self.query_store
            .execute_batch_statements(&statements)
            .await
            .map_err(map_storage_err)?;
        debug!(
            promise_id = %id,
            status = ?target_status,
            fence = new_fence,
            lock_expires_at,
            "worker locked task"
        );
        Ok(())
    }

    async fn renew_lease_inner(
        &self,
        req: SignedRequest<RenewLeaseRequest>,
    ) -> Result<Promise, PromiseStoreError> {
        req.verify(self.verifier.as_ref())?;
        if req.payload.lease_duration_ms <= 0 {
            return Err(PromiseStoreError::InvalidLeaseDuration);
        }

        let guard = self.write_lock.lock().await;
        let now = now_ms(&self.ctx);
        let id = req.payload.promise_id;

        let mut woken = Vec::new();
        let mut alerts = Vec::new();
        let mut promise = match self
            .validate_active_worker_lock(
                id,
                &req.actor,
                Some(req.payload.fence),
                true,
                now,
                &mut woken,
                &mut alerts,
            )
            .await
        {
            Ok(promise) => promise,
            Err(err) => {
                drop(guard);
                self.waiters.wake_ids(&woken);
                self.emit_alerts(alerts);
                return Err(err);
            }
        };

        let new_exp = compute_lock_expiry(
            &self.config,
            now,
            req.payload.lease_duration_ms,
            promise.deadline,
        )?;
        let (task_id, task_status, fence) = {
            let task = promise.task.as_mut().ok_or(PromiseStoreError::NotLocked)?;
            task.lock_expires_at = Some(new_exp);
            (task.id, task.status, task.fence)
        };

        let mut statements = Vec::with_capacity(2);
        let update_sql =
            String::from("UPDATE durable_tasks SET lock_expires_at = $1 WHERE promise_id = $2");
        statements.push((
            update_sql,
            vec![
                DataValue::Integer(u64_to_i64(new_exp)),
                promise_id_param(id),
            ],
        ));
        if self.config.audit_heartbeats {
            let mut next_seq = self.fetch_max_audit_seq().await?.saturating_add(1);
            let status_str = task_status_to_str(task_status);
            statements.extend(Self::build_audit_insert_statements(
                &mut next_seq,
                id,
                &promise.root_scope,
                Some(task_id),
                AuditEventType::Heartbeated,
                Some(&req.actor),
                Some(fence),
                Some(status_str),
                status_str,
                now,
                &json!({ "lock_expires_at": new_exp }),
            )?);
        }
        self.query_store
            .execute_batch_statements(&statements)
            .await
            .map_err(map_storage_err)?;
        debug!(
            promise_id = %id,
            fence,
            lock_expires_at = new_exp,
            "worker renewed task lease"
        );
        Ok(promise)
    }

    async fn release_lock_inner(
        &self,
        req: SignedRequest<ReleaseLockRequest>,
    ) -> Result<Promise, PromiseStoreError> {
        req.verify(self.verifier.as_ref())?;

        let guard = self.write_lock.lock().await;
        let now = now_ms(&self.ctx);
        let id = req.payload.promise_id;

        let mut woken = Vec::new();
        let mut alerts = Vec::new();
        let mut promise = match self
            .validate_active_worker_lock(
                id,
                &req.actor,
                Some(req.payload.fence),
                true,
                now,
                &mut woken,
                &mut alerts,
            )
            .await
        {
            Ok(promise) => promise,
            Err(err) => {
                drop(guard);
                self.waiters.wake_ids(&woken);
                self.emit_alerts(alerts);
                return Err(err);
            }
        };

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

        let mut next_seq = self.fetch_max_audit_seq().await?.saturating_add(1);
        let update_sql = String::from(
            "UPDATE durable_tasks \
             SET status = $1, locked_by = NULL, lock_expires_at = NULL, fence = $2 \
             WHERE promise_id = $3",
        );
        let audit_stmts = Self::build_audit_insert_statements(
            &mut next_seq,
            id,
            &promise.root_scope,
            Some(task_id),
            AuditEventType::Unlocked,
            Some(&req.actor),
            Some(new_fence),
            Some(task_status_to_str(prior_status)),
            task_status_to_str(new_status),
            now,
            &json!({}),
        )?;
        let mut statements = vec![(
            update_sql,
            vec![
                DataValue::Text(task_status_to_str(new_status).to_owned()),
                DataValue::Integer(u64_to_i64(new_fence)),
                promise_id_param(id),
            ],
        )];
        statements.extend(audit_stmts);
        self.query_store
            .execute_batch_statements(&statements)
            .await
            .map_err(map_storage_err)?;
        debug!(
            promise_id = %id,
            status = ?new_status,
            fence = new_fence,
            "worker released task lock"
        );
        Ok(promise)
    }

    async fn expire_lease_op(&self, id: PromiseId) -> Result<Promise, PromiseStoreError> {
        let guard = self.write_lock.lock().await;
        let now = now_ms(&self.ctx);

        let promise = self
            .fetch_promise_by_id(id)
            .await?
            .ok_or(PromiseStoreError::NotFound)?;

        if promise.status == PromiseStatus::Pending && now >= promise.deadline {
            let mut woken = Vec::new();
            let mut alerts = Vec::new();
            self.expire_deadline_db(&promise, now, &mut woken, &mut alerts)
                .await?;
            drop(guard);
            self.waiters.wake_ids(&woken);
            self.emit_alerts(alerts);
            return Err(PromiseStoreError::DeadlineExpired);
        }
        if promise.status.is_terminal() {
            return Err(PromiseStoreError::AlreadySettled(Box::new(promise)));
        }
        if let Some(scheduled_start) = promise.start_at {
            if scheduled_start > now {
                return Err(PromiseStoreError::NotReadyYet {
                    start_at: scheduled_start,
                });
            }
        }

        let should_expire = promise.task.as_ref().is_some_and(|task| {
            task.locked_by.is_some() && task.lock_expires_at.is_some_and(|exp| now >= exp)
        });
        if should_expire {
            return self.expire_lease_db(&promise, now).await;
        }
        Ok(promise)
    }

    #[allow(clippy::too_many_lines)]
    async fn settle_promise_inner(
        &self,
        req: SignedRequest<SettlePromiseRequest>,
    ) -> Result<Promise, PromiseStoreError> {
        req.verify(self.verifier.as_ref())?;
        validate_result_limit(&self.config, req.payload.result.as_ref())?;

        let guard = self.write_lock.lock().await;
        let now = now_ms(&self.ctx);
        let id = req.payload.promise_id;

        let mut promise = self
            .fetch_promise_by_id(id)
            .await?
            .ok_or(PromiseStoreError::NotFound)?;

        if promise.status.is_terminal() {
            return Err(PromiseStoreError::AlreadySettled(Box::new(promise)));
        }
        if let Some(scheduled_start) = promise.start_at {
            if scheduled_start > now {
                return Err(PromiseStoreError::NotReadyYet {
                    start_at: scheduled_start,
                });
            }
        }
        if now >= promise.deadline {
            let mut woken = Vec::new();
            let mut alerts = Vec::new();
            self.expire_deadline_db(&promise, now, &mut woken, &mut alerts)
                .await?;
            drop(guard);
            self.waiters.wake_ids(&woken);
            self.emit_alerts(alerts);
            return Err(PromiseStoreError::DeadlineExpired);
        }
        if promise.task.is_some() {
            return Err(PromiseStoreError::DirectTasklessSettleForbidden);
        }
        if !matches!(
            req.payload.status,
            PromiseStatus::Resolved | PromiseStatus::RejectedFailed
        ) {
            return Err(PromiseStoreError::InvalidSettlementStatus);
        }
        if promise.version != req.payload.version {
            return Err(PromiseStoreError::VersionMismatch);
        }

        promise.status = req.payload.status;
        promise.settled_by = Some(req.actor);
        promise.result = req.payload.result;

        let (result_text_param, result_blob_param) =
            encode_opt_payload_params(promise.result.as_ref())?;

        let mut next_seq = self.fetch_max_audit_seq().await?.saturating_add(1);
        let mut statements = Vec::with_capacity(5);
        let update_sql = String::from(
            "UPDATE durable_promises \
             SET status = $1, result = $2::jsonb, result_blob = $3, settled_at = $4, settled_by = $5 \
             WHERE id = $6",
        );
        statements.push((
            update_sql,
            vec![
                DataValue::Text(promise_status_to_str(promise.status).to_owned()),
                result_text_param,
                result_blob_param,
                DataValue::Integer(u64_to_i64(now)),
                opt_actor_param(promise.settled_by.as_ref()),
                promise_id_param(id),
            ],
        ));

        if !promise.detached {
            if let Some(parent_id) = promise.parent {
                if let Some(stmt) = self
                    .build_parent_unblock_statement(parent_id, id, now)
                    .await?
                {
                    statements.push(stmt);
                }
            }
        }

        statements.extend(Self::build_audit_insert_statements(
            &mut next_seq,
            id,
            &promise.root_scope,
            None,
            AuditEventType::Settled,
            promise.settled_by.as_ref(),
            None,
            Some("pending"),
            promise_status_to_str(promise.status),
            now,
            &json!({}),
        )?);

        let mut alerts = Vec::new();
        self.push_quarantine_settlement_statements(
            &promise,
            promise.status,
            now,
            &mut next_seq,
            &mut statements,
            &mut alerts,
        )
        .await?;

        self.query_store
            .execute_batch_statements(&statements)
            .await
            .map_err(map_storage_err)?;
        drop(guard);
        self.waiters.wake_ids(&[id]);
        self.emit_alerts(alerts);

        info!(promise_id = %id, status = ?promise.status, "settled taskless promise");
        Ok(promise)
    }

    #[allow(clippy::too_many_lines)]
    async fn settle_task_inner(
        &self,
        req: SignedRequest<SettleTaskRequest>,
    ) -> Result<Promise, PromiseStoreError> {
        req.verify(self.verifier.as_ref())?;
        validate_result_limit(&self.config, req.payload.result.as_ref())?;

        let guard = self.write_lock.lock().await;
        let now = now_ms(&self.ctx);
        let id = req.payload.promise_id;

        let mut woken = Vec::new();
        let mut alerts = Vec::new();
        let mut promise = match self
            .validate_active_worker_lock(
                id,
                &req.actor,
                Some(req.payload.fence),
                false,
                now,
                &mut woken,
                &mut alerts,
            )
            .await
        {
            Ok(promise) => promise,
            Err(err) => {
                drop(guard);
                self.waiters.wake_ids(&woken);
                self.emit_alerts(alerts);
                return Err(err);
            }
        };

        let (task_status, promise_status) = match req.payload.status {
            TaskStatus::Fulfilled => (TaskStatus::Fulfilled, PromiseStatus::Resolved),
            TaskStatus::Failed => (TaskStatus::Failed, PromiseStatus::RejectedFailed),
            _ => return Err(PromiseStoreError::InvalidSettlementStatus),
        };
        if promise.version != req.payload.version {
            return Err(PromiseStoreError::VersionMismatch);
        }

        // Reschedule retryable failures within attempt budget and deadline.
        if req.payload.status == TaskStatus::Failed && req.payload.retryable {
            let retry_candidate = promise.task.as_ref().and_then(|task| {
                if task.attempt < task.max_attempts {
                    task.retry_policy
                        .map(|policy| (task.attempt, task.max_attempts, policy))
                } else {
                    None
                }
            });
            if let Some((attempt, max_attempts, policy)) = retry_candidate {
                let delay_ms = compute_retry_delay_ms(&self.ctx, policy, attempt)?;
                let next_attempt_at = now.saturating_add(delay_ms);
                if next_attempt_at < promise.deadline {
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
                    let (last_error_text, last_error_blob) = encode_opt_payload_params(
                        promise.task.as_ref().and_then(|t| t.last_error.as_ref()),
                    )?;
                    let mut next_seq = self.fetch_max_audit_seq().await?.saturating_add(1);
                    let mut statements = vec![
                        (
                            String::from("UPDATE durable_promises SET start_at = $1 WHERE id = $2"),
                            vec![
                                DataValue::Integer(u64_to_i64(next_attempt_at)),
                                promise_id_param(id),
                            ],
                        ),
                        (
                            String::from(
                                "UPDATE durable_tasks \
                                 SET status = $1, locked_by = NULL, lock_expires_at = NULL, \
                                     fence = $2, attempt = $3, last_error = $4::jsonb, \
                                     last_error_blob = $5 \
                                 WHERE promise_id = $6",
                            ),
                            vec![
                                DataValue::Text(
                                    task_status_to_str(TaskStatus::Unlocked).to_owned(),
                                ),
                                DataValue::Integer(u64_to_i64(new_fence)),
                                DataValue::Integer(i64::from(new_attempt)),
                                last_error_text,
                                last_error_blob,
                                promise_id_param(id),
                            ],
                        ),
                    ];
                    statements.extend(Self::build_audit_insert_statements(
                        &mut next_seq,
                        id,
                        &promise.root_scope,
                        Some(task_id),
                        AuditEventType::RetryScheduled,
                        Some(&req.actor),
                        Some(new_fence),
                        Some("locked"),
                        "unlocked",
                        now,
                        &json!({
                            "attempt": new_attempt,
                            "max_attempts": max_attempts,
                            "next_attempt_at": next_attempt_at,
                            "delay_ms": delay_ms,
                        }),
                    )?);
                    self.query_store
                        .execute_batch_statements(&statements)
                        .await
                        .map_err(map_storage_err)?;
                    drop(guard);
                    info!(
                        promise_id = %id,
                        attempt = new_attempt,
                        max_attempts,
                        next_attempt_at,
                        delay_ms,
                        "scheduled retry for task"
                    );
                    return Ok(promise);
                }
            }
        }

        let task = promise.task.as_mut().ok_or(PromiseStoreError::NotLocked)?;
        task.status = task_status;
        task.locked_by = None;
        task.lock_expires_at = None;
        task.settled_by = Some(req.actor.clone());
        promise.status = promise_status;
        promise.settled_by = Some(req.actor);
        promise.result = req.payload.result;

        let statements = self
            .build_settle_task_statements(&promise, promise_status, task_status, now, &mut alerts)
            .await?;

        self.query_store
            .execute_batch_statements(&statements)
            .await
            .map_err(map_storage_err)?;
        drop(guard);
        self.waiters.wake_ids(&[id]);
        self.emit_alerts(alerts);

        info!(
            promise_id = %id,
            promise_status = ?promise.status,
            task_status = ?task_status,
            "settled task and linked promise"
        );
        Ok(promise)
    }

    async fn build_settle_task_statements(
        &self,
        promise: &Promise,
        promise_status: PromiseStatus,
        task_status: TaskStatus,
        now: u64,
        alerts: &mut Vec<QuarantineAlert>,
    ) -> Result<Vec<(String, Vec<DataValue>)>, PromiseStoreError> {
        let id = promise.id;
        let (result_text_param, result_blob_param) =
            encode_opt_payload_params(promise.result.as_ref())?;

        let mut next_seq = self.fetch_max_audit_seq().await?.saturating_add(1);
        let mut statements = Vec::with_capacity(6);
        let update_promise_sql = String::from(
            "UPDATE durable_promises \
             SET status = $1, result = $2::jsonb, result_blob = $3, settled_at = $4, settled_by = $5 \
             WHERE id = $6",
        );
        statements.push((
            update_promise_sql,
            vec![
                DataValue::Text(promise_status_to_str(promise_status).to_owned()),
                result_text_param,
                result_blob_param,
                DataValue::Integer(u64_to_i64(now)),
                opt_actor_param(promise.settled_by.as_ref()),
                promise_id_param(id),
            ],
        ));
        let update_task_sql = String::from(
            "UPDATE durable_tasks \
             SET status = $1, locked_by = NULL, lock_expires_at = NULL, settled_by = $2 \
             WHERE promise_id = $3",
        );
        statements.push((
            update_task_sql,
            vec![
                DataValue::Text(task_status_to_str(task_status).to_owned()),
                opt_actor_param(promise.settled_by.as_ref()),
                promise_id_param(id),
            ],
        ));

        if !promise.detached {
            if let Some(parent_id) = promise.parent {
                if let Some(stmt) = self
                    .build_parent_unblock_statement(parent_id, id, now)
                    .await?
                {
                    statements.push(stmt);
                }
            }
        }

        statements.extend(Self::build_audit_insert_statements(
            &mut next_seq,
            id,
            &promise.root_scope,
            promise.task.as_ref().map(|t| t.id),
            AuditEventType::Settled,
            promise.settled_by.as_ref(),
            promise.task.as_ref().map(|t| t.fence),
            Some("pending"),
            promise_status_to_str(promise.status),
            now,
            &json!({}),
        )?);

        self.push_quarantine_settlement_statements(
            promise,
            promise_status,
            now,
            &mut next_seq,
            &mut statements,
            alerts,
        )
        .await?;

        Ok(statements)
    }

    async fn authorize_cancel(
        &self,
        promise: &Promise,
        req: &SignedRequest<CancelPromiseRequest>,
        now: u64,
    ) -> Result<(), PromiseStoreError> {
        let is_requester = promise.requester_identity == req.actor;
        let is_root_requester = if let Some(root_id) = promise.root {
            self.fetch_promise_by_id(root_id)
                .await?
                .is_some_and(|root| root.requester_identity == req.actor)
        } else {
            false
        };
        if is_requester || is_root_requester {
            return Ok(());
        }

        let worker_check = promise.task.as_ref().map(|task| {
            let is_owner = task.locked_by.as_ref() == Some(&req.actor);
            let expired = task.lock_expires_at.is_some_and(|exp| now >= exp);
            let active_state = matches!(task.status, TaskStatus::Locked | TaskStatus::Blocked);
            (is_owner, expired, active_state, task.fence)
        });
        match worker_check {
            Some((true, true, _, _)) => {
                self.expire_lease_db(promise, now).await?;
                Err(PromiseStoreError::LeaseExpired)
            }
            Some((true, false, true, current_fence)) => {
                if req.payload.fence != Some(current_fence) {
                    return Err(PromiseStoreError::FenceMismatch);
                }
                Ok(())
            }
            _ => Err(PromiseStoreError::UnauthorizedCancel),
        }
    }

    async fn cancel_inner(
        &self,
        req: SignedRequest<CancelPromiseRequest>,
    ) -> Result<Promise, PromiseStoreError> {
        req.verify(self.verifier.as_ref())?;
        validate_result_limit(&self.config, req.payload.result.as_ref())?;

        let guard = self.write_lock.lock().await;
        let now = now_ms(&self.ctx);
        let id = req.payload.promise_id;

        let target = self
            .fetch_promise_by_id(id)
            .await?
            .ok_or(PromiseStoreError::NotFound)?;

        if target.status.is_terminal() {
            return Err(PromiseStoreError::AlreadySettled(Box::new(target)));
        }
        if now >= target.deadline {
            let mut woken = Vec::new();
            let mut alerts = Vec::new();
            self.expire_deadline_db(&target, now, &mut woken, &mut alerts)
                .await?;
            drop(guard);
            self.waiters.wake_ids(&woken);
            self.emit_alerts(alerts);
            return Err(PromiseStoreError::DeadlineExpired);
        }

        self.authorize_cancel(&target, &req, now).await?;

        // Traverse subtree breadth-first and cancel every still-pending node atomically.
        let mut queue = VecDeque::new();
        queue.push_back(id);
        let mut statements = Vec::new();
        let mut woken = Vec::new();
        let mut cancelled_target = target.clone();

        let (cancel_result_text, cancel_result_blob) =
            encode_opt_payload_params(req.payload.result.as_ref())?;
        let mut next_seq = self.fetch_max_audit_seq().await?.saturating_add(1);

        while let Some(current_id) = queue.pop_front() {
            let children = self.fetch_child_ids(current_id).await?;
            queue.extend(children);
            let Some(mut node) = self.fetch_promise_by_id(current_id).await? else {
                continue;
            };
            if node.status != PromiseStatus::Pending {
                continue;
            }
            node.status = PromiseStatus::RejectedCancelled;
            node.settled_by = Some(req.actor.clone());
            node.result.clone_from(&req.payload.result);
            Self::push_cancel_node_statements(
                &mut node,
                &req.actor,
                &cancel_result_text,
                &cancel_result_blob,
                now,
                &json!({}),
                &mut next_seq,
                &mut statements,
            )?;
            woken.push(current_id);
            if current_id == id {
                cancelled_target = node;
            }
        }

        if !target.detached {
            if let Some(parent_id) = target.parent {
                if let Some(stmt) = self
                    .build_parent_unblock_statement(parent_id, id, now)
                    .await?
                {
                    statements.push(stmt);
                }
            }
        }

        self.query_store
            .execute_batch_statements(&statements)
            .await
            .map_err(map_storage_err)?;
        drop(guard);
        self.waiters.wake_ids(&woken);

        info!(promise_id = %id, "cancelled promise and pending descendants");
        Ok(cancelled_target)
    }

    #[allow(clippy::too_many_arguments)]
    fn push_cancel_node_statements(
        node: &mut Promise,
        settled_by: &ActorPublicKey,
        result_text: &DataValue,
        result_blob: &DataValue,
        now: u64,
        details: &serde_json::Value,
        next_seq: &mut u64,
        statements: &mut Vec<(String, Vec<DataValue>)>,
    ) -> Result<(), PromiseStoreError> {
        let update_promise_sql = String::from(
            "UPDATE durable_promises \
             SET status = $1, result = $2::jsonb, result_blob = $3, settled_at = $4, settled_by = $5 \
             WHERE id = $6",
        );
        statements.push((
            update_promise_sql,
            vec![
                DataValue::Text(promise_status_to_str(PromiseStatus::RejectedCancelled).to_owned()),
                result_text.clone(),
                result_blob.clone(),
                DataValue::Integer(u64_to_i64(now)),
                actor_param(settled_by),
                promise_id_param(node.id),
            ],
        ));
        if let Some(ref mut task) = node.task {
            task.status = TaskStatus::Cancelled;
            task.locked_by = None;
            task.lock_expires_at = None;
            task.settled_by = Some(settled_by.clone());
            task.fence = task.fence.saturating_add(1);
            let update_task_sql = String::from(
                "UPDATE durable_tasks \
                 SET status = $1, locked_by = NULL, lock_expires_at = NULL, fence = $2, settled_by = $3 \
                 WHERE promise_id = $4",
            );
            statements.push((
                update_task_sql,
                vec![
                    DataValue::Text(task_status_to_str(TaskStatus::Cancelled).to_owned()),
                    DataValue::Integer(u64_to_i64(task.fence)),
                    actor_param(settled_by),
                    promise_id_param(node.id),
                ],
            ));
        }
        statements.extend(Self::build_audit_insert_statements(
            next_seq,
            node.id,
            &node.root_scope,
            node.task.as_ref().map(|t| t.id),
            AuditEventType::Cancelled,
            Some(settled_by),
            node.task.as_ref().map(|t| t.fence),
            Some("pending"),
            "rejected_cancelled",
            now,
            details,
        )?);
        statements.push((
            String::from(
                "UPDATE durable_quarantines \
                 SET probe_in_flight = 0, probe_promise_id = NULL, updated_at = $1 \
                 WHERE action_name = $2 AND version = $3 AND scope_key = $4 AND probe_promise_id = $5",
            ),
            vec![
                DataValue::Integer(u64_to_i64(now)),
                DataValue::Text(node.action_name.clone()),
                DataValue::Text(node.version.clone()),
                DataValue::Text(node.root_scope.to_lowercase()),
                promise_id_param(node.id),
            ],
        ));
        Ok(())
    }

    async fn expire_deadline_op(&self, id: PromiseId) -> Result<Promise, PromiseStoreError> {
        let guard = self.write_lock.lock().await;
        let now = now_ms(&self.ctx);

        let promise = self
            .fetch_promise_by_id(id)
            .await?
            .ok_or(PromiseStoreError::NotFound)?;

        if promise.status.is_terminal() {
            return Err(PromiseStoreError::AlreadySettled(Box::new(promise)));
        }
        if let Some(scheduled_start) = promise.start_at {
            if scheduled_start > now {
                return Err(PromiseStoreError::NotReadyYet {
                    start_at: scheduled_start,
                });
            }
        }

        let mut woken = Vec::new();
        let mut alerts = Vec::new();
        let result = if now >= promise.deadline {
            self.expire_deadline_db(&promise, now, &mut woken, &mut alerts)
                .await?
        } else {
            promise
        };
        drop(guard);
        self.waiters.wake_ids(&woken);
        self.emit_alerts(alerts);
        Ok(result)
    }

    async fn update_document_inner(
        &self,
        req: SignedRequest<UpdateDocumentRequest>,
    ) -> Result<Promise, PromiseStoreError> {
        req.verify(self.verifier.as_ref())?;

        let guard = self.write_lock.lock().await;
        let now = now_ms(&self.ctx);
        let id = req.payload.promise_id;

        let mut promise = self
            .fetch_promise_by_id(id)
            .await?
            .ok_or(PromiseStoreError::NotFound)?;

        if promise.status.is_terminal() {
            return Err(PromiseStoreError::AlreadySettled(Box::new(promise)));
        }
        if let Some(scheduled_start) = promise.start_at {
            if scheduled_start > now {
                return Err(PromiseStoreError::NotReadyYet {
                    start_at: scheduled_start,
                });
            }
        }

        let expected_task_fence =
            authorize_document_update(&promise, &req.actor, req.payload.expected_fence)?;

        if now >= promise.deadline {
            let mut woken = Vec::new();
            let mut alerts = Vec::new();
            self.expire_deadline_db(&promise, now, &mut woken, &mut alerts)
                .await?;
            drop(guard);
            self.waiters.wake_ids(&woken);
            self.emit_alerts(alerts);
            return Err(PromiseStoreError::DeadlineExpired);
        }

        if let Some(task) = promise.task.as_ref() {
            if task.lock_expires_at.is_some_and(|exp| now >= exp) {
                self.expire_lease_db(&promise, now).await?;
                return Err(PromiseStoreError::LeaseExpired);
            }
            if expected_task_fence != Some(task.fence) {
                return Err(PromiseStoreError::FenceMismatch);
            }
        }

        if promise.document_version != req.payload.expected_document_version {
            return Err(PromiseStoreError::DocumentVersionConflict {
                expected: req.payload.expected_document_version,
                actual: promise.document_version,
            });
        }

        let (normalized_doc, doc_blob, doc_meta_json) =
            validate_and_normalize_document(req.payload.document, &self.config)?;

        let next_version = promise.document_version.saturating_add(1);
        let content_hash = document_content_hash_hex(&normalized_doc);
        let mut next_seq = self.fetch_max_audit_seq().await?.saturating_add(1);
        let update_sql = String::from(
            "UPDATE durable_promises \
             SET document_blob = $1, document_metadata = $2::jsonb, document_version = $3 \
             WHERE id = $4 AND status = 'pending' AND document_version = $5",
        );
        let audit_stmts = Self::build_audit_insert_statements(
            &mut next_seq,
            id,
            &promise.root_scope,
            promise.task.as_ref().map(|t| t.id),
            AuditEventType::DocumentUpdated,
            Some(&req.actor),
            promise.task.as_ref().map(|t| t.fence),
            Some("pending"),
            "pending",
            now,
            &json!({
                "document_version": next_version,
                "content_hash": content_hash,
            }),
        )?;
        let mut statements = vec![(
            update_sql,
            vec![
                opt_blob_param(doc_blob.as_deref()),
                opt_text_param(doc_meta_json),
                DataValue::Integer(u64_to_i64(next_version)),
                promise_id_param(id),
                DataValue::Integer(u64_to_i64(req.payload.expected_document_version)),
            ],
        )];
        statements.extend(audit_stmts);
        self.query_store
            .execute_batch_statements(&statements)
            .await
            .map_err(map_storage_err)?;

        promise.document = normalized_doc;
        promise.document_version = next_version;
        drop(guard);
        debug!(
            promise_id = %id,
            document_version = promise.document_version,
            "updated promise document"
        );
        Ok(promise)
    }

    async fn list_audit_events_inner(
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

        let mut sql = String::from(
            "SELECT seq, event_id, promise_id, root_scope, task_id, event_type, \
             actor_identity, fence, from_status, to_status, occurred_at, details \
             FROM durable_promise_audit_events",
        );
        let mut clauses: Vec<String> = Vec::with_capacity(3);
        let mut params: Vec<DataValue> = Vec::with_capacity(4);
        let mut next_param = 1usize;

        if let Some(promise_id) = query.promise_id {
            clauses.push(format!("promise_id = ${next_param}"));
            next_param += 1;
            params.push(promise_id_param(promise_id));
        }
        if let Some(root_scope) = query.root_scope {
            clauses.push(format!("root_scope = ${next_param}"));
            next_param += 1;
            params.push(DataValue::Text(root_scope.to_lowercase()));
        }
        if let Some(after_seq) = query.after_seq {
            clauses.push(format!("seq > ${next_param}"));
            next_param += 1;
            params.push(DataValue::Integer(u64_to_i64(after_seq)));
        }

        if !clauses.is_empty() {
            sql.push_str(" WHERE ");
            sql.push_str(&clauses.join(" AND "));
        }
        let _ = write!(sql, " ORDER BY seq ASC LIMIT ${next_param}");
        let fetch_limit = effective_limit.saturating_add(1);
        params.push(DataValue::Integer(
            i64::try_from(fetch_limit).unwrap_or(i64::MAX),
        ));

        let rows = self
            .query_store
            .query(&sql, &params)
            .await
            .map_err(map_storage_err)?
            .collect_all()
            .await
            .map_err(map_storage_err)?;

        let mut events: Vec<PromiseAuditEvent> = rows
            .iter()
            .map(decode_audit_event_row)
            .collect::<Result<Vec<_>, _>>()?;

        let has_more = events.len() > effective_limit;
        if has_more {
            events.truncate(effective_limit);
        }
        let next_after_seq = if has_more {
            events.last().map(|ev| ev.seq)
        } else {
            None
        };
        Ok(AuditEventPage {
            events,
            next_after_seq,
        })
    }

    async fn fetch_schedule_by_id(
        &self,
        id: ScheduleId,
    ) -> Result<Option<Schedule>, PromiseStoreError> {
        let sql = format!("{SELECT_SCHEDULE_COLUMNS} WHERE id = $1");
        let rows = self
            .query_store
            .query(&sql, &[schedule_id_param(id)])
            .await
            .map_err(map_storage_err)?
            .collect_all()
            .await
            .map_err(map_storage_err)?;
        rows.first().map(decode_schedule_row).transpose()
    }

    async fn fetch_schedule_by_name(
        &self,
        unique_name: &str,
    ) -> Result<Option<Schedule>, PromiseStoreError> {
        let sql = format!("{SELECT_SCHEDULE_COLUMNS} WHERE unique_name = $1");
        let rows = self
            .query_store
            .query(&sql, &[DataValue::Text(unique_name.to_owned())])
            .await
            .map_err(map_storage_err)?
            .collect_all()
            .await
            .map_err(map_storage_err)?;
        rows.first().map(decode_schedule_row).transpose()
    }

    #[allow(clippy::too_many_lines)]
    async fn create_schedule_inner(
        &self,
        req: SignedRequest<CreateScheduleRequest>,
    ) -> Result<CreateScheduleOutcome, PromiseStoreError> {
        req.verify(self.verifier.as_ref())?;
        let (normalized_name, cron, normalized_ancestry_group_id) =
            validate_schedule_request(&self.config, self.name_limits, &req.payload)?;
        let data_hash = req.payload.data.compute_blake3_hash()?;
        let schedule_id = ScheduleId::from_unique_name(&normalized_name);

        let guard = self.write_lock.lock().await;
        let now = now_ms(&self.ctx);

        if let Some(existing) = self.fetch_schedule_by_name(&normalized_name).await? {
            if matches_idempotent_schedule(
                &existing,
                &req.actor,
                &req.payload,
                data_hash,
                normalized_ancestry_group_id.as_deref(),
            ) {
                return Ok(CreateScheduleOutcome::Existing(existing));
            }
            return Err(PromiseStoreError::ParameterConflict);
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
            unique_name: normalized_name,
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

        let (data_text, data_blob) = schedule.data.encode_for_storage()?;
        let metadata_json = serialize_metadata(&schedule.metadata)?;
        let misfire_json = serialize_misfire_policy(schedule.misfire_policy)?;
        let retry_policy_param = opt_retry_policy_param(schedule.retry_policy)?;
        let quarantine_policy_param = opt_quarantine_policy_param(schedule.quarantine_policy)?;
        let calendar_param = opt_calendar_param(schedule.calendar.as_ref())?;
        let insert_sql = String::from(
            "INSERT INTO durable_schedules (\
                id, unique_name, cron, timezone, action_name, version, \
                data, data_blob, data_hash, metadata, promise_timeout_ms, \
                overlap_policy, misfire_policy, status, next_run_at, \
                last_run_at, last_promise_id, requester_identity, created_at, updated_at, \
                retry_policy, quarantine_policy, ancestry_group_id, \
                calendar_json, holiday_policy\
            ) VALUES (\
                $1, $2, $3, $4, $5, $6, \
                $7::jsonb, $8, $9, $10::jsonb, $11, \
                $12, $13::jsonb, $14, $15, \
                $16, $17, $18, $19, $20, $21::jsonb, $22::jsonb, $23, $24::jsonb, $25\
            )",
        );
        let statements = vec![(
            insert_sql,
            vec![
                schedule_id_param(schedule.id),
                DataValue::Text(schedule.unique_name.clone()),
                DataValue::Text(schedule.cron.clone()),
                DataValue::Text(schedule.timezone.clone()),
                DataValue::Text(schedule.action_name.clone()),
                DataValue::Text(schedule.version.clone()),
                DataValue::Text(data_text),
                opt_blob_param(data_blob.as_deref()),
                DataValue::Text(hex::encode(schedule.data_hash)),
                DataValue::Text(metadata_json),
                DataValue::Integer(u64_to_i64(schedule.promise_timeout_ms)),
                DataValue::Text(schedule.overlap_policy.as_str().to_owned()),
                DataValue::Text(misfire_json),
                DataValue::Text(schedule.status.as_str().to_owned()),
                opt_u64_param(schedule.next_run_at),
                opt_u64_param(schedule.last_run_at),
                opt_promise_id_param(schedule.last_promise_id),
                actor_param(&schedule.requester_identity),
                DataValue::Integer(u64_to_i64(schedule.created_at)),
                DataValue::Integer(u64_to_i64(schedule.updated_at)),
                retry_policy_param,
                quarantine_policy_param,
                opt_text_param(schedule.ancestry_group_id.clone()),
                calendar_param,
                DataValue::Text(schedule.holiday_policy.as_str().to_owned()),
            ],
        )];
        self.query_store
            .execute_batch_statements(&statements)
            .await
            .map_err(map_storage_err)?;
        drop(guard);
        Ok(CreateScheduleOutcome::Created(schedule))
    }

    async fn pause_schedule_inner(
        &self,
        req: SignedRequest<PauseScheduleRequest>,
    ) -> Result<Schedule, PromiseStoreError> {
        req.verify(self.verifier.as_ref())?;
        let guard = self.write_lock.lock().await;
        let now = now_ms(&self.ctx);
        let id = req.payload.schedule_id;

        let mut schedule = self
            .fetch_schedule_by_id(id)
            .await?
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
            return Ok(schedule);
        }

        schedule.status = ScheduleStatus::Paused;
        schedule.next_run_at = None;
        schedule.updated_at = now;
        let statements = vec![(
            String::from(
                "UPDATE durable_schedules SET status = $1, next_run_at = NULL, updated_at = $2 WHERE id = $3",
            ),
            vec![
                DataValue::Text(schedule.status.as_str().to_owned()),
                DataValue::Integer(u64_to_i64(now)),
                schedule_id_param(id),
            ],
        )];
        self.query_store
            .execute_batch_statements(&statements)
            .await
            .map_err(map_storage_err)?;
        drop(guard);
        Ok(schedule)
    }

    async fn resume_schedule_inner(
        &self,
        req: SignedRequest<ResumeScheduleRequest>,
    ) -> Result<Schedule, PromiseStoreError> {
        req.verify(self.verifier.as_ref())?;
        let guard = self.write_lock.lock().await;
        let now = now_ms(&self.ctx);
        let id = req.payload.schedule_id;

        let mut schedule = self
            .fetch_schedule_by_id(id)
            .await?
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
        let statements = vec![(
            String::from(
                "UPDATE durable_schedules SET status = $1, next_run_at = $2, updated_at = $3 WHERE id = $4",
            ),
            vec![
                DataValue::Text(schedule.status.as_str().to_owned()),
                DataValue::Integer(u64_to_i64(next_run_at)),
                DataValue::Integer(u64_to_i64(now)),
                schedule_id_param(id),
            ],
        )];
        self.query_store
            .execute_batch_statements(&statements)
            .await
            .map_err(map_storage_err)?;
        drop(guard);
        Ok(schedule)
    }

    async fn delete_schedule_inner(
        &self,
        req: SignedRequest<DeleteScheduleRequest>,
    ) -> Result<Schedule, PromiseStoreError> {
        req.verify(self.verifier.as_ref())?;
        let guard = self.write_lock.lock().await;
        let now = now_ms(&self.ctx);
        let id = req.payload.schedule_id;

        let mut schedule = self
            .fetch_schedule_by_id(id)
            .await?
            .ok_or(PromiseStoreError::ScheduleNotFound(id))?;
        if schedule.requester_identity != req.actor {
            return Err(PromiseStoreError::UnauthorizedScheduleAction);
        }
        if schedule.status == ScheduleStatus::Deleted {
            return Ok(schedule);
        }

        schedule.status = ScheduleStatus::Deleted;
        schedule.next_run_at = None;
        schedule.updated_at = now;
        let statements = vec![(
            String::from(
                "UPDATE durable_schedules SET status = $1, next_run_at = NULL, updated_at = $2 WHERE id = $3",
            ),
            vec![
                DataValue::Text(schedule.status.as_str().to_owned()),
                DataValue::Integer(u64_to_i64(now)),
                schedule_id_param(id),
            ],
        )];
        self.query_store
            .execute_batch_statements(&statements)
            .await
            .map_err(map_storage_err)?;
        drop(guard);
        Ok(schedule)
    }

    async fn list_schedules_inner(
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

        let mut sql = String::from(SELECT_SCHEDULE_COLUMNS);
        let mut clauses = Vec::new();
        let mut params = Vec::new();
        let mut next_param = 1usize;

        if let Some(status) = query.status {
            clauses.push(format!("status = ${next_param}"));
            next_param += 1;
            params.push(DataValue::Text(status.as_str().to_owned()));
        }
        if let Some(after_name) = query.after_name {
            clauses.push(format!("unique_name > ${next_param}"));
            next_param += 1;
            params.push(DataValue::Text(after_name.to_lowercase()));
        }
        if !clauses.is_empty() {
            sql.push_str(" WHERE ");
            sql.push_str(&clauses.join(" AND "));
        }
        let _ = write!(sql, " ORDER BY unique_name ASC LIMIT ${next_param}");
        let fetch_limit = effective_limit.saturating_add(1);
        params.push(DataValue::Integer(
            i64::try_from(fetch_limit).unwrap_or(i64::MAX),
        ));

        let rows = self
            .query_store
            .query(&sql, &params)
            .await
            .map_err(map_storage_err)?
            .collect_all()
            .await
            .map_err(map_storage_err)?;

        let mut schedules: Vec<Schedule> = rows
            .iter()
            .map(decode_schedule_row)
            .collect::<Result<Vec<_>, _>>()?;

        let has_more = schedules.len() > effective_limit;
        if has_more {
            schedules.truncate(effective_limit);
        }
        let next_after_name = if has_more {
            schedules.last().map(|sched| sched.unique_name.clone())
        } else {
            None
        };
        Ok(SchedulePage {
            schedules,
            next_after_name,
        })
    }

    async fn cancel_subtree_internal(
        &self,
        root_id: PromiseId,
        settled_by: &ActorPublicKey,
        now: u64,
        details: &serde_json::Value,
        woken: &mut Vec<PromiseId>,
    ) -> Result<(), PromiseStoreError> {
        let mut queue = VecDeque::new();
        queue.push_back(root_id);
        let mut statements = Vec::new();
        let mut next_seq = self.fetch_max_audit_seq().await?.saturating_add(1);

        while let Some(current_id) = queue.pop_front() {
            let children = self.fetch_child_ids(current_id).await?;
            queue.extend(children);
            let Some(mut node) = self.fetch_promise_by_id(current_id).await? else {
                continue;
            };
            if node.status != PromiseStatus::Pending {
                continue;
            }
            node.status = PromiseStatus::RejectedCancelled;
            node.settled_by = Some(settled_by.clone());
            node.result = None;
            Self::push_cancel_node_statements(
                &mut node,
                settled_by,
                &DataValue::Null,
                &DataValue::Null,
                now,
                details,
                &mut next_seq,
                &mut statements,
            )?;
            woken.push(current_id);
        }

        if !statements.is_empty() {
            self.query_store
                .execute_batch_statements(&statements)
                .await
                .map_err(map_storage_err)?;
        }
        Ok(())
    }

    async fn spawn_scheduled_task_db(
        &self,
        schedule: &Schedule,
        fire_ts: u64,
        now: u64,
    ) -> Result<(PromiseId, bool), PromiseStoreError> {
        let raw_name = format!("sched-{}-{fire_ts}", schedule.unique_name);
        let parsed = PromiseName::parse(&raw_name, self.name_limits)?;
        let unique_name = parsed.as_str().to_owned();
        let promise_id = parsed.promise_id();

        if let Some(existing) = self.fetch_promise_by_name(&unique_name).await? {
            return Ok((existing.id, false));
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
            unique_name,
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
            quarantine_policy: schedule
                .quarantine_policy
                .or(self.config.default_quarantine_policy),
            ancestry_group_id: schedule.ancestry_group_id.clone(),
            awaiting_trigger: false,
            trigger_payload: None,
            triggered_at: None,
            scope: None,
        };

        let metadata_json = serialize_metadata(&promise.metadata)?;
        let (data_text, data_blob) = promise.data.encode_for_storage()?;
        let mut next_seq = self.fetch_max_audit_seq().await?.saturating_add(1);
        let statements = Self::build_scheduled_task_statements(
            &promise,
            &data_text,
            data_blob.as_deref(),
            &metadata_json,
            schedule.id,
            fire_ts,
            now,
            &mut next_seq,
        )?;
        self.query_store
            .execute_batch_statements(&statements)
            .await
            .map_err(map_storage_err)?;
        Ok((promise_id, true))
    }

    #[allow(clippy::too_many_arguments)]
    fn build_scheduled_task_statements(
        promise: &Promise,
        data_text: &str,
        data_blob: Option<&[u8]>,
        metadata_json: &str,
        schedule_id: ScheduleId,
        fire_ts: u64,
        now: u64,
        next_seq: &mut u64,
    ) -> Result<Vec<(String, Vec<DataValue>)>, PromiseStoreError> {
        let task_ref = promise.task.as_ref().ok_or(PromiseStoreError::NotFound)?;
        let quarantine_policy_param = opt_quarantine_policy_param(promise.quarantine_policy)?;
        let retry_policy_param = opt_retry_policy_param(task_ref.retry_policy)?;
        let mut stmts = vec![
            (
                String::from(
                    "INSERT INTO durable_promises (\
                        id, unique_name, root_scope, root_id, parent_id, detached, \
                        action_name, version, data, data_blob, data_hash, metadata, \
                        requester_identity, settled_by, result, result_blob, start_at, deadline, status, \
                        created_at, settled_at, document_blob, document_metadata, document_version, \
                        quarantine_policy, ancestry_group_id\
                    ) VALUES (\
                        $1, $2, $3, $4, $5, $6, $7, $8, $9::jsonb, $10, $11, $12::jsonb, \
                        $13, $14, $15::jsonb, $16, $17, $18, $19, $20, $21, $22, $23::jsonb, $24, $25::jsonb, $26\
                    )",
                ),
                vec![
                    promise_id_param(promise.id),
                    DataValue::Text(promise.unique_name.clone()),
                    DataValue::Text(promise.root_scope.clone()),
                    DataValue::Null,
                    DataValue::Null,
                    DataValue::Integer(0),
                    DataValue::Text(promise.action_name.clone()),
                    DataValue::Text(promise.version.clone()),
                    DataValue::Text(data_text.to_owned()),
                    opt_blob_param(data_blob),
                    DataValue::Text(hex::encode(promise.data_hash)),
                    DataValue::Text(metadata_json.to_owned()),
                    actor_param(&promise.requester_identity),
                    DataValue::Null,
                    DataValue::Null,
                    DataValue::Null,
                    DataValue::Null,
                    DataValue::Integer(u64_to_i64(promise.deadline)),
                    DataValue::Text(promise_status_to_str(promise.status).to_owned()),
                    DataValue::Integer(u64_to_i64(now)),
                    DataValue::Null,
                    DataValue::Null,
                    DataValue::Null,
                    DataValue::Integer(0),
                    quarantine_policy_param,
                    opt_text_param(promise.ancestry_group_id.clone()),
                ],
            ),
            (
                String::from(
                    "INSERT INTO durable_tasks (\
                        promise_id, task_id, task_name, action_name, version, \
                        fence, locked_by, lock_expires_at, settled_by, status, \
                        attempt, max_attempts, retry_policy, last_error, last_error_blob\
                    ) VALUES (\
                        $1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13::jsonb, $14::jsonb, $15\
                    )",
                ),
                vec![
                    promise_id_param(promise.id),
                    task_id_param(task_ref.id),
                    DataValue::Text(task_ref.task_name.clone()),
                    DataValue::Text(promise.action_name.clone()),
                    DataValue::Text(promise.version.clone()),
                    DataValue::Integer(0),
                    DataValue::Null,
                    DataValue::Null,
                    DataValue::Null,
                    DataValue::Text(task_status_to_str(TaskStatus::Pending).to_owned()),
                    DataValue::Integer(i64::from(task_ref.attempt)),
                    DataValue::Integer(i64::from(task_ref.max_attempts)),
                    retry_policy_param,
                    DataValue::Null,
                    DataValue::Null,
                ],
            ),
        ];
        stmts.extend(Self::build_audit_insert_statements(
            next_seq,
            promise.id,
            &promise.root_scope,
            Some(task_ref.id),
            AuditEventType::Created,
            Some(&promise.requester_identity),
            Some(0),
            None,
            promise_status_to_str(promise.status),
            now,
            &json!({
                "detached": false,
                "has_task": true,
                "schedule_id": schedule_id.to_string(),
                "fire_ts": fire_ts,
            }),
        )?);
        Ok(stmts)
    }

    async fn tick_schedules_inner(&self) -> Result<TickSchedulesReport, PromiseStoreError> {
        let guard = self.write_lock.lock().await;
        let now = now_ms(&self.ctx);
        let mut report = TickSchedulesReport::default();
        let mut woken = Vec::new();

        let due_sql = format!(
            "{SELECT_SCHEDULE_COLUMNS} \
             WHERE status = 'active' AND next_run_at IS NOT NULL AND next_run_at <= $1 \
             ORDER BY next_run_at ASC, id ASC"
        );
        let due_rows = self
            .query_store
            .query(&due_sql, &[DataValue::Integer(u64_to_i64(now))])
            .await
            .map_err(map_storage_err)?
            .collect_all()
            .await
            .map_err(map_storage_err)?;
        let due_schedules: Vec<Schedule> = due_rows
            .iter()
            .map(decode_schedule_row)
            .collect::<Result<Vec<_>, _>>()?;

        let mut alerts = Vec::new();
        for sched in due_schedules {
            self.process_due_schedule_db(sched, now, &mut report, &mut woken, &mut alerts)
                .await?;
        }

        self.populate_ready_and_next_wake_db(now, &mut report)
            .await?;

        drop(guard);
        self.waiters.wake_ids(&woken);
        self.emit_alerts(alerts);
        Ok(report)
    }

    async fn process_due_schedule_db(
        &self,
        mut sched: Schedule,
        now: u64,
        report: &mut TickSchedulesReport,
        woken: &mut Vec<PromiseId>,
        alerts: &mut Vec<QuarantineAlert>,
    ) -> Result<(), PromiseStoreError> {
        let Some(first_due) = sched.next_run_at else {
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
            if !self
                .apply_overlap_db(&sched, fire_ts, now, report, woken, alerts)
                .await?
            {
                break;
            }
            let (promise_id, created) = self.spawn_scheduled_task_db(&sched, fire_ts, now).await?;
            if created {
                report.fired_promise_ids.push(promise_id);
            }
            sched.last_run_at = Some(fire_ts);
            sched.last_promise_id = Some(promise_id);
        }

        sched.next_run_at = next_future;
        sched.updated_at = now;
        let update_stmt = vec![(
            String::from(
                "UPDATE durable_schedules \
                 SET next_run_at = $1, last_run_at = $2, last_promise_id = $3, updated_at = $4 \
                 WHERE id = $5",
            ),
            vec![
                opt_u64_param(sched.next_run_at),
                opt_u64_param(sched.last_run_at),
                opt_promise_id_param(sched.last_promise_id),
                DataValue::Integer(u64_to_i64(now)),
                schedule_id_param(sched.id),
            ],
        )];
        self.query_store
            .execute_batch_statements(&update_stmt)
            .await
            .map_err(map_storage_err)?;
        Ok(())
    }

    async fn apply_overlap_db(
        &self,
        sched: &Schedule,
        fire_ts: u64,
        now: u64,
        report: &mut TickSchedulesReport,
        woken: &mut Vec<PromiseId>,
        alerts: &mut Vec<QuarantineAlert>,
    ) -> Result<bool, PromiseStoreError> {
        let Some(last_id) = sched.last_promise_id else {
            return Ok(true);
        };
        let Some(last_promise) = self.fetch_promise_by_id(last_id).await? else {
            return Ok(true);
        };
        if last_promise.status != PromiseStatus::Pending {
            return Ok(true);
        }
        if now >= last_promise.deadline {
            self.expire_deadline_db(&last_promise, now, woken, alerts)
                .await?;
            return Ok(true);
        }
        match sched.overlap_policy {
            OverlapPolicy::Skip => {
                report.skipped_schedule_ids.push(sched.id);
                Ok(false)
            }
            OverlapPolicy::Allow => Ok(true),
            OverlapPolicy::CancelPrevious => {
                let cancel_details = json!({
                    "schedule_id": sched.id.to_string(),
                    "fire_ts": fire_ts,
                    "reason": "overlap_cancel_previous",
                });
                self.cancel_subtree_internal(
                    last_id,
                    &sched.requester_identity,
                    now,
                    &cancel_details,
                    woken,
                )
                .await?;
                report.cancelled_promise_ids.push(last_id);
                Ok(true)
            }
        }
    }

    async fn populate_ready_and_next_wake_db(
        &self,
        now: u64,
        report: &mut TickSchedulesReport,
    ) -> Result<(), PromiseStoreError> {
        let ready_sql = "\
            SELECT p.id \
            FROM durable_promises p \
            INNER JOIN durable_tasks t ON t.promise_id = p.id \
            WHERE p.status = 'pending' \
              AND t.status IN ('pending', 'unlocked') \
              AND p.start_at IS NOT NULL \
              AND p.start_at <= $1 \
              AND p.deadline > $2 \
            ORDER BY p.start_at ASC, p.id ASC";
        let ready_rows = self
            .query_store
            .query(
                ready_sql,
                &[
                    DataValue::Integer(u64_to_i64(now)),
                    DataValue::Integer(u64_to_i64(now)),
                ],
            )
            .await
            .map_err(map_storage_err)?
            .collect_all()
            .await
            .map_err(map_storage_err)?;
        for row in &ready_rows {
            let raw = row.get::<String>(0).map_err(map_storage_err)?;
            report.ready_delayed_promises.push(decode_promise_id(&raw)?);
        }

        let min_sched_rows = self
            .query_store
            .query(
                "SELECT MIN(next_run_at) FROM durable_schedules \
                 WHERE status = 'active' AND next_run_at IS NOT NULL AND next_run_at > $1",
                &[DataValue::Integer(u64_to_i64(now))],
            )
            .await
            .map_err(map_storage_err)?
            .collect_all()
            .await
            .map_err(map_storage_err)?;
        let min_sched = min_sched_rows
            .first()
            .and_then(|row| row.get::<Option<i64>>(0).transpose())
            .transpose()
            .map_err(map_storage_err)?
            .map(i64_to_u64);

        let min_delayed_rows = self
            .query_store
            .query(
                "SELECT MIN(p.start_at) \
                 FROM durable_promises p \
                 INNER JOIN durable_tasks t ON t.promise_id = p.id \
                 WHERE p.status = 'pending' AND p.start_at IS NOT NULL AND p.start_at > $1",
                &[DataValue::Integer(u64_to_i64(now))],
            )
            .await
            .map_err(map_storage_err)?
            .collect_all()
            .await
            .map_err(map_storage_err)?;
        let min_delayed = min_delayed_rows
            .first()
            .and_then(|row| row.get::<Option<i64>>(0).transpose())
            .transpose()
            .map_err(map_storage_err)?
            .map(i64_to_u64);

        report.next_wake_at = match (min_sched, min_delayed) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (Some(a), None) | (None, Some(a)) => Some(a),
            (None, None) => None,
        };
        Ok(())
    }
}

impl<Q: QueryStore + 'static> PromiseStore for PostgresPromiseStore<Q> {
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
            .await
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
            .await
        })
    }

    fn wait_settled(&self, id: PromiseId) -> PromiseFuture<'_, Promise> {
        Box::pin(async move {
            loop {
                let seq_before = self.waiters.current_seq();
                let Some(promise) = self.fetch_promise_by_id(id).await? else {
                    return Err(PromiseStoreError::NotFound);
                };
                if promise.status.is_terminal() {
                    return Ok(promise);
                }
                self.waiters.wait_for_change(id, seq_before).await?;
            }
        })
    }

    fn get_by_name<'a>(&'a self, unique_name: &'a str) -> PromiseFuture<'a, Option<Promise>> {
        Box::pin(async move {
            let normalized = unique_name.to_lowercase();
            self.fetch_promise_by_name(&normalized).await
        })
    }

    fn get_by_id(&self, id: PromiseId) -> PromiseFuture<'_, Option<Promise>> {
        Box::pin(async move { self.fetch_promise_by_id(id).await })
    }

    fn lock_task(&self, req: SignedRequest<LockTaskRequest>) -> PromiseFuture<'_, Promise> {
        Box::pin(async move { self.lock_task_inner(req, ScopeFilter::Unfiltered).await })
    }

    fn renew_lease(&self, req: SignedRequest<RenewLeaseRequest>) -> PromiseFuture<'_, Promise> {
        Box::pin(async move { self.renew_lease_inner(req).await })
    }

    fn release_lock(&self, req: SignedRequest<ReleaseLockRequest>) -> PromiseFuture<'_, Promise> {
        Box::pin(async move { self.release_lock_inner(req).await })
    }

    fn expire_lease(&self, id: PromiseId) -> PromiseFuture<'_, Promise> {
        Box::pin(async move { self.expire_lease_op(id).await })
    }

    fn settle_promise(
        &self,
        req: SignedRequest<SettlePromiseRequest>,
    ) -> PromiseFuture<'_, Promise> {
        Box::pin(async move { self.settle_promise_inner(req).await })
    }

    fn settle_task(&self, req: SignedRequest<SettleTaskRequest>) -> PromiseFuture<'_, Promise> {
        Box::pin(async move { self.settle_task_inner(req).await })
    }

    fn cancel(&self, req: SignedRequest<CancelPromiseRequest>) -> PromiseFuture<'_, Promise> {
        Box::pin(async move { self.cancel_inner(req).await })
    }

    fn expire_deadline(&self, id: PromiseId) -> PromiseFuture<'_, Promise> {
        Box::pin(async move { self.expire_deadline_op(id).await })
    }

    fn update_document(
        &self,
        req: SignedRequest<UpdateDocumentRequest>,
    ) -> PromiseFuture<'_, Promise> {
        Box::pin(async move { self.update_document_inner(req).await })
    }

    fn list_audit_events(&self, query: AuditEventQuery) -> PromiseFuture<'_, AuditEventPage> {
        Box::pin(async move { self.list_audit_events_inner(query).await })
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
            let now = now_ms(&self.ctx);
            let mut params = Vec::with_capacity(2 + capabilities.len().saturating_mul(2));
            params.push(DataValue::Integer(u64_to_i64(now)));
            params.push(DataValue::Integer(u64_to_i64(now)));
            let mut cap_clauses = Vec::with_capacity(capabilities.len());
            let mut next_param = 3usize;
            for (action_name, version) in capabilities {
                let action_idx = next_param;
                let version_idx = next_param + 1;
                next_param += 2;
                cap_clauses.push(format!(
                    "(t.action_name = ${action_idx} AND t.version = ${version_idx})"
                ));
                params.push(DataValue::Text(action_name));
                params.push(DataValue::Text(version));
            }
            let sql = format!(
                "{SELECT_PROMISE_COLUMNS} \
                 WHERE p.status = 'pending' \
                   AND t.status IN ('pending', 'unlocked') \
                   AND p.deadline > $1 \
                   AND ((p.awaiting_trigger = 0 AND (p.start_at IS NULL OR p.start_at <= $2)) \
                     OR (p.awaiting_trigger = 1 AND p.start_at IS NOT NULL AND p.start_at <= $2)) \
                   AND ({}) \
                 ORDER BY p.created_at ASC, p.id ASC \
                 LIMIT 1",
                cap_clauses.join(" OR ")
            );
            let rows = self
                .query_store
                .query(&sql, &params)
                .await
                .map_err(map_storage_err)?
                .collect_all()
                .await
                .map_err(map_storage_err)?;
            rows.first().map(decode_promise_row).transpose()
        })
    }

    fn create_schedule(
        &self,
        req: SignedRequest<CreateScheduleRequest>,
    ) -> PromiseFuture<'_, CreateScheduleOutcome> {
        Box::pin(async move { self.create_schedule_inner(req).await })
    }

    fn get_schedule_by_id(&self, id: ScheduleId) -> PromiseFuture<'_, Option<Schedule>> {
        Box::pin(async move { self.fetch_schedule_by_id(id).await })
    }

    fn get_schedule_by_name<'a>(
        &'a self,
        unique_name: &'a str,
    ) -> PromiseFuture<'a, Option<Schedule>> {
        Box::pin(async move {
            let normalized = unique_name.to_lowercase();
            self.fetch_schedule_by_name(&normalized).await
        })
    }

    fn pause_schedule(
        &self,
        req: SignedRequest<PauseScheduleRequest>,
    ) -> PromiseFuture<'_, Schedule> {
        Box::pin(async move { self.pause_schedule_inner(req).await })
    }

    fn resume_schedule(
        &self,
        req: SignedRequest<ResumeScheduleRequest>,
    ) -> PromiseFuture<'_, Schedule> {
        Box::pin(async move { self.resume_schedule_inner(req).await })
    }

    fn delete_schedule(
        &self,
        req: SignedRequest<DeleteScheduleRequest>,
    ) -> PromiseFuture<'_, Schedule> {
        Box::pin(async move { self.delete_schedule_inner(req).await })
    }

    fn list_schedules(&self, query: ScheduleListQuery) -> PromiseFuture<'_, SchedulePage> {
        Box::pin(async move { self.list_schedules_inner(query).await })
    }

    fn tick_schedules(&self) -> PromiseFuture<'_, TickSchedulesReport> {
        Box::pin(async move { self.tick_schedules_inner().await })
    }

    fn get_quarantine<'a>(
        &'a self,
        action_name: &'a str,
        version: &'a str,
        scope_key: &'a str,
    ) -> PromiseFuture<'a, Option<QuarantineRecord>> {
        Box::pin(async move { self.fetch_quarantine(action_name, version, scope_key).await })
    }

    fn list_quarantines(&self, query: QuarantineListQuery) -> PromiseFuture<'_, QuarantinePage> {
        Box::pin(async move {
            let validated = validate_quarantine_list_query(&self.config, &query)?;
            if validated.effective_limit == 0 {
                return Ok(QuarantinePage {
                    records: Vec::new(),
                    next_cursor: None,
                });
            }

            let mut sql = String::from(SELECT_QUARANTINE_COLUMNS);
            let mut clauses = Vec::new();
            let mut params = Vec::new();

            if let Some(status) = validated.status {
                params.push(DataValue::Text(status.to_owned()));
                clauses.push(format!("status = ${}", params.len()));
            }
            if let Some(ref action_name) = validated.action_name {
                params.push(DataValue::Text(action_name.clone()));
                clauses.push(format!("action_name = ${}", params.len()));
            }
            if let Some(ref scope_key) = validated.scope_key {
                params.push(DataValue::Text(scope_key.clone()));
                clauses.push(format!("scope_key = ${}", params.len()));
            }
            if let Some((ref c_action, ref c_version, ref c_scope)) = validated.cursor {
                params.push(DataValue::Text(c_action.clone()));
                let a_idx = params.len();
                params.push(DataValue::Text(c_version.clone()));
                let v_idx = params.len();
                params.push(DataValue::Text(c_scope.clone()));
                let s_idx = params.len();
                clauses.push(format!(
                    "(action_name > ${a_idx} OR (action_name = ${a_idx} AND (version > ${v_idx} OR (version = ${v_idx} AND scope_key > ${s_idx}))))"
                ));
            }
            if !clauses.is_empty() {
                sql.push_str(" WHERE ");
                sql.push_str(&clauses.join(" AND "));
            }
            let fetch_limit = validated.effective_limit.saturating_add(1);
            params.push(DataValue::Integer(
                i64::try_from(fetch_limit).unwrap_or(i64::MAX),
            ));
            let _ = write!(
                sql,
                " ORDER BY action_name ASC, version ASC, scope_key ASC LIMIT ${}",
                params.len()
            );

            let rows = self
                .query_store
                .query(&sql, &params)
                .await
                .map_err(map_storage_err)?
                .collect_all()
                .await
                .map_err(map_storage_err)?;
            let has_more = rows.len() > validated.effective_limit;
            let page_rows = if has_more {
                &rows[..validated.effective_limit]
            } else {
                &rows[..]
            };
            let records = page_rows
                .iter()
                .map(decode_quarantine_row)
                .collect::<Result<Vec<_>, _>>()?;
            let next_cursor = if has_more {
                records.last().map(|record| {
                    encode_quarantine_page_cursor(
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
            let guard = self.write_lock.lock().await;
            let now = now_ms(&self.ctx);
            let Some(mut record) = self
                .fetch_quarantine(
                    &req.payload.action_name,
                    &req.payload.version,
                    &req.payload.scope_key,
                )
                .await?
            else {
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

            let stmt = Self::build_upsert_quarantine_statement(&record)?;
            self.query_store
                .execute_batch_statements(&[stmt])
                .await
                .map_err(map_storage_err)?;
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
            drop(guard);
            self.alert_sink.on_alert(alert);
            Ok(Some(record))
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
            self.fetch_ancestry_snapshot(&normalized, exclude_promise_id)
                .await
        })
    }

    fn trigger_promise(
        &self,
        req: SignedRequest<TriggerPromiseRequest>,
    ) -> PromiseFuture<'_, TriggerOutcome> {
        Box::pin(async move { self.trigger_promise_inner(req).await })
    }

    fn get_operational_metrics(
        &self,
        query: OperationalMetricsQuery,
    ) -> PromiseFuture<'_, OperationalMetrics> {
        Box::pin(async move { self.get_operational_metrics_inner(&query).await })
    }

    fn list_dead_letters(&self, query: DeadLetterQuery) -> PromiseFuture<'_, DeadLetterPage> {
        Box::pin(async move { self.list_dead_letters_inner(&query).await })
    }

    fn list_promises_page(
        &self,
        filter: PromiseStreamFilter,
        cursor: Option<String>,
    ) -> PromiseFuture<'_, PromisePage> {
        Box::pin(async move {
            self.list_promises_page_inner(&filter, cursor.as_deref())
                .await
        })
    }

    fn list_audit_page(
        &self,
        filter: AuditStreamFilter,
        after_seq: Option<u64>,
    ) -> PromiseFuture<'_, AuditEventPage> {
        Box::pin(async move { self.list_audit_page_inner(&filter, after_seq).await })
    }

    fn delete_audit_logs(&self, filter: AuditDeleteFilter) -> PromiseFuture<'_, u64> {
        Box::pin(async move { self.delete_audit_logs_inner(filter).await })
    }

    fn poll_pending_task_scoped<'a>(
        &'a self,
        capabilities: &'a [(String, String)],
        worker_scope: Option<&'a str>,
    ) -> PromiseFuture<'a, Option<Promise>> {
        Box::pin(async move {
            self.poll_pending_task_scoped_inner(capabilities, worker_scope)
                .await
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
            let Some(promise) = self.fetch_promise_by_id(id).await? else {
                return Ok(None);
            };
            if !scope_matches_filter(promise.scope.as_deref(), worker_scope) {
                return Err(PromiseStoreError::ScopeMismatch);
            }
            Ok(Some(promise))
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
            let Some(promise) = self.fetch_promise_by_name(&normalized).await? else {
                return Ok(None);
            };
            if !scope_matches_filter(promise.scope.as_deref(), worker_scope) {
                return Err(PromiseStoreError::ScopeMismatch);
            }
            Ok(Some(promise))
        })
    }

    fn lock_task_scoped<'a>(
        &'a self,
        req: SignedRequest<LockTaskRequest>,
        worker_scope: Option<&'a str>,
    ) -> PromiseFuture<'a, Promise> {
        Box::pin(async move {
            self.lock_task_inner(req, ScopeFilter::Enforce(worker_scope))
                .await
        })
    }

    fn create_approval_request(&self, req: ApprovalRequest) -> PromiseFuture<'_, ApprovalRequest> {
        Box::pin(async move { self.create_approval_request_inner(req).await })
    }

    fn delete_pending_approval_request<'a>(
        &'a self,
        approval_id: &'a str,
    ) -> PromiseFuture<'a, bool> {
        Box::pin(async move {
            let _guard = self.write_lock.lock().await;
            let deleted = self
                .query_store
                .execute(
                    "DELETE FROM durable_approvals WHERE approval_id = $1 AND status = 'pending'",
                    &[DataValue::Text(approval_id.to_owned())],
                )
                .await
                .map_err(map_storage_err)?;
            Ok(deleted > 0)
        })
    }

    fn get_approval_request<'a>(
        &'a self,
        approval_id: &'a str,
    ) -> PromiseFuture<'a, Option<ApprovalRequest>> {
        Box::pin(async move { self.fetch_approval_by_id(approval_id).await })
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
                .await
        })
    }

    fn consume_approval(&self, req: ConsumeApprovalRequest) -> PromiseFuture<'_, ApprovalRequest> {
        Box::pin(async move { self.consume_approval_inner(req).await })
    }

    fn record_guard_audit(&self, entry: GuardAuditEntry) -> PromiseFuture<'_, GuardAuditEntry> {
        Box::pin(async move { self.record_guard_audit_inner(entry).await })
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
                .await
        })
    }

    fn list_guard_audit_entries(&self) -> PromiseFuture<'_, Vec<GuardAuditEntry>> {
        Box::pin(async move { self.list_guard_audit_entries_inner().await })
    }
}

impl<Q: QueryStore + 'static> PostgresPromiseStore<Q> {
    #[allow(clippy::too_many_lines)]
    async fn trigger_promise_inner(
        &self,
        req: SignedRequest<TriggerPromiseRequest>,
    ) -> Result<TriggerOutcome, PromiseStoreError> {
        req.verify(self.verifier.as_ref())?;
        if let Some(ref payload) = req.payload.trigger_payload {
            if payload.encoded_byte_len() > self.config.max_data_bytes {
                return Err(PromiseStoreError::LimitExceeded);
            }
        }

        let guard = self.write_lock.lock().await;
        let now = now_ms(&self.ctx);
        let mut promise = match &req.payload.target {
            TriggerTarget::ById(id) => self.fetch_promise_by_id(*id).await?,
            TriggerTarget::ByName(name) => {
                let normalized = name.to_lowercase();
                self.fetch_promise_by_name(&normalized).await?
            }
        }
        .ok_or(PromiseStoreError::NotFound)?;

        if promise.status.is_terminal() {
            return Err(PromiseStoreError::AlreadySettled(Box::new(promise)));
        }
        if now >= promise.deadline {
            let mut woken = Vec::new();
            let mut alerts = Vec::new();
            self.expire_deadline_db(&promise, now, &mut woken, &mut alerts)
                .await?;
            drop(guard);
            self.waiters.wake_ids(&woken);
            self.emit_alerts(alerts);
            return Err(PromiseStoreError::DeadlineExpired);
        }
        if promise
            .task
            .as_ref()
            .is_some_and(|t| matches!(t.status, TaskStatus::Locked | TaskStatus::Blocked))
        {
            return Err(PromiseStoreError::NotAwaitingTrigger);
        }

        if promise.awaiting_trigger {
            let has_payload = req.payload.trigger_payload.is_some();
            let (payload_text, payload_blob) =
                encode_opt_payload_params(req.payload.trigger_payload.as_ref())?;
            let mut next_seq = self.fetch_max_audit_seq().await?.saturating_add(1);
            let update_sql = String::from(
                "UPDATE durable_promises \
                 SET awaiting_trigger = 0, trigger_payload = $1::jsonb, trigger_payload_blob = $2, triggered_at = $3 \
                 WHERE id = $4",
            );
            let audit_stmts = Self::build_audit_insert_statements(
                &mut next_seq,
                promise.id,
                &promise.root_scope,
                promise.task.as_ref().map(|t| t.id),
                AuditEventType::PromiseTriggered,
                Some(&req.actor),
                promise.task.as_ref().map(|t| t.fence),
                Some("pending"),
                "pending",
                now,
                &json!({
                    "triggered_at": now,
                    "idempotency_key": req.payload.idempotency_key,
                    "has_payload": has_payload,
                }),
            )?;
            let mut statements = vec![(
                update_sql,
                vec![
                    payload_text,
                    payload_blob,
                    DataValue::Integer(u64_to_i64(now)),
                    promise_id_param(promise.id),
                ],
            )];
            statements.extend(audit_stmts);
            self.query_store
                .execute_batch_statements(&statements)
                .await
                .map_err(map_storage_err)?;
            promise.awaiting_trigger = false;
            promise.trigger_payload = req.payload.trigger_payload;
            promise.triggered_at = Some(now);
            return Ok(TriggerOutcome::Triggered(promise));
        }

        if promise.triggered_at.is_some() {
            if promise.trigger_payload == req.payload.trigger_payload {
                return Ok(TriggerOutcome::AlreadyTriggered(promise));
            }
            return Err(PromiseStoreError::ParameterConflict);
        }

        Err(PromiseStoreError::NotAwaitingTrigger)
    }

    #[allow(clippy::too_many_lines)]
    async fn get_operational_metrics_inner(
        &self,
        query: &OperationalMetricsQuery,
    ) -> Result<OperationalMetrics, PromiseStoreError> {
        let bounds = query.time_filter.resolve_bounds()?;
        let root_scope_filter = query.root_scope.as_deref().map(str::to_lowercase);
        let ancestry_filter = query.ancestry_group_id.as_deref().map(str::to_lowercase);

        // Query 1: overall status counts.
        let mut count_params = Vec::new();
        let (pending_cond, terminal_cond) = if let Some((start_ms, end_ms)) = bounds {
            count_params.push(DataValue::Integer(u64_to_i64(start_ms)));
            count_params.push(DataValue::Integer(u64_to_i64(end_ms)));
            (
                "AND p.created_at >= $1 AND p.created_at < $2",
                "AND p.settled_at IS NOT NULL AND p.settled_at >= $1 AND p.settled_at < $2",
            )
        } else {
            ("", "")
        };

        let mut where_clauses: Vec<String> = Vec::new();
        if let Some(ref action) = query.action_name {
            count_params.push(DataValue::Text(action.clone()));
            where_clauses.push(format!("p.action_name = ${}", count_params.len()));
        }
        if let Some(ref scope) = root_scope_filter {
            count_params.push(DataValue::Text(scope.clone()));
            where_clauses.push(format!("p.root_scope = ${}", count_params.len()));
        }
        if let Some(ref group_id) = ancestry_filter {
            count_params.push(DataValue::Text(group_id.clone()));
            where_clauses.push(format!("p.ancestry_group_id = ${}", count_params.len()));
        }
        let where_sql = if where_clauses.is_empty() {
            String::new()
        } else {
            format!("WHERE {}", where_clauses.join(" AND "))
        };

        let counts_sql = format!(
            "SELECT \
                COALESCE(SUM(CASE WHEN p.status = 'pending' {pending_cond} THEN 1 ELSE 0 END), 0)::bigint, \
                COALESCE(SUM(CASE WHEN p.status = 'pending' AND p.awaiting_trigger = 1 {pending_cond} THEN 1 ELSE 0 END), 0)::bigint, \
                COALESCE(SUM(CASE WHEN p.status = 'pending' AND t.status IN ('locked', 'blocked') {pending_cond} THEN 1 ELSE 0 END), 0)::bigint, \
                COALESCE(SUM(CASE WHEN p.status = 'resolved' {terminal_cond} THEN 1 ELSE 0 END), 0)::bigint, \
                COALESCE(SUM(CASE WHEN p.status = 'rejected_failed' {terminal_cond} THEN 1 ELSE 0 END), 0)::bigint, \
                COALESCE(SUM(CASE WHEN p.status = 'rejected_timeout' {terminal_cond} THEN 1 ELSE 0 END), 0)::bigint, \
                COALESCE(SUM(CASE WHEN p.status = 'rejected_cancelled' {terminal_cond} THEN 1 ELSE 0 END), 0)::bigint \
             FROM durable_promises p \
             LEFT JOIN durable_tasks t ON t.promise_id = p.id \
             {where_sql}"
        );
        let count_rows = self
            .query_store
            .query(&counts_sql, &count_params)
            .await
            .map_err(map_storage_err)?
            .collect_all()
            .await
            .map_err(map_storage_err)?;

        let mut metrics = OperationalMetrics::default();
        if let Some(row) = count_rows.first() {
            metrics.pending = i64_to_u64(row.get::<i64>(0).map_err(map_storage_err)?);
            metrics.awaiting_trigger = i64_to_u64(row.get::<i64>(1).map_err(map_storage_err)?);
            metrics.locked = i64_to_u64(row.get::<i64>(2).map_err(map_storage_err)?);
            metrics.resolved = i64_to_u64(row.get::<i64>(3).map_err(map_storage_err)?);
            metrics.rejected_failed = i64_to_u64(row.get::<i64>(4).map_err(map_storage_err)?);
            metrics.rejected_timeout = i64_to_u64(row.get::<i64>(5).map_err(map_storage_err)?);
            metrics.rejected_cancelled = i64_to_u64(row.get::<i64>(6).map_err(map_storage_err)?);
        }
        metrics.total_dead_letters = metrics
            .rejected_failed
            .saturating_add(metrics.rejected_timeout);

        // Query 2: per-action terminal failure breakdown.
        let mut action_clauses: Vec<String> = vec![String::from(
            "p.status IN ('rejected_failed', 'rejected_timeout', 'rejected_cancelled')",
        )];
        let mut action_params: Vec<DataValue> = Vec::new();
        if let Some((start_ms, end_ms)) = bounds {
            action_clauses.push(String::from("p.settled_at IS NOT NULL"));
            action_params.push(DataValue::Integer(u64_to_i64(start_ms)));
            action_clauses.push(format!("p.settled_at >= ${}", action_params.len()));
            action_params.push(DataValue::Integer(u64_to_i64(end_ms)));
            action_clauses.push(format!("p.settled_at < ${}", action_params.len()));
        }
        if let Some(ref action) = query.action_name {
            action_params.push(DataValue::Text(action.clone()));
            action_clauses.push(format!("p.action_name = ${}", action_params.len()));
        }
        if let Some(ref scope) = root_scope_filter {
            action_params.push(DataValue::Text(scope.clone()));
            action_clauses.push(format!("p.root_scope = ${}", action_params.len()));
        }
        if let Some(ref group_id) = ancestry_filter {
            action_params.push(DataValue::Text(group_id.clone()));
            action_clauses.push(format!("p.ancestry_group_id = ${}", action_params.len()));
        }
        let action_sql = format!(
            "SELECT \
                p.action_name, \
                COALESCE(SUM(CASE WHEN p.status = 'rejected_failed' THEN 1 ELSE 0 END), 0)::bigint, \
                COALESCE(SUM(CASE WHEN p.status = 'rejected_timeout' THEN 1 ELSE 0 END), 0)::bigint, \
                COALESCE(SUM(CASE WHEN p.status = 'rejected_cancelled' THEN 1 ELSE 0 END), 0)::bigint \
             FROM durable_promises p \
             WHERE {} \
             GROUP BY p.action_name \
             ORDER BY p.action_name ASC",
            action_clauses.join(" AND ")
        );
        let action_rows = self
            .query_store
            .query(&action_sql, &action_params)
            .await
            .map_err(map_storage_err)?
            .collect_all()
            .await
            .map_err(map_storage_err)?;
        for row in &action_rows {
            metrics.by_action.push(ActionFailureCount {
                action_name: row.get::<String>(0).map_err(map_storage_err)?,
                failed: i64_to_u64(row.get::<i64>(1).map_err(map_storage_err)?),
                timeout: i64_to_u64(row.get::<i64>(2).map_err(map_storage_err)?),
                cancelled: i64_to_u64(row.get::<i64>(3).map_err(map_storage_err)?),
            });
        }

        // Query 3: live active quarantines filtered by action_name and root_scope.
        let mut q_clauses: Vec<String> = vec![String::from("status = 'quarantined'")];
        let mut q_params: Vec<DataValue> = Vec::new();
        if let Some(ref action) = query.action_name {
            q_params.push(DataValue::Text(action.clone()));
            q_clauses.push(format!("action_name = ${}", q_params.len()));
        }
        if let Some(ref scope) = root_scope_filter {
            q_params.push(DataValue::Text(scope.clone()));
            q_clauses.push(format!("scope_key = ${}", q_params.len()));
        }
        let q_sql = format!(
            "SELECT COUNT(*)::bigint FROM durable_quarantines WHERE {}",
            q_clauses.join(" AND ")
        );
        let q_rows = self
            .query_store
            .query(&q_sql, &q_params)
            .await
            .map_err(map_storage_err)?
            .collect_all()
            .await
            .map_err(map_storage_err)?;
        if let Some(row) = q_rows.first() {
            metrics.active_quarantines = i64_to_u64(row.get::<i64>(0).map_err(map_storage_err)?);
        }

        Ok(metrics)
    }

    #[allow(clippy::too_many_lines)]
    async fn list_dead_letters_inner(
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
        let statuses = dead_letter_statuses(query);
        if effective_limit == 0 || statuses.is_empty() {
            return Ok(DeadLetterPage::default());
        }

        let root_scope_filter = query.root_scope.as_deref().map(str::to_lowercase);
        let ancestry_filter = query.ancestry_group_id.as_deref().map(str::to_lowercase);

        let mut clauses: Vec<String> = Vec::new();
        let mut params: Vec<DataValue> = Vec::new();
        let mut status_placeholders = Vec::with_capacity(statuses.len());
        for status in statuses {
            params.push(DataValue::Text(status.to_owned()));
            status_placeholders.push(format!("${}", params.len()));
        }
        clauses.push(format!("p.status IN ({})", status_placeholders.join(", ")));
        clauses.push(String::from("p.settled_at IS NOT NULL"));

        if let Some((start_ms, end_ms)) = bounds {
            params.push(DataValue::Integer(u64_to_i64(start_ms)));
            clauses.push(format!("p.settled_at >= ${}", params.len()));
            params.push(DataValue::Integer(u64_to_i64(end_ms)));
            clauses.push(format!("p.settled_at < ${}", params.len()));
        }
        if let Some(ref action) = query.action_name {
            params.push(DataValue::Text(action.clone()));
            clauses.push(format!("p.action_name = ${}", params.len()));
        }
        if let Some(ref scope) = root_scope_filter {
            params.push(DataValue::Text(scope.clone()));
            clauses.push(format!("p.root_scope = ${}", params.len()));
        }
        if let Some(ref group_id) = ancestry_filter {
            params.push(DataValue::Text(group_id.clone()));
            clauses.push(format!("p.ancestry_group_id = ${}", params.len()));
        }
        if let Some((c_settled_at, ref c_id)) = cursor {
            params.push(DataValue::Integer(u64_to_i64(c_settled_at)));
            let ts_idx = params.len();
            params.push(DataValue::Text(c_id.clone()));
            let id_idx = params.len();
            clauses.push(format!(
                "(p.settled_at < ${ts_idx} OR (p.settled_at = ${ts_idx} AND p.id < ${id_idx}))"
            ));
        }

        let fetch_limit = effective_limit.saturating_add(1);
        params.push(DataValue::Integer(u64_to_i64(fetch_limit as u64)));
        let limit_idx = params.len();

        let sql = format!(
            "{SELECT_DEAD_LETTER_COLUMNS} \
             WHERE {} \
             ORDER BY p.settled_at DESC NULLS LAST, p.id DESC \
             LIMIT ${limit_idx}",
            clauses.join(" AND ")
        );
        let rows = self
            .query_store
            .query(&sql, &params)
            .await
            .map_err(map_storage_err)?
            .collect_all()
            .await
            .map_err(map_storage_err)?;

        let has_more = rows.len() > effective_limit;
        let page_rows = if has_more {
            &rows[..effective_limit]
        } else {
            &rows[..]
        };

        let mut items = Vec::with_capacity(page_rows.len());
        let mut last_settled_at = None;
        for row in page_rows {
            items.push(decode_promise_row(row)?);
            last_settled_at = Some(i64_to_u64(row.get::<i64>(41).map_err(map_storage_err)?));
        }

        let next_cursor = if has_more {
            match (last_settled_at, items.last()) {
                (Some(settled_at), Some(promise)) => {
                    Some(encode_dead_letter_cursor(settled_at, promise.id))
                }
                _ => None,
            }
        } else {
            None
        };

        Ok(DeadLetterPage { items, next_cursor })
    }

    async fn list_promises_page_inner(
        &self,
        filter: &PromiseStreamFilter,
        cursor: Option<&str>,
    ) -> Result<PromisePage, PromiseStoreError> {
        let validated = validate_promise_stream_filter(&self.config, filter, cursor)?;
        if validated.effective_limit == 0 {
            return Ok(PromisePage::default());
        }

        let mut clauses: Vec<String> = Vec::new();
        let mut params: Vec<DataValue> = Vec::new();

        if let Some((start_ms, end_ms)) = validated.bounds {
            params.push(DataValue::Integer(u64_to_i64(start_ms)));
            clauses.push(format!("p.created_at >= ${}", params.len()));
            params.push(DataValue::Integer(u64_to_i64(end_ms)));
            clauses.push(format!("p.created_at < ${}", params.len()));
        }
        if let Some(status) = validated.status {
            params.push(DataValue::Text(status.to_owned()));
            clauses.push(format!("p.status = ${}", params.len()));
        }
        if let Some(ref action) = validated.action_name {
            params.push(DataValue::Text(action.clone()));
            clauses.push(format!("p.action_name = ${}", params.len()));
        }
        if let Some(ref scope) = validated.root_scope {
            params.push(DataValue::Text(scope.clone()));
            clauses.push(format!("p.root_scope = ${}", params.len()));
        }
        if let Some(ref group_id) = validated.ancestry_group_id {
            params.push(DataValue::Text(group_id.clone()));
            clauses.push(format!("p.ancestry_group_id = ${}", params.len()));
        }
        if let Some((c_created_at, ref c_id)) = validated.cursor {
            params.push(DataValue::Integer(u64_to_i64(c_created_at)));
            let ts_idx = params.len();
            params.push(DataValue::Text(c_id.clone()));
            let id_idx = params.len();
            clauses.push(format!(
                "(p.created_at > ${ts_idx} OR (p.created_at = ${ts_idx} AND p.id > ${id_idx}))"
            ));
        }

        let fetch_limit = validated.effective_limit.saturating_add(1);
        params.push(DataValue::Integer(u64_to_i64(fetch_limit as u64)));
        let limit_idx = params.len();

        let mut sql = String::from(SELECT_PROMISE_PAGE_COLUMNS);
        if !clauses.is_empty() {
            sql.push_str(" WHERE ");
            sql.push_str(&clauses.join(" AND "));
        }
        let _ = write!(
            sql,
            " ORDER BY p.created_at ASC, p.id ASC LIMIT ${limit_idx}"
        );

        let rows = self
            .query_store
            .query(&sql, &params)
            .await
            .map_err(map_storage_err)?
            .collect_all()
            .await
            .map_err(map_storage_err)?;

        let has_more = rows.len() > validated.effective_limit;
        let page_rows = if has_more {
            &rows[..validated.effective_limit]
        } else {
            &rows[..]
        };

        let mut items = Vec::with_capacity(page_rows.len());
        let mut last_created_at = None;
        for row in page_rows {
            items.push(decode_promise_row(row)?);
            last_created_at = Some(i64_to_u64(row.get::<i64>(41).map_err(map_storage_err)?));
        }

        let next_cursor = if has_more {
            match (last_created_at, items.last()) {
                (Some(created_at), Some(promise)) => {
                    Some(encode_promise_stream_cursor(created_at, promise.id))
                }
                _ => None,
            }
        } else {
            None
        };

        Ok(PromisePage { items, next_cursor })
    }

    async fn list_audit_page_inner(
        &self,
        filter: &AuditStreamFilter,
        after_seq: Option<u64>,
    ) -> Result<AuditEventPage, PromiseStoreError> {
        let validated = validate_audit_stream_filter(&self.config, filter)?;
        if validated.effective_limit == 0 {
            return Ok(AuditEventPage {
                events: Vec::new(),
                next_after_seq: None,
            });
        }

        let mut sql = if validated.ancestry_group_id.is_some() {
            String::from(
                "SELECT a.seq, a.event_id, a.promise_id, a.root_scope, a.task_id, a.event_type, \
                 a.actor_identity, a.fence, a.from_status, a.to_status, a.occurred_at, a.details \
                 FROM durable_promise_audit_events a \
                 INNER JOIN durable_promises p ON p.id = a.promise_id",
            )
        } else {
            String::from(
                "SELECT a.seq, a.event_id, a.promise_id, a.root_scope, a.task_id, a.event_type, \
                 a.actor_identity, a.fence, a.from_status, a.to_status, a.occurred_at, a.details \
                 FROM durable_promise_audit_events a",
            )
        };

        let mut clauses: Vec<String> = Vec::new();
        let mut params: Vec<DataValue> = Vec::new();

        if let Some(after) = after_seq {
            params.push(DataValue::Integer(u64_to_i64(after)));
            clauses.push(format!("a.seq > ${}", params.len()));
        }
        if let Some(promise_id) = validated.promise_id {
            params.push(promise_id_param(promise_id));
            clauses.push(format!("a.promise_id = ${}", params.len()));
        }
        if let Some(ref scope) = validated.root_scope {
            params.push(DataValue::Text(scope.clone()));
            clauses.push(format!("a.root_scope = ${}", params.len()));
        }
        if let Some(ref group_id) = validated.ancestry_group_id {
            params.push(DataValue::Text(group_id.clone()));
            clauses.push(format!("p.ancestry_group_id = ${}", params.len()));
        }
        if let Some(event_type) = validated.event_type {
            params.push(DataValue::Text(event_type.to_owned()));
            clauses.push(format!("a.event_type = ${}", params.len()));
        }
        if let Some((start_ms, end_ms)) = validated.bounds {
            params.push(DataValue::Integer(u64_to_i64(start_ms)));
            clauses.push(format!("a.occurred_at >= ${}", params.len()));
            params.push(DataValue::Integer(u64_to_i64(end_ms)));
            clauses.push(format!("a.occurred_at < ${}", params.len()));
        }

        if !clauses.is_empty() {
            sql.push_str(" WHERE ");
            sql.push_str(&clauses.join(" AND "));
        }
        let fetch_limit = validated.effective_limit.saturating_add(1);
        params.push(DataValue::Integer(
            i64::try_from(fetch_limit).unwrap_or(i64::MAX),
        ));
        let _ = write!(sql, " ORDER BY a.seq ASC LIMIT ${}", params.len());

        let rows = self
            .query_store
            .query(&sql, &params)
            .await
            .map_err(map_storage_err)?
            .collect_all()
            .await
            .map_err(map_storage_err)?;

        let mut events: Vec<PromiseAuditEvent> = rows
            .iter()
            .map(decode_audit_event_row)
            .collect::<Result<Vec<_>, _>>()?;

        let has_more = events.len() > validated.effective_limit;
        if has_more {
            events.truncate(validated.effective_limit);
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

    #[allow(clippy::too_many_lines)]
    async fn delete_audit_logs_inner(
        &self,
        filter: AuditDeleteFilter,
    ) -> Result<u64, PromiseStoreError> {
        let _guard = self.write_lock.lock().await;
        match filter {
            AuditDeleteFilter::All => self
                .query_store
                .execute("DELETE FROM durable_promise_audit_events", &[])
                .await
                .map_err(map_storage_err),
            AuditDeleteFilter::ByIds(ids) => {
                let chunks = chunk_audit_delete_ids(&ids, self.config.audit_delete_batch_size);
                if chunks.is_empty() {
                    return Ok(0);
                }
                if chunks.len() == 1 {
                    let chunk = &chunks[0];
                    let placeholders: Vec<String> =
                        (1..=chunk.len()).map(|idx| format!("${idx}")).collect();
                    let sql = format!(
                        "DELETE FROM durable_promise_audit_events WHERE event_id IN ({})",
                        placeholders.join(", ")
                    );
                    let params: Vec<DataValue> = chunk
                        .iter()
                        .map(|id| DataValue::Text(id.to_string()))
                        .collect();
                    return self
                        .query_store
                        .execute(&sql, &params)
                        .await
                        .map_err(map_storage_err);
                }
                let mut total_deleted: u64 = 0;
                let mut statements: Vec<(String, Vec<DataValue>)> =
                    Vec::with_capacity(chunks.len());
                for chunk in chunks {
                    let placeholders: Vec<String> =
                        (1..=chunk.len()).map(|idx| format!("${idx}")).collect();
                    let joined = placeholders.join(", ");
                    let params: Vec<DataValue> = chunk
                        .iter()
                        .map(|id| DataValue::Text(id.to_string()))
                        .collect();
                    let count_sql = format!(
                        "SELECT COUNT(*)::bigint FROM durable_promise_audit_events WHERE event_id IN ({joined})"
                    );
                    let count_rows = self
                        .query_store
                        .query(&count_sql, &params)
                        .await
                        .map_err(map_storage_err)?
                        .collect_all()
                        .await
                        .map_err(map_storage_err)?;
                    if let Some(row) = count_rows.first() {
                        let count = i64_to_u64(row.get::<i64>(0).map_err(map_storage_err)?);
                        total_deleted = total_deleted.saturating_add(count);
                    }
                    let delete_sql = format!(
                        "DELETE FROM durable_promise_audit_events WHERE event_id IN ({joined})"
                    );
                    statements.push((delete_sql, params));
                }
                self.query_store
                    .execute_batch_statements(&statements)
                    .await
                    .map_err(map_storage_err)?;
                Ok(total_deleted)
            }
            AuditDeleteFilter::Matching(stream_filter) => {
                let validated = validate_audit_stream_filter(&self.config, &stream_filter)?;
                let mut clauses: Vec<String> = Vec::new();
                let mut params: Vec<DataValue> = Vec::new();

                if let Some(promise_id) = validated.promise_id {
                    params.push(promise_id_param(promise_id));
                    clauses.push(format!("promise_id = ${}", params.len()));
                }
                if let Some(ref scope) = validated.root_scope {
                    params.push(DataValue::Text(scope.clone()));
                    clauses.push(format!("root_scope = ${}", params.len()));
                }
                if let Some(ref group_id) = validated.ancestry_group_id {
                    params.push(DataValue::Text(group_id.clone()));
                    clauses.push(format!(
                        "promise_id IN (SELECT id FROM durable_promises WHERE ancestry_group_id = ${})",
                        params.len()
                    ));
                }
                if let Some(event_type) = validated.event_type {
                    params.push(DataValue::Text(event_type.to_owned()));
                    clauses.push(format!("event_type = ${}", params.len()));
                }
                if let Some((start_ms, end_ms)) = validated.bounds {
                    params.push(DataValue::Integer(u64_to_i64(start_ms)));
                    clauses.push(format!("occurred_at >= ${}", params.len()));
                    params.push(DataValue::Integer(u64_to_i64(end_ms)));
                    clauses.push(format!("occurred_at < ${}", params.len()));
                }

                let mut sql = String::from("DELETE FROM durable_promise_audit_events");
                if !clauses.is_empty() {
                    sql.push_str(" WHERE ");
                    sql.push_str(&clauses.join(" AND "));
                }
                self.query_store
                    .execute(&sql, &params)
                    .await
                    .map_err(map_storage_err)
            }
        }
    }

    async fn poll_pending_task_scoped_inner(
        &self,
        capabilities: &[(String, String)],
        worker_scope: Option<&str>,
    ) -> Result<Option<Promise>, PromiseStoreError> {
        let normalized_scope = worker_scope
            .map(|ws| normalize_and_validate_action_scope(ws, self.config.max_scope_bytes))
            .transpose()?;
        if capabilities.is_empty() {
            return Ok(None);
        }
        let now = now_ms(&self.ctx);
        let mut params = Vec::with_capacity(2 + capabilities.len().saturating_mul(2));
        params.push(DataValue::Integer(u64_to_i64(now)));
        let scope_clause = match normalized_scope {
            None => String::from("p.scope IS NULL"),
            Some(ws) => {
                params.push(DataValue::Text(ws));
                let idx = params.len();
                format!(
                    "(p.scope = ${idx} OR (length(p.scope) > length(${idx}) AND left(p.scope, length(${idx}) + 1) = (${idx} || '.')))"
                )
            }
        };
        let mut cap_clauses = Vec::with_capacity(capabilities.len());
        for (action_name, version) in capabilities {
            params.push(DataValue::Text(action_name.clone()));
            let act_idx = params.len();
            params.push(DataValue::Text(version.clone()));
            let ver_idx = params.len();
            cap_clauses.push(format!(
                "(t.action_name = ${act_idx} AND t.version = ${ver_idx})"
            ));
        }
        let sql = format!(
            "{SELECT_PROMISE_COLUMNS} \
             WHERE p.status = 'pending' \
               AND t.status IN ('pending', 'unlocked') \
               AND p.deadline > $1 \
               AND ((p.awaiting_trigger = 0 AND (p.start_at IS NULL OR p.start_at <= $1)) \
                 OR (p.awaiting_trigger = 1 AND p.start_at IS NOT NULL AND p.start_at <= $1)) \
               AND {scope_clause} \
               AND ({}) \
             ORDER BY p.created_at ASC, p.id ASC \
             LIMIT 1",
            cap_clauses.join(" OR ")
        );
        let rows = self
            .query_store
            .query(&sql, &params)
            .await
            .map_err(map_storage_err)?
            .collect_all()
            .await
            .map_err(map_storage_err)?;
        rows.first().map(decode_promise_row).transpose()
    }

    async fn fetch_approval_by_id(
        &self,
        approval_id: &str,
    ) -> Result<Option<ApprovalRequest>, PromiseStoreError> {
        let sql = format!("{SELECT_APPROVAL_COLUMNS} WHERE approval_id = $1");
        let rows = self
            .query_store
            .query(&sql, &[DataValue::Text(approval_id.to_owned())])
            .await
            .map_err(map_storage_err)?
            .collect_all()
            .await
            .map_err(map_storage_err)?;
        rows.first().map(decode_approval_row).transpose()
    }

    async fn create_approval_request_inner(
        &self,
        req: ApprovalRequest,
    ) -> Result<ApprovalRequest, PromiseStoreError> {
        let validated = validate_new_approval_request(req, self.config.max_scope_bytes)?;
        let _guard = self.write_lock.lock().await;
        if self
            .fetch_approval_by_id(&validated.approval_id)
            .await?
            .is_some()
        {
            return Err(PromiseStoreError::ApprovalInvalid {
                reason: format!("approval_id already exists: {}", validated.approval_id),
            });
        }
        self.query_store
            .execute(
                "INSERT INTO durable_approvals (\
                    approval_id, requester_kind, requester_subject, action_name, \
                    target_scope, reason, expires_at_ms, status, created_at_ms, updated_at_ms\
                 ) VALUES ($1, $2, $3, $4, $5, $6, $7, 'pending', $8, $9)",
                &[
                    DataValue::Text(validated.approval_id.clone()),
                    DataValue::Text(validated.requester_kind.clone()),
                    DataValue::Text(validated.requester_subject.clone()),
                    DataValue::Text(validated.action_name.clone()),
                    DataValue::Text(validated.target_scope.clone()),
                    DataValue::Text(validated.reason.clone()),
                    DataValue::Integer(u64_to_i64(validated.expires_at_ms)),
                    DataValue::Integer(u64_to_i64(validated.created_at_ms)),
                    DataValue::Integer(u64_to_i64(validated.updated_at_ms)),
                ],
            )
            .await
            .map_err(map_storage_err)?;
        Ok(validated)
    }

    async fn decide_approval_inner(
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
        let _guard = self.write_lock.lock().await;
        let record = self
            .fetch_approval_by_id(approval_id)
            .await?
            .ok_or_else(|| PromiseStoreError::ApprovalNotFound(approval_id.to_owned()))?;
        match prepare_approval_decision(
            &record,
            decider_subject,
            decision,
            now_ms,
            self.config.max_scope_bytes,
        )? {
            ApprovalDecisionCheck::MarkExpired => {
                self.query_store
                    .execute(
                        "UPDATE durable_approvals \
                         SET status = 'expired', updated_at_ms = $2 \
                         WHERE approval_id = $1 AND status = 'pending' AND expires_at_ms <= $2",
                        &[
                            DataValue::Text(approval_id.to_owned()),
                            DataValue::Integer(u64_to_i64(now_ms)),
                        ],
                    )
                    .await
                    .map_err(map_storage_err)?;
                Err(PromiseStoreError::ApprovalExpired(approval_id.to_owned()))
            }
            ApprovalDecisionCheck::Apply(updated) => {
                let affected = if updated.status == ApprovalStatus::Approved {
                    self.query_store
                        .execute(
                            "UPDATE durable_approvals \
                             SET status = 'approved', \
                                 granted_scope = $2, \
                                 granted_expires_at_ms = $3, \
                                 decided_by_subject = $4, \
                                 decision_reason = $5, \
                                 updated_at_ms = $6 \
                             WHERE approval_id = $1 \
                               AND status = 'pending' \
                               AND expires_at_ms > $6",
                            &[
                                DataValue::Text(approval_id.to_owned()),
                                opt_text_param(updated.granted_scope.clone()),
                                opt_u64_param(updated.granted_expires_at_ms),
                                opt_text_param(updated.decided_by_subject.clone()),
                                opt_text_param(updated.decision_reason.clone()),
                                DataValue::Integer(u64_to_i64(updated.updated_at_ms)),
                            ],
                        )
                        .await
                        .map_err(map_storage_err)?
                } else {
                    self.query_store
                        .execute(
                            "UPDATE durable_approvals \
                             SET status = 'denied', \
                                 decided_by_subject = $2, \
                                 decision_reason = $3, \
                                 updated_at_ms = $4 \
                             WHERE approval_id = $1 \
                               AND status = 'pending' \
                               AND expires_at_ms > $4",
                            &[
                                DataValue::Text(approval_id.to_owned()),
                                opt_text_param(updated.decided_by_subject.clone()),
                                opt_text_param(updated.decision_reason.clone()),
                                DataValue::Integer(u64_to_i64(updated.updated_at_ms)),
                            ],
                        )
                        .await
                        .map_err(map_storage_err)?
                };
                if affected != 1 {
                    return Err(PromiseStoreError::ApprovalAlreadyDecided(
                        approval_id.to_owned(),
                    ));
                }
                Ok(*updated)
            }
        }
    }

    async fn consume_approval_inner(
        &self,
        req: ConsumeApprovalRequest,
    ) -> Result<ApprovalRequest, PromiseStoreError> {
        let normalized_scope =
            normalize_and_validate_action_scope(&req.requested_scope, self.config.max_scope_bytes)?;
        let _guard = self.write_lock.lock().await;
        let record = self
            .fetch_approval_by_id(&req.approval_id)
            .await?
            .ok_or_else(|| PromiseStoreError::ApprovalNotFound(req.approval_id.clone()))?;

        match prepare_approval_consumption(&record, &req, &normalized_scope)? {
            ApprovalConsumeCheck::MarkExpired => {
                self.query_store
                    .execute(
                        "UPDATE durable_approvals \
                         SET status = 'expired', updated_at_ms = $2 \
                         WHERE approval_id = $1 AND status = 'approved' AND granted_expires_at_ms <= $2",
                        &[
                            DataValue::Text(req.approval_id.clone()),
                            DataValue::Integer(u64_to_i64(req.now_ms)),
                        ],
                    )
                    .await
                    .map_err(map_storage_err)?;
                Err(PromiseStoreError::ApprovalExpired(req.approval_id))
            }
            ApprovalConsumeCheck::Consume {
                updated,
                normalized_scope,
            } => {
                let rows = self
                    .query_store
                    .query(
                        "UPDATE durable_approvals \
                         SET status = 'consumed', updated_at_ms = $6 \
                         WHERE approval_id = $1 \
                           AND status = 'approved' \
                           AND granted_expires_at_ms > $6 \
                           AND requester_kind = $2 \
                           AND requester_subject = $3 \
                           AND action_name = $4 \
                           AND ($5 = granted_scope \
                             OR (length($5) > length(granted_scope) \
                                 AND left($5, length(granted_scope) + 1) = (granted_scope || '.'))) \
                         RETURNING approval_id",
                        &[
                            DataValue::Text(req.approval_id.clone()),
                            DataValue::Text(req.requester_kind),
                            DataValue::Text(req.requester_subject),
                            DataValue::Text(req.action_name),
                            DataValue::Text(normalized_scope),
                            DataValue::Integer(u64_to_i64(req.now_ms)),
                        ],
                    )
                    .await
                    .map_err(map_storage_err)?
                    .collect_all()
                    .await
                    .map_err(map_storage_err)?;
                if rows.len() != 1 {
                    return Err(PromiseStoreError::ApprovalConsumed(req.approval_id));
                }
                Ok(*updated)
            }
        }
    }

    async fn fetch_guard_audit_by_id(
        &self,
        audit_id: &str,
    ) -> Result<Option<GuardAuditEntry>, PromiseStoreError> {
        let sql = format!("{SELECT_GUARD_AUDIT_COLUMNS} WHERE audit_id = $1");
        let rows = self
            .query_store
            .query(&sql, &[DataValue::Text(audit_id.to_owned())])
            .await
            .map_err(map_storage_err)?
            .collect_all()
            .await
            .map_err(map_storage_err)?;
        rows.first().map(decode_guard_audit_row).transpose()
    }

    async fn record_guard_audit_inner(
        &self,
        entry: GuardAuditEntry,
    ) -> Result<GuardAuditEntry, PromiseStoreError> {
        let validated = validate_new_guard_audit(entry, self.config.max_scope_bytes)?;
        let details_json = serialize_guard_audit_details(&validated.details)?;
        let _guard = self.write_lock.lock().await;
        if self
            .fetch_guard_audit_by_id(&validated.audit_id)
            .await?
            .is_some()
        {
            return Err(PromiseStoreError::AuditFailure(format!(
                "duplicate audit_id: {}",
                validated.audit_id
            )));
        }
        self.query_store
            .execute(
                "INSERT INTO durable_guard_audit_entries (\
                    audit_id, event_type, status, principal_kind, principal_subject, \
                    action_name, action_kind, resource_scope, approval_id, reason, \
                    occurred_at_ms, updated_at_ms, details\
                 ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13::jsonb)",
                &[
                    DataValue::Text(validated.audit_id.clone()),
                    DataValue::Text(validated.event_type.clone()),
                    DataValue::Text(validated.status.as_str().to_owned()),
                    DataValue::Text(validated.principal_kind.clone()),
                    DataValue::Text(validated.principal_subject.clone()),
                    DataValue::Text(validated.action_name.clone()),
                    DataValue::Text(validated.action_kind.clone()),
                    opt_text_param(validated.resource_scope.clone()),
                    opt_text_param(validated.approval_id.clone()),
                    opt_text_param(validated.reason.clone()),
                    DataValue::Integer(u64_to_i64(validated.occurred_at_ms)),
                    DataValue::Integer(u64_to_i64(validated.updated_at_ms)),
                    DataValue::Text(details_json),
                ],
            )
            .await
            .map_err(map_storage_err)?;
        Ok(validated)
    }

    async fn update_guard_audit_outcome_inner(
        &self,
        audit_id: &str,
        status: GuardAuditStatus,
        reason: Option<String>,
        updated_at_ms: u64,
        details: JsonValue,
    ) -> Result<GuardAuditEntry, PromiseStoreError> {
        validate_guard_audit_outcome_status(status)?;
        let details_json = serialize_guard_audit_details(&details)?;
        let _guard = self.write_lock.lock().await;
        let affected = self
            .query_store
            .execute(
                "UPDATE durable_guard_audit_entries \
                 SET status = $2, reason = $3, updated_at_ms = $4, details = $5::jsonb \
                 WHERE audit_id = $1 AND status = 'pending'",
                &[
                    DataValue::Text(audit_id.to_owned()),
                    DataValue::Text(status.as_str().to_owned()),
                    opt_text_param(reason),
                    DataValue::Integer(u64_to_i64(updated_at_ms)),
                    DataValue::Text(details_json),
                ],
            )
            .await
            .map_err(map_storage_err)?;
        if affected != 1 {
            return Err(PromiseStoreError::AuditFailure(format!(
                "guard audit entry {audit_id} not found or not pending"
            )));
        }
        self.fetch_guard_audit_by_id(audit_id)
            .await?
            .ok_or_else(|| {
                PromiseStoreError::AuditFailure(format!("guard audit entry not found: {audit_id}"))
            })
    }

    async fn list_guard_audit_entries_inner(
        &self,
    ) -> Result<Vec<GuardAuditEntry>, PromiseStoreError> {
        let sql = format!("{SELECT_GUARD_AUDIT_COLUMNS} ORDER BY occurred_at_ms ASC, audit_id ASC");
        let rows = self
            .query_store
            .query(&sql, &[])
            .await
            .map_err(map_storage_err)?
            .collect_all()
            .await
            .map_err(map_storage_err)?;
        rows.iter().map(decode_guard_audit_row).collect()
    }
}
