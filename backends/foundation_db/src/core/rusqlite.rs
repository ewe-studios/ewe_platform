//! Configuration and SQL behavior shared by the SQLite store hosts.

use std::{path::PathBuf, time::Duration};

#[cfg(any(not(target_family = "wasm"), feature = "rusqlite-worker"))]
use ::rusqlite::types::{Assign, ToSql, ValueRef};

#[cfg(any(not(target_family = "wasm"), feature = "rusqlite-worker"))]
use crate::{DataValue, SqlRow};
use crate::{StorageError, StorageResult};

/// Selects where SQLite stores its database.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RusqliteLocation {
    /// Keep the database in memory for the lifetime of this store.
    Memory,
    /// Open a native database file.
    File(PathBuf),
    /// Open a named database in the browser's origin private file system.
    Opfs(String),
}

/// Configures a SQLite store and the limits of its operations.
#[derive(Clone, Debug)]
pub struct RusqliteConfig {
    location: RusqliteLocation,
    max_batch_len: usize,
    queue_capacity: usize,
    idle_timeout: Duration,
    lock_timeout: Duration,
    pool_capacity: u32,
    worker_module: String,
    startup_timeout: Duration,
}

impl RusqliteConfig {
    fn new(location: RusqliteLocation) -> Self {
        Self {
            location,
            max_batch_len: 1_000,
            queue_capacity: 32,
            idle_timeout: Duration::from_secs(30),
            lock_timeout: Duration::from_secs(30),
            pool_capacity: 6,
            worker_module: "/rusqlite.js".to_owned(),
            startup_timeout: Duration::from_secs(30),
        }
    }

    /// Make an isolated memory database.
    #[must_use]
    pub fn memory() -> Self {
        Self::new(RusqliteLocation::Memory)
    }

    /// Open or create a database at a native file path.
    #[must_use]
    pub fn file(path: impl Into<PathBuf>) -> Self {
        Self::new(RusqliteLocation::File(path.into()))
    }

    /// Open or create a named database at this browser origin.
    #[must_use]
    pub fn opfs(name: impl Into<String>) -> Self {
        Self::new(RusqliteLocation::Opfs(name.into()))
    }

    /// Get the selected database location.
    #[must_use]
    pub const fn location(&self) -> &RusqliteLocation {
        &self.location
    }

    /// Get the maximum number of statements per parameterized batch.
    #[must_use]
    pub const fn max_batch_len(&self) -> usize {
        self.max_batch_len
    }

    /// Set the maximum number of statements per parameterized batch.
    /// The default is 1,000 statements.
    #[must_use]
    pub const fn with_max_batch_len(mut self, limit: usize) -> Self {
        self.max_batch_len = limit;
        self
    }

    /// Get the maximum number of admitted operations.
    #[must_use]
    pub const fn queue_capacity(&self) -> usize {
        self.queue_capacity
    }

    /// Limit active and waiting operations. The default is 32.
    #[must_use]
    pub const fn with_queue_capacity(mut self, capacity: usize) -> Self {
        self.queue_capacity = capacity;
        self
    }

    /// Get the maximum time a cursor can wait for another row request.
    #[must_use]
    pub const fn idle_timeout(&self) -> Duration {
        self.idle_timeout
    }

    /// Set the cursor idle timeout. The default is 30 seconds.
    #[must_use]
    pub const fn with_idle_timeout(mut self, timeout: Duration) -> Self {
        self.idle_timeout = timeout;
        self
    }

    /// Get the maximum time to wait for a database lease.
    #[must_use]
    pub const fn lock_timeout(&self) -> Duration {
        self.lock_timeout
    }

    /// Set the lock wait. The default matches `SQLx`'s 30-second pool acquire timeout.
    #[must_use]
    pub const fn with_lock_timeout(mut self, timeout: Duration) -> Self {
        self.lock_timeout = timeout;
        self
    }

    /// Get the number of private file handles available to the browser pool.
    #[must_use]
    pub const fn pool_capacity(&self) -> u32 {
        self.pool_capacity
    }

    /// Set the browser pool size. The default is six files, matching `sqlite-wasm-vfs`.
    #[must_use]
    pub const fn with_pool_capacity(mut self, capacity: u32) -> Self {
        self.pool_capacity = capacity;
        self
    }

    /// Get the browser worker module address.
    #[must_use]
    pub fn worker_module(&self) -> &str {
        &self.worker_module
    }

    /// Set the browser worker module address. The default is `/rusqlite.js`.
    #[must_use]
    pub fn with_worker_module(mut self, module: impl Into<String>) -> Self {
        self.worker_module = module.into();
        self
    }

    /// Get the maximum time to start the browser worker.
    #[must_use]
    pub const fn startup_timeout(&self) -> Duration {
        self.startup_timeout
    }

    /// Set the browser worker startup timeout. The default is 30 seconds.
    #[must_use]
    pub const fn with_startup_timeout(mut self, timeout: Duration) -> Self {
        self.startup_timeout = timeout;
        self
    }

