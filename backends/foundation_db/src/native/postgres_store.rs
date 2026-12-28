//! Run PostgreSQL operations on one dedicated database thread.

use async_channel::{Receiver, Sender};
use futures_lite::stream;
use postgres::types::{FromSql, IsNull, ToSql, Type};
use postgres::{Client, NoTls, Row};

use crate::{
    AsyncQueryStream, DataValue, QueryStore, SqlDialect, SqlRow, StorageError, StorageResult,
};

type Reply<T> = Sender<StorageResult<T>>;
type Statements = Vec<(String, Vec<DataValue>)>;

enum Operation {
    Query {
        sql: String,
        params: Vec<DataValue>,
        reply: Reply<Vec<SqlRow>>,
    },
    Execute {
        sql: String,
        params: Vec<DataValue>,
        reply: Reply<u64>,
    },
    Batch {
        sql: String,
        reply: Reply<()>,
    },
    Statements {
        statements: Statements,
        reply: Reply<()>,
    },
}

/// An async PostgreSQL store backed by one native database thread.
///
/// Clones share the same database connection and worker thread.
#[derive(Clone)]
pub struct PostgresStore {
    commands: Sender<Operation>,
}

impl PostgresStore {
    /// Connect to a PostgreSQL database and start its worker thread.
    ///
    /// # Errors
    ///
    /// Returns [`StorageError::Postgres`] if the connection fails or
    /// [`StorageError::Io`] if the worker thread cannot start.
    pub fn connect(url: &str) -> StorageResult<Self> {
        let url = url.to_owned();
        let (commands, operations) = async_channel::bounded(64);
        let (opened, ready) = async_channel::bounded(1);

        std::thread::Builder::new()
            .name("foundation-postgres".into())
            .spawn(move || run_worker(&url, &operations, &opened))?;

        ready.recv_blocking().map_err(|_| worker_closed())??;
        Ok(Self { commands })
    }
}

#[async_trait::async_trait]
impl QueryStore for PostgresStore {
    fn dialect(&self) -> SqlDialect {
        SqlDialect::Postgres
    }

    async fn query(&self, sql: &str, params: &[DataValue]) -> StorageResult<AsyncQueryStream> {
        let (reply, result) = async_channel::bounded(1);
        self.commands
            .send(Operation::Query {
                sql: sql.to_owned(),
                params: params.to_vec(),
                reply,
            })
            .await
            .map_err(|_| worker_closed())?;
        let rows = result.recv().await.map_err(|_| worker_closed())??;
        Ok(AsyncQueryStream::new(stream::iter(
            rows.into_iter().map(Ok),
        )))
    }

    async fn execute(&self, sql: &str, params: &[DataValue]) -> StorageResult<u64> {
        let (reply, result) = async_channel::bounded(1);
        self.commands
            .send(Operation::Execute {
                sql: sql.to_owned(),
                params: params.to_vec(),
                reply,
            })
            .await
            .map_err(|_| worker_closed())?;
        result.recv().await.map_err(|_| worker_closed())?
    }

    async fn execute_batch(&self, sql: &str) -> StorageResult<()> {
        let (reply, result) = async_channel::bounded(1);
        self.commands
            .send(Operation::Batch {
                sql: sql.to_owned(),
                reply,
            })
            .await
            .map_err(|_| worker_closed())?;
        result.recv().await.map_err(|_| worker_closed())?
    }

    async fn execute_batch_statements(
        &self,
        statements: &[(String, Vec<DataValue>)],
    ) -> StorageResult<()> {
        let (reply, result) = async_channel::bounded(1);
        self.commands
            .send(Operation::Statements {
                statements: statements.to_vec(),
                reply,
            })
            .await
            .map_err(|_| worker_closed())?;
        result.recv().await.map_err(|_| worker_closed())?
    }

    fn batch_is_transactional(&self) -> bool {
        true
    }
}

fn worker_closed() -> StorageError {
    StorageError::Connection("The PostgreSQL database thread is closed".into())
}

fn pg_err(error: &postgres::Error) -> StorageError {
    StorageError::Postgres(error.to_string())
}

