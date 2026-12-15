//! Durable ownership of an accepted creation.

use std::sync::Arc;

use foundation_db::core::storage_provider::BlobStore;
use futures::lock::Mutex;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::{blob_error, workload::WorkloadOwner};
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::ids::{SandboxId, UploadId};

/// Client-supplied identity shared by retries of one Create call.
pub const CREATE_RETRY_HEADER: &str = "idempotency-key";
/// Explicitly keep the creation on the caller's response stream.
pub const CREATE_CALLER_OWNED_HEADER: &str = "x-ewe-caller-owned-create";

#[cfg(any(target_family = "wasm", feature = "testing"))]
pub(crate) const ACCEPTED_CREATE_LABEL: &str = "ewe.accepted-create";

const KEY: &str = "sandbox.accepted_create.v1";

/// The routing identifier and full fingerprint for one owner-scoped retry.
pub struct CreateScope {
    id: SandboxId,
    digest: [u8; 32],
}

impl CreateScope {
    /// Derive a stable route from an authenticated owner and a caller's retry key.
    ///
    /// # Errors
    /// Returns an error if the derived identifier cannot be parsed.
    pub fn new(owner: &WorkloadOwner, key: &UploadId) -> SandboxResult<Self> {
        let digest: [u8; 32] = Sha256::new()
            .chain_update(b"ewe-cloudflare-accepted-create-v1")
            .chain_update(owner.project().to_string())
            .chain_update(owner.fingerprint())
            .chain_update(key.as_str())
            .finalize()
            .into();
        let mut route_bytes = [0; 8];
        route_bytes[2..].copy_from_slice(&digest[..6]);
        let route = format!("{:012x}", u64::from_be_bytes(route_bytes));
        Ok(Self {
            id: route.parse()?,
            digest,
        })
    }

    /// The sandbox identifier used to route to the owning Durable Object.
    #[must_use]
    pub fn id(&self) -> &SandboxId {
        &self.id
    }

    /// The full fingerprint used to check ownership if route prefixes collide.
    #[must_use]
    pub fn digest(&self) -> [u8; 32] {
        self.digest
    }
}

/// The phase that a caller can observe after acceptance.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum AcceptedCreatePhase {
    /// The service owns a pending launch.
    Pending,
    /// The guest became ready.
    Ready,
    /// The launch failed.
    Failed,
    /// The owner requested cancellation and the host still owns cleanup.
    Cancelling,
    /// The host released resources after cancellation.
    Cancelled,
}

/// Whether the caller can start the launch or only observe it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CreateReservation {
    /// The accepted record is new. Start the operation once.
    Start,
    /// A retry of an operation that already owns the slot.
    Observe(AcceptedCreatePhase),
}

#[derive(Deserialize, Serialize)]
struct Record {
    owner: WorkloadOwner,
    request_digest: [u8; 32],
    scope_digest: [u8; 32],
    phase: AcceptedCreatePhase,
    #[serde(default)]
    failure_kind: Option<String>,
}

/// One accepted creation slot in a sandbox Durable Object.
///
/// Use one slot per object instance. Its lock serializes reservations and
/// terminal transitions. Durable storage keeps the record across restarts.
pub struct AcceptedCreateSlot {
    storage: Arc<dyn BlobStore>,
    access: Mutex<()>,
}

impl AcceptedCreateSlot {
    /// Open the slot over the object's existing storage.
    #[must_use]
    pub fn new(storage: Arc<dyn BlobStore>) -> Self {
        Self {
            storage,
            access: Mutex::new(()),
        }
    }

    /// Check whether an accepted record exists.
    ///
    /// # Errors
    /// Reports a storage error.
    pub async fn exists(&self) -> SandboxResult<bool> {
        self.storage
            .blob_exists(KEY)
            .await
            .map_err(|error| blob_error(&error).into())
    }

    /// Persist an acceptance or observe an identical retry.
    ///
    /// # Errors
    /// Rejects a foreign owner, a different key, a changed request, or storage errors.
    pub async fn reserve(
        &self,
        owner: &WorkloadOwner,
        scope_digest: [u8; 32],
        request_digest: [u8; 32],
    ) -> SandboxResult<CreateReservation> {
        let _access = self.access.lock().await;
        if let Some(record) = self.read().await? {
            if &record.owner != owner || record.scope_digest != scope_digest {
                return Err(SandboxError::Unauthorized.into());
            }
            if record.request_digest != request_digest {
                return Err(SandboxError::InvalidSpec {
                    field: "create_request".into(),
                    reason: "the accepted operation has different input".into(),
                }
                .into());
            }
            return Ok(CreateReservation::Observe(record.phase));
        }
        self.write(&Record {
            owner: owner.clone(),
            request_digest,
            scope_digest,
            phase: AcceptedCreatePhase::Pending,
            failure_kind: None,
        })
        .await?;
        Ok(CreateReservation::Start)
    }

    #[cfg(any(target_family = "wasm", feature = "testing"))]
    pub(crate) async fn abandon(
        &self,
        owner: &WorkloadOwner,
        scope_digest: [u8; 32],
    ) -> SandboxResult<()> {
        let _access = self.access.lock().await;
        let Some(record) = self.read().await? else {
            return Ok(());
        };
        if &record.owner != owner || record.scope_digest != scope_digest {
            return Err(SandboxError::Unauthorized.into());
        }
        if record.phase == AcceptedCreatePhase::Pending {
            self.storage
                .delete_blob(KEY)
                .await
                .map_err(|error| blob_error(&error))?;
        }
        Ok(())
    }

