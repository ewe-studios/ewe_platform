//! Append-only Durable Stream audit log with owner-only read enforcement.
//!
//! Every secret mutation, read, metadata listing, vault provisioning, token
//! issuance, and revocation appends an event to the stream. Only the platform
//! owner reads events from the stream. Service callers fail closed with
//! [`SecretsError::Forbidden`].

use std::sync::{Arc, Mutex};

use foundation_compact::time::unix_millis;
use foundation_context::Ctx;
use foundation_db::{DataValue, QueryStore, SqlRow};
use futures_util::StreamExt as _;
use serde::{Deserialize, Serialize};
use tracing::instrument;

use crate::error::SecretsError;
use crate::vault::VaultName;

/// Configuration for reading pages from the secret audit stream.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AuditStreamConfig {
    /// Default number of events returned when a caller omits a page limit.
    ///
    /// Defaults to 100 events, matching standard log-stream page sizes.
    pub default_read_limit: usize,
    /// Maximum number of events returned in one read call.
    ///
    /// Defaults to 1,000 events to bound response memory on Workers and servers.
    pub max_read_limit: usize,
}

impl Default for AuditStreamConfig {
    fn default() -> Self {
        Self {
            default_read_limit: 100,
            max_read_limit: 1_000,
        }
    }
}

impl AuditStreamConfig {
    /// Set the default read page size.
    #[must_use]
    pub fn with_default_read_limit(mut self, limit: usize) -> Self {
        self.default_read_limit = limit;
        self
    }

    /// Set the maximum read page size.
    #[must_use]
    pub fn with_max_read_limit(mut self, limit: usize) -> Self {
        self.max_read_limit = limit;
        self
    }

    /// Clamp a requested read limit into `[1, max_read_limit]`.
    #[must_use]
    pub fn clamp_limit(&self, requested: usize) -> usize {
        let limit = if requested == 0 {
            self.default_read_limit
        } else {
            requested
        };
        let cap = self.max_read_limit.max(1);
        limit.clamp(1, cap)
    }
}

/// Caller role checked before reading events from [`SecretAuditStream`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuditReaderRole {
    /// Platform owner with permission to inspect the audit stream.
    PlatformOwner,
    /// Service or workload token caller, always denied audit stream reads.
    ServiceCaller,
}

/// One append-only event recorded in the secret audit stream.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SecretAuditEvent {
    /// Monotonic stream sequence number assigned on append (starts at 1).
    pub seq: u64,
    /// Unique event identifier generated from the injected [`Ctx`].
    pub id: String,
    /// Wall-clock timestamp in Unix milliseconds from the injected clock.
    pub timestamp_ms: i64,
    /// Target vault name recorded for the event.
    pub vault: String,
    /// Authenticated actor subject or owner identifier.
    pub actor: String,
    /// Operation name, such as `secret.put`, `secret.get`, or `token.revoked`.
    pub action: String,
    /// Target secret scope name.
    pub scope: String,
    /// Optional target secret name inside the scope.
    pub name: Option<String>,
    /// Outcome label, such as `ok`, `not_found`, `denied`, or `revoked`.
    pub outcome: String,
    /// Optional non-secret diagnostic detail.
    pub detail: Option<String>,
}

/// Build an unsigned [`SecretAuditEvent`] using the clock and identifier
/// generator in `ctx`.
#[must_use]
#[allow(clippy::too_many_arguments)]
pub fn new_audit_event(
    ctx: &Ctx,
    vault: impl Into<String>,
    actor: impl Into<String>,
    action: impl Into<String>,
    scope: impl Into<String>,
    name: Option<String>,
    outcome: impl Into<String>,
    detail: Option<String>,
) -> SecretAuditEvent {
    let id = ctx.env().map_or_else(
        || ctx.unique("audit").to_string(),
        |env| env.ids().next_id().to_string(),
    );
    let timestamp_ms = unix_millis(ctx.clock().wall_now());
    SecretAuditEvent {
        seq: 0,
        id,
        timestamp_ms,
        vault: vault.into(),
        actor: actor.into(),
        action: action.into(),
        scope: scope.into(),
        name,
        outcome: outcome.into(),
        detail,
    }
}

