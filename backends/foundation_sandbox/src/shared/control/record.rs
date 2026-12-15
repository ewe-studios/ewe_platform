//! The sandbox record, its state machine and the record store.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};

use foundation_context::Ctx;

use crate::shared::control::{ExitReport, SandboxInfo, SandboxState};
use crate::shared::driver::{SlaveEndpoint, StoredRecord, SubstrateHandle};
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::ids::{DriverId, SandboxId};
use crate::shared::rpc::messages::SlaveInfo;
use crate::shared::spec::SandboxSpec;
use crate::shared::BoxFuture;

/// Where sandbox records are kept outside the manager's memory.
///
/// The in-memory store keeps nothing after the process ends. Feature 07 gives
/// a store on Durable Object (DO) storage.
pub trait RecordStore: Send + Sync + 'static {
    /// Stores a record, or replaces the record with the same identifier.
    fn put(&self, record: StoredRecord) -> BoxFuture<'_, SandboxResult<()>>;

    /// Removes the record with this identifier. A missing record is not an
    /// error.
    fn remove(&self, id: &SandboxId) -> BoxFuture<'_, SandboxResult<()>>;

    /// Every stored record.
    fn list(&self) -> BoxFuture<'_, SandboxResult<Vec<StoredRecord>>>;
}

/// One record operation that the host writes later.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DeferredRecord {
    /// Writes this record, or replaces the record with the same identifier.
    Put(Box<crate::shared::driver::StoredRecord>),
    /// Removes the record with this identifier.
    Remove(SandboxId),
}

/// Defers record writes so that the create task never awaits the store.
///
/// A Durable Object (DO) storage promise settles only on the DO's own async
/// future. A valtron task parks on a queue wake that such a promise never
/// sends, so the create task must not await the store. It calls [`defer`] and
/// returns at once. The host calls [`flush`] on its own async task.
///
/// [`defer`]: RecordWriter::defer
/// [`flush`]: RecordWriter::flush
pub trait RecordWriter: Send + Sync + 'static {
    /// Queues one record write. It returns at once and does no input/output.
    fn defer(&self, record: crate::shared::driver::StoredRecord);

    /// Queues one record removal. It returns at once and does no input/output.
    fn defer_remove(&self, id: SandboxId);

    /// Writes every queued operation, in order, on the caller's async task.
    ///
    /// # Errors
    /// The first error of the store. The rest of the batch waits for the next
    /// flush.
    fn flush(&self) -> BoxFuture<'_, SandboxResult<()>>;
}

/// A record writer over one [`RecordStore`].
///
/// It is the writer of a host whose store writes settle on its own async task:
/// the Cloudflare Durable Object, and any native host that injects it. A flush
/// writes at once.
pub struct StoreRecordWriter {
    store: Arc<dyn RecordStore>,
    queue: Mutex<Vec<DeferredRecord>>,
}

impl StoreRecordWriter {
    /// A writer over one store.
    #[must_use]
    pub fn new(store: Arc<dyn RecordStore>) -> Self {
        Self {
            store,
            queue: Mutex::new(Vec::new()),
        }
    }

    /// The operations that wait for the next flush, in order.
    #[must_use]
    pub fn pending(&self) -> Vec<DeferredRecord> {
        self.queue
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    fn take(&self) -> Vec<DeferredRecord> {
        std::mem::take(
            &mut *self
                .queue
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner),
        )
    }

    /// Returns an operation that failed back to the front of the queue.
    fn restore(&self, operations: Vec<DeferredRecord>) {
        let mut queue = self
            .queue
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut operations = operations;
        operations.extend(queue.drain(..));
        *queue = operations;
    }
}

impl RecordWriter for StoreRecordWriter {
    fn defer(&self, record: crate::shared::driver::StoredRecord) {
        self.queue
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(DeferredRecord::Put(Box::new(record)));
    }

    fn defer_remove(&self, id: SandboxId) {
        self.queue
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(DeferredRecord::Remove(id));
    }

    fn flush(&self) -> BoxFuture<'_, SandboxResult<()>> {
        let batch = self.take();
        Box::pin(async move {
            for (index, operation) in batch.iter().enumerate() {
                let result = match operation {
                    DeferredRecord::Put(record) => self.store.put(record.as_ref().clone()).await,
                    DeferredRecord::Remove(id) => self.store.remove(id).await,
                };
                if let Err(error) = result {
                    self.restore(batch[index..].to_vec());
                    return Err(error);
                }
            }
            Ok(())
        })
    }
}

