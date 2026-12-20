//! The `SandboxService` definition. Feature 02 and feature 06 implement it.

#![allow(
    unused_variables,
    reason = "the service macro generates default bodies that ignore their parameters"
)]

use foundation_connectrpc::{service, ConnectResult, Request, Response, RpcCtx};

use super::image_build::{ImageBuildEvent, ImageBuildOperation, ImageBuildUpload};
use super::messages::{
    ContainerFetchEvent, CreateEvent, CreateRequest, Empty, ExecEventMsg, ExecInputRequest,
    ExecInputResponse, ExecRequest, ExecSignalRequest, FileChunk, FileReadRequest,
    FileWriteAbortRequest, FileWriteBeginRequest, FileWriteBeginResponse, FileWriteChunkRequest,
    FileWriteChunkResponse, FileWriteCommitRequest, FileWriteCommitResponse, ListResponse,
    ProbeResponse, SandboxInfo, SandboxRef, Scoped, UnpackAbortRequest, UnpackBeginRequest,
    UnpackBeginResponse, UnpackChunkRequest, UnpackChunkResponse, UnpackCommitRequest,
    UnpackCommitResponse,
};
use crate::shared::container::PortRequest;
use crate::shared::control::ExitReport;
use crate::shared::guest_deploy::{
    WorkloadActivationEvent, WorkloadPreflight, WorkloadReceipt, WorkloadRequirements,
    WorkloadResult, WorkloadStatus, WorkloadUpload,
};

use crate::shared::task_history::{
    TaskHistoryPage, TaskHistoryQuery, TaskHistoryRecoverRequest, TaskHistoryReleaseRequest,
    TaskHistorySnapshot, TaskHistorySyncRequest, TaskHistorySyncResponse,
};
use crate::shared::worker_workload::{WorkerCleanupAck, WorkerCleanupBatch, WorkerCleanupRequest};

/// The service that runs in the control plane.
#[service(package = "ewe.sandbox.control.v1", codecs(json))]
pub trait SandboxService {
    /// Asks every registered driver what this host can do.
    async fn probe(
        &self,
        ctx: RpcCtx,
        req: Request<Empty>,
    ) -> ConnectResult<Response<ProbeResponse>>;

    /// Creates one sandbox and streams its progress.
    async fn create(
        &self,
        ctx: RpcCtx,
        req: Request<CreateRequest>,
    ) -> ConnectResult<impl futures::Stream<Item = ConnectResult<CreateEvent>>>;

    /// Checks workload requirements before artifact upload.
    async fn workload_preflight(
        &self,
        ctx: RpcCtx,
        req: Request<WorkloadRequirements>,
    ) -> ConnectResult<Response<WorkloadPreflight>>;

    /// Stages and verifies one workload stream before activation.
    async fn workload_upload(
        &self,
        ctx: RpcCtx,
        reqs: impl futures::Stream<Item = ConnectResult<WorkloadUpload>> + Send,
    ) -> ConnectResult<Response<WorkloadResult>>;

    /// Verifies a workload stream and returns a receipt for its owner.
    async fn workload_stage(
        &self,
        ctx: RpcCtx,
        reqs: impl futures::Stream<Item = ConnectResult<WorkloadUpload>> + Send,
    ) -> ConnectResult<Response<WorkloadReceipt>>;

    /// Claims the caller's receipt and streams workload activation progress.
    async fn workload_activate(
        &self,
        ctx: RpcCtx,
        req: Request<WorkloadReceipt>,
    ) -> ConnectResult<impl futures::Stream<Item = ConnectResult<WorkloadActivationEvent>>>;

    /// Reads receipt status without starting or resuming an activation.
    async fn workload_status(
        &self,
        ctx: RpcCtx,
        req: Request<WorkloadReceipt>,
    ) -> ConnectResult<Response<WorkloadStatus>>;

    /// Claims cleanup of retired provider candidates owned by the caller.
    async fn worker_cleanup_claim(
        &self,
        ctx: RpcCtx,
        req: Request<WorkerCleanupRequest>,
    ) -> ConnectResult<Response<WorkerCleanupBatch>>;

    /// Records that the local Deployer removes an inactive candidate.
    async fn worker_cleanup_ack(
        &self,
        ctx: RpcCtx,
        req: Request<WorkerCleanupAck>,
    ) -> ConnectResult<Response<Empty>>;

    /// Synchronizes one task and returns confirmed control plane events.
    async fn task_history_sync(
        &self,
        ctx: RpcCtx,
        req: Request<TaskHistorySyncRequest>,
    ) -> ConnectResult<Response<TaskHistorySyncResponse>>;

    /// Lists tasks visible to the authenticated caller.
    async fn task_history_list(
        &self,
        ctx: RpcCtx,
        req: Request<TaskHistoryQuery>,
    ) -> ConnectResult<Response<TaskHistoryPage>>;

    /// Claims recovery at the expected task revision.
    async fn task_history_recover(
        &self,
        ctx: RpcCtx,
        req: Request<TaskHistoryRecoverRequest>,
    ) -> ConnectResult<Response<TaskHistorySnapshot>>;

    /// Releases the current recovery claim after reconciliation.
    async fn task_history_release(
        &self,
        ctx: RpcCtx,
        req: Request<TaskHistoryReleaseRequest>,
    ) -> ConnectResult<Response<TaskHistorySnapshot>>;

