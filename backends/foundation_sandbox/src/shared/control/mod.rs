//! The control-plane interface, the sandbox handle and its implementation.
//!
//! Feature 00 declares the interface in this module. The `control` feature
//! adds the implementation in the submodules: `SandboxManager`, the create
//! task, the record store, the slave client, the handles, the stop and kill
//! stories, the two remote procedure call (RPC) adapters and the simulation
//! helpers.

use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::shared::command::{Command, ExecOutput};
use crate::shared::container::ContainerHandle;
use crate::shared::driver::HostReport;
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::handles::{CreateStream, ExecFileCalls, ExecHandle, FileStream};
use crate::shared::ids::{DriverId, SandboxId};
use crate::shared::images::ImageManifest;
use crate::shared::rpc::messages::SlaveInfo;
use crate::shared::spec::SandboxSpec;
use crate::shared::unpack::{UnpackOptions, UnpackReport};
use crate::shared::{BoxByteStream, BoxFuture, ByteStream};

/// Wraps the typed slave calls with a host-direct implementation.
///
/// The control plane stores the typed `SlaveClient` in a record. A host whose
/// container fetch parks under valtron supplies a factory that wraps that
/// client, so `Exec` and `FileRead` run on the host coroutine instead.
pub trait CallsFactory: Send + Sync + 'static {
    /// The calls of one ready sandbox.
    fn calls(&self, client: Arc<dyn ExecFileCalls>) -> Arc<dyn ExecFileCalls>;
}

#[cfg(feature = "control")]
mod background_exec;
#[cfg(feature = "control")]
pub use background_exec::BackgroundExecCaller;
#[cfg(feature = "control")]
pub mod create;
#[cfg(feature = "control")]
mod create_watch;
#[cfg(feature = "control")]
pub mod handle;
/// The persisted control plane task state and ordered event streams.
#[cfg(feature = "control")]
pub mod history;
#[cfg(feature = "control")]
pub mod host;
#[cfg(feature = "control")]
pub mod manager;
#[cfg(all(feature = "control", not(target_family = "wasm")))]
mod native_history;
#[cfg(feature = "control")]
pub mod probe;
#[cfg(feature = "control")]
pub mod record;
#[cfg(feature = "control")]
pub mod run;
#[cfg(feature = "control")]
pub mod service;
#[cfg(feature = "control")]
pub mod slave_client;
#[cfg(feature = "control")]
pub mod stop;
#[cfg(feature = "testing")]
pub mod testing;

#[cfg(feature = "control")]
pub use handle::{
    exec_session, exec_session_with_id, run_capture, write_file_stream, LocalSandboxOps,
    RemoteSandboxOps, ScopedCalls,
};
#[cfg(feature = "control")]
pub use host::{detach_or_await, run_on_host, HostCell, HostSpawn};
#[cfg(feature = "control")]
pub use manager::{DropPolicy, ManagerConfig, SandboxIdPolicy, SandboxManager};
#[cfg(feature = "control")]
pub use probe::{
    ClientSlaveCaller, HostSlaveProbe, ProbeAnswer, ProbeCall, ProbeRequest, SlaveCaller,
    SlaveProbe,
};
#[cfg(feature = "control")]
pub use record::{
    DeferredRecord, MemoryRecordStore, RecordState, RecordStore, RecordWriter, SandboxRecord,
    StopGate, StoreRecordWriter,
};
#[cfg(feature = "control")]
pub use service::{authorize, ControlService, SandboxRpcClient};
#[cfg(feature = "control")]
pub use slave_client::SlaveClient;
#[cfg(feature = "control")]
pub use stop::{kill_record, reap_exited, spawn_detached, start_watcher, stop_record};

/// Waits until `deadline` on the timer of the injected environment.
///
/// # Errors
/// [`crate::shared::error::SandboxError::HostNotConfigured`] when the context
/// holds no environment with a timer.
pub(crate) async fn wait_until(
    deadline: foundation_compact::Instant,
    ctx: &foundation_context::Ctx,
) -> SandboxResult<()> {
    let timer = ctx
        .try_timer()
        .map_err(|_| crate::shared::error::SandboxError::HostNotConfigured)?;
    timer.sleep_until(ctx.clone(), deadline).await;
    Ok(())
}