    pub(crate) fn validate(&self) -> StorageResult<()> {
        let invalid = |message: &str| StorageError::RusqliteConfig(message.into());
        if self.max_batch_len == 0
            || self.queue_capacity == 0
            || self.idle_timeout.is_zero()
            || self.lock_timeout.is_zero()
            || self.startup_timeout.is_zero()
        {
            return Err(invalid("Batch and operation limits must be positive"));
        }
        match &self.location {
            RusqliteLocation::Memory => {}
            RusqliteLocation::File(path) => {
                if cfg!(target_family = "wasm") {
                    return Err(invalid("File mode requires a native host"));
                }
                if path.as_os_str().is_empty()
                    || path.as_os_str().as_encoded_bytes().contains(&0)
                    || path
                        .to_str()
                        .is_some_and(|name| name == ":memory:" || name.starts_with("file:"))
                {
                    return Err(invalid("File mode requires a nonempty file path"));
                }
            }
            RusqliteLocation::Opfs(name) => {
                if !cfg!(target_family = "wasm") {
                    return Err(invalid("OPFS mode requires a browser host"));
                }
                if name.trim().is_empty()
                    || matches!(name.as_str(), "." | ".." | ":memory:")
                    || name.contains(['/', '\\', ':'])
                    || name.chars().any(char::is_control)
                    || self.pool_capacity == 0
                {
                    return Err(invalid(
                        "OPFS mode requires a valid name and a nonempty pool",
                    ));
                }
            }
        }
        if cfg!(target_family = "wasm") && self.worker_module.trim().is_empty() {
            return Err(invalid("Browser mode requires a worker module"));
        }
        Ok(())
    }
}

#[cfg(any(not(target_family = "wasm"), feature = "rusqlite-worker"))]
struct Parameter<'a>(&'a DataValue);

#[cfg(any(not(target_family = "wasm"), feature = "rusqlite-worker"))]
impl ToSql for Parameter<'_> {
    fn to_sql(&self, target: Assign<'_>) -> ::rusqlite::Result<()> {
        let value = match self.0 {
            DataValue::Null => ValueRef::Null,
            DataValue::Integer(value) => ValueRef::Integer(*value),
            DataValue::Real(value) => ValueRef::Real(*value),
            DataValue::Text(value) => ValueRef::Text(value.as_bytes()),
            DataValue::Blob(value) => ValueRef::Blob(value),
        };
        value.to_sql(target)
    }
}

#[cfg(any(not(target_family = "wasm"), feature = "rusqlite-worker"))]
pub(crate) fn bind(values: &[DataValue]) -> impl ::rusqlite::Params + '_ {
    ::rusqlite::params_from_iter(values.iter().map(Parameter))
}

#[cfg(any(not(target_family = "wasm"), feature = "rusqlite-worker"))]
pub(crate) fn owned_row(columns: &[String], row: &::rusqlite::Row<'_>) -> StorageResult<SqlRow> {
    let values = columns
        .iter()
        .enumerate()
        .map(|(index, name)| {
            let value = match row.get_ref(index)? {
                ValueRef::Null => DataValue::Null,
                ValueRef::Integer(value) => DataValue::Integer(value),
                ValueRef::Real(value) => DataValue::Real(value),
                ValueRef::Text(value) => DataValue::Text(
                    std::str::from_utf8(value)
                        .map_err(|error| StorageError::SqlConversion(error.to_string()))?
                        .to_owned(),
                ),
                ValueRef::Blob(value) => DataValue::Blob(value.to_vec()),
            };
            Ok((name.clone(), value))
        })
        .collect::<StorageResult<_>>()?;
    Ok(SqlRow::new(values))
}

pub(crate) fn check_batch_len(len: usize, max_batch_len: usize) -> StorageResult<()> {
    if len > max_batch_len {
        return Err(StorageError::RusqliteConfig(
            "The parameterized batch exceeds its statement limit".into(),
        ));
    }
    Ok(())
}

#[cfg(any(not(target_family = "wasm"), feature = "rusqlite-worker"))]
pub(crate) fn execute_batch_statements(
    connection: &mut ::rusqlite::Connection,
    statements: &[(String, Vec<DataValue>)],
    max_batch_len: usize,
) -> StorageResult<()> {
    use ::rusqlite::hooks::{AuthAction, AuthContext, Authorization};

    check_batch_len(statements.len(), max_batch_len)?;
    connection.execute_batch("BEGIN IMMEDIATE")?;
    let installed = connection.authorizer(Some(|context: AuthContext<'_>| match context.action {
        AuthAction::Transaction { .. }
        | AuthAction::Savepoint { .. }
        | AuthAction::Attach { .. }
        | AuthAction::Detach { .. } => Authorization::Deny,
        _ => Authorization::Allow,
    }));
    let executed = installed.and_then(|()| {
        for (sql, values) in statements {
            connection.execute(sql, bind(values))?;
        }
        Ok(())
    });
    let removed = connection.authorizer(None::<fn(AuthContext<'_>) -> Authorization>);
    let result = removed
        .and(executed)
        .and_then(|()| connection.execute_batch("COMMIT"));
    match result {
        Ok(()) => Ok(()),
        Err(error) => {
            if !connection.is_autocommit() {
                connection.execute_batch("ROLLBACK").map_err(|rollback| {
                    StorageError::Backend(format!(
                        "SQLite statement failed: {error}. Rollback failed: {rollback}"
                    ))
                })?;
            }
            Err(error.into())
        }
    }
}
