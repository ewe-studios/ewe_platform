//! Stage one workload in the Durable Object that will start it.

use std::sync::Arc;
use std::time::Duration;

use foundation_connectrpc::ConnectResult;
use foundation_context::Ctx;
use foundation_db::core::storage_provider::BlobStore;
use futures::{Stream, lock::Mutex};
use serde::{Deserialize, Serialize};

use crate::host_client::HostIdentity;
use crate::shared::control::record::created_unix_ms;
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::guest_deploy::{
    WorkloadBegin, WorkloadKind, WorkloadResult, WorkloadUpload, receive_workload_bytes,
};
use crate::shared::limits::SandboxLimits;
use crate::shared::release_catalog::valid_digest;
use crate::shared::{BoxByteStream, Secret};
use sha2::{Digest, Sha256};

use super::{DoAlarm, blob_error};

#[cfg(target_family = "wasm")]
pub(crate) const WORKLOAD_CANDIDATE_LABEL: &str = "ewe.workload-candidate";
const WORKLOAD_SERVICE_PORT: &str = "workload:service-port";
const RECORD: &str = "workload:receipt";

/// The limits for one prepared workload in a Cloudflare deployment.
#[derive(Clone, Debug)]
pub struct CloudflareWorkloadLimits {
    /// Compressed bytes. The default allows JSON byte encoding within the 100 MB request limit.
    pub max_archive_bytes: u64,
    /// The most bytes in the persisted workload manifest. Default 64 KiB.
    pub max_manifest_bytes: usize,
    /// Stored parts. The default allows the largest archive in parts as small as 32 KiB.
    pub max_parts: usize,
    /// How long an unused or interrupted receipt lasts.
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
    /// Identify a caller after the Worker validates its bearer secret.
    #[must_use]
    pub fn from_bearer(project: HostIdentity, secret: &Secret) -> Self {
        Self {
            project,
            fingerprint: Sha256::digest(secret.expose().as_bytes()).into(),
        }
    }
}

#[derive(Debug, Deserialize, Serialize)]
struct Upload {
    owner: WorkloadOwner,
    begin: WorkloadBegin,
    expires: u64,
    parts: usize,
    stage: Stage,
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
    limits: CloudflareWorkloadLimits,
    access: Mutex<()>,
}

impl WorkloadSlot {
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
            limits,
            access: Mutex::new(()),
        }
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
        self.validate(&begin, limits)?;
        let expiry_ms = u64::try_from(self.limits.receipt_lifetime.as_millis()).unwrap_or(u64::MAX);
        let expires = created_unix_ms(ctx).saturating_add(expiry_ms);
        {
            let _access = self.access.lock().await;
            if self.read().await?.is_some() {
                return Err(invalid("the object already has a workload receipt").into());
            }
            self.alarm.set(expires).await?;
            self.write(&Upload {
                owner,
                begin: begin.clone(),
                expires,
                parts: 0,
                stage: Stage::Receiving,
            })
            .await?;
        }

        let uploaded =
            receive_workload_bytes(ctx, &begin, input, limits, |data, _| self.part(ctx, data))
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

    /// Claim the verified bytes once, or read the result of a completed activation.
    /// # Errors
    /// Reports an expired, unverified, or foreign receipt, or a storage error.
    pub async fn claim(&self, ctx: &Ctx, owner: &WorkloadOwner) -> SandboxResult<ClaimedWorkload> {
        let _access = self.access.lock().await;
        let mut pending = self.active(ctx).await?;
        if &pending.owner != owner {
            return Err(SandboxError::Unauthorized.into());
        }
        match &pending.stage {
            Stage::Complete(result) => return Ok(ClaimedWorkload::Complete(result.clone())),
            Stage::Verified => {}
            Stage::Receiving | Stage::Activating => {
                return Err(invalid("the workload is not available for activation").into());
            }
        }
        pending.stage = Stage::Activating;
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

    /// Record the selected workload and remove its staged archive.
    /// # Errors
    /// Reports a lost claim or storage error.
    pub async fn complete(
        &self,
        ctx: &Ctx,
        owner: &WorkloadOwner,
        result: WorkloadResult,
    ) -> SandboxResult<()> {
        let _access = self.access.lock().await;
        let mut pending = self.active(ctx).await?;
        if &pending.owner != owner || !matches!(pending.stage, Stage::Activating) {
            return Err(SandboxError::Unauthorized.into());
        }
        pending.stage = Stage::Complete(result);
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

    fn validate(&self, begin: &WorkloadBegin, limits: &SandboxLimits) -> SandboxResult<()> {
        if begin.length == 0
            || begin.length > self.limits.max_archive_bytes.min(limits.max_unpack_bytes)
            || !valid_digest(&begin.sha256)
            || !valid_digest(&begin.manifest.sandboxfile_sha256)
        {
            return Err(invalid("the workload archive length or checksum is invalid").into());
        }
        if !matches!(begin.requirements.kind, WorkloadKind::Program { .. })
            || begin.manifest.guest.is_some()
            || begin.manifest.startup.is_empty()
        {
            return Err(invalid("the container workload requires a program manifest").into());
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
    use crate::shared::guest_deploy::WorkloadPreflight;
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
