//! Shared Structured Query Language (SQL) implementation of [`PromiseStore`].
//!
//! Uses a dialect-aware [`QueryStore`] so SQLite-family engines and PostgreSQL
//! share the same lifecycle, fencing, lineage, and cancellation rules.

use core::future::Future;
use core::pin::Pin;
use core::sync::atomic::{AtomicU64, Ordering};
use core::task::{Context, Poll, Waker};
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::sync::Arc;

use foundation_compact::crypto::{ActorPublicKey, SignatureVerifier};
use foundation_compact::time::unix_millis;
use foundation_compact::uuid::UuidV8;
use foundation_context::Ctx;
use foundation_core::durable::promises::shared::{
    decode_stored_document, validate_and_normalize_document, AuditEventPage, AuditEventQuery,
    CancelPromiseRequest, CreateOutcome, CreatePromiseRequest, CreateTaskRequest, LockTaskRequest,
    NameLimits, Promise, PromiseConfig, PromiseDocument, PromiseFuture, PromiseId, PromiseName,
    PromisePayload, PromiseStatus, PromiseStore, PromiseStoreError, ReleaseLockRequest,
    RenewLeaseRequest, SettlePromiseRequest, SettleTaskRequest, SignedRequest, Task, TaskId,
    TaskStatus, UpdateDocumentRequest,
};
use foundation_vfs::EmptyFs;
use tracing::{debug, info, warn};

use crate::core::errors::{StorageError, StorageResult};
use crate::core::schema::{MigrationConfig, MigrationRunner, RunSummary};
use crate::core::storage_provider::{DataValue, QueryStore, SqlDialect, SqlRow};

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