/// A record store in process memory.
///
/// The store keeps nothing after the process or Worker isolate ends. A manager
/// in a Worker isolate therefore loses every record on a restart or in a new
/// isolate. See [`SandboxManager::worker_local`].
///
/// [`SandboxManager::worker_local`]: crate::shared::control::SandboxManager::worker_local
#[derive(Debug, Default)]
pub struct MemoryRecordStore {
    records: Mutex<HashMap<SandboxId, StoredRecord>>,
}

impl MemoryRecordStore {
    /// An empty store.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

impl RecordStore for MemoryRecordStore {
    fn put(&self, record: StoredRecord) -> BoxFuture<'_, SandboxResult<()>> {
        let id = record.id.clone();
        let records = &self.records;
        Box::pin(async move {
            records
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .insert(id, record);
            Ok(())
        })
    }

    fn remove(&self, id: &SandboxId) -> BoxFuture<'_, SandboxResult<()>> {
        let id = id.clone();
        let records = &self.records;
        Box::pin(async move {
            records
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .remove(&id);
            Ok(())
        })
    }

    fn list(&self) -> BoxFuture<'_, SandboxResult<Vec<StoredRecord>>> {
        let records = &self.records;
        Box::pin(async move {
            Ok(records
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .values()
                .cloned()
                .collect())
        })
    }
}

/// The lifetime deadline of one sandbox, as Unix milliseconds.
///
/// The create calls this one time and stores the result in the record. A
/// restart reads the stored value, so it never moves the deadline.
#[must_use]
pub fn lifetime_deadline(created_unix_ms: u64, ttl: Option<std::time::Duration>) -> Option<u64> {
    ttl.map(|ttl| {
        let millis = u64::try_from(ttl.as_millis()).unwrap_or(u64::MAX);
        created_unix_ms.saturating_add(millis)
    })
}

/// The changing part of one sandbox record.
pub struct RecordState {
    /// The state of the sandbox.
    pub state: SandboxState,
    /// How to reach the slave, once the driver answered.
    pub endpoint: Option<SlaveEndpoint>,
    /// The handle of the substrate.
    pub substrate: Option<Arc<dyn SubstrateHandle>>,
    /// The typed client of the slave.
    pub client: Option<Arc<crate::shared::control::SlaveClient>>,
    /// Host-direct calls that wrap the typed client, for a host whose container
    /// fetch parks under valtron. `None` uses `client`.
    pub host_calls: Option<Arc<dyn crate::shared::handles::ExecFileCalls>>,
    /// What the slave reported in `Info`.
    pub slave: Option<SlaveInfo>,
    /// How the sandbox ended, frozen at the first stop, kill or exit.
    pub exit: Option<ExitReport>,
}

#[cfg(all(not(target_family = "wasm"), feature = "workload-delivery"))]
pub(crate) enum WorkloadName {
    Original,
    Unnamed,
    Selected(crate::shared::ids::SlaveName),
}

/// One sandbox, as the manager and the handles share it.
pub struct SandboxRecord {
    /// The control plane only holds a connection to this slave.
    pub(crate) external_slave: bool,
    /// The sandbox identifier.
    pub id: SandboxId,
    /// The driver that runs the sandbox.
    pub driver: DriverId,
    /// The spec that the caller gave.
    pub spec: SandboxSpec,
    #[cfg(all(not(target_family = "wasm"), feature = "workload-delivery"))]
    workload_name: Mutex<WorkloadName>,
    /// The image manifest, when the root came from a named image.
    pub manifest: Option<crate::shared::images::ImageManifest>,
    /// The creation time as Unix milliseconds.
    pub created_unix_ms: u64,
    /// The lifetime deadline as Unix milliseconds, or `None` for no limit.
    pub expires_at_unix_ms: Option<u64>,
    /// The changing part.
    pub state: Mutex<RecordState>,
    /// The signal that a stop or kill finished.
    pub stop: StopGate,
    pub(super) publication: futures::lock::Mutex<()>,
}

