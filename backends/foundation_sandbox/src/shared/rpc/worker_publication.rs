//! The private project authority interface for prepared Worker modules.

use foundation_connectrpc::{service, ConnectResult, Request, Response, RpcCtx};
use serde::{Deserialize, Serialize};

use crate::host_client::HostIdentity;
use crate::shared::guest_deploy::WorkloadMember;
use crate::shared::ids::SandboxId;
use crate::shared::rpc::messages::Empty;
use crate::shared::worker_workload::{WorkerPublication, WorkerPublicationTarget, WorkerWorkload};

/// The claim and verified archive description of one publication.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkerPublicationBegin {
    /// The candidate receipt owned by the project control plane.
    pub receipt: SandboxId,
    /// The registered project's compiled module manifest.
    pub workload: WorkerWorkload,
    /// The byte length and digest of the entire archive.
    pub archive: WorkloadMember,
}

/// The authority receives one verified description followed by ordered bytes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum WorkerPublicationInput {
    /// The source and module identity before sending bytes.
    Begin(Box<WorkerPublicationBegin>),
    /// The next bounded part of the prepared artifact.
    Chunk(Vec<u8>),
    /// The control plane could not read the rest of the declared modules.
    Abort,
}

/// Remove one receipt-owned candidate within a publication authority.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkerPublicationCleanup {
    /// The registered project that owns the candidate.
    pub project: HostIdentity,
    /// The receipt that fixed the candidate script name.
    pub receipt: SandboxId,
}

/// A project provider that owns the credentials and the publication namespace.
#[service(package = "ewe.sandbox.workload.authority.v1", codecs(json))]
pub trait WorkerPublicationService {
    /// Confirms the project identity, name and exact tool before upload.
    async fn preflight(
        &self,
        _ctx: RpcCtx,
        _request: Request<WorkerPublicationTarget>,
    ) -> ConnectResult<Response<Empty>>;

    /// Verifies and publishes a prepared module stream for the authenticated project.
    async fn publish(
        &self,
        _ctx: RpcCtx,
        _input: impl futures::Stream<Item = ConnectResult<WorkerPublicationInput>> + Send,
    ) -> ConnectResult<Response<WorkerPublication>>;
    /// Delete the script derived from one authorized receipt.
    async fn cleanup(
        &self,
        _ctx: RpcCtx,
        _request: Request<WorkerPublicationCleanup>,
    ) -> ConnectResult<Response<Empty>>;
}
