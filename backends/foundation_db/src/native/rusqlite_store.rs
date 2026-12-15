//! Run SQLite operations on one database thread.

use std::{
    cell::RefCell,
    ffi::CStr,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::Duration,
};

use ::rusqlite::{Connection, OpenFlags};
use async_channel::{Receiver, Sender};
use async_lock::{Mutex, MutexGuardArc, Semaphore, SemaphoreGuardArc};
use foundation_compact::Instant;
use foundation_context::{timer::with_timeout, Ctx};
use futures_lite::{future::block_on, stream};

use crate::{
    core::rusqlite::{bind, execute_batch_statements, owned_row},
    AsyncQueryStream, DataValue, LockMode, QueryStore, RusqliteConfig, RusqliteLocation, SqlRow,
    StorageError, StorageResult,
};

type Reply<T> = Sender<StorageResult<T>>;
type RowRequest = Reply<Option<SqlRow>>;
type Statements = Vec<(String, Vec<DataValue>)>;

enum Operation {
    Query {
        sql: String,
        params: Vec<DataValue>,
        requests: Receiver<RowRequest>,
        expired: Arc<AtomicBool>,
        ready: Reply<()>,
    },
    Execute(String, Vec<DataValue>, Reply<u64>),
    Batch(String, Reply<()>),
    Statements(Statements, Reply<()>),
    Close(Reply<()>),
}

struct Command {
    operation: Operation,
    admission: SemaphoreGuardArc,
    lease: MutexGuardArc<()>,
}

#[derive(Clone)]
/// An async SQLite store backed by one native database thread.
///
/// Clones share the connection. A live row stream holds its database lease.
pub struct RusqliteStore {
    commands: Sender<Command>,
    lease: Arc<Mutex<()>>,
    admission: Arc<Semaphore>,
    ctx: Ctx,
    lock_timeout: Duration,
    max_batch_len: usize,
}

impl RusqliteStore {
    /// Open the selected SQLite database on its owning thread.
    ///
    /// # Errors
    /// Returns an error for invalid configuration, unavailable host effects,
    /// incompatible SQLite linkage, or failure to open the database.
    pub async fn open(config: RusqliteConfig, ctx: Ctx) -> StorageResult<Self> {
        config.validate()?;
        let clock = ctx
            .try_clock()
            .ok_or_else(|| StorageError::RusqliteConfig("A host clock is required".into()))?;
        ctx.try_timer()
            .map_err(|error| StorageError::RusqliteConfig(error.to_string()))?;
        for duration in [config.lock_timeout(), config.idle_timeout()] {
            if clock.now().checked_add(duration).is_none() {
                return Err(StorageError::RusqliteConfig(
                    "SQLite timeout exceeds the host clock range".into(),
                ));
            }
        }

        let lock_timeout = config.lock_timeout();
        let max_batch_len = config.max_batch_len();
        let admission = Arc::new(Semaphore::new(config.queue_capacity()));
        let (commands, operations) = async_channel::bounded(1);
        let (opened, ready) = async_channel::bounded(1);
        let host = ctx.clone();
        std::thread::Builder::new()
            .name("foundation-sqlite".into())
            .spawn(move || run_worker(&config, &host, &operations, &opened))?;

        ready.recv().await.map_err(|_| worker_closed())??;
        Ok(Self {
            commands,
            lease: Arc::default(),
            admission,
            ctx,
            lock_timeout,
            max_batch_len,
        })
    }

    /// Close the database for all clones.
    ///
    /// # Errors
    /// Returns an error if the lease times out or SQLite cannot close the connection.
    pub async fn close(&self) -> StorageResult<()> {
        if self.commands.is_closed() {
            return Ok(());
        }
        let (reply, result) = async_channel::bounded(1);
        if let Err(error) = self.submit(Operation::Close(reply)).await {
            if self.commands.is_closed() {
                return Ok(());
            }
            return Err(error);
        }
        result.recv().await.map_err(|_| worker_closed())?
    }

    async fn submit(&self, operation: Operation) -> StorageResult<()> {
        let admission = self
            .admission
            .try_acquire_arc()
            .ok_or(StorageError::RusqliteQueueFull)?;
        let lease = with_timeout(
            Arc::clone(&self.lease).lock_arc(),
            self.lock_timeout,
            &self.ctx,
        )
        .await
        .map_err(|_| lock_timeout(self.lock_timeout))?;

        self.commands
            .send(Command {
                operation,
                admission,
                lease,
            })
            .await
            .map_err(|_| worker_closed())
    }
}

