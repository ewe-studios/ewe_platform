//! Stage one workload in the Durable Object that will start it.

use std::sync::Arc;
use std::time::Duration;

use foundation_connectrpc::ConnectResult;
use foundation_context::Ctx;
use foundation_db::core::storage_provider::BlobStore;
use futures::{lock::Mutex, Stream};
use serde::{Deserialize, Serialize};

use crate::host_client::HostIdentity;
use crate::shared::control::record::created_unix_ms;
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::guest_deploy::{
    receive_workload_bytes, WorkloadBegin, WorkloadKind, WorkloadResult, WorkloadStatus,
    WorkloadUpload,
};
use crate::shared::ids::{SandboxId, SlaveName};
use crate::shared::limits::SandboxLimits;
use crate::shared::release_catalog::valid_digest;
use crate::shared::worker_workload::{WorkerPublication, WorkerPublicationDestination};
use crate::shared::{BoxByteStream, Secret};
use sha2::{Digest, Sha256};

use super::{blob_error, DoAlarm, DoRecordStore};

#[cfg(target_family = "wasm")]
pub(crate) const WORKLOAD_CANDIDATE_LABEL: &str = "ewe.workload-candidate";
const WORKLOAD_SERVICE_PORT: &str = "workload:service-port";
const WORKER_PUBLICATION: &str = "workload:worker";
const RECORD: &str = "workload:receipt";
const OWNER: &str = "workload:owner";

/// The reserved header on private requests to the workload object.
pub const WORKLOAD_OWNER_HEADER: &str = "ewe-forwarded-workload-owner";

/// The limits for one prepared workload in a Cloudflare deployment.
#[derive(Clone, Debug)]
pub struct CloudflareWorkloadLimits {
    /// Compressed bytes. The default allows JSON byte encoding within the 100 MB request limit.
    pub max_archive_bytes: u64,
    /// The most bytes in the persisted workload manifest. Default 64 KiB.
    pub max_manifest_bytes: usize,
    /// Stored parts. The default allows the largest archive in parts as small as 32 KiB.
    pub max_parts: usize,
    /// How long an unused receipt or completed result lasts.
    ///
    /// The default follows the ten-minute idle period for Cloudflare containers.
    pub receipt_lifetime: Duration,
}