fn run_worker(url: &str, operations: &Receiver<Operation>, opened: &Reply<()>) {
    let mut client = match Client::connect(url, NoTls) {
        Ok(client) => client,
        Err(error) => {
            let _ = opened.try_send(Err(pg_err(&error)));
            return;
        }
    };
    if opened.try_send(Ok(())).is_err() {
        return;
    }

    while let Ok(operation) = operations.recv_blocking() {
        match operation {
            Operation::Query { sql, params, reply } => {
                if !reply.is_closed() {
                    let result = run_query(&mut client, &sql, &params);
                    let _ = reply.try_send(result);
                }
            }
            Operation::Execute { sql, params, reply } => {
                if !reply.is_closed() {
                    let result = run_execute(&mut client, &sql, &params);
                    let _ = reply.try_send(result);
                }
            }
            Operation::Batch { sql, reply } => {
                if !reply.is_closed() {
                    let result = client.batch_execute(&sql).map_err(|err| pg_err(&err));
                    let _ = reply.try_send(result);
                }
            }
            Operation::Statements { statements, reply } => {
                if !reply.is_closed() {
                    let result = run_statements(&mut client, &statements);
                    let _ = reply.try_send(result);
                }
            }
        }
    }
}

fn run_query(client: &mut Client, sql: &str, params: &[DataValue]) -> StorageResult<Vec<SqlRow>> {
    let pg_params: Vec<PgParam> = params.iter().cloned().map(PgParam).collect();
    let refs: Vec<&(dyn ToSql + Sync)> = pg_params
        .iter()
        .map(|param| param as &(dyn ToSql + Sync))
        .collect();
    let rows = client.query(sql, &refs).map_err(|err| pg_err(&err))?;
    rows.iter().map(decode_row).collect()
}

fn run_execute(client: &mut Client, sql: &str, params: &[DataValue]) -> StorageResult<u64> {
    let pg_params: Vec<PgParam> = params.iter().cloned().map(PgParam).collect();
    let refs: Vec<&(dyn ToSql + Sync)> = pg_params
        .iter()
        .map(|param| param as &(dyn ToSql + Sync))
        .collect();
    client.execute(sql, &refs).map_err(|err| pg_err(&err))
}

fn run_statements(
    client: &mut Client,
    statements: &[(String, Vec<DataValue>)],
) -> StorageResult<()> {
    let mut tx = client.transaction().map_err(|err| pg_err(&err))?;
    for (sql, params) in statements {
        let pg_params: Vec<PgParam> = params.iter().cloned().map(PgParam).collect();
        let refs: Vec<&(dyn ToSql + Sync)> = pg_params
            .iter()
            .map(|param| param as &(dyn ToSql + Sync))
            .collect();
        tx.execute(sql.as_str(), &refs)
            .map_err(|err| pg_err(&err))?;
    }
    tx.commit().map_err(|err| pg_err(&err))?;
    Ok(())
}

#[derive(Debug)]
struct PgParam(DataValue);

impl ToSql for PgParam {
    fn to_sql(
        &self,
        ty: &Type,
        out: &mut postgres::types::private::BytesMut,
    ) -> Result<IsNull, Box<dyn std::error::Error + Sync + Send>> {
        match &self.0 {
            DataValue::Null => Ok(IsNull::Yes),
            DataValue::Integer(value) => match *ty {
                Type::BOOL => (*value != 0).to_sql_checked(ty, out),
                Type::INT2 => i16::try_from(*value)
                    .map_err(|err| Box::new(err) as Box<dyn std::error::Error + Sync + Send>)?
                    .to_sql_checked(ty, out),
                Type::INT4 => i32::try_from(*value)
                    .map_err(|err| Box::new(err) as Box<dyn std::error::Error + Sync + Send>)?
                    .to_sql_checked(ty, out),
                _ => value.to_sql_checked(ty, out),
            },
            DataValue::Real(value) => match *ty {
                Type::FLOAT4 => {
                    #[allow(clippy::cast_possible_truncation)]
                    let narrow = *value as f32;
                    narrow.to_sql_checked(ty, out)
                }
                _ => value.to_sql_checked(ty, out),
            },
            DataValue::Text(value) => match *ty {
                Type::JSONB => {
                    // PostgreSQL JSONB binary format starts with version byte 1.
                    out.extend_from_slice(&[1u8]);
                    out.extend_from_slice(value.as_bytes());
                    Ok(IsNull::No)
                }
                Type::JSON => {
                    out.extend_from_slice(value.as_bytes());
                    Ok(IsNull::No)
                }
                _ => value.to_sql_checked(ty, out),
            },
            DataValue::Blob(value) => value.as_slice().to_sql_checked(ty, out),
        }
    }