    /// Return the phase if the caller owns this operation.
    ///
    /// # Errors
    /// Rejects a foreign owner or invalid storage.
    pub async fn phase(&self, owner: &WorkloadOwner) -> SandboxResult<Option<AcceptedCreatePhase>> {
        let _access = self.access.lock().await;
        self.read()
            .await?
            .map(|record| {
                if &record.owner != owner {
                    return Err(SandboxError::Unauthorized.into());
                }
                Ok(record.phase)
            })
            .transpose()
    }

    /// Cancel a pending launch on behalf of the authenticated owner.
    ///
    /// Returns true only when this caller changes the phase.
    ///
    /// # Errors
    /// Rejects a foreign owner, an unknown operation, or storage errors.
    pub async fn cancel(&self, owner: &WorkloadOwner) -> SandboxResult<bool> {
        self.transition(owner, AcceptedCreatePhase::Cancelling, None)
            .await
    }

    /// Record that the host finished cleanup after explicit cancellation.
    ///
    /// # Errors
    /// Rejects a foreign owner or invalid storage.
    pub async fn complete_cancellation(&self, owner: &WorkloadOwner) -> SandboxResult<()> {
        let _access = self.access.lock().await;
        let Some(mut record) = self.read().await? else {
            return Err(SandboxError::NotFound {
                what: "accepted creation".into(),
            }
            .into());
        };
        if &record.owner != owner {
            return Err(SandboxError::Unauthorized.into());
        }
        if record.phase == AcceptedCreatePhase::Cancelling {
            record.phase = AcceptedCreatePhase::Cancelled;
            self.write(&record).await?;
        }
        Ok(())
    }

    /// Save the launch result if the operation is still pending.
    ///
    /// Returns false if cancellation or another result already took effect.
    ///
    /// # Errors
    /// Rejects a foreign owner, an unknown operation, or storage errors.
    pub async fn finish(&self, owner: &WorkloadOwner, ready: bool) -> SandboxResult<bool> {
        let phase = if ready {
            AcceptedCreatePhase::Ready
        } else {
            AcceptedCreatePhase::Failed
        };
        self.transition(owner, phase, None).await
    }

    /// Save a machine-readable failure kind without preserving provider data.
    ///
    /// # Errors
    /// Rejects a foreign owner or invalid storage.
    pub async fn fail(&self, owner: &WorkloadOwner, error: &SandboxError) -> SandboxResult<bool> {
        self.transition(
            owner,
            AcceptedCreatePhase::Failed,
            Some(error.variant_name()),
        )
        .await
    }

    /// Read the recorded failure kind for the authenticated owner.
    ///
    /// # Errors
    /// Rejects a foreign owner or invalid storage.
    pub async fn failure_kind(&self, owner: &WorkloadOwner) -> SandboxResult<Option<String>> {
        let _access = self.access.lock().await;
        self.read()
            .await?
            .map(|record| {
                if &record.owner != owner {
                    return Err(SandboxError::Unauthorized.into());
                }
                Ok(record.failure_kind)
            })
            .transpose()
            .map(Option::flatten)
    }

    #[cfg(any(target_family = "wasm", feature = "testing"))]
    pub(crate) async fn interrupted_phase(&self) -> SandboxResult<Option<AcceptedCreatePhase>> {
        let _access = self.access.lock().await;
        Ok(self
            .read()
            .await?
            .map(|record| record.phase)
            .filter(|phase| {
                matches!(
                    phase,
                    AcceptedCreatePhase::Pending | AcceptedCreatePhase::Cancelling
                )
            }))
    }

    #[cfg(any(target_family = "wasm", feature = "testing"))]
    pub(crate) async fn complete_recovery(&self, restored_ready: bool) -> SandboxResult<()> {
        let _access = self.access.lock().await;
        let Some(mut record) = self.read().await? else {
            return Ok(());
        };
        match record.phase {
            AcceptedCreatePhase::Pending if restored_ready => {
                record.phase = AcceptedCreatePhase::Ready;
            }
            AcceptedCreatePhase::Pending => {
                record.phase = AcceptedCreatePhase::Failed;
                record.failure_kind = Some(SandboxError::StreamLost.variant_name().to_owned());
            }
            AcceptedCreatePhase::Cancelling => record.phase = AcceptedCreatePhase::Cancelled,
            _ => return Ok(()),
        }
        self.write(&record).await
    }

    async fn transition(
        &self,
        owner: &WorkloadOwner,
        phase: AcceptedCreatePhase,
        failure_kind: Option<&str>,
    ) -> SandboxResult<bool> {
        let _access = self.access.lock().await;
        let mut record = self.read().await?.ok_or(SandboxError::NotFound {
            what: "accepted creation".into(),
        })?;
        if &record.owner != owner {
            return Err(SandboxError::Unauthorized.into());
        }
        if record.phase != AcceptedCreatePhase::Pending {
            return Ok(false);
        }
        record.phase = phase;
        record.failure_kind = failure_kind.map(str::to_owned);
        self.write(&record).await?;
        Ok(true)
    }

    async fn read(&self) -> SandboxResult<Option<Record>> {
        self.storage
            .get_blob(KEY)
            .await
            .map_err(|error| blob_error(&error))?
            .map(|data| {
                serde_json::from_slice(&data).map_err(|_| {
                    SandboxError::Io {
                        op: "read accepted creation".into(),
                        message: "the stored record is invalid".into(),
                    }
                    .into()
                })
            })
            .transpose()
    }

    async fn write(&self, record: &Record) -> SandboxResult<()> {
        let data = serde_json::to_vec(record).map_err(|_| SandboxError::Io {
            op: "save accepted creation".into(),
            message: "cannot encode the record".into(),
        })?;
        self.storage
            .put_blob(KEY, &data)
            .await
            .map_err(|error| blob_error(&error).into())
    }
}