/// Boxes a future for a `Send` slot.
///
/// On a native target the future must be `Send` already. On single-threaded
/// wasm the connectrpc client futures are not `Send`, so the wrapper asserts
/// the bound; the target has one thread, and the value never crosses one.
#[cfg(all(feature = "control", not(target_family = "wasm")))]
pub(crate) fn send_box<'a, F, T>(future: F) -> BoxFuture<'a, T>
where
    F: std::future::Future<Output = T> + Send + 'a,
    T: 'a,
{
    Box::pin(future)
}

/// Boxes a future for a `Send` slot on single-threaded wasm.
#[cfg(all(feature = "control", target_family = "wasm"))]
pub(crate) fn send_box<'a, F, T>(future: F) -> BoxFuture<'a, T>
where
    F: std::future::Future<Output = T> + 'a,
    T: 'a,
{
    Box::pin(foundation_compact::SendWrapper::new(future))
}

/// An adapter that makes a stream `Send` on single-threaded wasm.
///
/// On a native target [`foundation_compact::SendWrapper`] is transparent, so
/// the stream must be `Send` already. On wasm it supplies the bound.
#[cfg(feature = "control")]
pub(crate) struct SendStream<S>(foundation_compact::SendWrapper<S>);

#[cfg(feature = "control")]
impl<S> SendStream<S> {
    pub(crate) fn new(inner: S) -> Self {
        Self(foundation_compact::SendWrapper::new(inner))
    }
}

#[cfg(feature = "control")]
impl<S> futures::Stream for SendStream<S>
where
    S: futures::Stream + Unpin,
{
    type Item = S::Item;

    fn poll_next(
        self: std::pin::Pin<&mut Self>,
        context: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Option<Self::Item>> {
        let this = self.get_mut();
        std::pin::Pin::new(&mut *this.0).poll_next(context)
    }
}

/// The state of one sandbox.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SandboxState {
    /// The control plane starts the sandbox.
    Creating,
    /// The sandbox is ready for commands and files.
    Ready,
    /// The control plane stops the sandbox.
    Stopping,
    /// The sandbox stopped.
    Stopped,
    /// The sandbox failed.
    Failed,
}

/// What the control plane knows about one sandbox.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SandboxInfo {
    /// The sandbox identifier.
    pub id: String,
    /// The driver that runs the sandbox.
    pub driver: DriverId,
    /// The state of the sandbox.
    pub state: SandboxState,
    /// The creation time as Unix milliseconds.
    pub created_unix_ms: u64,
    /// The lifetime deadline as Unix milliseconds, or `None` for no limit.
    #[serde(default)]
    pub expires_at_unix_ms: Option<u64>,
    /// What the slave reports, when the control plane reached it.
    pub slave: Option<SlaveInfo>,
    /// The labels of the sandbox spec.
    #[serde(default)]
    pub labels: std::collections::BTreeMap<String, String>,
    /// The image manifest, when the root came from a named image (feature 12).
    #[serde(default)]
    pub manifest: Option<crate::shared::images::ImageManifest>,
}

impl SandboxInfo {
    /// The sandbox name returned by the control plane.
    ///
    /// # Errors
    /// Returns an error when a recorded name is invalid.
    pub fn name(&self) -> SandboxResult<Option<crate::shared::ids::SlaveName>> {
        use crate::shared::spec::{HOST_SLAVE_NAME_LABEL, SANDBOX_NAME_LABEL};

        let name = self
            .labels
            .get(SANDBOX_NAME_LABEL)
            .or_else(|| self.labels.get(HOST_SLAVE_NAME_LABEL));
        match name {
            Some(name) => name.parse().map(Some).map_err(Into::into),
            None if self.driver == DriverId::Host => {
                Ok(self.slave.as_ref().and_then(|slave| slave.name.clone()))
            }
            None => Ok(None),
        }
    }
}

