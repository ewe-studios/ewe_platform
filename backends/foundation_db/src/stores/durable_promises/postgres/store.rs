//! PostgreSQL implementation of [`PromiseStore`].
//!
//! Uses native PostgreSQL `$1, $2, ...` positional parameters, explicit `::jsonb` casts
//! for JSONB columns, and `BYTEA` binary columns.

use core::fmt::Write as _;
use std::collections::VecDeque;
use std::sync::Arc;

use foundation_compact::crypto::{ActorPublicKey, SignatureVerifier};
use foundation_context::Ctx;
use foundation_core::durable::promises::shared::{
    validate_and_normalize_document, AuditEventPage, AuditEventQuery, AuditEventType,
    CancelPromiseRequest, CreateOutcome, CreatePromiseRequest, CreateScheduleOutcome,
    CreateScheduleRequest, CreateTaskRequest, DeleteScheduleRequest, LockTaskRequest, NameLimits,
    PauseScheduleRequest, Promise, PromiseAuditEvent, PromiseConfig, PromiseFuture, PromiseId,
    PromiseName, PromiseStatus, PromiseStore, PromiseStoreError, ReleaseLockRequest,
    RenewLeaseRequest, ResumeScheduleRequest, Schedule, ScheduleId, ScheduleListQuery,
    SchedulePage, SettlePromiseRequest, SettleTaskRequest, SignedRequest, TaskId, TaskStatus,
    TickSchedulesReport, UpdateDocumentRequest,
};
use foundation_vfs::EmptyFs;
use serde_json::json;
use tracing::{debug, info, warn};