impl Default for CloudflareWorkloadLimits {
    fn default() -> Self {
        Self {
            max_archive_bytes: 16 * 1024 * 1024,
            max_manifest_bytes: 64 * 1024,
            max_parts: 512,
            receipt_lifetime: Duration::from_secs(600),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
enum Stage {
    Receiving,
    Verified,
    Activating,
    Complete(WorkloadResult),
}

/// The registered project and the authorized caller's fingerprint.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct WorkloadOwner {
    project: HostIdentity,
    fingerprint: [u8; 32],
}

impl WorkloadOwner {
    /// The authenticated project's stable identity.
    #[must_use]
    pub fn project(&self) -> &HostIdentity {
        &self.project
    }

    pub(crate) fn fingerprint(&self) -> &[u8; 32] {
        &self.fingerprint
    }

    /// Identify a caller after the Worker validates its bearer secret.
    #[must_use]
    pub fn from_bearer(project: HostIdentity, secret: &Secret) -> Self {
        Self {
            project,
            fingerprint: Sha256::digest(secret.expose().as_bytes()).into(),
        }
    }

    /// Identify a caller by the issuer and subject of a verified Access assertion.
    #[must_use]
    pub fn from_access(project: HostIdentity, issuer: &str, subject: &str) -> Self {
        let fingerprint = Sha256::new()
            .chain_update(b"ewe-cloudflare-access-workload-v1")
            .chain_update((issuer.len() as u64).to_be_bytes())
            .chain_update(issuer.as_bytes())
            .chain_update(subject.as_bytes())
            .finalize()
            .into();
        Self {
            project,
            fingerprint,
        }
    }

    /// Decode authority delivered by the trusted Worker to its own project object.
    ///
    /// # Errors
    /// Rejects absent, malformed, or foreign-project authority.
    pub fn from_private_header(project: &HostIdentity, value: Option<&str>) -> SandboxResult<Self> {
        value
            .and_then(|value| serde_json::from_str::<Self>(value).ok())
            .filter(|owner| owner.project() == project)
            .ok_or_else(|| SandboxError::Unauthorized.into())
    }
}

#[derive(Debug, Deserialize, Serialize)]
struct Upload {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    receipt_id: Option<SandboxId>,
    owner: WorkloadOwner,
    begin: WorkloadBegin,
    expires: u64,
    parts: usize,
    stage: Stage,
    #[serde(default)]
    managed_lifetime: bool,
}

/// Provider resources owned by this project's activation candidate.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct WorkerCandidate {
    /// The authenticated project that owns the candidate.
    pub project: HostIdentity,
    /// The sandbox identifier that determines the provider resource name.
    pub receipt: SandboxId,
    /// The selected workload name in this project.
    pub name: SlaveName,
    /// The replaced identifier awaiting confirmed cleanup.
    #[serde(default)]
    pub previous: Option<SandboxId>,
    /// The optional explicit Worker script name verified at stage time.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub script_name: Option<String>,
    /// The confirmed provider result, when available.
    pub publication: Option<WorkerPublication>,
}

/// Verify an activation receipt strictly against the staged candidate and expected destination.
///
/// # Errors
/// Returns [`SandboxError::Unauthorized`] when the receipt destination or publication mismatches.
pub fn verify_worker_activation(
    candidate: &WorkerCandidate,
    owner: &WorkloadOwner,
    receipt_id: &SandboxId,
    expected_destination: &WorkerPublicationDestination,
    supplied_destination: Option<&WorkerPublicationDestination>,
    publication: &WorkerPublication,
) -> SandboxResult<()> {
    if candidate.receipt != *receipt_id
        || candidate.project != *owner.project()
        || supplied_destination != Some(expected_destination)
        || publication.address != expected_destination.address
        || publication.deployment.is_empty()
        || candidate
            .publication
            .as_ref()
            .is_some_and(|saved| saved != publication)
    {
        return Err(SandboxError::Unauthorized.into());
    }
    Ok(())
}

/// How cleanup handles one stored Worker publication reservation row.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WorkerCleanupDisposition {
    /// The reservation belongs to the currently selected generation.
    SkipSelected,
    /// The reservation is retired, but its script name is still live on the active generation.
    /// Delete only the superseded Durable Object row without deleting the Cloudflare Worker script.
    RetireSupersededInPlace,
    /// The reservation is retired and its Cloudflare Worker script is safe to delete.
    Candidate,
    /// The reservation is not retired yet and requires an explicit abandon decision.
    Pending,
}

/// Classify a stored reservation row during cleanup claim.
#[must_use]
pub fn classify_worker_cleanup_reservation(
    is_selected: bool,
    retired: bool,
    script: &str,
    active_scripts: &std::collections::BTreeSet<String>,
) -> WorkerCleanupDisposition {
    if is_selected {
        WorkerCleanupDisposition::SkipSelected
    } else if retired && active_scripts.contains(script) {
        WorkerCleanupDisposition::RetireSupersededInPlace
    } else if retired {
        WorkerCleanupDisposition::Candidate
    } else {
        WorkerCleanupDisposition::Pending
    }
}

/// The activation input of an authenticated workload claim.
pub enum ClaimedWorkload {
    /// The caller owns the archive and can start its workload.
    Activate {
        /// The verified header and startup metadata.
        begin: Box<WorkloadBegin>,
        /// The archive in the order that the client sent it.
        bytes: BoxByteStream,
    },
    /// The same receipt already activated the workload.
    Complete(WorkloadResult),
}

/// The durable stage for one workload receipt.
pub struct WorkloadSlot {
    storage: Arc<dyn BlobStore>,
    alarm: Arc<dyn DoAlarm>,
    receipts: Option<DoRecordStore>,
    limits: CloudflareWorkloadLimits,
    access: Mutex<()>,
    #[cfg(target_family = "wasm")]
    activation: Mutex<()>,
}

struct WorkerModuleVerifier<'a> {
    left: &'a [crate::shared::worker_workload::WorkerWorkloadModule],
    offset: u64,
    hash: Sha256,
}

impl WorkerModuleVerifier<'_> {
    fn receive(&mut self, mut bytes: &[u8]) -> SandboxResult<()> {
        while let Some(module) = self.left.first() {
            let remaining = module.artifact.length - self.offset;
            if remaining != 0 && bytes.is_empty() {
                break;
            }
            let count = bytes
                .len()
                .min(usize::try_from(remaining).unwrap_or(usize::MAX));
            let (data, rest) = bytes.split_at(count);
            self.hash.update(data);
            self.offset += count as u64;
            bytes = rest;
            if self.offset == module.artifact.length {
                if format!("{:x}", std::mem::take(&mut self.hash).finalize())
                    != module.artifact.sha256
                {
                    return Err(invalid("a Worker module does not match its checksum").into());
                }
                self.left = &self.left[1..];
                self.offset = 0;
            }
        }
        Ok(())
    }
}