/// Durable Stream append-only audit log interface.
#[async_trait::async_trait]
pub trait SecretAuditStream: Send + Sync + 'static {
    /// Append one event and return its assigned monotonic sequence number.
    ///
    /// # Errors
    /// Returns [`SecretsError::Storage`] when persistence fails.
    async fn append(&self, event: SecretAuditEvent) -> Result<u64, SecretsError>;

    /// Read events across all vaults with sequence numbers greater than `since_seq`.
    ///
    /// # Errors
    /// Returns [`SecretsError::Forbidden`] when `reader_role` is not
    /// [`AuditReaderRole::PlatformOwner`], or [`SecretsError::Storage`] on
    /// storage failure.
    async fn read_events(
        &self,
        reader_role: AuditReaderRole,
        since_seq: u64,
        limit: usize,
    ) -> Result<Vec<SecretAuditEvent>, SecretsError>;

    /// Read events for `vault` with sequence numbers greater than `since_seq`.
    ///
    /// # Errors
    /// Returns [`SecretsError::Forbidden`] when `reader_role` is not
    /// [`AuditReaderRole::PlatformOwner`], or [`SecretsError::Storage`] on
    /// storage failure.
    async fn read_vault_events(
        &self,
        reader_role: AuditReaderRole,
        vault: &VaultName,
        since_seq: u64,
        limit: usize,
    ) -> Result<Vec<SecretAuditEvent>, SecretsError>;
}

/// Enforce fail-closed owner-only read access on the audit stream.
fn ensure_owner_reader(reader_role: AuditReaderRole) -> Result<(), SecretsError> {
    match reader_role {
        AuditReaderRole::PlatformOwner => Ok(()),
        AuditReaderRole::ServiceCaller => Err(SecretsError::Forbidden(
            "only the platform owner can read the secret audit stream".to_string(),
        )),
    }
}

/// In-memory append-only [`SecretAuditStream`] for tests and deterministic runs.
#[derive(Debug)]
pub struct MemoryAuditStream {
    events: Mutex<Vec<SecretAuditEvent>>,
    config: AuditStreamConfig,
}

impl Default for MemoryAuditStream {
    fn default() -> Self {
        Self::new(AuditStreamConfig::default())
    }
}

impl MemoryAuditStream {
    /// Create an empty in-memory audit stream with `config`.
    #[must_use]
    pub fn new(config: AuditStreamConfig) -> Self {
        Self {
            events: Mutex::new(Vec::new()),
            config,
        }
    }
}

#[async_trait::async_trait]
impl SecretAuditStream for MemoryAuditStream {
    #[instrument(skip(self, event), fields(vault = %event.vault, action = %event.action, scope = %event.scope, outcome = %event.outcome))]
    async fn append(&self, mut event: SecretAuditEvent) -> Result<u64, SecretsError> {
        let mut events = self
            .events
            .lock()
            .map_err(|e| SecretsError::Storage(format!("audit stream lock poisoned: {e}")))?;
        let seq = u64::try_from(events.len())
            .unwrap_or(u64::MAX)
            .saturating_add(1);
        event.seq = seq;
        events.push(event);
        Ok(seq)
    }

    #[instrument(skip(self), fields(?reader_role, since_seq, limit))]
    async fn read_events(
        &self,
        reader_role: AuditReaderRole,
        since_seq: u64,
        limit: usize,
    ) -> Result<Vec<SecretAuditEvent>, SecretsError> {
        ensure_owner_reader(reader_role)?;
        let cap = self.config.clamp_limit(limit);
        let events = self
            .events
            .lock()
            .map_err(|e| SecretsError::Storage(format!("audit stream lock poisoned: {e}")))?;
        Ok(events
            .iter()
            .filter(|event| event.seq > since_seq)
            .take(cap)
            .cloned()
            .collect())
    }