/// How a sandbox ended.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExitReport {
    /// The exit code of the substrate.
    pub substrate_exit_code: Option<i32>,
    /// Whether the platform forced the exit.
    pub killed: bool,
}

/// The control plane, as a trait.
///
/// `SandboxManager` (local, feature 02) and `SandboxRpcClient` (remote,
/// feature 06) both implement it.
pub trait SandboxProvider: Send + Sync + 'static {
    /// Asks every registered driver what this host can do.
    fn probe(&self) -> BoxFuture<'_, SandboxResult<Vec<HostReport>>>;

    /// Creates one sandbox and returns its handle.
    fn create(&self, spec: SandboxSpec) -> BoxFuture<'_, SandboxResult<SandboxHandle>>;

    /// Creates one sandbox and reports its progress.
    fn create_with_progress(&self, spec: SandboxSpec) -> CreateStream;

    /// Creates one sandbox and reports its progress, with the record work on
    /// this host future.
    ///
    /// The default keeps the record work in the create task, as
    /// [`Self::create_with_progress`] does. A provider whose record store has
    /// foreign input/output overrides it: a DO storage promise settles only on
    /// the host coroutine, so the create task must not await it. Such a provider
    /// writes the record here, and the create task only defers later writes to the
    /// host [`RecordWriter`].
    ///
    /// The result also carries the slave probe, when the provider has one. The
    /// caller must drive it while it reads the stream: the create task asks for
    /// each `Info` and `Prepare` call, and the host runs the call on its own
    /// async task.
    ///
    /// # Errors
    /// The error of the record work. A failure writes no record.
    #[cfg(feature = "control")]
    fn create_on_host(
        &self,
        spec: SandboxSpec,
    ) -> BoxFuture<'_, SandboxResult<create::HostCreate>> {
        send_box(async move {
            Ok(create::HostCreate {
                stream: self.create_with_progress(spec),
                probe: None,
            })
        })
    }

    /// Creates one sandbox and sends preparation progress on a bounded channel.
    #[cfg(feature = "control")]
    fn create_on_host_with_progress(
        &self,
        spec: SandboxSpec,
        _progress: futures::channel::mpsc::Sender<crate::shared::driver::CreateProgress>,
    ) -> BoxFuture<'_, SandboxResult<create::HostCreate>> {
        self.create_on_host(spec)
    }

    /// Check whether an older guest uses the native workload upload directory.
    #[cfg(all(not(target_family = "wasm"), feature = "workload-delivery"))]
    fn uses_verified_guest_storage(&self, _id: &SandboxId, _root: &std::path::Path) -> bool {
        false
    }

    /// Publish a ready candidate under the expected workload name.
    #[cfg(all(not(target_family = "wasm"), feature = "workload-delivery"))]
    fn commit_workload_name(
        &self,
        _name: crate::shared::ids::SlaveName,
        _expected: Option<SandboxId>,
        _candidate: SandboxId,
        _durable: BoxFuture<'static, SandboxResult<()>>,
    ) -> BoxFuture<'static, SandboxResult<()>> {
        Box::pin(std::future::ready(Err(
            crate::shared::guest_deploy::unsupported_delivery(),
        )))
    }

    /// Checks workload compatibility before the client sends artifacts.
    fn workload_preflight(
        &self,
        _requirements: crate::shared::guest_deploy::WorkloadRequirements,
    ) -> BoxFuture<'_, SandboxResult<crate::shared::guest_deploy::WorkloadPreflight>> {
        Box::pin(std::future::ready(Err(
            crate::shared::guest_deploy::unsupported_delivery(),
        )))
    }

    /// Streams a workload to the selected control plane for verification and activation.
    fn workload_upload(
        &self,
        _upload: crate::shared::guest_deploy::WorkloadStream,
    ) -> BoxFuture<'_, SandboxResult<crate::shared::guest_deploy::WorkloadResult>> {
        Box::pin(std::future::ready(Err(
            crate::shared::guest_deploy::unsupported_delivery(),
        )))
    }

    /// Verifies a workload on the host and returns its one-use receipt.
    fn workload_stage(
        &self,
        _upload: crate::shared::guest_deploy::WorkloadStream,
        _timeout: Option<std::time::Duration>,
    ) -> BoxFuture<'_, SandboxResult<crate::shared::guest_deploy::WorkloadReceipt>> {
        Box::pin(std::future::ready(Err(
            crate::shared::guest_deploy::unsupported_delivery(),
        )))
    }

    /// Claims a receipt and streams progress until the workload becomes ready.
    fn workload_activate(
        &self,
        _receipt: crate::shared::guest_deploy::WorkloadReceipt,
        _timeout: Option<std::time::Duration>,
    ) -> BoxFuture<'_, SandboxResult<crate::shared::guest_deploy::WorkloadActivationStream>> {
        Box::pin(std::future::ready(Err(
            crate::shared::guest_deploy::unsupported_delivery(),
        )))
    }

    /// Reads a receipt without starting activation.
    fn workload_status(
        &self,
        _receipt: crate::shared::guest_deploy::WorkloadReceipt,
    ) -> BoxFuture<'_, SandboxResult<crate::shared::guest_deploy::WorkloadStatus>> {
        Box::pin(std::future::ready(Err(
            crate::shared::guest_deploy::unsupported_delivery(),
        )))
    }

    /// Reads the inactive Worker candidates authorized for cleanup.
    fn worker_cleanup_claim(
        &self,
        _request: crate::shared::worker_workload::WorkerCleanupRequest,
    ) -> BoxFuture<'_, SandboxResult<crate::shared::worker_workload::WorkerCleanupBatch>> {
        Box::pin(std::future::ready(Err(
            crate::shared::guest_deploy::unsupported_delivery(),
        )))
    }

    /// Acknowledges cleanup of an inactive Worker candidate.
    fn worker_cleanup_ack(
        &self,
        _ack: crate::shared::worker_workload::WorkerCleanupAck,
    ) -> BoxFuture<'_, SandboxResult<()>> {
        Box::pin(std::future::ready(Err(
            crate::shared::guest_deploy::unsupported_delivery(),
        )))
    }

    /// Synchronizes one task and returns confirmed control plane events.
    fn task_history_sync(
        &self,
        _request: crate::shared::task_history::TaskHistorySyncRequest,
    ) -> BoxFuture<'_, SandboxResult<crate::shared::task_history::TaskHistorySyncResponse>> {
        Box::pin(std::future::ready(Err(
            crate::shared::guest_deploy::unsupported_delivery(),
        )))
    }

    /// Lists tasks visible to the authenticated caller.
    fn task_history_list(
        &self,
        _request: crate::shared::task_history::TaskHistoryQuery,
    ) -> BoxFuture<'_, SandboxResult<crate::shared::task_history::TaskHistoryPage>> {
        Box::pin(std::future::ready(Err(
            crate::shared::guest_deploy::unsupported_delivery(),
        )))
    }

    /// Claims recovery at the expected task revision.
    fn task_history_recover(
        &self,
        _request: crate::shared::task_history::TaskHistoryRecoverRequest,
    ) -> BoxFuture<'_, SandboxResult<crate::shared::task_history::TaskHistorySnapshot>> {
        Box::pin(std::future::ready(Err(
            crate::shared::guest_deploy::unsupported_delivery(),
        )))
    }

    /// Releases the current recovery claim after reconciliation.
    fn task_history_release(
        &self,
        _request: crate::shared::task_history::TaskHistoryReleaseRequest,
    ) -> BoxFuture<'_, SandboxResult<crate::shared::task_history::TaskHistorySnapshot>> {
        Box::pin(std::future::ready(Err(
            crate::shared::guest_deploy::unsupported_delivery(),
        )))
    }

    /// Fetches an HTTP reply from a published workload service.
    fn workload_fetch(
        &self,
        _id: SandboxId,
        _request: crate::shared::container::PortRequest,
    ) -> BoxFuture<'_, SandboxResult<crate::shared::container::PortResponse>> {
        Box::pin(std::future::ready(Err(
            crate::shared::guest_deploy::unsupported_delivery(),
        )))
    }

    /// Finds a live sandbox.
    fn get(&self, id: SandboxId) -> BoxFuture<'_, SandboxResult<SandboxHandle>>;

    /// Find a sandbox with this exact name on the selected control plane.
    #[cfg(feature = "control")]
    fn get_by_name(
        &self,
        name: crate::shared::ids::SlaveName,
    ) -> BoxFuture<'_, SandboxResult<SandboxHandle>> {
        send_box(async move {
            for info in self.list().await? {
                if info.name()?.as_ref() == Some(&name) {
                    return self.get(info.id.parse()?).await;
                }
            }
            Err(crate::shared::error::SandboxError::NotFound {
                what: format!("sandbox {name}"),
            }
            .into())
        })
    }

    /// Lists every live sandbox.
    fn list(&self) -> BoxFuture<'_, SandboxResult<Vec<SandboxInfo>>>;

    /// Stops one sandbox.
    fn stop(&self, id: SandboxId) -> BoxFuture<'_, SandboxResult<ExitReport>>;

    /// Kills one sandbox.
    fn kill(&self, id: SandboxId) -> BoxFuture<'_, SandboxResult<ExitReport>>;
}

