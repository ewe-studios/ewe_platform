//! Persistent Turso queries in a browser with a private file system.

use std::{fmt, sync::Arc};

use foundation_compact::SendWrapper;
use futures_util::stream;
use js_sys::{Array, BigInt, Error, Uint8Array};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::spawn_local;

use crate::{AsyncQueryStream, DataValue, QueryStore, SqlRow, StorageError, StorageResult};

#[wasm_bindgen(module = "/src/wasm/browser_turso.js")]
extern "C" {
    type TursoConnection;
    type TursoCursor;

    #[wasm_bindgen(catch, js_name = connectTurso)]
    async fn connect_turso(name: &str, module_url: &str) -> Result<TursoConnection, JsValue>;

    #[wasm_bindgen(method, catch, js_name = openCursor)]
    fn open_cursor(
        this: &TursoConnection,
        sql: &str,
        params: Array,
    ) -> Result<TursoCursor, JsValue>;

    #[wasm_bindgen(method, catch)]
    async fn execute(this: &TursoConnection, sql: &str, params: Array) -> Result<BigInt, JsValue>;

    #[wasm_bindgen(method, catch, js_name = executeBatch)]
    async fn execute_batch(this: &TursoConnection, sql: &str) -> Result<(), JsValue>;

    #[wasm_bindgen(method, catch)]
    async fn transaction(this: &TursoConnection, statements: Array) -> Result<(), JsValue>;

    #[wasm_bindgen(method, catch)]
    async fn close(this: &TursoConnection) -> Result<(), JsValue>;

    #[wasm_bindgen(method, catch, js_name = nextRow)]
    async fn next_row(this: &TursoCursor) -> Result<JsValue, JsValue>;

    #[wasm_bindgen(method, catch)]
    async fn cancel(this: &TursoCursor) -> Result<(), JsValue>;
}

/// A persistent Turso connection for the application's browser origin.
pub struct BrowserTursoStore {
    connection: Arc<BrowserConnection>,
}

impl fmt::Debug for BrowserTursoStore {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("BrowserTursoStore")
            .finish_non_exhaustive()
    }
}

impl BrowserTursoStore {
    /// Open a database file through a locally served Turso ES module.
    ///
    /// # Errors
    /// Returns an error for an invalid file name or if the module or file cannot open.
    pub async fn connect(database_name: &str, module_url: &str) -> StorageResult<Self> {
        if matches!(database_name, "" | "." | ".." | ":memory:")
            || database_name.starts_with("file:")
            || database_name.contains(['/', '\\', '\0'])
        {
            return Err(StorageError::Connection(
                "Use a persistent browser database file name.".into(),
            ));
        }
        let connection = SendWrapper::new(connect_turso(database_name, module_url))
            .await
            .map_err(|error| StorageError::Connection(js_message(error)))?;
        Ok(Self {
            connection: Arc::new(BrowserConnection(Some(SendWrapper::new(connection)))),
        })
    }

    /// Close the database after all row streams finish.
    ///
    /// # Errors
    /// Returns an error if a row stream still owns the connection or Turso cannot close the file.
    pub async fn close(self) -> StorageResult<()> {
        let mut connection = Arc::try_unwrap(self.connection).map_err(|_| {
            StorageError::Connection("Finish the Turso row streams before closing the file.".into())
        })?;
        let handle = connection.0.take().ok_or_else(closed)?;
        SendWrapper::new(handle.close())
            .await
            .map_err(backend_error)
    }
}

// The bridge uses the non-atomic browser Wasm target. Its JavaScript handles stay on one thread.
struct BrowserConnection(Option<SendWrapper<TursoConnection>>);

impl BrowserConnection {
    fn handle(&self) -> StorageResult<&TursoConnection> {
        self.0.as_deref().ok_or_else(closed)
    }
}

impl Drop for BrowserConnection {
    fn drop(&mut self) {
        if let Some(connection) = self.0.take() {
            spawn_local(async move {
                if let Err(error) = connection.close().await {
                    tracing::warn!(message = %js_message(error), "Could not close the browser Turso database");
                }
            });
        }
    }
}

struct BrowserCursor {
    handle: Option<SendWrapper<TursoCursor>>,
    connection: Arc<BrowserConnection>,
}

impl Drop for BrowserCursor {
    fn drop(&mut self) {
        if let Some(cursor) = self.handle.take() {
            let connection = Arc::clone(&self.connection);
            spawn_local(async move {
                if let Err(error) = cursor.cancel().await {
                    tracing::warn!(message = %js_message(error), "Could not close the browser Turso cursor");
                }
                drop(connection);
            });
        }
    }
}