impl SandboxRecord {
    /// A record in the `Creating` state.
    #[must_use]
    pub fn new(
        id: SandboxId,
        driver: DriverId,
        spec: SandboxSpec,
        created_unix_ms: u64,
        expires_at_unix_ms: Option<u64>,
    ) -> Self {
        Self {
            external_slave: false,
            id,
            driver,
            spec,
            #[cfg(all(not(target_family = "wasm"), feature = "workload-delivery"))]
            workload_name: Mutex::new(WorkloadName::Original),
            manifest: None,
            created_unix_ms,
            expires_at_unix_ms,
            state: Mutex::new(RecordState {
                state: SandboxState::Creating,
                endpoint: None,
                substrate: None,
                client: None,
                host_calls: None,
                slave: None,
                exit: None,
            }),
            stop: StopGate::new(),
            publication: futures::lock::Mutex::new(()),
        }
    }

    pub(super) fn persistent_publication(&self) -> bool {
        self.driver == DriverId::Firecracker
            && self.spec.network == crate::shared::spec::NetworkMode::Host
            && !self.spec.published_tcp.is_empty()
    }

    pub(crate) fn public_name(&self) -> SandboxResult<Option<crate::shared::ids::SlaveName>> {
        #[cfg(all(not(target_family = "wasm"), feature = "workload-delivery"))]
        match &*self
            .workload_name
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
        {
            WorkloadName::Selected(name) => return Ok(Some(name.clone())),
            WorkloadName::Unnamed => return Ok(None),
            WorkloadName::Original => {}
        }
        self.spec.sandbox_name()
    }

    #[cfg(all(not(target_family = "wasm"), feature = "workload-delivery"))]
    pub(crate) fn set_workload_name(&self, name: WorkloadName) {
        *self
            .workload_name
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = name;
    }

    #[cfg(all(not(target_family = "wasm"), feature = "workload-delivery"))]
    pub(crate) fn selected_workload_name(&self) -> Option<crate::shared::ids::SlaveName> {
        match &*self
            .workload_name
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
        {
            WorkloadName::Selected(name) => Some(name.clone()),
            _ => None,
        }
    }

    fn public_labels(&self) -> std::collections::BTreeMap<String, String> {
        let labels = self.spec.labels.clone();
        #[cfg(all(not(target_family = "wasm"), feature = "workload-delivery"))]
        let labels = {
            let mut labels = labels;
            let key = crate::shared::spec::SANDBOX_NAME_LABEL;
            match &*self
                .workload_name
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
            {
                WorkloadName::Selected(name) => {
                    labels.insert(key.to_string(), name.to_string());
                }
                WorkloadName::Unnamed => {
                    labels.remove(key);
                }
                WorkloadName::Original => {}
            }
            labels
        };
        labels
    }

    /// What the control plane knows about this sandbox.
    #[must_use]
    pub fn info(&self) -> SandboxInfo {
        let state = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        SandboxInfo {
            id: self.id.to_string(),
            driver: self.driver,
            state: state.state,
            created_unix_ms: self.created_unix_ms,
            expires_at_unix_ms: self.expires_at_unix_ms,
            slave: state.slave.clone(),
            labels: self.public_labels(),
            manifest: self.manifest.clone(),
        }
    }

    /// The record as it is stored outside the manager's memory.
    #[must_use]
    pub fn stored(&self) -> StoredRecord {
        let state = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        StoredRecord {
            id: self.id.clone(),
            driver: self.driver,
            spec: self.spec.clone(),
            state: state.state,
            created_unix_ms: self.created_unix_ms,
            expires_at_unix_ms: self.expires_at_unix_ms,
            endpoint: state.endpoint.clone(),
            manifest: self.manifest.clone(),
        }
    }

    /// Moves the state along an allowed edge.
    ///
    /// It returns `false` and changes nothing when the edge is not allowed.
    /// The caller holds the state lock.
    pub fn transition(state: &mut RecordState, next: SandboxState) -> bool {
        if !allowed_edge(state.state, next) {
            return false;
        }
        state.state = next;
        true
    }
}

/// Whether the state machine allows this edge.
#[must_use]
#[allow(
    clippy::unnested_or_patterns,
    reason = "the pairs read clearer grouped by the state they leave"
)]
pub fn allowed_edge(from: SandboxState, to: SandboxState) -> bool {
    matches!(
        (from, to),
        (
            SandboxState::Creating,
            SandboxState::Ready | SandboxState::Failed | SandboxState::Stopped
        ) | (
            SandboxState::Ready,
            SandboxState::Stopping | SandboxState::Failed
        ) | (SandboxState::Stopping, SandboxState::Stopped)
            | (SandboxState::Failed, SandboxState::Stopped)
    )
}