impl WorkloadSlot {
    #[cfg(target_family = "wasm")]
    pub(crate) async fn lock_activation(&self) -> futures::lock::MutexGuard<'_, ()> {
        self.activation.lock().await
    }

    /// Open the slot with the existing object storage and alarm.
    #[must_use]
    pub fn new(
        storage: Arc<dyn BlobStore>,
        alarm: Arc<dyn DoAlarm>,
        limits: CloudflareWorkloadLimits,
    ) -> Self {
        Self {
            storage,
            alarm,
            receipts: None,
            limits,
            access: Mutex::new(()),
            #[cfg(target_family = "wasm")]
            activation: Mutex::new(()),
        }
    }

    pub(crate) fn with_receipt_repository(mut self, repository: DoRecordStore) -> Self {
        self.receipts = Some(repository);
        self
    }

    /// Store a verified program archive under a new durable receipt identifier.
    ///
    /// # Errors
    /// Rejects invalid uploads, an unavailable repository, or an identifier collision.
    pub async fn stage_receipt(
        &self,
        ctx: &Ctx,
        id: &SandboxId,
        owner: WorkloadOwner,
        begin: WorkloadBegin,
        input: impl Stream<Item = ConnectResult<WorkloadUpload>>,
        limits: &SandboxLimits,
    ) -> SandboxResult<()> {
        self.stage_inner(ctx, Some(id), owner, begin, input, limits)
            .await
    }

    /// Verify and store one program archive before the object starts a container.
    /// # Errors
    /// Reports an invalid manifest, checksum, storage, or stream.
    pub async fn stage(
        &self,
        ctx: &Ctx,
        owner: WorkloadOwner,
        begin: WorkloadBegin,
        input: impl Stream<Item = ConnectResult<WorkloadUpload>>,
        limits: &SandboxLimits,
    ) -> SandboxResult<()> {
        self.stage_inner(ctx, None, owner, begin, input, limits)
            .await
    }

    async fn stage_inner(
        &self,
        ctx: &Ctx,
        id: Option<&SandboxId>,
        owner: WorkloadOwner,
        begin: WorkloadBegin,
        input: impl Stream<Item = ConnectResult<WorkloadUpload>>,
        limits: &SandboxLimits,
    ) -> SandboxResult<()> {
        self.validate(&begin, limits)?;
        if begin
            .manifest
            .worker
            .as_ref()
            .is_some_and(|manifest| &manifest.project != owner.project())
        {
            return Err(SandboxError::Unauthorized.into());
        }
        let expires = expiry_after(ctx, self.limits.receipt_lifetime);
        {
            let _access = self.access.lock().await;
            if self.read().await?.is_some() {
                return Err(invalid("the object already has a workload receipt").into());
            }
            if let Some(id) = id {
                self.receipts
                    .as_ref()
                    .ok_or(SandboxError::HostNotConfigured)?
                    .reserve_workload_receipt(id, &owner, expires)
                    .await?;
            }
            self.alarm.set(expires).await?;
            self.write(&Upload {
                receipt_id: id.cloned(),
                owner,
                begin: begin.clone(),
                expires,
                parts: 0,
                stage: Stage::Receiving,
                managed_lifetime: false,
            })
            .await?;
        }

        let mut worker = begin
            .manifest
            .worker
            .as_ref()
            .map(|manifest| WorkerModuleVerifier {
                left: &manifest.modules,
                offset: 0,
                hash: Sha256::new(),
            });
        let uploaded = receive_workload_bytes(ctx, &begin, input, limits, |data, _| {
            let checked = worker
                .as_mut()
                .map_or(Ok(()), |worker| worker.receive(&data));
            async {
                checked?;
                self.part(ctx, data).await
            }
        })
        .await;
        let _access = self.access.lock().await;
        if let Err(error) = uploaded {
            if let Err(cleanup) = self.remove().await {
                tracing::warn!(%cleanup, "cannot remove an incomplete workload upload");
            }
            return Err(error);
        }

        let mut pending = self.active(ctx).await?;
        pending.stage = Stage::Verified;
        self.write(&pending).await
    }

    /// Read a receipt's state without claiming it or opening a control plane.
    ///
    /// # Errors
    /// Rejects unknown and foreign receipts and reports storage errors.
    pub async fn receipt_status(
        &self,
        ctx: &Ctx,
        id: &SandboxId,
        owner: &WorkloadOwner,
    ) -> SandboxResult<(WorkloadStatus, Option<SlaveName>)> {
        let _access = self.access.lock().await;
        let mut history = self
            .receipts
            .as_ref()
            .ok_or(SandboxError::HostNotConfigured)?
            .workload_receipt_history(id)
            .await?;
        if history
            .as_ref()
            .is_some_and(|record| &record.owner != owner)
        {
            return Err(SandboxError::Unauthorized.into());
        }
        if let Some(completed) = history
            .as_mut()
            .and_then(|history| history.completed.take())
        {
            return Ok((
                WorkloadStatus::Ready(completed.result),
                Some(completed.name),
            ));
        }
        let now = created_unix_ms(ctx);
        let Some(receipt) = self.read().await? else {
            let history = history.ok_or(SandboxError::Unauthorized)?;
            return Ok((
                if history.expires <= now {
                    WorkloadStatus::Expired
                } else {
                    WorkloadStatus::Failed
                },
                None,
            ));
        };
        if &receipt.owner != owner
            || receipt
                .receipt_id
                .as_ref()
                .is_some_and(|saved| saved != id || history.is_none())
        {
            return Err(SandboxError::Unauthorized.into());
        }
        if receipt.expires <= now {
            return Ok((WorkloadStatus::Expired, None));
        }
        // Task authorization needs the name from the active, verified receipt.
        let verified_name = (receipt.receipt_id.as_ref() == Some(id))
            .then_some(receipt.begin.requirements.name.clone());
        let status = match receipt.stage {
            Stage::Receiving | Stage::Verified => WorkloadStatus::Pending,
            Stage::Activating => WorkloadStatus::Activating,
            Stage::Complete(result) => {
                return Ok((
                    WorkloadStatus::Ready(result),
                    Some(receipt.begin.requirements.name),
                ))
            }
        };
        Ok((status, verified_name))
    }

    /// Verify the receipt owner before opening an activation response stream.
    ///
    /// # Errors
    /// Reports an expired or foreign receipt, or a storage error.
    pub async fn authorize_receipt(&self, ctx: &Ctx, owner: &WorkloadOwner) -> SandboxResult<()> {
        let _access = self.access.lock().await;
        if self.active(ctx).await?.owner != *owner {
            return Err(SandboxError::Unauthorized.into());
        }
        Ok(())
    }

    #[cfg(target_family = "wasm")]
    pub(crate) async fn authorize_activation(
        &self,
        ctx: &Ctx,
        id: &SandboxId,
        owner: &WorkloadOwner,
    ) -> SandboxResult<()> {
        let _access = self.access.lock().await;
        let receipt = self.active(ctx).await?;
        if &receipt.owner != owner {
            return Err(SandboxError::Unauthorized.into());
        }
        self.verify_activation_history(id, &receipt).await
    }

    async fn verify_activation_history(
        &self,
        id: &SandboxId,
        receipt: &Upload,
    ) -> SandboxResult<()> {
        let history = self
            .receipts
            .as_ref()
            .ok_or(SandboxError::HostNotConfigured)?
            .workload_receipt_history(id)
            .await?;
        if receipt
            .receipt_id
            .as_ref()
            .is_some_and(|saved| saved != id || history.is_none())
            || history.is_some_and(|record| record.owner != receipt.owner)
        {
            return Err(SandboxError::Unauthorized.into());
        }
        Ok(())
    }

    /// Claim the verified bytes once, or read the result of a completed activation.
    /// # Errors
    /// Reports an expired, unverified, or foreign receipt, or a storage error.
    pub async fn claim(&self, ctx: &Ctx, owner: &WorkloadOwner) -> SandboxResult<ClaimedWorkload> {
        self.claim_inner(ctx, owner, None, None, || Ok(())).await
    }

    /// Claim a verified receipt only while its observer can accept it.
    ///
    /// The host budget replaces the admission expiry once the claim is durable.
    /// A completed result is a read and ignores the admission check.
    ///
    /// # Errors
    /// Reports a rejected check, an invalid or foreign receipt, or a storage error.
    pub async fn claim_for_activation(
        &self,
        ctx: &Ctx,
        owner: &WorkloadOwner,
        host_budget: Duration,
        check: impl FnOnce() -> SandboxResult<()> + Send,
    ) -> SandboxResult<ClaimedWorkload> {
        self.claim_inner(ctx, owner, Some(host_budget), None, check)
            .await
    }

    #[cfg(target_family = "wasm")]
    pub(crate) async fn claim_unconsumed(
        &self,
        ctx: &Ctx,
        id: &SandboxId,
        owner: &WorkloadOwner,
        host_budget: Duration,
        check: impl FnOnce() -> SandboxResult<()> + Send,
    ) -> SandboxResult<ClaimedWorkload> {
        self.claim_inner(ctx, owner, Some(host_budget), Some(id), check)
            .await
    }

    async fn claim_inner(
        &self,
        ctx: &Ctx,
        owner: &WorkloadOwner,
        host_budget: Option<Duration>,
        activation_id: Option<&SandboxId>,
        check: impl FnOnce() -> SandboxResult<()> + Send,
    ) -> SandboxResult<ClaimedWorkload> {
        let _access = self.access.lock().await;
        let mut pending = self.active(ctx).await?;
        if &pending.owner != owner {
            return Err(SandboxError::Unauthorized.into());
        }
        if let Some(id) = activation_id {
            self.verify_activation_history(id, &pending).await?;
        }
        match &pending.stage {
            Stage::Complete(result) if activation_id.is_none() => {
                return Ok(ClaimedWorkload::Complete(result.clone()));
            }
            Stage::Complete(_) => {
                return Err(invalid("the workload receipt was already used").into())
            }
            Stage::Verified => {}
            Stage::Receiving | Stage::Activating => {
                return Err(invalid("the workload is not available for activation").into());
            }
        }
        pending.stage = Stage::Activating;
        if let Some(budget) = host_budget {
            pending.managed_lifetime = true;
            pending.expires = expiry_after(ctx, budget);
        }
        check()?;
        self.write(&pending).await?;

        let storage = Arc::clone(&self.storage);
        let count = pending.parts;
        let bytes = futures::stream::try_unfold(0, move |index| {
            let storage = Arc::clone(&storage);
            async move {
                if index == count {
                    return Ok(None);
                }
                let part = storage
                    .get_blob(&part_key(index))
                    .await
                    .map_err(|error| blob_error(&error))?
                    .ok_or(SandboxError::StreamLost)?;
                Ok(Some((part, index + 1)))
            }
        });
        Ok(ClaimedWorkload::Activate {
            begin: Box::new(pending.begin),
            bytes: Box::pin(bytes),
        })
    }

    /// Bind an Access workload to its owner before activation can select it.
    ///
    /// # Errors
    /// Reports a foreign owner or a storage error.
    pub async fn bind_owner(&self, owner: &WorkloadOwner) -> SandboxResult<()> {
        let _access = self.access.lock().await;
        if let Some(current) = self.bound_owner().await? {
            return if &current == owner {
                Ok(())
            } else {
                Err(SandboxError::Unauthorized.into())
            };
        }
        let bytes =
            serde_json::to_vec(owner).map_err(|_| invalid("cannot encode workload owner"))?;
        self.storage
            .put_blob(OWNER, &bytes)
            .await
            .map_err(|error| blob_error(&error).into())
    }

    /// Read the owner of an Access workload after its upload receipt expires.
    ///
    /// # Errors
    /// Reports invalid data or a storage error.
    pub async fn bound_owner(&self) -> SandboxResult<Option<WorkloadOwner>> {
        self.storage
            .get_blob(OWNER)
            .await
            .map_err(|error| blob_error(&error))?
            .map(|bytes| {
                serde_json::from_slice(&bytes)
                    .map_err(|_| invalid("cannot decode workload owner").into())
            })
            .transpose()
    }

    /// Record the selected workload and remove its staged archive.
    /// # Errors
    /// Reports a lost claim or storage error.
    pub async fn complete(
        &self,
        ctx: &Ctx,
        owner: &WorkloadOwner,
        result: WorkloadResult,
    ) -> SandboxResult<()> {
        self.complete_inner(ctx, None, owner, result).await
    }

    /// Preserve the exact deployment for the receipt owner after staging cleanup.
    ///
    /// # Errors
    /// Reports a lost claim or a storage error.
    pub async fn complete_receipt(
        &self,
        ctx: &Ctx,
        id: &SandboxId,
        owner: &WorkloadOwner,
        result: WorkloadResult,
    ) -> SandboxResult<()> {
        self.complete_inner(ctx, Some(id), owner, result).await
    }

    async fn complete_inner(
        &self,
        ctx: &Ctx,
        id: Option<&SandboxId>,
        owner: &WorkloadOwner,
        result: WorkloadResult,
    ) -> SandboxResult<()> {
        let _access = self.access.lock().await;
        let Some(mut pending) = self.read().await? else {
            return Err(SandboxError::Unauthorized.into());
        };
        if &pending.owner != owner
            || !matches!(pending.stage, Stage::Activating)
            || (!pending.managed_lifetime && pending.expires <= created_unix_ms(ctx))
        {
            return Err(SandboxError::Unauthorized.into());
        }
        if let Some(id) = id {
            self.receipts
                .as_ref()
                .ok_or(SandboxError::HostNotConfigured)?
                .complete_workload_receipt(
                    id,
                    owner,
                    pending.begin.requirements.name.clone(),
                    result.clone(),
                    pending.expires,
                )
                .await?;
        }
        pending.stage = Stage::Complete(result);
        if pending.managed_lifetime {
            pending.expires = expiry_after(ctx, self.limits.receipt_lifetime);
        }
        self.write(&pending).await?;
        self.delete_parts(pending.parts).await
    }

    /// Remove a failed or canceled activation.
    /// # Errors
    /// Reports a foreign receipt or a storage error.
    pub async fn abort(&self, owner: &WorkloadOwner) -> SandboxResult<()> {
        let _access = self.access.lock().await;
        let Some(pending) = self.read().await? else {
            return Ok(());
        };
        if &pending.owner != owner {
            return Err(SandboxError::Unauthorized.into());
        }
        if !matches!(pending.stage, Stage::Complete(_)) {
            self.remove().await?;
        }
        Ok(())
    }

    /// Find a candidate that stopped before persisting its final receipt.
    /// # Errors
    /// Reports an error from durable storage.
    pub async fn expired_activation(
        &self,
        ctx: &Ctx,
    ) -> SandboxResult<Option<crate::shared::ids::SlaveName>> {
        let _access = self.access.lock().await;
        Ok(self
            .read()
            .await?
            .filter(|receipt| {
                matches!(receipt.stage, Stage::Activating)
                    && receipt.expires <= created_unix_ms(ctx)
            })
            .map(|receipt| receipt.begin.requirements.name))
    }

    /// Remove expired staging data when the Durable Object alarm runs.
    /// # Errors
    /// Reports a storage or alarm error.
    pub async fn expire(&self, ctx: &Ctx) -> SandboxResult<bool> {
        let _access = self.access.lock().await;
        let Some(pending) = self.read().await? else {
            return Ok(false);
        };
        if pending.expires <= created_unix_ms(ctx) {
            self.remove().await?;
            return Ok(false);
        }
        let waiting = matches!(pending.stage, Stage::Receiving | Stage::Verified);
        if waiting {
            self.alarm.set(pending.expires).await?;
        }
        Ok(waiting)
    }

    /// Read the time when the current receipt needs its next cleanup.
    ///
    /// # Errors
    /// Reports a storage error.
    pub async fn receipt_expiry(&self) -> SandboxResult<Option<u64>> {
        let _access = self.access.lock().await;
        Ok(self.read().await?.map(|receipt| receipt.expires))
    }

    /// Record the selected service independently from temporary upload parts.
    /// # Errors
    /// Reports an error from durable storage.
    pub async fn write_service_port(&self, port: Option<u16>) -> SandboxResult<()> {
        match port {
            Some(port) => {
                self.storage
                    .put_blob(WORKLOAD_SERVICE_PORT, &port.to_le_bytes())
                    .await
            }
            None => self.storage.delete_blob(WORKLOAD_SERVICE_PORT).await,
        }
        .map_err(|error| blob_error(&error).into())
    }

    /// Read the port of the selected service after its upload receipt expires.
    /// # Errors
    /// Reports an invalid saved port or an error from durable storage.
    pub async fn read_service_port(&self) -> SandboxResult<Option<u16>> {
        let value = self
            .storage
            .get_blob(WORKLOAD_SERVICE_PORT)
            .await
            .map_err(|error| blob_error(&error))?;
        value
            .map(|bytes| {
                let bytes = <[u8; 2]>::try_from(bytes)
                    .map_err(|_| invalid("the saved workload port is invalid"))?;
                Ok(u16::from_le_bytes(bytes))
            })
            .transpose()
    }

    /// Check whether this object owns a Worker receipt or publication.
    ///
    /// # Errors
    /// Reports a storage error.
    pub async fn uses_worker(&self) -> SandboxResult<bool> {
        Ok(self.read().await?.is_some_and(|record| {
            matches!(record.begin.requirements.kind, WorkloadKind::Worker { .. })
        }) || self.read_worker_candidate().await?.is_some())
    }

    /// Store the provider candidate before the authority receives module bytes.
    ///
    /// # Errors
    /// Reports a storage error.
    pub async fn write_worker_candidate(
        &self,
        worker: Option<&WorkerCandidate>,
    ) -> SandboxResult<()> {
        if let Some(worker) = worker {
            let value = serde_json::to_vec(worker)
                .map_err(|_| invalid("cannot encode the Worker candidate"))?;
            self.storage.put_blob(WORKER_PUBLICATION, &value).await
        } else {
            self.storage.delete_blob(WORKER_PUBLICATION).await
        }
        .map_err(|error| blob_error(&error).into())
    }

    /// Read the provider candidate even after the upload receipt expires.
    ///
    /// # Errors
    /// Reports invalid data or a storage error.
    pub async fn read_worker_candidate(&self) -> SandboxResult<Option<WorkerCandidate>> {
        self.storage
            .get_blob(WORKER_PUBLICATION)
            .await
            .map_err(|error| blob_error(&error))?
            .map(|data| {
                serde_json::from_slice(&data)
                    .map_err(|_| invalid("cannot decode the Worker candidate").into())
            })
            .transpose()
    }

    fn validate(&self, begin: &WorkloadBegin, limits: &SandboxLimits) -> SandboxResult<()> {
        if begin.length == 0
            || begin.length > self.limits.max_archive_bytes.min(limits.max_unpack_bytes)
            || !valid_digest(&begin.sha256)
            || !valid_digest(&begin.manifest.sandboxfile_sha256)
        {
            return Err(invalid("the workload archive length or checksum is invalid").into());
        }
        let manifest = &begin.manifest;
        match &begin.requirements.kind {
            WorkloadKind::Program { .. }
                if manifest.worker.is_none()
                    && manifest.guest.is_none()
                    && !manifest.startup.is_empty() => {}
            WorkloadKind::Worker { tool } => {
                let worker = manifest
                    .worker
                    .as_ref()
                    .ok_or_else(|| invalid("the Worker module list is absent"))?;
                if worker.tool != *tool
                    || worker.name != begin.requirements.name
                    || worker.sandboxfile_sha256 != manifest.sandboxfile_sha256
                    || manifest.guest.is_some()
                    || !manifest.startup.is_empty()
                    || manifest.service_port.is_some()
                    || begin.requirements.runtime.is_some()
                {
                    return Err(invalid(
                        "the Worker manifest differs from its preflight requirements",
                    )
                    .into());
                }
                worker.validate(
                    self.limits.max_archive_bytes,
                    self.limits.max_archive_bytes,
                    self.limits.max_parts,
                )?;
                let declared = worker
                    .modules
                    .iter()
                    .map(|module| module.artifact.length)
                    .sum::<u64>();
                if declared != begin.length {
                    return Err(invalid(
                        "the Worker modules differ from the declared stream length",
                    )
                    .into());
                }
            }
            _ => return Err(invalid("the Cloudflare workload format is invalid").into()),
        }
        let record =
            serde_json::to_vec(begin).map_err(|_| invalid("cannot encode the workload"))?;
        if record.len() > self.limits.max_manifest_bytes.min(limits.max_message_bytes) {
            return Err(invalid("the workload manifest exceeds its size limit").into());
        }
        Ok(())
    }

    async fn part(&self, ctx: &Ctx, data: Vec<u8>) -> SandboxResult<()> {
        let _access = self.access.lock().await;
        let mut pending = self.active(ctx).await?;
        if !matches!(pending.stage, Stage::Receiving) || pending.parts >= self.limits.max_parts {
            return Err(invalid("the upload exceeds the allowed part count").into());
        }
        let key = part_key(pending.parts);
        // Record the destination first so expiry can remove an interrupted write.
        pending.parts += 1;
        self.write(&pending).await?;
        self.storage
            .put_blob(&key, &data)
            .await
            .map_err(|error| blob_error(&error).into())
    }

    async fn active(&self, ctx: &Ctx) -> SandboxResult<Upload> {
        self.read()
            .await?
            .filter(|entry| entry.expires > created_unix_ms(ctx))
            .ok_or_else(|| SandboxError::Unauthorized.into())
    }

    async fn read(&self) -> SandboxResult<Option<Upload>> {
        self.storage
            .get_blob(RECORD)
            .await
            .map_err(|error| blob_error(&error))?
            .map(|bytes| {
                serde_json::from_slice(&bytes).map_err(|error| {
                    SandboxError::Io {
                        op: "decode workload receipt".into(),
                        message: error.to_string(),
                    }
                    .into()
                })
            })
            .transpose()
    }

    async fn write(&self, pending: &Upload) -> SandboxResult<()> {
        let bytes = serde_json::to_vec(pending)
            .map_err(|_| invalid("cannot encode the workload receipt"))?;
        self.storage
            .put_blob(RECORD, &bytes)
            .await
            .map_err(|error| blob_error(&error).into())
    }

    async fn remove(&self) -> SandboxResult<()> {
        if let Some(pending) = self.read().await? {
            self.delete_parts(pending.parts).await?;
            self.storage
                .delete_blob(RECORD)
                .await
                .map_err(|error| blob_error(&error))?;
        }
        Ok(())
    }

    async fn delete_parts(&self, count: usize) -> SandboxResult<()> {
        for index in 0..count {
            self.storage
                .delete_blob(&part_key(index))
                .await
                .map_err(|error| blob_error(&error))?;
        }
        Ok(())
    }
}