    fn accepts(ty: &Type) -> bool {
        // `accepts` receives no value, so accept all types here and validate
        // non-null variants inside `to_sql`. This allows `DataValue::Null` to
        // bind cleanly to any PostgreSQL column type.
        let _ = ty;
        true
    }

    postgres::types::to_sql_checked!();
}

struct RawJsonText(String);

impl<'a> FromSql<'a> for RawJsonText {
    fn from_sql(
        ty: &Type,
        raw: &'a [u8],
    ) -> Result<Self, Box<dyn std::error::Error + Sync + Send>> {
        let payload = if *ty == Type::JSONB {
            if raw.first() != Some(&1) {
                return Err("Unsupported PostgreSQL JSONB binary version".into());
            }
            &raw[1..]
        } else {
            raw
        };
        let text = std::str::from_utf8(payload)?;
        Ok(Self(text.to_owned()))
    }

    fn accepts(ty: &Type) -> bool {
        matches!(*ty, Type::JSON | Type::JSONB)
    }
}

fn decode_row(row: &Row) -> StorageResult<SqlRow> {
    let mut columns = Vec::with_capacity(row.len());
    for (index, column) in row.columns().iter().enumerate() {
        let name = column.name().to_string();
        let value = decode_column(row, index, column.type_())?;
        columns.push((name, value));
    }
    Ok(SqlRow::new(columns))
}

fn decode_column(row: &Row, index: usize, ty: &Type) -> StorageResult<DataValue> {
    let map_err = |err: postgres::Error| {
        StorageError::SqlConversion(format!("PostgreSQL column {index} ({ty}): {err}"))
    };

    match *ty {
        Type::BOOL => Ok(row
            .try_get::<_, Option<bool>>(index)
            .map_err(map_err)?
            .map_or(DataValue::Null, |v| DataValue::Integer(i64::from(v)))),
        Type::INT2 => Ok(row
            .try_get::<_, Option<i16>>(index)
            .map_err(map_err)?
            .map_or(DataValue::Null, |v| DataValue::Integer(i64::from(v)))),
        Type::INT4 => Ok(row
            .try_get::<_, Option<i32>>(index)
            .map_err(map_err)?
            .map_or(DataValue::Null, |v| DataValue::Integer(i64::from(v)))),
        Type::INT8 => Ok(row
            .try_get::<_, Option<i64>>(index)
            .map_err(map_err)?
            .map_or(DataValue::Null, DataValue::Integer)),
        Type::FLOAT4 => Ok(row
            .try_get::<_, Option<f32>>(index)
            .map_err(map_err)?
            .map_or(DataValue::Null, |v| DataValue::Real(f64::from(v)))),
        Type::FLOAT8 => Ok(row
            .try_get::<_, Option<f64>>(index)
            .map_err(map_err)?
            .map_or(DataValue::Null, DataValue::Real)),
        Type::TEXT | Type::VARCHAR | Type::NAME | Type::BPCHAR => Ok(row
            .try_get::<_, Option<String>>(index)
            .map_err(map_err)?
            .map_or(DataValue::Null, DataValue::Text)),
        Type::JSON | Type::JSONB => Ok(row
            .try_get::<_, Option<RawJsonText>>(index)
            .map_err(map_err)?
            .map_or(DataValue::Null, |val| DataValue::Text(val.0))),
        Type::BYTEA => Ok(row
            .try_get::<_, Option<Vec<u8>>>(index)
            .map_err(map_err)?
            .map_or(DataValue::Null, DataValue::Blob)),
        _ => {
            if let Ok(opt) = row.try_get::<_, Option<String>>(index) {
                return Ok(opt.map_or(DataValue::Null, DataValue::Text));
            }
            Err(StorageError::SqlConversion(format!(
                "Unsupported PostgreSQL column type {ty} at index {index}"
            )))
        }
    }
}