/// The operations of one sandbox.
///
/// Feature 02 implements this trait. A caller uses [`SandboxHandle`].
pub trait SandboxOps: Send + Sync + 'static {
    /// What the control plane knows about the sandbox.
    fn info(&self) -> SandboxInfo;

    /// Runs one command.
    fn exec(&self, command: Command) -> BoxFuture<'_, SandboxResult<ExecHandle>>;

    /// Runs one command and captures at most `max_captured_output` bytes of
    /// each output stream.
    fn run(&self, command: Command) -> BoxFuture<'_, SandboxResult<ExecOutput>>;

    /// Writes one file from a byte stream.
    fn write_file(
        &self,
        path: String,
        mode: u32,
        data: BoxByteStream,
    ) -> BoxFuture<'_, SandboxResult<u64>>;

    /// Reads one file as a byte stream.
    fn read_file(&self, path: String) -> BoxFuture<'_, SandboxResult<FileStream>>;

    /// Applies one uncompressed tar stream to a directory of the guest.
    fn unpack(
        &self,
        dest: String,
        options: UnpackOptions,
        tar: BoxByteStream,
    ) -> BoxFuture<'_, SandboxResult<UnpackReport>>;

    /// Stops the sandbox.
    fn stop(&self) -> BoxFuture<'_, SandboxResult<ExitReport>>;

    /// Kills the sandbox.
    fn kill(&self) -> BoxFuture<'_, SandboxResult<ExitReport>>;

    /// The container under this sandbox, when the substrate is a container.
    ///
    /// The default is `None` for a microVM.
    fn container(&self) -> Option<ContainerHandle> {
        None
    }

    /// The low-level calls of this sandbox.
    ///
    /// The `ControlService` of feature 06 uses them to pass a remote caller's
    /// calls through with no change.
    fn calls(&self) -> Arc<dyn ExecFileCalls>;

    /// The image manifest of this sandbox, when its root came from an image.
    ///
    /// The default is `None` for a sandbox that started from a bare root.
    fn manifest(&self) -> Option<ImageManifest> {
        None
    }
}