use crate::core::errors::{StorageError, StorageResult};
use crate::core::schema::{MigrationConfig, MigrationRunner, RunSummary};
use crate::core::storage_provider::{DataValue, QueryStore};
use crate::stores::durable_promises::postgres::migrations::postgres_promise_migrations;
use crate::stores::durable_promises::shared::{
    actor_param, authorize_document_update, build_initial_state, compute_lock_expiry,
    decode_ancestor_deadline_row, decode_audit_event_row, decode_promise_id, decode_promise_row,
    default_deadline_ms, document_content_hash_hex, encode_opt_payload_params, i64_to_u64,
    map_storage_err, matches_idempotent_spec, now_ms, opt_actor_param, opt_blob_param,
    opt_promise_id_param, opt_task_id_param, opt_text_param, opt_u64_param, promise_id_param,
    promise_status_to_str, serialize_audit_details, serialize_metadata, task_id_param,
    task_status_to_str, u64_to_i64, validate_create_limits, validate_result_limit,
    AncestorDeadlineRow, CreateSpec, ExpandedAncestor, WaiterRegistry,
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
    t.settled_by AS task_settled_by \
FROM durable_promises p \
LEFT JOIN durable_tasks t ON t.promise_id = p.id";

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
        let sql = "SELECT COALESCE(MAX(seq), 0) FROM durable_promise_audit_events";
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
        Ok(i64_to_u64(max_seq))
    }

    #[allow(clippy::too_many_arguments)]
    fn build_audit_insert_statement(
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
    ) -> Result<(String, Vec<DataValue>), PromiseStoreError> {
        let seq = *next_seq;
        *next_seq = next_seq.saturating_add(1);
        let event_id = PromiseAuditEvent::derive_event_id(promise_id, seq, event_type);
        let details_json = serialize_audit_details(details)?;
        let sql = String::from(
            "INSERT INTO durable_promise_audit_events (\
                seq, event_id, promise_id, root_scope, task_id, event_type, \
                actor_identity, fence, from_status, to_status, occurred_at, details\
            ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12::jsonb)",
        );
        Ok((
            sql,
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
        ))
    }

    async fn fetch_ancestor_deadline_row(
        &self,
        id: PromiseId,
    ) -> Result<Option<AncestorDeadlineRow>, PromiseStoreError> {
        let sql = "SELECT p.parent_id, p.detached, p.deadline, p.created_at, \
                          p.root_scope, p.status, t.task_id, t.fence \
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
                let max_anc_deadline = row
                    .created_at
                    .saturating_add(self.config.max_deadline_duration_ms);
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
            let audit_stmt = Self::build_audit_insert_statement(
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
            let statements = vec![
                (
                    update_sql,
                    vec![
                        DataValue::Text(task_status_to_str(task.status).to_owned()),
                        DataValue::Integer(u64_to_i64(task.fence)),
                        promise_id_param(updated.id),
                    ],
                ),
                audit_stmt,
            ];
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

    async fn expire_deadline_db(
        &self,
        promise: &Promise,
        now: u64,
        woken: &mut Vec<PromiseId>,
    ) -> Result<Promise, PromiseStoreError> {
        if promise.status.is_terminal() {
            return Ok(promise.clone());
        }
        let mut updated = promise.clone();
        updated.status = PromiseStatus::RejectedTimeout;
        updated.result = None;

        let mut next_seq = self.fetch_max_audit_seq().await?.saturating_add(1);
        let mut statements = Vec::with_capacity(4);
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

        statements.push(Self::build_audit_insert_statement(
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

    async fn validate_active_worker_lock(
        &self,
        id: PromiseId,
        actor: &ActorPublicKey,
        expected_fence: Option<u64>,
        allow_blocked: bool,
        now: u64,
        woken: &mut Vec<PromiseId>,
    ) -> Result<Promise, PromiseStoreError> {
        let promise = self
            .fetch_promise_by_id(id)
            .await?
            .ok_or(PromiseStoreError::NotFound)?;

        if promise.status == PromiseStatus::Pending && now >= promise.deadline {
            self.expire_deadline_db(&promise, now, woken).await?;
            return Err(PromiseStoreError::DeadlineExpired);
        }
        if promise.status == PromiseStatus::RejectedTimeout {
            return Err(PromiseStoreError::DeadlineExpired);
        }
        if promise.status.is_terminal() {
            return Err(PromiseStoreError::AlreadySettled(Box::new(promise)));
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
    ) -> Result<Option<Promise>, PromiseStoreError> {
        let Some(existing) = self.fetch_promise_by_name(&spec.unique_name).await? else {
            return Ok(None);
        };
        if matches_idempotent_spec(&existing, spec, data_hash) {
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

    async fn create_inner(&self, mut spec: CreateSpec) -> Result<CreateOutcome, PromiseStoreError> {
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

        if let Some(existing) = self.lookup_idempotent(&spec, data_hash).await? {
            return Ok(CreateOutcome::Existing(existing));
        }

        validate_create_limits(&self.config, &spec)?;
        let (document, doc_blob, doc_meta_json) =
            validate_and_normalize_document(std::mem::take(&mut spec.document), &self.config)?;

        if let Some(parent_id) = spec.parent {
            let mut woken = Vec::new();
            if let Err(err) = self
                .validate_active_worker_lock(
                    parent_id,
                    &spec.actor,
                    spec.parent_fence,
                    true,
                    now,
                    &mut woken,
                )
                .await
            {
                drop(guard);
                self.waiters.wake_ids(&woken);
                return Err(err);
            }
        }

        let deadline = spec
            .deadline
            .unwrap_or_else(|| now.saturating_add(default_deadline_ms(&self.config)));
        if deadline > now.saturating_add(self.config.max_deadline_duration_ms) {
            return Err(PromiseStoreError::InvalidDeadline);
        }

        let ancestors_to_expand = self
            .collect_ancestors_to_expand(spec.parent, spec.detached, deadline)
            .await?;

        let (status, task) = build_initial_state(&spec, deadline, now)?;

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
            start_at: None,
            deadline,
            status,
            task,
            document,
            document_version: 0,
        };

        let mut next_seq = self.fetch_max_audit_seq().await?.saturating_add(1);
        let statements = Self::build_create_statements(
            &promise,
            doc_blob.as_deref(),
            doc_meta_json,
            &ancestors_to_expand,
            now,
            &mut next_seq,
        )?;
        self.query_store
            .execute_batch_statements(&statements)
            .await
            .map_err(map_storage_err)?;
        drop(guard);

        info!(
            promise_id = %promise.id,
            unique_name = %promise.unique_name,
            is_task = spec.is_task,
            status = ?promise.status,
            "created durable promise"
        );
        Ok(CreateOutcome::Created(promise))
    }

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

        let mut statements = Vec::with_capacity(3);
        let insert_promise_sql = String::from(
            "INSERT INTO durable_promises (\
                id, unique_name, root_scope, root_id, parent_id, detached, \
                action_name, version, data, data_blob, data_hash, metadata, \
                requester_identity, settled_by, result, result_blob, deadline, status, \
                created_at, settled_at, document_blob, document_metadata, document_version\
            ) VALUES (\
                $1, $2, $3, $4, $5, $6, $7, $8, $9::jsonb, $10, $11, $12::jsonb, \
                $13, $14, $15::jsonb, $16, $17, $18, $19, $20, $21, $22::jsonb, $23\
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
                DataValue::Integer(u64_to_i64(promise.deadline)),
                DataValue::Text(promise_status_to_str(promise.status).to_owned()),
                DataValue::Integer(u64_to_i64(now)),
                settled_at,
                opt_blob_param(doc_blob),
                opt_text_param(doc_meta_json),
                DataValue::Integer(u64_to_i64(promise.document_version)),
            ],
        ));

        if let Some(task) = promise.task.as_ref() {
            let insert_task_sql = String::from(
                "INSERT INTO durable_tasks (\
                    promise_id, task_id, task_name, action_name, version, \
                    fence, locked_by, lock_expires_at, settled_by, status\
                ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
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
                statements.push(Self::build_audit_insert_statement(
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

        statements.push(Self::build_audit_insert_statement(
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

    async fn lock_task_inner(
        &self,
        req: SignedRequest<LockTaskRequest>,
    ) -> Result<Promise, PromiseStoreError> {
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
        let task = promise.task.as_ref().ok_or(PromiseStoreError::NotFound)?;

        if promise.status == PromiseStatus::Pending && now >= promise.deadline {
            let mut woken = Vec::new();
            self.expire_deadline_db(&promise, now, &mut woken).await?;
            drop(guard);
            self.waiters.wake_ids(&woken);
            return Err(PromiseStoreError::DeadlineExpired);
        }
        if promise.status == PromiseStatus::RejectedTimeout {
            return Err(PromiseStoreError::DeadlineExpired);
        }
        if promise.status.is_terminal() {
            return Err(PromiseStoreError::AlreadySettled(Box::new(promise)));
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
        let audit_stmt = Self::build_audit_insert_statement(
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
        let statements = vec![
            (
                update_sql,
                vec![
                    DataValue::Text(task_status_to_str(target_status).to_owned()),
                    actor_param(actor),
                    DataValue::Integer(u64_to_i64(lock_expires_at)),
                    DataValue::Integer(u64_to_i64(new_fence)),
                    promise_id_param(id),
                ],
            ),
            audit_stmt,
        ];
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
        let mut promise = match self
            .validate_active_worker_lock(
                id,
                &req.actor,
                Some(req.payload.fence),
                true,
                now,
                &mut woken,
            )
            .await
        {
            Ok(promise) => promise,
            Err(err) => {
                drop(guard);
                self.waiters.wake_ids(&woken);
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
            statements.push(Self::build_audit_insert_statement(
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
        let mut promise = match self
            .validate_active_worker_lock(
                id,
                &req.actor,
                Some(req.payload.fence),
                true,
                now,
                &mut woken,
            )
            .await
        {
            Ok(promise) => promise,
            Err(err) => {
                drop(guard);
                self.waiters.wake_ids(&woken);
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
        let audit_stmt = Self::build_audit_insert_statement(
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
        let statements = vec![
            (
                update_sql,
                vec![
                    DataValue::Text(task_status_to_str(new_status).to_owned()),
                    DataValue::Integer(u64_to_i64(new_fence)),
                    promise_id_param(id),
                ],
            ),
            audit_stmt,
        ];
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
            self.expire_deadline_db(&promise, now, &mut woken).await?;
            drop(guard);
            self.waiters.wake_ids(&woken);
            return Err(PromiseStoreError::DeadlineExpired);
        }
        if promise.status.is_terminal() {
            return Err(PromiseStoreError::AlreadySettled(Box::new(promise)));
        }

        let should_expire = promise.task.as_ref().is_some_and(|task| {
            task.locked_by.is_some() && task.lock_expires_at.is_some_and(|exp| now >= exp)
        });
        if should_expire {
            return self.expire_lease_db(&promise, now).await;
        }
        Ok(promise)
    }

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
        if now >= promise.deadline {
            let mut woken = Vec::new();
            self.expire_deadline_db(&promise, now, &mut woken).await?;
            drop(guard);
            self.waiters.wake_ids(&woken);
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
        let mut statements = Vec::with_capacity(3);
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

        statements.push(Self::build_audit_insert_statement(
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

        self.query_store
            .execute_batch_statements(&statements)
            .await
            .map_err(map_storage_err)?;
        drop(guard);
        self.waiters.wake_ids(&[id]);

        info!(promise_id = %id, status = ?promise.status, "settled taskless promise");
        Ok(promise)
    }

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
        let mut promise = match self
            .validate_active_worker_lock(
                id,
                &req.actor,
                Some(req.payload.fence),
                false,
                now,
                &mut woken,
            )
            .await
        {
            Ok(promise) => promise,
            Err(err) => {
                drop(guard);
                self.waiters.wake_ids(&woken);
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

        let task = promise.task.as_mut().ok_or(PromiseStoreError::NotLocked)?;
        task.status = task_status;
        task.locked_by = None;
        task.lock_expires_at = None;
        task.settled_by = Some(req.actor.clone());
        promise.status = promise_status;
        promise.settled_by = Some(req.actor);
        promise.result = req.payload.result;

        let statements = self
            .build_settle_task_statements(&promise, promise_status, task_status, now)
            .await?;

        self.query_store
            .execute_batch_statements(&statements)
            .await
            .map_err(map_storage_err)?;
        drop(guard);
        self.waiters.wake_ids(&[id]);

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
    ) -> Result<Vec<(String, Vec<DataValue>)>, PromiseStoreError> {
        let id = promise.id;
        let (result_text_param, result_blob_param) =
            encode_opt_payload_params(promise.result.as_ref())?;

        let mut next_seq = self.fetch_max_audit_seq().await?.saturating_add(1);
        let mut statements = Vec::with_capacity(4);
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

        statements.push(Self::build_audit_insert_statement(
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
            self.expire_deadline_db(&target, now, &mut woken).await?;
            drop(guard);
            self.waiters.wake_ids(&woken);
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
        statements.push(Self::build_audit_insert_statement(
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
            &json!({}),
        )?);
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

        let mut woken = Vec::new();
        let result = if now >= promise.deadline {
            self.expire_deadline_db(&promise, now, &mut woken).await?
        } else {
            promise
        };
        drop(guard);
        self.waiters.wake_ids(&woken);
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

        let expected_task_fence =
            authorize_document_update(&promise, &req.actor, req.payload.expected_fence)?;

        if now >= promise.deadline {
            let mut woken = Vec::new();
            self.expire_deadline_db(&promise, now, &mut woken).await?;
            drop(guard);
            self.waiters.wake_ids(&woken);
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
        let audit_stmt = Self::build_audit_insert_statement(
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
        let statements = vec![
            (
                update_sql,
                vec![
                    opt_blob_param(doc_blob.as_deref()),
                    opt_text_param(doc_meta_json),
                    DataValue::Integer(u64_to_i64(next_version)),
                    promise_id_param(id),
                    DataValue::Integer(u64_to_i64(req.payload.expected_document_version)),
                ],
            ),
            audit_stmt,
        ];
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
                deadline: req.payload.deadline,
                document: req.payload.document,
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
                deadline: req.payload.deadline,
                document: req.payload.document,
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
        Box::pin(async move { self.lock_task_inner(req).await })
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
            let mut params = Vec::with_capacity(1 + capabilities.len().saturating_mul(2));
            params.push(DataValue::Integer(u64_to_i64(now)));
            let mut cap_clauses = Vec::with_capacity(capabilities.len());
            let mut next_param = 2usize;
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
        _req: SignedRequest<CreateScheduleRequest>,
    ) -> PromiseFuture<'_, CreateScheduleOutcome> {
        todo!("Story 8 Step 2")
    }

    fn get_schedule_by_id(&self, _id: ScheduleId) -> PromiseFuture<'_, Option<Schedule>> {
        todo!("Story 8 Step 2")
    }

    fn get_schedule_by_name<'a>(
        &'a self,
        _unique_name: &'a str,
    ) -> PromiseFuture<'a, Option<Schedule>> {
        todo!("Story 8 Step 2")
    }

    fn pause_schedule(
        &self,
        _req: SignedRequest<PauseScheduleRequest>,
    ) -> PromiseFuture<'_, Schedule> {
        todo!("Story 8 Step 2")
    }

    fn resume_schedule(
        &self,
        _req: SignedRequest<ResumeScheduleRequest>,
    ) -> PromiseFuture<'_, Schedule> {
        todo!("Story 8 Step 2")
    }

    fn delete_schedule(
        &self,
        _req: SignedRequest<DeleteScheduleRequest>,
    ) -> PromiseFuture<'_, Schedule> {
        todo!("Story 8 Step 2")
    }

    fn list_schedules(&self, _query: ScheduleListQuery) -> PromiseFuture<'_, SchedulePage> {
        todo!("Story 8 Step 2")
    }

    fn tick_schedules(&self) -> PromiseFuture<'_, TickSchedulesReport> {
        todo!("Story 8 Step 2")
    }
}