#[async_trait::async_trait]
impl QueryStore for RusqliteStore {
    async fn query(&self, sql: &str, params: &[DataValue]) -> StorageResult<AsyncQueryStream> {
        let (requests, demand) = async_channel::bounded(1);
        let (ready, started) = async_channel::bounded(1);
        let expired = Arc::new(AtomicBool::new(false));
        self.submit(Operation::Query {
            sql: sql.to_owned(),
            params: params.to_vec(),
            requests: demand,
            expired: Arc::clone(&expired),
            ready,
        })
        .await?;
        started.recv().await.map_err(|_| worker_closed())??;
        Ok(AsyncQueryStream::new(stream::unfold(
            Some((requests, expired)),
            |state| async move {
                let (requests, expired) = state?;
                let (reply, result) = async_channel::bounded(1);
                if requests.send(reply).await.is_err() {
                    let error = if expired.load(Ordering::Acquire) {
                        StorageError::RusqliteCursorExpired
                    } else {
                        worker_closed()
                    };
                    return Some((Err(error), None));
                }
                match result.recv().await {
                    Ok(Ok(Some(row))) => Some((Ok(row), Some((requests, expired)))),
                    Ok(Ok(None)) => None,
                    Ok(Err(error)) => Some((Err(error), None)),
                    Err(_) => Some((Err(worker_closed()), None)),
                }
            },
        )))
    }

    async fn execute(&self, sql: &str, params: &[DataValue]) -> StorageResult<u64> {
        let (reply, result) = async_channel::bounded(1);
        self.submit(Operation::Execute(sql.to_owned(), params.to_vec(), reply))
            .await?;
        result
            .recv()
            .await
            .map_err(|_| StorageError::RusqliteOutcomeUnknown)?
    }

    async fn execute_batch(&self, sql: &str) -> StorageResult<()> {
        let (reply, result) = async_channel::bounded(1);
        self.submit(Operation::Batch(sql.to_owned(), reply)).await?;
        result
            .recv()
            .await
            .map_err(|_| StorageError::RusqliteOutcomeUnknown)?
    }

    async fn execute_batch_statements(
        &self,
        statements: &[(String, Vec<DataValue>)],
    ) -> StorageResult<()> {
        crate::core::rusqlite::check_batch_len(statements.len(), self.max_batch_len)?;
        let (reply, result) = async_channel::bounded(1);
        self.submit(Operation::Statements(statements.to_vec(), reply))
            .await?;
        result
            .recv()
            .await
            .map_err(|_| StorageError::RusqliteOutcomeUnknown)?
    }

    fn batch_is_transactional(&self) -> bool {
        true
    }
}

fn worker_closed() -> StorageError {
    StorageError::Connection("The SQLite database thread is closed".into())
}

fn lock_timeout(waited: Duration) -> StorageError {
    StorageError::LockTimeout {
        mode: LockMode::Write,
        waited,
    }
}

fn check_sqlite_identity() -> StorageResult<()> {
    if cfg!(feature = "libsql-local") {
        return Err(StorageError::Connection(
            "Bundled SQLite and libsql require separate executable dependency graphs".into(),
        ));
    }
    // SAFETY: SQLite returns a pointer to a static NUL-terminated source identifier.
    let linked = unsafe { CStr::from_ptr(::rusqlite::ffi::sqlite3_sourceid()) };
    let expected = ::rusqlite::ffi::SQLITE_SOURCE_ID;
    if linked != expected {
        return Err(StorageError::Connection(format!(
            "Linked SQLite source {linked:?} differs from bundled rusqlite source {expected:?}. Keep bundled SQLite and libsql in separate executables."
        )));
    }
    Ok(())
}

thread_local! {
    static BUSY: RefCell<Option<(Ctx, Instant)>> = const { RefCell::new(None) };
}

fn busy_handler(_: i32) -> bool {
    BUSY.with_borrow(|busy| {
        let Some((ctx, deadline)) = busy else {
            return false;
        };
        let now = ctx.clock().now();
        if now >= *deadline {
            return false;
        }
        let delay = deadline.duration_since(now).min(Duration::from_millis(5));
        block_on(ctx.timer().sleep_until(ctx.clone(), now + delay));
        ctx.clock().now() < *deadline
    })
}

fn with_busy_deadline<T>(
    ctx: &Ctx,
    timeout: Duration,
    op: impl FnOnce() -> StorageResult<T>,
) -> StorageResult<T> {
    BUSY.with_borrow_mut(|busy| *busy = Some((ctx.clone(), ctx.clock().now() + timeout)));
    let result = op();
    BUSY.with_borrow_mut(|busy| *busy = None);
    match result {
        Err(StorageError::Rusqlite(::rusqlite::Error::SqliteFailure(error, _)))
            if matches!(
                error.code,
                ::rusqlite::ErrorCode::DatabaseBusy | ::rusqlite::ErrorCode::DatabaseLocked
            ) =>
        {
            Err(lock_timeout(timeout))
        }
        result => result,
    }
}