#[async_trait::async_trait]
impl QueryStore for BrowserTursoStore {
    async fn query(&self, sql: &str, params: &[DataValue]) -> StorageResult<AsyncQueryStream> {
        let cursor = self
            .connection
            .handle()?
            .open_cursor(sql, bind_parameters(params))
            .map_err(backend_error)?;
        let cursor = BrowserCursor {
            handle: Some(SendWrapper::new(cursor)),
            connection: Arc::clone(&self.connection),
        };
        Ok(AsyncQueryStream::new(stream::try_unfold(
            cursor,
            |mut cursor| async move {
                let handle = cursor.handle.as_ref().ok_or_else(closed)?;
                let row = SendWrapper::new(handle.next_row())
                    .await
                    .map_err(backend_error)?;
                if row.is_null() {
                    drop(cursor.handle.take());
                    return Ok(None);
                }
                Ok(Some((decode_row(row)?, cursor)))
            },
        )))
    }

    async fn execute(&self, sql: &str, params: &[DataValue]) -> StorageResult<u64> {
        let operation = self
            .connection
            .handle()?
            .execute(sql, bind_parameters(params));
        let changes = SendWrapper::new(operation).await.map_err(backend_error)?;
        u64::try_from(changes).map_err(|_| conversion_error("Invalid Turso change count."))
    }

    async fn execute_batch(&self, sql: &str) -> StorageResult<()> {
        SendWrapper::new(self.connection.handle()?.execute_batch(sql))
            .await
            .map_err(backend_error)
    }

    async fn execute_batch_statements(
        &self,
        statements: &[(String, Vec<DataValue>)],
    ) -> StorageResult<()> {
        if statements.is_empty() {
            return Ok(());
        }
        let statements = statements
            .iter()
            .map(|(sql, params)| Array::of2(&JsValue::from_str(sql), &bind_parameters(params)))
            .collect();
        SendWrapper::new(self.connection.handle()?.transaction(statements))
            .await
            .map_err(backend_error)
    }

    fn batch_is_transactional(&self) -> bool {
        true
    }
}

fn bind_parameters(params: &[DataValue]) -> Array {
    params
        .iter()
        .map(|value| match value {
            DataValue::Null => JsValue::NULL,
            DataValue::Integer(value) => BigInt::from(*value).into(),
            DataValue::Real(value) => JsValue::from_f64(*value),
            DataValue::Text(value) => JsValue::from_str(value),
            DataValue::Blob(value) => Uint8Array::from(value.as_slice()).into(),
        })
        .collect()
}

fn decode_row(row: JsValue) -> StorageResult<SqlRow> {
    let columns = row
        .dyn_into::<Array>()
        .map_err(|_| conversion_error("Turso did not return a row."))?;
    columns
        .iter()
        .map(|column| {
            let pair = column
                .dyn_into::<Array>()
                .map_err(|_| conversion_error("Turso did not return a column pair."))?;
            let name = pair
                .get(0)
                .as_string()
                .ok_or_else(|| conversion_error("Turso returned an invalid column name."))?;
            Ok((name, decode_value(&pair.get(1))?))
        })
        .collect::<StorageResult<_>>()
        .map(SqlRow::new)
}

fn decode_value(value: &JsValue) -> StorageResult<DataValue> {
    if value.is_null() {
        return Ok(DataValue::Null);
    }
    if let Some(integer) = value.dyn_ref::<BigInt>() {
        return i64::try_from(integer.clone())
            .map(DataValue::Integer)
            .map_err(|_| {
                conversion_error("Turso returned an integer outside the signed 64-bit range.")
            });
    }
    if let Some(real) = value.as_f64() {
        return Ok(DataValue::Real(real));
    }
    if let Some(text) = value.as_string() {
        return Ok(DataValue::Text(text));
    }
    if let Some(blob) = value.dyn_ref::<Uint8Array>() {
        return Ok(DataValue::Blob(blob.to_vec()));
    }
    Err(conversion_error(
        "Turso returned an unknown SQL value type.",
    ))
}

fn closed() -> StorageError {
    StorageError::Connection("The browser Turso database is closed.".into())
}

fn conversion_error(message: &str) -> StorageError {
    StorageError::SqlConversion(message.into())
}

fn backend_error(error: JsValue) -> StorageError {
    StorageError::Backend(js_message(error))
}

fn js_message(error: JsValue) -> String {
    let message = match error.dyn_into::<Error>() {
        Ok(error) => error.message().as_string(),
        Err(error) => error.as_string(),
    };
    message.unwrap_or_else(|| "The browser Turso operation failed.".into())
}
