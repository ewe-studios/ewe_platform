//! The dedicated worker owns each SQLite connection and its file handles.

use crate::{
    core::rusqlite::{bind, execute_batch_statements, owned_row},
    DataValue, StorageError, StorageResult,
};
use js_sys::{Function, Promise};
use rusqlite::{Connection, OpenFlags};
use sqlite_wasm_rs::WasmOsCallback;
use sqlite_wasm_vfs::sahpool::{install, OpfsSAHPoolCfgBuilder, OpfsSAHPoolUtil};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;

use super::protocol::{encode, Options, Request};

const VFS: &str = "foundation-db";
const DATABASE: &str = "main.sqlite3";

/// The worker calls this adapter while it holds the database lock.
#[wasm_bindgen]
pub struct SqliteWorker {
    options: Options,
    pool: Option<OpfsSAHPoolUtil>,
    connection: Option<Connection>,
}

#[wasm_bindgen]
impl SqliteWorker {
    /// Decode settings from the same site as the worker.
    ///
    /// # Errors
    /// Return an error if the settings do not match the protocol.
    #[wasm_bindgen(constructor)]
    pub fn new(options: JsValue) -> Result<SqliteWorker, JsValue> {
        let options = serde_wasm_bindgen::from_value(options)?;
        Ok(Self {
            options,
            pool: None,
            connection: None,
        })
    }

    /// Run one request. The caller grants credit for one row at a time.
    ///
    /// # Errors
    /// Report access, query and channel errors to the caller.
    pub async fn dispatch(&mut self, request: JsValue, send: Function) -> Result<JsValue, JsValue> {
        let operation: Request = serde_wasm_bindgen::from_value(request)?;
        if let Some(name) = &self.options.name {
            if self.pool.is_none() {
                // Hash the logical name to keep each pool in one safe directory.
                use sha2::{Digest, Sha256};
                let directory = format!(
                    ".foundation-db-{}",
                    hex::encode(Sha256::digest(name.as_bytes()))
                );
                let config = OpfsSAHPoolCfgBuilder::new()
                    .directory(&directory)
                    .vfs_name(VFS)
                    .initial_capacity(self.options.capacity)
                    .build();
                self.pool = Some(
                    install::<WasmOsCallback>(&config, false)
                        .await
                        .map_err(error)?,
                );
            }
            let pool = self.pool.as_ref().ok_or("Missing browser file pool.")?;
            if pool.is_paused() {
                pool.resume().await.map_err(error)?;
            }
        }
        if self.connection.is_none() {
            let connection = if self.pool.is_some() {
                Connection::open_with_flags_and_vfs(
                    DATABASE,
                    OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_CREATE,
                    VFS,
                )
            } else {
                Connection::open_in_memory()
            }
            .map_err(error)?;
            // Force SQLite to read the schema before the store reports success.
            connection
                .query_row("PRAGMA schema_version", [], |row| row.get::<_, i64>(0))
                .map_err(error)?;
            self.connection = Some(connection);
        }
        let db = self
            .connection
            .as_mut()
            .ok_or("Missing SQLite connection.")?;
        let result = execute(db, operation, send, self.options.max_batch_len).await;
        // Never let one request leave an open transaction for the next caller.
        if !db.is_autocommit() {
            db.execute_batch("ROLLBACK").map_err(error)?;
            if result.is_ok() {
                return Err("The statement leaves a transaction open.".into());
            }
        }
        result.map_err(error)
    }

    /// Close SQLite before the browser grants the lock to another worker.
    ///
    /// # Errors
    /// Report both connection and file release failures.
    pub fn release(&mut self) -> Result<(), JsValue> {
        let closed = self.connection.take().map(Connection::close).transpose();
        let paused = self.pool.as_ref().map(OpfsSAHPoolUtil::pause).transpose();
        match (closed, paused) {
            (Ok(_), Ok(_)) => Ok(()),
            (Err((_, close)), Err(pause)) => Err(error(format!(
                "Close failed ({close}). Pause failed ({pause})."
            ))),
            (Err((_, close)), _) => Err(error(close)),
            (_, Err(pause)) => Err(error(pause)),
        }
    }
}

async fn execute(
    db: &mut Connection,
    operation: Request,
    send: Function,
    max_batch_len: usize,
) -> StorageResult<JsValue> {
    match operation {
        Request::Open => {}
        Request::Execute(sql, values) => {
            let count = db.execute(&sql, bind(&values))?;
            return Ok(JsValue::from(count as u64));
        }
        Request::Batch(sql) => db.execute_batch(&sql)?,
        Request::Transaction(statements) => {
            execute_batch_statements(db, &statements, max_batch_len)?;
        }
        Request::Query(sql, values) => rows(db, &sql, &values, send).await?,
    }
    Ok(JsValue::UNDEFINED)
}

async fn rows(
    db: &Connection,
    sql: &str,
    values: &[DataValue],
    send: Function,
) -> StorageResult<()> {
    let mut statement = db.prepare(sql)?;
    let names = statement
        .column_names()
        .map(str::to_owned)
        .collect::<Vec<_>>();
    let mut rows = statement.query(bind(values))?;
    while let Some(row) = rows.next()? {
        let value = encode(&owned_row(&names, row)?)
            .map_err(|err| StorageError::Serialization(err.to_string()))?;
        let response = send
            .call1(&JsValue::UNDEFINED, &value)
            .map_err(|err| channel_error(&err))?;
        let credit = JsFuture::from(Promise::resolve(&response))
            .await
            .map_err(|err| channel_error(&err))?;
        if credit.as_bool() != Some(true) {
            break;
        }
    }
    Ok(())
}

fn error(message: impl std::fmt::Display) -> JsValue {
    JsValue::from_str(&message.to_string())
}

fn channel_error(value: &JsValue) -> StorageError {
    StorageError::Backend(value.as_string().unwrap_or_else(|| format!("{value:?}")))
}