    /// Accepts one complete build context for service-owned execution.
    async fn image_build(
        &self,
        ctx: RpcCtx,
        requests: impl futures::Stream<Item = ConnectResult<ImageBuildUpload>> + Send,
    ) -> ConnectResult<Response<ImageBuildOperation>>;

    /// Streams the current state and the final result for the build owner.
    async fn image_build_result(
        &self,
        ctx: RpcCtx,
        req: Request<ImageBuildOperation>,
    ) -> ConnectResult<impl futures::Stream<Item = ConnectResult<ImageBuildEvent>>>;

    /// Requests cancellation of one accepted build owned by the caller.
    async fn image_build_cancel(
        &self,
        ctx: RpcCtx,
        req: Request<ImageBuildOperation>,
    ) -> ConnectResult<Response<ImageBuildEvent>>;

    /// Streams an HTTP reply from the sandbox's published workload service.
    async fn workload_fetch(
        &self,
        ctx: RpcCtx,
        req: Request<Scoped<PortRequest>>,
    ) -> ConnectResult<impl futures::Stream<Item = ConnectResult<ContainerFetchEvent>>>;

    /// Finds one sandbox.
    async fn get(
        &self,
        ctx: RpcCtx,
        req: Request<SandboxRef>,
    ) -> ConnectResult<Response<SandboxInfo>>;

    /// Lists the live sandboxes.
    async fn list(&self, ctx: RpcCtx, req: Request<Empty>)
        -> ConnectResult<Response<ListResponse>>;

    /// Stops one sandbox.
    async fn stop(
        &self,
        ctx: RpcCtx,
        req: Request<SandboxRef>,
    ) -> ConnectResult<Response<ExitReport>>;

    /// Kills one sandbox.
    async fn kill(
        &self,
        ctx: RpcCtx,
        req: Request<SandboxRef>,
    ) -> ConnectResult<Response<ExitReport>>;

    /// Runs one program in a sandbox and streams its events.
    async fn exec(
        &self,
        ctx: RpcCtx,
        req: Request<Scoped<ExecRequest>>,
    ) -> ConnectResult<impl futures::Stream<Item = ConnectResult<ExecEventMsg>>>;

    /// Streams retained output and the exit result of an accepted command.
    async fn exec_result(
        &self,
        ctx: RpcCtx,
        req: Request<Scoped<super::messages::ExecResultRequest>>,
    ) -> ConnectResult<impl futures::Stream<Item = ConnectResult<super::messages::ExecResultEvent>>>;

    /// Writes one chunk of input to a running program.
    async fn exec_input(
        &self,
        ctx: RpcCtx,
        req: Request<Scoped<ExecInputRequest>>,
    ) -> ConnectResult<Response<ExecInputResponse>>;

    /// Sends one signal to a running program.
    async fn exec_signal(
        &self,
        ctx: RpcCtx,
        req: Request<Scoped<ExecSignalRequest>>,
    ) -> ConnectResult<Response<Empty>>;

    /// Starts a file write.
    async fn file_write_begin(
        &self,
        ctx: RpcCtx,
        req: Request<Scoped<FileWriteBeginRequest>>,
    ) -> ConnectResult<Response<FileWriteBeginResponse>>;

    /// Writes one file chunk.
    async fn file_write_chunk(
        &self,
        ctx: RpcCtx,
        req: Request<Scoped<FileWriteChunkRequest>>,
    ) -> ConnectResult<Response<FileWriteChunkResponse>>;

    /// Commits a file write.
    async fn file_write_commit(
        &self,
        ctx: RpcCtx,
        req: Request<Scoped<FileWriteCommitRequest>>,
    ) -> ConnectResult<Response<FileWriteCommitResponse>>;

    /// Aborts a file write.
    async fn file_write_abort(
        &self,
        ctx: RpcCtx,
        req: Request<Scoped<FileWriteAbortRequest>>,
    ) -> ConnectResult<Response<Empty>>;

    /// Reads one file and streams its chunks.
    async fn file_read(
        &self,
        ctx: RpcCtx,
        req: Request<Scoped<FileReadRequest>>,
    ) -> ConnectResult<impl futures::Stream<Item = ConnectResult<FileChunk>>>;

    /// Starts an image unpack.
    async fn unpack_begin(
        &self,
        ctx: RpcCtx,
        req: Request<Scoped<UnpackBeginRequest>>,
    ) -> ConnectResult<Response<UnpackBeginResponse>>;

    /// Writes one chunk of the tar stream.
    async fn unpack_chunk(
        &self,
        ctx: RpcCtx,
        req: Request<Scoped<UnpackChunkRequest>>,
    ) -> ConnectResult<Response<UnpackChunkResponse>>;

    /// Ends the tar stream and applies the archive.
    async fn unpack_commit(
        &self,
        ctx: RpcCtx,
        req: Request<Scoped<UnpackCommitRequest>>,
    ) -> ConnectResult<Response<UnpackCommitResponse>>;

    /// Ends an unpack without applying it.
    async fn unpack_abort(
        &self,
        ctx: RpcCtx,
        req: Request<Scoped<UnpackAbortRequest>>,
    ) -> ConnectResult<Response<Empty>>;
}
