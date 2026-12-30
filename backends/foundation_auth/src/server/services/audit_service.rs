//! Fail-closed audit logging for mutating identity provider operations.
//!
//! Each mutating route writes a [`AuditOutcome::Pending`] record before it
//! changes state. When `IdpConfig::audit_required` is `true`, a failure to
//! persist the pending record aborts the mutation and returns HTTP `503`.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use derive_more::{Display, Error};
use foundation_context::Ctx;
use foundation_db::core::storage_provider::{DataValue, QueryStore};
use serde::{Deserialize, Serialize};
use tracing::{debug, error, warn};

/// Lifecycle state of an audit entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuditOutcome {
    /// Mutation has not executed yet.
    Pending,
    /// Mutation completed successfully.
    Succeeded,
    /// Mutation failed with an error.
    Failed,
}

/// One audit record written around a mutating route.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuditRecord {
    /// Unique identifier for this audit record.
    pub id: String,
    /// Actor user ID, if authenticated.
    pub actor_id: Option<String>,
    /// Logical action name (for example `user.update`).
    pub action: String,
    /// Resource kind affected by the action (for example `user`).
    pub resource_type: String,
    /// Target resource identifier, if known.
    pub resource_id: Option<String>,
    /// Caller Internet Protocol (IP) address, if supplied.
    pub ip_address: Option<String>,
    /// Caller `User-Agent` header, if supplied.
    pub user_agent: Option<String>,
    /// Additional structured context for the pending entry.
    pub metadata: serde_json::Value,
    /// Creation timestamp in Unix epoch milliseconds.
    pub created_at: i64,
    /// Current lifecycle status.
    pub outcome: AuditOutcome,
    /// Optional completion detail or truncated error text.
    pub detail: Option<String>,
}