    #[instrument(skip(self), fields(?reader_role, vault = %vault, since_seq, limit))]
    async fn read_vault_events(
        &self,
        reader_role: AuditReaderRole,
        vault: &VaultName,
        since_seq: u64,
        limit: usize,
    ) -> Result<Vec<SecretAuditEvent>, SecretsError> {
        ensure_owner_reader(reader_role)?;
        let cap = self.config.clamp_limit(limit);
        let events = self
            .events
            .lock()
            .map_err(|e| SecretsError::Storage(format!("audit stream lock poisoned: {e}")))?;
        Ok(events
            .iter()
            .filter(|event| event.vault == vault.as_str() && event.seq > since_seq)
            .take(cap)
            .cloned()
            .collect())
    }
}

/// Structured Query Language (SQL) audit stream backed by [`QueryStore`].
pub struct SqlAuditStream<QS: QueryStore + ?Sized + 'static> {
    store: Arc<QS>,
    config: AuditStreamConfig,
}

impl<QS: QueryStore + ?Sized + 'static> std::fmt::Debug for SqlAuditStream<QS> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SqlAuditStream")
            .field("config", &self.config)
            .finish_non_exhaustive()
    }
}

impl<QS: QueryStore + ?Sized + 'static> SqlAuditStream<QS> {
    /// Create a SQL-backed audit stream over `store`.
    #[must_use]
    pub fn new(store: Arc<QS>, config: AuditStreamConfig) -> Self {
        Self { store, config }
    }

    fn rewrite(&self, sql: &str) -> String {
        self.store.dialect().rewrite_placeholders(sql)
    }
}

fn parse_audit_row(row: &SqlRow) -> Result<SecretAuditEvent, SecretsError> {
    let seq_raw: i64 = row
        .get_by_name("seq")
        .map_err(|e| SecretsError::Storage(format!("audit seq column: {e}")))?;
    let seq = u64::try_from(seq_raw)
        .map_err(|_| SecretsError::Storage(format!("negative audit seq {seq_raw}")))?;
    let id: String = row
        .get_by_name("event_id")
        .map_err(|e| SecretsError::Storage(format!("audit event_id column: {e}")))?;
    let timestamp_ms: i64 = row
        .get_by_name("timestamp_ms")
        .map_err(|e| SecretsError::Storage(format!("audit timestamp_ms column: {e}")))?;
    let vault: String = row
        .get_by_name("vault_name")
        .map_err(|e| SecretsError::Storage(format!("audit vault_name column: {e}")))?;
    let actor: String = row
        .get_by_name("actor")
        .map_err(|e| SecretsError::Storage(format!("audit actor column: {e}")))?;
    let action: String = row
        .get_by_name("action")
        .map_err(|e| SecretsError::Storage(format!("audit action column: {e}")))?;
    let scope: String = row
        .get_by_name("scope")
        .map_err(|e| SecretsError::Storage(format!("audit scope column: {e}")))?;
    let name: Option<String> = row
        .get_by_name("name")
        .map_err(|e| SecretsError::Storage(format!("audit name column: {e}")))?;
    let outcome: String = row
        .get_by_name("outcome")
        .map_err(|e| SecretsError::Storage(format!("audit outcome column: {e}")))?;
    let detail: Option<String> = row
        .get_by_name("detail")
        .map_err(|e| SecretsError::Storage(format!("audit detail column: {e}")))?;
    Ok(SecretAuditEvent {
        seq,
        id,
        timestamp_ms,
        vault,
        actor,
        action,
        scope,
        name,
        outcome,
        detail,
    })
}

