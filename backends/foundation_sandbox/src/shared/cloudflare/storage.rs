//! Pair a sandbox record and its files in the existing Durable Object.
//!
//! Cloudflare gives each Worker its own object namespace. Each sandbox object owns
//! one storage handle. Both views use that handle, so callers cannot mix objects.

use std::sync::Arc;

#[cfg(any(target_family = "wasm", feature = "testing"))]
use foundation_context::Ctx;
use foundation_db::traits::{BlobListStream, BlobStore, StorageError};
use foundation_errstacks::ErrorTrace;
use foundation_nativeapis::shared::vfs::{blob_delta::BlobDelta, AsyncVfsFileSystem, VfsError};
use foundation_storage::{DeploymentStore, DeploymentStoreProvider};
use sha2::{Digest, Sha256};

use super::workload::{CloudflareWorkloadLimits, WorkloadSlot};
use super::{CloudflareHost, DoAlarm, DoRecordStore, SandboxIndex};
use crate::host_client::HostIdentity;
use crate::shared::control::RecordStore;
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::personal_host::PersonalHostKey;

/// The immutable identity supplied by the personal Worker deployment.
#[derive(Clone)]
pub struct WorkerBinding {
    key: PersonalHostKey,
    fingerprint: HostIdentity,
}

impl WorkerBinding {
    /// Check the current account, owner and plane against the deployed Worker fingerprint.
    ///
    /// # Errors
    /// Reject a fingerprint that belongs to another Worker.
    pub fn verify(key: PersonalHostKey, fingerprint: &HostIdentity) -> SandboxResult<Self> {
        // Both provisioning paths name the Worker from the same versioned key.
        let worker = format!("ewe-ph-{}", &key.digest()[..56]);
        let expected = Sha256::new()
            .chain_update(key.account().as_bytes())
            .chain_update([0_u8])
            .chain_update(worker.as_bytes())
            .finalize();
        if &HostIdentity::new(expected.into()) != fingerprint {
            return Err(SandboxError::Unauthorized.into());
        }
        Ok(Self {
            key,
            fingerprint: fingerprint.clone(),
        })
    }

    /// Return the complete key after verification.
    #[must_use]
    pub fn key(&self) -> &PersonalHostKey {
        &self.key
    }
}

/// Cloudflare supplies all three ports for one object. Keep them together.
/// Application code cannot construct this capability or replace a port.
struct WorkerObject {
    binding: WorkerBinding,
    storage: Arc<dyn BlobStore>,
    index: Arc<dyn SandboxIndex>,
    alarm: Arc<dyn DoAlarm>,
}

/// Open the two views of one verified sandbox object.
pub struct WorkerDeploymentManager {
    object: Arc<WorkerObject>,
    files: BlobDelta<WorkerFileBlobs>,
}

impl WorkerDeploymentManager {
    #[cfg(any(target_family = "wasm", feature = "testing"))]
    pub(crate) fn from_object(
        ctx: Ctx,
        binding: WorkerBinding,
        storage: Arc<dyn BlobStore>,
        index: Arc<dyn SandboxIndex>,
        alarm: Arc<dyn DoAlarm>,
    ) -> Self {
        let object = Arc::new(WorkerObject {
            binding,
            storage,
            index,
            alarm,
        });
        let files = BlobDelta::from_store(
            WorkerFileBlobs {
                object: Arc::clone(&object),
                prefix: "vfs/",
            },
            ctx,
        );
        Self { object, files }
    }

    /// Inject a file view from another test object to exercise rejection before access.
    #[cfg(feature = "testing")]
    #[must_use]
    pub fn with_test_files(mut self, other: &Self) -> Self {
        self.files = other.files.clone();
        self
    }

    /// Give the test host the same object boundary as a Worker.
    #[cfg(feature = "testing")]
    #[must_use]
    pub fn for_test(ctx: &Ctx, host: &CloudflareHost, binding: &WorkerBinding) -> Self {
        Self::from_object(
            ctx.clone(),
            binding.clone(),
            Arc::clone(&host.storage),
            Arc::clone(&host.index),
            Arc::clone(&host.alarm),
        )
    }
}

/// The existing record store and a block filesystem on the same object.
pub struct WorkerDeploymentStore {
    object: Arc<WorkerObject>,
    records: DoRecordStore,
    files: BlobDelta<WorkerFileBlobs>,
}

impl WorkerDeploymentStore {
    pub(super) fn verify_host(
        &self,
        host: &CloudflareHost,
        binding: &WorkerBinding,
    ) -> SandboxResult<()> {
        let object = &self.object;
        if object.binding.key() != binding.key()
            || !Arc::ptr_eq(object, &self.files.store().object)
            || !Arc::ptr_eq(&object.storage, &host.storage)
            || !Arc::ptr_eq(&object.index, &host.index)
            || !Arc::ptr_eq(&object.alarm, &host.alarm)
        {
            return Err(SandboxError::Unauthorized.into());
        }
        Ok(())
    }