/// Error returned by an [`AuditSink`].
#[derive(Debug, Display, Error)]
pub enum AuditError {
    /// Storage backend failed while writing an audit entry.
    #[display("audit storage error: {_0}")]
    Storage(#[error(not(source))] String),
    /// Serialization failed while encoding audit metadata.
    #[display("audit serialization error: {_0}")]
    Serialization(#[error(not(source))] String),
    /// Test or circuit-breaker failure injected into the sink.
    #[display("audit sink unavailable: {_0}")]
    Unavailable(#[error(not(source))] String),
}

/// Persistent destination for fail-closed audit records.
#[async_trait::async_trait]
pub trait AuditSink: Send + Sync + 'static {
    /// Persist a pending record before the mutation runs.
    async fn record_pending(&self, record: &AuditRecord) -> Result<(), AuditError>;

    /// Mark a pending record as succeeded after the mutation completes.
    async fn mark_succeeded(&self, id: &str, detail: Option<&str>) -> Result<(), AuditError>;

    /// Mark a pending record as failed after the mutation returns an error.
    async fn mark_failed(&self, id: &str, error: &str) -> Result<(), AuditError>;
}

/// Audit sink backed by the existing `audit_logs` Structured Query Language (SQL) table.
///
/// Stores lifecycle status and error detail inside the `changes` JSON column so
/// no database migration is required.
pub struct SqlAuditSink {
    store: Arc<dyn QueryStore>,
    _ctx: Ctx,
}

impl SqlAuditSink {
    /// Create a SQL audit sink over `store`.
    #[must_use]
    pub fn new(store: Arc<dyn QueryStore>, ctx: Ctx) -> Self {
        Self { store, _ctx: ctx }
    }
}

#[async_trait::async_trait]
impl AuditSink for SqlAuditSink {
    #[tracing::instrument(skip_all, fields(audit_id = %record.id, action = %record.action))]
    async fn record_pending(&self, record: &AuditRecord) -> Result<(), AuditError> {
        let changes = serde_json::json!({
            "status": "pending",
            "actor_id": record.actor_id,
            "metadata": record.metadata,
        });
        let changes_json = serde_json::to_string(&changes)
            .map_err(|e| AuditError::Serialization(e.to_string()))?;
        let user_id = record
            .actor_id
            .as_deref()
            .filter(|id| !id.is_empty())
            .map_or(DataValue::Null, |id| DataValue::Text(id.to_string()));
        let resource_id = record
            .resource_id
            .as_deref()
            .map_or(DataValue::Null, |id| DataValue::Text(id.to_string()));
        let ip = record
            .ip_address
            .as_deref()
            .map_or(DataValue::Null, |v| DataValue::Text(v.to_string()));
        let ua = record
            .user_agent
            .as_deref()
            .map_or(DataValue::Null, |v| DataValue::Text(v.to_string()));

        let sql = "INSERT INTO audit_logs (id, user_id, action, resource_type, resource_id, changes, ip_address, user_agent, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)";
        self.store
            .execute(
                sql,
                &[
                    DataValue::Text(record.id.clone()),
                    user_id,
                    DataValue::Text(record.action.clone()),
                    DataValue::Text(record.resource_type.clone()),
                    resource_id,
                    DataValue::Text(changes_json),
                    ip,
                    ua,
                    DataValue::Integer(record.created_at),
                ],
            )
            .await
            .map_err(|e| {
                error!(error = %e, "failed to record pending audit log");
                AuditError::Storage(e.to_string())
            })?;
        debug!(action = %record.action, "recorded pending audit log");
        Ok(())
    }

    #[tracing::instrument(skip_all, fields(audit_id = %id))]
    async fn mark_succeeded(&self, id: &str, detail: Option<&str>) -> Result<(), AuditError> {
        let changes = serde_json::json!({
            "status": "succeeded",
            "detail": detail,
        });
        let changes_json = serde_json::to_string(&changes)
            .map_err(|e| AuditError::Serialization(e.to_string()))?;
        let sql = "UPDATE audit_logs SET changes = ? WHERE id = ?";
        self.store
            .execute(
                sql,
                &[
                    DataValue::Text(changes_json),
                    DataValue::Text(id.to_string()),
                ],
            )
            .await
            .map_err(|e| {
                warn!(error = %e, "failed to mark audit log succeeded");
                AuditError::Storage(e.to_string())
            })?;
        Ok(())
    }

    #[tracing::instrument(skip_all, fields(audit_id = %id))]
    async fn mark_failed(&self, id: &str, error_message: &str) -> Result<(), AuditError> {
        let changes = serde_json::json!({
            "status": "failed",
            "error": error_message,
        });
        let changes_json = serde_json::to_string(&changes)
            .map_err(|e| AuditError::Serialization(e.to_string()))?;
        let sql = "UPDATE audit_logs SET changes = ? WHERE id = ?";
        self.store
            .execute(
                sql,
                &[
                    DataValue::Text(changes_json),
                    DataValue::Text(id.to_string()),
                ],
            )
            .await
            .map_err(|e| {
                warn!(error = %e, "failed to mark audit log failed");
                AuditError::Storage(e.to_string())
            })?;
        Ok(())
    }
}

/// In-memory audit sink with optional failure injection for tests.
#[derive(Debug, Default)]
pub struct MemoryAuditSink {
    records: Mutex<Vec<AuditRecord>>,
    fail_pending: AtomicBool,
    fail_update: AtomicBool,
}

impl MemoryAuditSink {
    /// Create an empty in-memory audit sink.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Enable or disable injected failures on [`AuditSink::record_pending`].
    pub fn set_fail_pending(&self, fail: bool) {
        self.fail_pending.store(fail, Ordering::SeqCst);
    }

    /// Enable or disable injected failures on status updates.
    pub fn set_fail_update(&self, fail: bool) {
        self.fail_update.store(fail, Ordering::SeqCst);
    }

    /// Return a snapshot of all recorded entries.
    #[must_use]
    pub fn records(&self) -> Vec<AuditRecord> {
        self.records.lock().map_or_default(|guard| guard.clone())
    }
}

#[async_trait::async_trait]
impl AuditSink for MemoryAuditSink {
    async fn record_pending(&self, record: &AuditRecord) -> Result<(), AuditError> {
        if self.fail_pending.load(Ordering::SeqCst) {
            return Err(AuditError::Unavailable("injected pending failure".into()));
        }
        let mut guard = self
            .records
            .lock()
            .map_err(|_| AuditError::Storage("audit mutex poisoned".into()))?;
        guard.push(record.clone());
        Ok(())
    }

    async fn mark_succeeded(&self, id: &str, detail: Option<&str>) -> Result<(), AuditError> {
        if self.fail_update.load(Ordering::SeqCst) {
            return Err(AuditError::Unavailable("injected update failure".into()));
        }
        let mut guard = self
            .records
            .lock()
            .map_err(|_| AuditError::Storage("audit mutex poisoned".into()))?;
        if let Some(entry) = guard.iter_mut().find(|r| r.id == id) {
            entry.outcome = AuditOutcome::Succeeded;
            entry.detail = detail.map(String::from);
        }
        Ok(())
    }

    async fn mark_failed(&self, id: &str, error_message: &str) -> Result<(), AuditError> {
        if self.fail_update.load(Ordering::SeqCst) {
            return Err(AuditError::Unavailable("injected update failure".into()));
        }
        let mut guard = self
            .records
            .lock()
            .map_err(|_| AuditError::Storage("audit mutex poisoned".into()))?;
        if let Some(entry) = guard.iter_mut().find(|r| r.id == id) {
            entry.outcome = AuditOutcome::Failed;
            entry.detail = Some(error_message.to_string());
        }
        Ok(())
    }
}

/// Audit sink that discards all records.
///
/// Use only in environments that explicitly disable required audit logging.
#[derive(Debug, Default)]
pub struct NoopAuditSink;

#[async_trait::async_trait]
impl AuditSink for NoopAuditSink {
    async fn record_pending(&self, _record: &AuditRecord) -> Result<(), AuditError> {
        Ok(())
    }

    async fn mark_succeeded(&self, _id: &str, _detail: Option<&str>) -> Result<(), AuditError> {
        Ok(())
    }

    async fn mark_failed(&self, _id: &str, _error: &str) -> Result<(), AuditError> {
        Ok(())
    }
}