struct WaitForSeq {
    waiters: Arc<std::sync::Mutex<HashMap<PromiseId, Vec<Waker>>>>,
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

/// Durable promise and task store backed by any [`QueryStore`].
///
/// Uses the clock from [`Ctx`] for all deadline and lease checks.
pub struct SqlPromiseStore<Q: QueryStore> {
    query_store: Arc<Q>,
    ctx: Ctx,
    verifier: Arc<dyn SignatureVerifier>,
    config: PromiseConfig,
    name_limits: NameLimits,
    write_lock: Arc<async_lock::Mutex<()>>,
    waiters: Arc<std::sync::Mutex<HashMap<PromiseId, Vec<Waker>>>>,
    notify_seq: Arc<AtomicU64>,
}

impl<Q: QueryStore> Clone for SqlPromiseStore<Q> {
    fn clone(&self) -> Self {
        Self {
            query_store: Arc::clone(&self.query_store),
            ctx: self.ctx.fork(),
            verifier: Arc::clone(&self.verifier),
            config: self.config.clone(),
            name_limits: self.name_limits,
            write_lock: Arc::clone(&self.write_lock),
            waiters: Arc::clone(&self.waiters),
            notify_seq: Arc::clone(&self.notify_seq),
        }
    }
}

impl<Q: QueryStore> SqlPromiseStore<Q> {
    /// Builds a new [`SqlPromiseStore`] with default [`NameLimits`].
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
            waiters: Arc::new(std::sync::Mutex::new(HashMap::new())),
            notify_seq: Arc::new(AtomicU64::new(0)),
        }
    }

    /// Builds a new [`SqlPromiseStore`] with custom [`NameLimits`].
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
            waiters: Arc::new(std::sync::Mutex::new(HashMap::new())),
            notify_seq: Arc::new(AtomicU64::new(0)),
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
            waiters: Arc::clone(&self.waiters),
            notify_seq: Arc::clone(&self.notify_seq),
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

    /// Runs the dialect-specific durable promise migrations on the underlying store.
    ///
    /// # Errors
    ///
    /// Returns [`StorageError`] when migration planning or execution fails.
    pub async fn migrate(&self) -> StorageResult<RunSummary> {
        let set = match self.query_store.dialect() {
            SqlDialect::Sqlite => &crate::stores::durable_promises::sqlite::migrations::MIGRATIONS,
            SqlDialect::Postgres => {
                &crate::stores::durable_promises::postgres::migrations::MIGRATIONS
            }
        };
        let config = MigrationConfig::default().with_clock(self.ctx.clock());
        let runner = MigrationRunner::from_static(set).with_config(config);
        runner
            .run_async(&EmptyFs::new(), self.query_store.as_ref())
            .await
            .map_err(StorageError::from)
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

    fn rewrite(&self, sql: &str) -> String {
        self.query_store.dialect().rewrite_placeholders(sql)
    }

    fn wake_ids(&self, ids: &[PromiseId]) {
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

    async fn fetch_promise_by_id(
        &self,
        id: PromiseId,
    ) -> Result<Option<Promise>, PromiseStoreError> {
        let sql = self.rewrite(&format!("{SELECT_PROMISE_COLUMNS} WHERE p.id = ?"));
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
        let sql = self.rewrite(&format!("{SELECT_PROMISE_COLUMNS} WHERE p.unique_name = ?"));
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

    async fn fetch_ancestor_deadline_row(
        &self,
        id: PromiseId,
    ) -> Result<Option<(Option<PromiseId>, bool, u64, u64)>, PromiseStoreError> {
        let sql = self.rewrite(
            "SELECT parent_id, detached, deadline, created_at FROM durable_promises WHERE id = ?",
        );
        let rows = self
            .query_store
            .query(&sql, &[promise_id_param(id)])
            .await
            .map_err(map_storage_err)?
            .collect_all()
            .await
            .map_err(map_storage_err)?;
        let Some(row) = rows.first() else {
            return Ok(None);
        };
        let parent = row
            .get::<Option<String>>(0)
            .map_err(map_storage_err)?
            .as_deref()
            .map(decode_promise_id)
            .transpose()?;
        let detached = row.get::<i64>(1).map_err(map_storage_err)? != 0;
        let deadline = i64_to_u64(row.get::<i64>(2).map_err(map_storage_err)?);
        let created_at = i64_to_u64(row.get::<i64>(3).map_err(map_storage_err)?);
        Ok(Some((parent, detached, deadline, created_at)))
    }

    async fn collect_ancestors_to_expand(
        &self,
        parent: Option<PromiseId>,
        detached: bool,
        deadline: u64,
    ) -> Result<Vec<PromiseId>, PromiseStoreError> {
        let mut ancestors_to_expand = Vec::new();
        if detached {
            return Ok(ancestors_to_expand);
        }
        let mut cursor = parent;
        while let Some(anc_id) = cursor {
            let Some((anc_parent, anc_detached, anc_deadline, anc_created_at)) =
                self.fetch_ancestor_deadline_row(anc_id).await?
            else {
                break;
            };
            if anc_deadline < deadline {
                let max_anc_deadline =
                    anc_created_at.saturating_add(self.config.max_deadline_duration_ms);
                if deadline > max_anc_deadline {
                    return Err(PromiseStoreError::InvalidDeadline);
                }
                ancestors_to_expand.push(anc_id);
            }
            if anc_detached {
                break;
            }
            cursor = anc_parent;
        }
        Ok(ancestors_to_expand)
    }

    async fn fetch_child_ids(
        &self,
        parent_id: PromiseId,
    ) -> Result<Vec<PromiseId>, PromiseStoreError> {
        let sql = self.rewrite("SELECT id FROM durable_promises WHERE parent_id = ?");
        let rows = self
            .query_store
            .query(&sql, &[promise_id_param(parent_id)])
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
        let sql = self.rewrite(
            "SELECT COUNT(*) FROM durable_promises p \
             INNER JOIN durable_tasks t ON t.promise_id = p.id \
             WHERE p.parent_id = ? AND p.detached = 0 AND p.status = 'pending'",
        );
        let rows = self
            .query_store
            .query(&sql, &[promise_id_param(parent_id)])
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
        let sql = self.rewrite(
            "SELECT COUNT(*) FROM durable_promises \
             WHERE parent_id = ? AND detached = 0 AND status = 'pending' AND id <> ?",
        );
        let rows = self
            .query_store
            .query(
                &sql,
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
            let sql = self.rewrite("UPDATE durable_tasks SET status = ? WHERE promise_id = ?");
            let params = vec![
                DataValue::Text(task_status_to_str(TaskStatus::Locked).to_owned()),
                promise_id_param(parent_id),
            ];
            Ok(Some((sql, params)))
        } else {
            let next_fence = task.fence.saturating_add(1);
            let sql = self.rewrite(
                "UPDATE durable_tasks \
                 SET status = ?, locked_by = NULL, lock_expires_at = NULL, fence = ? \
                 WHERE promise_id = ?",
            );
            let params = vec![
                DataValue::Text(task_status_to_str(TaskStatus::Pending).to_owned()),
                DataValue::Integer(u64_to_i64(next_fence)),
                promise_id_param(parent_id),
            ];
            Ok(Some((sql, params)))
        }
    }

    async fn expire_lease_db(&self, promise: &Promise) -> Result<Promise, PromiseStoreError> {
        let mut updated = promise.clone();
        if let Some(ref mut task) = updated.task {
            task.locked_by = None;
            task.lock_expires_at = None;
            task.fence = task.fence.saturating_add(1);
            if task.status == TaskStatus::Locked {
                task.status = TaskStatus::Unlocked;
            }
            let sql = self.rewrite(
                "UPDATE durable_tasks \
                 SET status = ?, locked_by = NULL, lock_expires_at = NULL, fence = ? \
                 WHERE promise_id = ?",
            );
            self.query_store
                .execute(
                    &sql,
                    &[
                        DataValue::Text(task_status_to_str(task.status).to_owned()),
                        DataValue::Integer(u64_to_i64(task.fence)),
                        promise_id_param(updated.id),
                    ],
                )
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

        let mut statements = Vec::with_capacity(3);
        let update_promise_sql = self.rewrite(
            "UPDATE durable_promises \
             SET status = ?, result = NULL, result_blob = NULL, settled_at = ? \
             WHERE id = ?",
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
            let update_task_sql = self.rewrite(
                "UPDATE durable_tasks \
                 SET status = ?, locked_by = NULL, lock_expires_at = NULL, fence = ? \
                 WHERE promise_id = ?",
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
            self.expire_lease_db(&promise).await?;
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
        // Step 2: parse and normalize unique_name against backend NameLimits.
        let parsed = PromiseName::parse(&spec.unique_name, self.name_limits)?;
        parsed.as_str().clone_into(&mut spec.unique_name);
        spec.root_scope = spec.root_scope.to_lowercase();

        let guard = self.write_lock.lock().await;
        let now = self.now_ms();
        let data_hash = spec.data.compute_blake3_hash()?;
        let promise_id = parsed.promise_id();

        // Step 3: verify lineage consistency.
        let root_id = self
            .validate_lineage_for_create(&spec, &parsed, promise_id)
            .await?;

        // Step 4: idempotent lookup on canonical lowercase unique_name.
        if let Some(existing) = self.lookup_idempotent(&spec, data_hash).await? {
            return Ok(CreateOutcome::Existing(existing));
        }

        // Step 5: enforce remaining limits, validate document, verify parent lock, check deadline, and persist.
        self.validate_create_limits(&spec)?;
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
                self.wake_ids(&woken);
                return Err(err);
            }
        }

        let deadline = spec
            .deadline
            .unwrap_or_else(|| now.saturating_add(self.default_deadline_ms()));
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
            deadline,
            status,
            task,
            document,
            document_version: 0,
        };

        let statements = self.build_create_statements(
            &promise,
            doc_blob.as_deref(),
            doc_meta_json,
            &ancestors_to_expand,
            now,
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
        &self,
        promise: &Promise,
        doc_blob: Option<&[u8]>,
        doc_meta_json: Option<String>,
        ancestors_to_expand: &[PromiseId],
        now: u64,
    ) -> Result<Vec<(String, Vec<DataValue>)>, PromiseStoreError> {
        let metadata_json = serde_json::to_string(&promise.metadata).map_err(|err| {
            PromiseStoreError::Storage(format!("metadata serialization failed: {err}"))
        })?;
        let settled_at = if promise.status.is_terminal() {
            DataValue::Integer(u64_to_i64(now))
        } else {
            DataValue::Null
        };

        let (data_text, data_blob) = promise.data.encode_for_storage()?;
        let (result_text_param, result_blob_param) =
            encode_opt_payload_params(promise.result.as_ref())?;

        let mut statements = Vec::with_capacity(3);
        let insert_promise_sql = self.rewrite(
            "INSERT INTO durable_promises (\
                id, unique_name, root_scope, root_id, parent_id, detached, \
                action_name, version, data, data_blob, data_hash, metadata, \
                requester_identity, settled_by, result, result_blob, deadline, status, \
                created_at, settled_at, document_blob, document_metadata, document_version\
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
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
            let insert_task_sql = self.rewrite(
                "INSERT INTO durable_tasks (\
                    promise_id, task_id, task_name, action_name, version, \
                    fence, locked_by, lock_expires_at, settled_by, status\
                ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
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
                let block_parent_sql = self.rewrite(
                    "UPDATE durable_tasks SET status = ? WHERE promise_id = ? AND status = ?",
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

        if !ancestors_to_expand.is_empty() {
            let expand_sql = self.rewrite("UPDATE durable_promises SET deadline = ? WHERE id = ?");
            for &anc_id in ancestors_to_expand {
                statements.push((
                    expand_sql.clone(),
                    vec![
                        DataValue::Integer(u64_to_i64(promise.deadline)),
                        promise_id_param(anc_id),
                    ],
                ));
            }
        }

        Ok(statements)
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
        let now = self.now_ms();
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
            self.wake_ids(&woken);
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
                    promise = self.expire_lease_db(&promise).await?;
                    (TaskStatus::Unlocked, false)
                }
                TaskStatus::Blocked => {
                    promise = self.expire_lease_db(&promise).await?;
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

        let lock_expires_at =
            self.compute_lock_expiry(now, req.payload.lease_duration_ms, promise.deadline)?;
        let task_mut = promise.task.as_mut().ok_or(PromiseStoreError::NotFound)?;
        task_mut.status = target_status;
        task_mut.locked_by = Some(req.actor);
        task_mut.lock_expires_at = Some(lock_expires_at);
        task_mut.fence = task_mut.fence.saturating_add(1);

        let sql = self.rewrite(
            "UPDATE durable_tasks \
             SET status = ?, locked_by = ?, lock_expires_at = ?, fence = ? \
             WHERE promise_id = ?",
        );
        self.query_store
            .execute(
                &sql,
                &[
                    DataValue::Text(task_status_to_str(target_status).to_owned()),
                    opt_actor_param(task_mut.locked_by.as_ref()),
                    DataValue::Integer(u64_to_i64(lock_expires_at)),
                    DataValue::Integer(u64_to_i64(task_mut.fence)),
                    promise_id_param(id),
                ],
            )
            .await
            .map_err(map_storage_err)?;
        debug!(
            promise_id = %id,
            status = ?task_mut.status,
            fence = task_mut.fence,
            lock_expires_at,
            "worker locked task"
        );
        Ok(promise)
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
        let now = self.now_ms();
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
                self.wake_ids(&woken);
                return Err(err);
            }
        };

        let new_exp =
            self.compute_lock_expiry(now, req.payload.lease_duration_ms, promise.deadline)?;
        let task = promise.task.as_mut().ok_or(PromiseStoreError::NotLocked)?;
        task.lock_expires_at = Some(new_exp);

        let sql = self.rewrite("UPDATE durable_tasks SET lock_expires_at = ? WHERE promise_id = ?");
        self.query_store
            .execute(
                &sql,
                &[
                    DataValue::Integer(u64_to_i64(new_exp)),
                    promise_id_param(id),
                ],
            )
            .await
            .map_err(map_storage_err)?;
        debug!(
            promise_id = %id,
            fence = task.fence,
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
        let now = self.now_ms();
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
                self.wake_ids(&woken);
                return Err(err);
            }
        };

        let task = promise.task.as_mut().ok_or(PromiseStoreError::NotLocked)?;
        task.locked_by = None;
        task.lock_expires_at = None;
        task.fence = task.fence.saturating_add(1);
        if task.status == TaskStatus::Locked {
            task.status = TaskStatus::Unlocked;
        }

        let sql = self.rewrite(
            "UPDATE durable_tasks \
             SET status = ?, locked_by = NULL, lock_expires_at = NULL, fence = ? \
             WHERE promise_id = ?",
        );
        self.query_store
            .execute(
                &sql,
                &[
                    DataValue::Text(task_status_to_str(task.status).to_owned()),
                    DataValue::Integer(u64_to_i64(task.fence)),
                    promise_id_param(id),
                ],
            )
            .await
            .map_err(map_storage_err)?;
        debug!(
            promise_id = %id,
            status = ?task.status,
            fence = task.fence,
            "worker released task lock"
        );
        Ok(promise)
    }

    async fn expire_lease_op(&self, id: PromiseId) -> Result<Promise, PromiseStoreError> {
        let guard = self.write_lock.lock().await;
        let now = self.now_ms();

        let promise = self
            .fetch_promise_by_id(id)
            .await?
            .ok_or(PromiseStoreError::NotFound)?;

        if promise.status == PromiseStatus::Pending && now >= promise.deadline {
            let mut woken = Vec::new();
            self.expire_deadline_db(&promise, now, &mut woken).await?;
            drop(guard);
            self.wake_ids(&woken);
            return Err(PromiseStoreError::DeadlineExpired);
        }
        if promise.status.is_terminal() {
            return Err(PromiseStoreError::AlreadySettled(Box::new(promise)));
        }

        let should_expire = promise.task.as_ref().is_some_and(|task| {
            task.locked_by.is_some() && task.lock_expires_at.is_some_and(|exp| now >= exp)
        });
        if should_expire {
            return self.expire_lease_db(&promise).await;
        }
        Ok(promise)
    }

    async fn settle_promise_inner(
        &self,
        req: SignedRequest<SettlePromiseRequest>,
    ) -> Result<Promise, PromiseStoreError> {
        req.verify(self.verifier.as_ref())?;
        self.validate_result_limit(req.payload.result.as_ref())?;

        let guard = self.write_lock.lock().await;
        let now = self.now_ms();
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
            self.wake_ids(&woken);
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

        let mut statements = Vec::with_capacity(2);
        let update_sql = self.rewrite(
            "UPDATE durable_promises \
             SET status = ?, result = ?, result_blob = ?, settled_at = ?, settled_by = ? \
             WHERE id = ?",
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

        self.query_store
            .execute_batch_statements(&statements)
            .await
            .map_err(map_storage_err)?;
        drop(guard);
        self.wake_ids(&[id]);

        info!(promise_id = %id, status = ?promise.status, "settled taskless promise");
        Ok(promise)
    }

    async fn settle_task_inner(
        &self,
        req: SignedRequest<SettleTaskRequest>,
    ) -> Result<Promise, PromiseStoreError> {
        req.verify(self.verifier.as_ref())?;
        self.validate_result_limit(req.payload.result.as_ref())?;

        let guard = self.write_lock.lock().await;
        let now = self.now_ms();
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
                self.wake_ids(&woken);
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

        let (result_text_param, result_blob_param) =
            encode_opt_payload_params(promise.result.as_ref())?;

        let mut statements = Vec::with_capacity(3);
        let update_promise_sql = self.rewrite(
            "UPDATE durable_promises \
             SET status = ?, result = ?, result_blob = ?, settled_at = ?, settled_by = ? \
             WHERE id = ?",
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
        let update_task_sql = self.rewrite(
            "UPDATE durable_tasks \
             SET status = ?, locked_by = NULL, lock_expires_at = NULL, settled_by = ? \
             WHERE promise_id = ?",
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

        self.query_store
            .execute_batch_statements(&statements)
            .await
            .map_err(map_storage_err)?;
        drop(guard);
        self.wake_ids(&[id]);

        info!(
            promise_id = %id,
            promise_status = ?promise.status,
            task_status = ?task_status,
            "settled task and linked promise"
        );
        Ok(promise)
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
                self.expire_lease_db(promise).await?;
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
        self.validate_result_limit(req.payload.result.as_ref())?;

        let guard = self.write_lock.lock().await;
        let now = self.now_ms();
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
            self.wake_ids(&woken);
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
            self.push_cancel_node_statements(
                &mut node,
                &req.actor,
                &cancel_result_text,
                &cancel_result_blob,
                now,
                &mut statements,
            );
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
        self.wake_ids(&woken);

        info!(promise_id = %id, "cancelled promise and pending descendants");
        Ok(cancelled_target)
    }

    fn push_cancel_node_statements(
        &self,
        node: &mut Promise,
        settled_by: &ActorPublicKey,
        result_text: &DataValue,
        result_blob: &DataValue,
        now: u64,
        statements: &mut Vec<(String, Vec<DataValue>)>,
    ) {
        let update_promise_sql = self.rewrite(
            "UPDATE durable_promises \
             SET status = ?, result = ?, result_blob = ?, settled_at = ?, settled_by = ? \
             WHERE id = ?",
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
            let update_task_sql = self.rewrite(
                "UPDATE durable_tasks \
                 SET status = ?, locked_by = NULL, lock_expires_at = NULL, fence = ?, settled_by = ? \
                 WHERE promise_id = ?",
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
    }

    async fn expire_deadline_op(&self, id: PromiseId) -> Result<Promise, PromiseStoreError> {
        let guard = self.write_lock.lock().await;
        let now = self.now_ms();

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
        self.wake_ids(&woken);
        Ok(result)
    }

    async fn update_document_inner(
        &self,
        req: SignedRequest<UpdateDocumentRequest>,
    ) -> Result<Promise, PromiseStoreError> {
        // Step 1: verify actor signature before any database access.
        req.verify(self.verifier.as_ref())?;

        let guard = self.write_lock.lock().await;
        let now = self.now_ms();
        let id = req.payload.promise_id;

        // Step 2: load promise by identifier.
        let mut promise = self
            .fetch_promise_by_id(id)
            .await?
            .ok_or(PromiseStoreError::NotFound)?;

        // Step 3: return AlreadySettled before checking deadline.
        if promise.status.is_terminal() {
            return Err(PromiseStoreError::AlreadySettled(Box::new(promise)));
        }

        // Step 4: verify actor authority and expected_fence presence before lazy expiry.
        let expected_task_fence =
            authorize_document_update(&promise, &req.actor, req.payload.expected_fence)?;

        // Step 5: check deadline and expire if overdue.
        if now >= promise.deadline {
            let mut woken = Vec::new();
            self.expire_deadline_db(&promise, now, &mut woken).await?;
            drop(guard);
            self.wake_ids(&woken);
            return Err(PromiseStoreError::DeadlineExpired);
        }

        // Step 6: for task-backed promises, check lease expiry and fence equality.
        if let Some(task) = promise.task.as_ref() {
            if task.lock_expires_at.is_some_and(|exp| now >= exp) {
                self.expire_lease_db(&promise).await?;
                return Err(PromiseStoreError::LeaseExpired);
            }
            if expected_task_fence != Some(task.fence) {
                return Err(PromiseStoreError::FenceMismatch);
            }
        }

        // Step 7: check optimistic document_version.
        if promise.document_version != req.payload.expected_document_version {
            return Err(PromiseStoreError::DocumentVersionConflict {
                expected: req.payload.expected_document_version,
                actual: promise.document_version,
            });
        }

        // Step 8: validate and normalize the incoming document.
        let (normalized_doc, doc_blob, doc_meta_json) =
            validate_and_normalize_document(req.payload.document, &self.config)?;

        // Step 9: persist the document with an atomic version-guarded SQL update.
        let next_version = promise.document_version.saturating_add(1);
        let update_sql = self.rewrite(
            "UPDATE durable_promises \
             SET document_blob = ?, document_metadata = ?, document_version = ? \
             WHERE id = ? AND status = 'pending' AND document_version = ?",
        );
        let affected = self
            .query_store
            .execute(
                &update_sql,
                &[
                    opt_blob_param(doc_blob.as_deref()),
                    opt_text_param(doc_meta_json),
                    DataValue::Integer(u64_to_i64(next_version)),
                    promise_id_param(id),
                    DataValue::Integer(u64_to_i64(req.payload.expected_document_version)),
                ],
            )
            .await
            .map_err(map_storage_err)?;

        if affected != 1 {
            if let Some(current) = self.fetch_promise_by_id(id).await? {
                if current.status.is_terminal() {
                    return Err(PromiseStoreError::AlreadySettled(Box::new(current)));
                }
                if current.document_version != req.payload.expected_document_version {
                    return Err(PromiseStoreError::DocumentVersionConflict {
                        expected: req.payload.expected_document_version,
                        actual: current.document_version,
                    });
                }
            }
            return Err(PromiseStoreError::Storage(format!(
                "guarded document update affected {affected} rows"
            )));
        }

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
}

impl<Q: QueryStore + 'static> PromiseStore for SqlPromiseStore<Q> {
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
                let seq_before = self.notify_seq.load(Ordering::SeqCst);
                let Some(promise) = self.fetch_promise_by_id(id).await? else {
                    return Err(PromiseStoreError::NotFound);
                };
                if promise.status.is_terminal() {
                    return Ok(promise);
                }
                WaitForSeq {
                    waiters: Arc::clone(&self.waiters),
                    notify_seq: Arc::clone(&self.notify_seq),
                    id,
                    seen_seq: seq_before,
                }
                .await?;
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

    fn list_audit_events(&self, _query: AuditEventQuery) -> PromiseFuture<'_, AuditEventPage> {
        Box::pin(async { todo!("Story 6 Step 2") })
    }
}

fn authorize_document_update(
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

fn build_initial_state(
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
        };
        Ok((PromiseStatus::Pending, Some(task)))
    } else if deadline <= now {
        Ok((PromiseStatus::Resolved, None))
    } else {
        Ok((PromiseStatus::Pending, None))
    }
}

#[allow(clippy::needless_pass_by_value)]
fn map_storage_err(err: StorageError) -> PromiseStoreError {
    PromiseStoreError::Storage(err.to_string())
}

fn u64_to_i64(value: u64) -> i64 {
    i64::try_from(value).unwrap_or(i64::MAX)
}

fn i64_to_u64(value: i64) -> u64 {
    u64::try_from(value).unwrap_or(0)
}

fn promise_id_param(id: PromiseId) -> DataValue {
    DataValue::Text(id.as_uuid().to_string())
}

fn opt_promise_id_param(id: Option<PromiseId>) -> DataValue {
    match id {
        Some(value) => promise_id_param(value),
        None => DataValue::Null,
    }
}

fn task_id_param(id: TaskId) -> DataValue {
    DataValue::Text(id.as_uuid().to_string())
}

fn actor_param(actor: &ActorPublicKey) -> DataValue {
    DataValue::Text(hex::encode(actor.as_bytes()))
}

fn opt_actor_param(actor: Option<&ActorPublicKey>) -> DataValue {
    match actor {
        Some(key) => actor_param(key),
        None => DataValue::Null,
    }
}

fn opt_blob_param(bytes: Option<&[u8]>) -> DataValue {
    match bytes {
        Some(data) => DataValue::Blob(data.to_vec()),
        None => DataValue::Null,
    }
}

fn opt_text_param(value: Option<String>) -> DataValue {
    match value {
        Some(text) => DataValue::Text(text),
        None => DataValue::Null,
    }
}

fn encode_opt_payload_params(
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

fn opt_u64_param(value: Option<u64>) -> DataValue {
    match value {
        Some(num) => DataValue::Integer(u64_to_i64(num)),
        None => DataValue::Null,
    }
}

fn decode_uuid_v8(raw: &str) -> Result<UuidV8, PromiseStoreError> {
    raw.parse::<UuidV8>()
        .map_err(|err| PromiseStoreError::Storage(format!("invalid UUID v8 column '{raw}': {err}")))
}

fn decode_promise_id(raw: &str) -> Result<PromiseId, PromiseStoreError> {
    decode_uuid_v8(raw).map(PromiseId::from_uuid)
}

fn decode_task_id(raw: &str) -> Result<TaskId, PromiseStoreError> {
    decode_uuid_v8(raw).map(TaskId::from_uuid)
}

fn decode_data_hash(raw: &str) -> Result<[u8; 32], PromiseStoreError> {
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

fn decode_actor_key(raw: &str) -> Result<ActorPublicKey, PromiseStoreError> {
    let bytes = hex::decode(raw).map_err(|err| {
        PromiseStoreError::Storage(format!("invalid hex in actor key column: {err}"))
    })?;
    Ok(ActorPublicKey::new(bytes))
}

const fn promise_status_to_str(status: PromiseStatus) -> &'static str {
    match status {
        PromiseStatus::Pending => "pending",
        PromiseStatus::Resolved => "resolved",
        PromiseStatus::RejectedFailed => "rejected_failed",
        PromiseStatus::RejectedTimeout => "rejected_timeout",
        PromiseStatus::RejectedCancelled => "rejected_cancelled",
    }
}

fn str_to_promise_status(raw: &str) -> Result<PromiseStatus, PromiseStoreError> {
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

const fn task_status_to_str(status: TaskStatus) -> &'static str {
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

fn str_to_task_status(raw: &str) -> Result<TaskStatus, PromiseStoreError> {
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

fn decode_optional_task(row: &SqlRow) -> Result<Option<Task>, PromiseStoreError> {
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
    }))
}

fn decode_promise_row(row: &SqlRow) -> Result<Promise, PromiseStoreError> {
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
        deadline,
        status,
        task,
        document,
        document_version,
    })
}
