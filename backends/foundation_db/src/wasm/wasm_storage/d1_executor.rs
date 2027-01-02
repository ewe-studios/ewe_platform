//! A Cloudflare D1 executor for the Durable Streams SQL virtual file system
//! (VFS).
//!
//! The VFS engine lives in `foundation_core::durable::streams::sql`. This file only maps
//! its three executor calls to D1: `prepare` and `bind` for a statement,
//! `raw` for a query and `batch` for an atomic transaction.
//!
//! D1 returns a JavaScript Number for every parameter. A 64-bit value past
//! 2^53 does not fit a Number, so this executor binds such a value as decimal
//! text; the typed SQLite column converts it back to an integer.

use foundation_compact::SendWrapper;
use foundation_core::durable::streams::sql::{
    SqlError, SqlExecutor, SqlFuture, SqlRow, SqlStatement,
};
use js_sys::{Array, Reflect};
use std::sync::Arc;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;

use super::sql_value::{js_to_value, value_to_js};
use crate::wasm::bindgen::{D1Database, D1DatabaseSession, D1PreparedStatement};

#[derive(Clone)]
enum D1ExecutorTarget {
    Database(Arc<D1Database>),
    Session {
        db: Arc<D1Database>,
        session: Arc<D1DatabaseSession>,
    },
}

impl D1ExecutorTarget {
    fn db(&self) -> &Arc<D1Database> {
        match self {
            Self::Database(db) | Self::Session { db, .. } => db,
        }
    }

    fn prepare(&self, sql: &str) -> D1PreparedStatement {
        match self {
            Self::Database(db) => db.prepare(sql),
            Self::Session { session, .. } => session.prepare(sql),
        }
    }

    fn batch(&self, statements: Array) -> js_sys::Promise {
        match self {
            Self::Database(db) => db.batch(statements),
            Self::Session { session, .. } => session.batch(statements),
        }
    }

    fn bookmark(&self) -> Option<String> {
        match self {
            Self::Database(_) => None,
            Self::Session { session, .. } => session.get_bookmark(),
        }
    }
}

/// A D1-backed executor.
#[derive(Clone)]
pub struct D1Executor {
    target: D1ExecutorTarget,
}

impl D1Executor {
    /// Build an executor from a D1 binding.
    #[must_use]
    pub fn new(db: Arc<D1Database>) -> Self {
        Self {
            target: D1ExecutorTarget::Database(db),
        }
    }

    /// Extract the D1 binding from the Worker environment.
    ///
    /// # Errors
    ///
    /// Returns a JavaScript error when the binding is missing.
    pub fn from_env(env: &JsValue, binding: &str) -> Result<Self, JsError> {
        Ok(Self::new(Arc::new(D1Database::from_env(env, binding)?)))
    }

    /// Start a D1 database session with an optional constraint or bookmark token.
    ///
    /// Pass `Some("first-primary")` or a bookmark token from [`Self::get_bookmark`]
    /// to enforce read-your-writes consistency. Pass `None` or
    /// `Some("first-unconstrained")` to allow replica reads.
    #[must_use]
    pub fn with_session(&self, constraint_or_bookmark: Option<&str>) -> Self {
        let db = Arc::clone(self.target.db());
        let session = Arc::new(db.with_session(constraint_or_bookmark));
        Self {
            target: D1ExecutorTarget::Session { db, session },
        }
    }

    /// Return the latest bookmark token for this session, or `None` outside a session.
    #[must_use]
    pub fn get_bookmark(&self) -> Option<String> {
        self.target.bookmark()
    }

    fn prepare(&self, statement: &SqlStatement) -> D1PreparedStatement {
        let prepared = self.target.prepare(&statement.sql);
        if statement.params.is_empty() {
            return prepared;
        }
        let bound = Array::new();
        for value in &statement.params {
            bound.push(&value_to_js(value));
        }
        prepared.bind(bound)
    }
}

impl SqlExecutor for D1Executor {
    fn execute(&self, statement: SqlStatement) -> SqlFuture<'_, u64> {
        Box::pin(SendWrapper::new(async move {
            let prepared = self.prepare(&statement);
            let result = JsFuture::from(prepared.run())
                .await
                .map_err(|error| js_error(&error))?;
            changes(&result)
        }))
    }

    fn query(&self, statement: SqlStatement) -> SqlFuture<'_, Vec<SqlRow>> {
        Box::pin(SendWrapper::new(async move {
            let prepared = self.prepare(&statement);
            let result = JsFuture::from(prepared.raw())
                .await
                .map_err(|error| js_error(&error))?;
            rows(&result)
        }))
    }

    fn transaction(&self, statements: Vec<SqlStatement>) -> SqlFuture<'_, Vec<u64>> {
        Box::pin(SendWrapper::new(async move {
            let batch = Array::new();
            for statement in &statements {
                let prepared = self.prepare(statement);
                batch.push(&prepared.into());
            }
            let result = JsFuture::from(self.target.batch(batch))
                .await
                .map_err(|error| js_error(&error))?;
            let results = result
                .dyn_ref::<Array>()
                .ok_or_else(|| fail("the D1 batch returned no result array"))?;
            let mut counts = Vec::with_capacity(usize::try_from(results.length()).unwrap_or(0));
            for index in 0..results.length() {
                counts.push(changes(&results.get(index))?);
            }
            Ok(counts)
        }))
    }
}

fn fail(message: &str) -> SqlError {
    SqlError::Io(Box::new(std::io::Error::other(message.to_string())))
}

fn js_error(error: &JsValue) -> SqlError {
    SqlError::Io(Box::new(std::io::Error::other(format!(
        "D1 call failed: {error:?}"
    ))))
}

/// Read the changed-row count from one D1 result.
fn changes(result: &JsValue) -> Result<u64, SqlError> {
    let object = result
        .dyn_ref::<js_sys::Object>()
        .ok_or_else(|| fail("the D1 result is not an object"))?;
    if let Ok(success) = Reflect::get(object, &JsValue::from_str("success")) {
        if success.as_bool() == Some(false) {
            return Err(fail("a D1 batch statement failed"));
        }
    }
    let meta = Reflect::get(object, &JsValue::from_str("meta"))
        .ok()
        .and_then(|value| value.dyn_into::<js_sys::Object>().ok());
    let count = meta
        .and_then(|meta| Reflect::get(&meta, &JsValue::from_str("changes")).ok())
        .and_then(|value| value.as_f64())
        .unwrap_or(0.0);
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    Ok(count.max(0.0) as u64)
}

/// Read the rows of a `raw()` result, in column order.
fn rows(result: &JsValue) -> Result<Vec<SqlRow>, SqlError> {
    let rows = result
        .dyn_ref::<Array>()
        .ok_or_else(|| fail("the D1 raw query returned no row array"))?;
    let mut out = Vec::with_capacity(usize::try_from(rows.length()).unwrap_or(0));
    for row_index in 0..rows.length() {
        let row = rows
            .get(row_index)
            .dyn_into::<Array>()
            .map_err(|_| fail("a D1 raw row is not an array"))?;
        let mut values = Vec::with_capacity(usize::try_from(row.length()).unwrap_or(0));
        for column in 0..row.length() {
            values.push(js_to_value(&row.get(column)));
        }
        out.push(SqlRow::new(values));
    }
    Ok(out)
}