/// The one-time signal that carries the first `ExitReport` to every waiter.
#[derive(Debug, Default)]
pub struct StopGate {
    current: Mutex<Arc<StopAttempt>>,
}

#[derive(Debug, Default)]
pub(super) struct StopAttempt {
    inner: Mutex<StopGateState>,
}

#[derive(Debug, Default)]
struct StopGateState {
    report: Option<ExitReport>,
    /// The clean-up error of the stop that completed the gate.
    cleanup_error: Option<SandboxError>,
    wakers: Vec<Waker>,
}

impl StopGate {
    /// A gate with no report yet.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub(super) fn attempt(&self, retry: bool) -> (Arc<StopAttempt>, bool) {
        let mut current = self
            .current
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let restarted = retry && current.failed();
        if restarted {
            *current = Arc::new(StopAttempt::default());
        }
        (Arc::clone(&current), restarted)
    }

    /// Stores the result of the current attempt and wakes its waiters.
    pub fn complete(&self, report: ExitReport) {
        self.attempt(false).0.complete_with(report, None);
    }

    /// Returns the report from the current attempt.
    #[must_use]
    pub fn report(&self) -> Option<ExitReport> {
        self.attempt(false).0.report()
    }

    /// Waits for the current attempt's exit report.
    pub async fn wait(&self) -> ExitReport {
        self.attempt(false).0.wait().await
    }

    /// Waits for the current attempt's result.
    /// # Errors
    /// Returns the cleanup error.
    pub async fn wait_result(&self) -> SandboxResult<ExitReport> {
        self.attempt(false).0.wait_result().await
    }
}

impl StopAttempt {
    fn failed(&self) -> bool {
        self.inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .cleanup_error
            .is_some()
    }

    /// Stores the report and its clean-up error, and wakes every waiter.
    ///
    /// The first result wins.
    pub(crate) fn complete_with(&self, report: ExitReport, cleanup_error: Option<SandboxError>) {
        let mut state = self
            .inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if state.report.is_some() {
            return;
        }
        state.report = Some(report);
        state.cleanup_error = cleanup_error;
        for waker in state.wakers.drain(..) {
            waker.wake();
        }
    }

    /// The stored report, when a stop or kill already finished.
    #[must_use]
    pub fn report(&self) -> Option<ExitReport> {
        self.inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .report
    }

    /// Waits for the first `ExitReport`.
    pub async fn wait(&self) -> ExitReport {
        futures::future::poll_fn(|context| self.poll_report(context)).await
    }

    fn poll_report(&self, context: &mut Context<'_>) -> Poll<ExitReport> {
        let mut state = self
            .inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(report) = state.report {
            return Poll::Ready(report);
        }
        // Register the waker while the lock is held, so a completion that
        // happens between the check and the park cannot lose the wake.
        state.wakers.push(context.waker().clone());
        Poll::Pending
    }

    /// Waits for the first `ExitReport` and its clean-up result.
    ///
    /// # Errors
    /// The clean-up error of the stop that completed the gate.
    pub async fn wait_result(&self) -> SandboxResult<ExitReport> {
        futures::future::poll_fn(|context| self.poll_result(context)).await
    }

    fn poll_result(&self, context: &mut Context<'_>) -> Poll<SandboxResult<ExitReport>> {
        let mut state = self
            .inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(report) = state.report {
            let result = match &state.cleanup_error {
                Some(error) => Err(error.clone().into()),
                None => Ok(report),
            };
            return Poll::Ready(result);
        }
        // Register the waker while the lock is held, so a completion that
        // happens between the check and the park cannot lose the wake.
        state.wakers.push(context.waker().clone());
        Poll::Pending
    }
}

/// The creation time as Unix milliseconds from the injected clock.
#[must_use]
pub fn created_unix_ms(ctx: &Ctx) -> u64 {
    let wall = ctx.clock().wall_now();
    wall.duration_since(foundation_compact::SystemTime::UNIX_EPOCH)
        .map_or(0, |duration| {
            u64::try_from(duration.as_millis()).unwrap_or(u64::MAX)
        })
}