    /// Keep staged parts at their existing keys on the selected file backend.
    /// The receipt and the parts use the same object as recovery.
    #[must_use]
    pub fn workload_slot(&self, limits: CloudflareWorkloadLimits) -> WorkloadSlot {
        let files = self.files().store();
        let parts = WorkerFileBlobs {
            object: Arc::clone(&files.object),
            prefix: "workload:",
        };
        WorkloadSlot::new(Arc::new(parts), Arc::clone(&self.object.alarm), limits)
            .with_receipt_repository(self.records.clone())
    }

    #[cfg(target_family = "wasm")]
    pub(crate) fn storage(&self) -> Arc<dyn BlobStore> {
        Arc::clone(&self.object.storage)
    }

    #[cfg(target_family = "wasm")]
    pub(crate) fn alarm(&self) -> Arc<dyn DoAlarm> {
        Arc::clone(&self.object.alarm)
    }

    #[cfg(target_family = "wasm")]
    pub(crate) fn index(&self) -> Arc<dyn SandboxIndex> {
        Arc::clone(&self.object.index)
    }
}

impl DeploymentStore for WorkerDeploymentStore {
    type Key = PersonalHostKey;
    type Repository = DoRecordStore;
    type Files = BlobDelta<WorkerFileBlobs>;

    fn key(&self) -> &Self::Key {
        self.object.binding.key()
    }

    fn repository(&self) -> &Self::Repository {
        &self.records
    }

    fn files(&self) -> &Self::Files {
        &self.files
    }
}

impl DeploymentStoreProvider for WorkerDeploymentManager {
    type Key = PersonalHostKey;
    type Store = WorkerDeploymentStore;
    type Error = ErrorTrace<SandboxError>;

    async fn open(&self, key: Self::Key) -> SandboxResult<Self::Store> {
        let file_object = &self.files.store().object;
        if self.object.binding.key() != &key
            || file_object.binding.key() != &key
            || !Arc::ptr_eq(&self.object, file_object)
        {
            return Err(SandboxError::Unauthorized.into());
        }
        let object = Arc::clone(&self.object);
        let records = DoRecordStore::new(
            Arc::clone(&object.storage),
            Arc::clone(&object.index),
            Arc::clone(&object.alarm),
        );
        // Read both views before the control plane writes the sandbox identifier.
        // Neither read creates a file or changes an existing record.
        records.list().await?;
        // An empty object has no root entry. Reject a corrupt root or a failed read.
        match self.files.open_directory_async("/".into()).await {
            Ok(_) => {}
            Err(error) if matches!(error.current_context(), VfsError::NotFound { .. }) => {}
            Err(error) => {
                return Err(SandboxError::Io {
                    op: "open Worker file root".into(),
                    message: error.to_string(),
                }
                .into());
            }
        }
        let pair = WorkerDeploymentStore {
            object,
            records,
            files: self.files.clone(),
        };
        // An Access workload retains its project after its receipt expires.
        if pair
            .workload_slot(CloudflareWorkloadLimits::default())
            .bound_owner()
            .await?
            .is_some_and(|owner| owner.project() != &self.object.binding.fingerprint)
        {
            return Err(SandboxError::Unauthorized.into());
        }
        Ok(pair)
    }
}

/// Keep filesystem operations inside the virtual filesystem (VFS) keys.
/// The underlying object also contains private records and credentials.
pub struct WorkerFileBlobs {
    object: Arc<WorkerObject>,
    prefix: &'static str,
}

impl WorkerFileBlobs {
    fn file_key<'a>(&self, key: &'a str) -> Result<&'a str, StorageError> {
        if !key.starts_with(self.prefix)
            || key.contains(['\\', '\0'])
            || key.split('/').any(|part| matches!(part, "." | ".."))
        {
            return Err(StorageError::Backend("invalid Worker file key".into()));
        }
        Ok(key)
    }
}

#[async_trait::async_trait]
impl BlobStore for WorkerFileBlobs {
    async fn put_blob(&self, key: &str, data: &[u8]) -> Result<(), StorageError> {
        self.object
            .storage
            .put_blob(self.file_key(key)?, data)
            .await
    }

    async fn get_blob(&self, key: &str) -> Result<Option<Vec<u8>>, StorageError> {
        self.object.storage.get_blob(self.file_key(key)?).await
    }

    async fn delete_blob(&self, key: &str) -> Result<(), StorageError> {
        self.object.storage.delete_blob(self.file_key(key)?).await
    }

    async fn blob_exists(&self, key: &str) -> Result<bool, StorageError> {
        self.object.storage.blob_exists(self.file_key(key)?).await
    }

    async fn list_blobs_after(
        &self,
        prefix: &str,
        start_after: Option<&str>,
        limit: Option<usize>,
    ) -> Result<BlobListStream, StorageError> {
        self.object
            .storage
            .list_blobs_after(self.file_key(prefix)?, start_after, limit)
            .await
    }
}