fn expiry_after(ctx: &Ctx, lifetime: Duration) -> u64 {
    let millis = u64::try_from(lifetime.as_millis()).unwrap_or(u64::MAX);
    created_unix_ms(ctx).saturating_add(millis)
}

fn part_key(index: usize) -> String {
    format!("workload:part:{index}")
}

fn invalid(reason: &str) -> SandboxError {
    SandboxError::InvalidSpec {
        field: "workload".to_string(),
        reason: reason.to_string(),
    }
}

/// Verify the native program target without creating a container or a receipt.
/// # Errors
/// Reports an unsupported workload format or a changed named target.
pub fn preflight(
    requested: &crate::shared::guest_deploy::WorkloadRequirements,
    records: &[crate::shared::control::SandboxInfo],
    runtime: Option<&crate::shared::guest_deploy::CloudflareProgramRuntime>,
) -> SandboxResult<crate::shared::guest_deploy::WorkloadPreflight> {
    use crate::shared::spec::GuestArch;

    let guest_arch = GuestArch::X86_64;
    requested
        .firecracker_launch
        .validate(Some(crate::shared::ids::DriverId::CloudflareContainer))?;
    if !matches!(requested.kind, WorkloadKind::Program { arch } if arch == guest_arch) {
        return Err(
            invalid("the registered Cloudflare project does not support this workload").into(),
        );
    }
    runtime
        .ok_or(SandboxError::HostNotConfigured)?
        .confirm(requested.runtime.as_ref())?;
    resolve_workload_name(requested, records, Some(guest_arch))
}

pub(crate) fn resolve_workload_name(
    requested: &crate::shared::guest_deploy::WorkloadRequirements,
    records: &[crate::shared::control::SandboxInfo],
    guest_arch: Option<crate::shared::spec::GuestArch>,
) -> SandboxResult<crate::shared::guest_deploy::WorkloadPreflight> {
    use crate::shared::guest_deploy::WorkloadPreflight;

    let mut existing_id = None;
    for record in records {
        if record.name()?.as_ref() == Some(&requested.name) {
            existing_id = Some(
                record
                    .id
                    .parse::<crate::shared::ids::SandboxId>()
                    .map_err(|_| {
                        invalid("the indexed workload has an invalid sandbox identifier")
                    })?,
            );
            break;
        }
    }
    if requested.expected_id.is_some() && requested.expected_id != existing_id {
        return Err(SandboxError::NameConflict {
            name: requested.name.to_string(),
        }
        .into());
    }
    Ok(WorkloadPreflight {
        guest_arch,
        existing_id,
        replaces_expected: false,
    })
}