#[async_trait::async_trait]
impl<QS: QueryStore + ?Sized + 'static> SecretAuditStream for SqlAuditStream<QS> {
    #[instrument(skip(self, event), fields(vault = %event.vault, action = %event.action, scope = %event.scope, outcome = %event.outcome))]
    async fn append(&self, event: SecretAuditEvent) -> Result<u64, SecretsError> {
        let current_max = {
            let mut seq_stream = self
                .store
                .query(
                    "SELECT COALESCE(MAX(seq), 0) AS max_seq FROM secret_audit_stream",
                    &[],
                )
                .await
                .map_err(|e| SecretsError::Storage(format!("reading audit sequence: {e}")))?;
            match seq_stream.next().await {
                Some(Ok(row)) => row
                    .get_by_name::<i64>("max_seq")
                    .map_err(|e| SecretsError::Storage(format!("reading max_seq: {e}")))?,
                Some(Err(e)) => {
                    return Err(SecretsError::Storage(format!(
                        "reading audit sequence: {e}"
                    )));
                }
                None => 0,
            }
        };
        let next_seq = current_max.saturating_add(1);
        let sql = self.rewrite(
            "INSERT INTO secret_audit_stream \
             (seq, event_id, timestamp_ms, vault_name, actor, action, scope, name, outcome, detail) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        );
        self.store
            .execute(
                &sql,
                &[
                    DataValue::Integer(next_seq),
                    DataValue::Text(event.id),
                    DataValue::Integer(event.timestamp_ms),
                    DataValue::Text(event.vault),
                    DataValue::Text(event.actor),
                    DataValue::Text(event.action),
                    DataValue::Text(event.scope),
                    event.name.map_or(DataValue::Null, DataValue::Text),
                    DataValue::Text(event.outcome),
                    event.detail.map_or(DataValue::Null, DataValue::Text),
                ],
            )
            .await
            .map_err(|e| SecretsError::Storage(format!("inserting audit event: {e}")))?;
        u64::try_from(next_seq)
            .map_err(|_| SecretsError::Storage("audit sequence overflow".to_string()))
    }

    #[instrument(skip(self), fields(?reader_role, since_seq, limit))]
    async fn read_events(
        &self,
        reader_role: AuditReaderRole,
        since_seq: u64,
        limit: usize,
    ) -> Result<Vec<SecretAuditEvent>, SecretsError> {
        ensure_owner_reader(reader_role)?;
        let cap = self.config.clamp_limit(limit);
        let since_i64 = i64::try_from(since_seq).unwrap_or(i64::MAX);
        let limit_i64 = i64::try_from(cap).unwrap_or(i64::MAX);
        let sql = self.rewrite(
            "SELECT seq, event_id, timestamp_ms, vault_name, actor, action, scope, name, outcome, detail \
             FROM secret_audit_stream \
             WHERE seq > ? \
             ORDER BY seq ASC \
             LIMIT ?",
        );
        let rows = self
            .store
            .query(
                &sql,
                &[DataValue::Integer(since_i64), DataValue::Integer(limit_i64)],
            )
            .await
            .map_err(|e| SecretsError::Storage(format!("querying audit stream: {e}")))?
            .collect_all()
            .await
            .map_err(|e| SecretsError::Storage(format!("collecting audit stream rows: {e}")))?;
        rows.iter().map(parse_audit_row).collect()
    }

    #[instrument(skip(self), fields(?reader_role, vault = %vault, since_seq, limit))]
    async fn read_vault_events(
        &self,
        reader_role: AuditReaderRole,
        vault: &VaultName,
        since_seq: u64,
        limit: usize,
    ) -> Result<Vec<SecretAuditEvent>, SecretsError> {
        ensure_owner_reader(reader_role)?;
        let cap = self.config.clamp_limit(limit);
        let since_i64 = i64::try_from(since_seq).unwrap_or(i64::MAX);
        let limit_i64 = i64::try_from(cap).unwrap_or(i64::MAX);
        let sql = self.rewrite(
            "SELECT seq, event_id, timestamp_ms, vault_name, actor, action, scope, name, outcome, detail \
             FROM secret_audit_stream \
             WHERE vault_name = ? AND seq > ? \
             ORDER BY seq ASC \
             LIMIT ?",
        );
        let rows = self
            .store
            .query(
                &sql,
                &[
                    DataValue::Text(vault.as_str().to_string()),
                    DataValue::Integer(since_i64),
                    DataValue::Integer(limit_i64),
                ],
            )
            .await
            .map_err(|e| SecretsError::Storage(format!("querying vault audit stream: {e}")))?
            .collect_all()
            .await
            .map_err(|e| {
                SecretsError::Storage(format!("collecting vault audit stream rows: {e}"))
            })?;
        rows.iter().map(parse_audit_row).collect()
    }
}