/// A cheap handle to one sandbox.
#[derive(Clone)]
pub struct SandboxHandle {
    id: SandboxId,
    ops: Arc<dyn SandboxOps>,
}

impl SandboxHandle {
    /// A handle over a sandbox and its operations.
    #[must_use]
    pub fn new(id: SandboxId, ops: Arc<dyn SandboxOps>) -> Self {
        Self { id, ops }
    }

    /// The sandbox identifier.
    #[must_use]
    pub fn id(&self) -> &SandboxId {
        &self.id
    }

    /// What the control plane knows about the sandbox.
    #[must_use]
    pub fn info(&self) -> SandboxInfo {
        self.ops.info()
    }

    /// The container under this sandbox, when the substrate is a container.
    #[must_use]
    pub fn container(&self) -> Option<ContainerHandle> {
        self.ops.container()
    }

    /// Runs one command.
    ///
    /// # Errors
    /// [`crate::shared::error::SandboxError::SandboxStopped`] when the sandbox
    /// is not ready, [`crate::shared::error::SandboxError::NoContainer`] when
    /// it has no container, or the error of the slave call.
    pub async fn exec(&self, command: Command) -> SandboxResult<ExecHandle> {
        self.ops.exec(command).await
    }

    /// Runs the start command of the image manifest (feature 12).
    ///
    /// # Errors
    /// [`SandboxError::InvalidSpec`] with field `cmd` when the sandbox has no
    /// image manifest or the manifest has no command, or the error of the
    /// slave call.
    pub async fn start_cmd(&self) -> SandboxResult<ExecHandle> {
        self.exec(self.image_command()?).await
    }