fn open_connection(location: &RusqliteLocation) -> StorageResult<Connection> {
    let mut connection = match location {
        RusqliteLocation::Memory => Connection::open_in_memory()?,
        RusqliteLocation::File(path) => Connection::open_with_flags(
            path,
            OpenFlags::SQLITE_OPEN_READ_WRITE
                | OpenFlags::SQLITE_OPEN_CREATE
                | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )?,
        RusqliteLocation::Opfs(_) => {
            return Err(StorageError::RusqliteConfig(
                "OPFS requires a browser host".into(),
            ));
        }
    };
    connection.busy_handler(Some(busy_handler))?;
    connection.query_row("PRAGMA schema_version", [], |row| row.get::<_, i32>(0))?;
    Ok(connection)
}

fn run_worker(
    config: &RusqliteConfig,
    ctx: &Ctx,
    operations: &Receiver<Command>,
    opened: &Reply<()>,
) {
    let mut connection = match check_sqlite_identity().and_then(|()| {
        with_busy_deadline(ctx, config.lock_timeout(), || {
            open_connection(config.location())
        })
    }) {
        Ok(connection) => connection,
        Err(error) => {
            let _ = opened.try_send(Err(error));
            return;
        }
    };
    if opened.try_send(Ok(())).is_err() {
        return;
    }
    while let Ok(Command {
        operation,
        admission,
        lease,
    }) = operations.recv_blocking()
    {
        let timeout = config.lock_timeout();
        let release = || {
            drop(admission);
            drop(lease);
        };
        match operation {
            Operation::Query {
                sql,
                params,
                requests,
                expired,
                ready,
            } => {
                let terminal = run_query(
                    &connection,
                    ctx,
                    config,
                    &sql,
                    &params,
                    &requests,
                    &expired,
                    &ready,
                );
                release();
                if let Some(terminal) = terminal {
                    terminal.reply(&ready);
                }
            }
            Operation::Execute(sql, params, reply) => {
                if !reply.is_closed() {
                    let result = with_busy_deadline(ctx, timeout, || {
                        Ok(connection.execute(&sql, bind(&params))? as u64)
                    });
                    release();
                    let _ = reply.try_send(result);
                }
            }
            Operation::Batch(sql, reply) => {
                if !reply.is_closed() {
                    let result =
                        with_busy_deadline(ctx, timeout, || Ok(connection.execute_batch(&sql)?));
                    release();
                    let _ = reply.try_send(result);
                }
            }
            Operation::Statements(statements, reply) => {
                if !reply.is_closed() {
                    let result = with_busy_deadline(ctx, timeout, || {
                        execute_batch_statements(
                            &mut connection,
                            &statements,
                            config.max_batch_len(),
                        )
                    });
                    let closed = !connection.is_autocommit();
                    if closed {
                        operations.close();
                    }
                    release();
                    let _ = reply.try_send(result);
                    if closed {
                        return;
                    }
                }
            }
            Operation::Close(reply) => {
                let result = connection
                    .close()
                    .map_err(|(_, error)| StorageError::from(error));
                operations.close();
                release();
                let _ = reply.try_send(result);
                return;
            }
        }
    }
}

enum QueryTerminal {
    Start(StorageError),
    Read(RowRequest, StorageResult<Option<SqlRow>>),
}

impl QueryTerminal {
    fn reply(self, ready: &Reply<()>) {
        match self {
            Self::Start(error) => {
                let _ = ready.try_send(Err(error));
            }
            Self::Read(reply, row) => {
                let _ = reply.try_send(row);
            }
        }
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "The cursor takes its bounded channels and borrowed connection."
)]
fn run_query(
    connection: &Connection,
    ctx: &Ctx,
    config: &RusqliteConfig,
    sql: &str,
    params: &[DataValue],
    requests: &Receiver<RowRequest>,
    expired: &AtomicBool,
    ready: &Reply<()>,
) -> Option<QueryTerminal> {
    let mut statement =
        match with_busy_deadline(ctx, config.lock_timeout(), || Ok(connection.prepare(sql)?)) {
            Ok(statement) => statement,
            Err(error) => return Some(QueryTerminal::Start(error)),
        };
    let columns = statement
        .column_names()
        .map(str::to_owned)
        .collect::<Vec<_>>();
    let mut rows = match statement.query(bind(params)) {
        Ok(rows) => rows,
        Err(error) => return Some(QueryTerminal::Start(error.into())),
    };
    ready.try_send(Ok(())).ok()?;
    loop {
        let reply = match block_on(with_timeout(requests.recv(), config.idle_timeout(), ctx)) {
            Ok(Ok(reply)) => reply,
            Ok(Err(_)) => return None,
            Err(_) => {
                expired.store(true, Ordering::Release);
                return None;
            }
        };
        if reply.is_closed() {
            return None;
        }
        let row = with_busy_deadline(ctx, config.lock_timeout(), || {
            rows.next()?.map(|row| owned_row(&columns, row)).transpose()
        });
        if !matches!(row, Ok(Some(_))) {
            return Some(QueryTerminal::Read(reply, row));
        }
        reply.try_send(row).ok()?;
    }
}