    fn image_command(&self) -> SandboxResult<Command> {
        let manifest = self
            .ops
            .manifest()
            .ok_or_else(|| SandboxError::InvalidSpec {
                field: "cmd".to_string(),
                reason: "the sandbox has no image manifest".to_string(),
            })?;
        let argv = manifest
            .cmd
            .filter(|argv| !argv.is_empty())
            .ok_or_else(|| SandboxError::InvalidSpec {
                field: "cmd".to_string(),
                reason: "the image manifest has no command".to_string(),
            })?;
        Ok(Command::new(argv))
    }

    /// Runs one command and captures its output, up to `max_captured_output`
    /// bytes for each stream.
    ///
    /// # Errors
    /// [`crate::shared::error::SandboxError::SandboxStopped`] when the sandbox
    /// is not ready, [`crate::shared::error::SandboxError::NoContainer`] when
    /// it has no container, or the error of the slave call.
    pub async fn run(&self, command: Command) -> SandboxResult<ExecOutput> {
        self.ops.run(command).await
    }

    /// Writes one file from a byte stream and returns its size.
    ///
    /// # Errors
    /// [`crate::shared::error::SandboxError::SandboxStopped`] when the sandbox
    /// is not ready, [`crate::shared::error::SandboxError::NoContainer`] when
    /// it has no container, or the error of the slave call.
    pub async fn write_file(
        &self,
        path: &str,
        mode: u32,
        data: impl ByteStream,
    ) -> SandboxResult<u64> {
        let data: BoxByteStream = Box::pin(data);
        self.ops.write_file(path.to_string(), mode, data).await
    }

    /// Applies one uncompressed tar stream to `dest` in the guest (feature 12).
    ///
    /// # Errors
    /// [`SandboxError::SandboxStopped`] when the sandbox is not ready,
    /// [`SandboxError::NoContainer`] when it has no container, the error of the
    /// slave call, or [`SandboxError::ArtifactTooLarge`] when the archive
    /// passes a configured unpack limit.
    pub async fn unpack(
        &self,
        dest: &str,
        tar: impl ByteStream,
        options: UnpackOptions,
    ) -> SandboxResult<UnpackReport> {
        let tar: BoxByteStream = Box::pin(tar);
        self.ops.unpack(dest.to_string(), options, tar).await
    }

    /// The low-level execution and file calls of this sandbox.
    #[must_use]
    pub fn calls(&self) -> Arc<dyn ExecFileCalls> {
        self.ops.calls()
    }

    /// Reads one file as a byte stream.
    ///
    /// # Errors
    /// [`crate::shared::error::SandboxError::SandboxStopped`] when the sandbox
    /// is not ready, [`crate::shared::error::SandboxError::NoContainer`] when
    /// it has no container, or the error of the slave call.
    pub async fn read_file(&self, path: &str) -> SandboxResult<FileStream> {
        self.ops.read_file(path.to_string()).await
    }

    /// Stops the sandbox.
    ///
    /// # Errors
    /// The error of the stop call.
    pub async fn stop(&self) -> SandboxResult<ExitReport> {
        self.ops.stop().await
    }

    /// Kills the sandbox.
    ///
    /// # Errors
    /// The error of the kill call.
    pub async fn kill(&self) -> SandboxResult<ExitReport> {
        self.ops.kill().await
    }
}
