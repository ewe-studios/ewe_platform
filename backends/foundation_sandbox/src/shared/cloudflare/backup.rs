//! Owner-bound directory backups in a private object bucket.

use super::snapshot::{export_snapshot, restore_snapshot, SnapshotKind};
use super::workload::WorkloadOwner;
use crate::shared::control::SandboxHandle;
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::ids::{SandboxId, UploadId};
use crate::shared::unpack::UnpackReport;
use crate::shared::{BoxByteStream, BoxFuture};
use foundation_context::Ctx;
use futures::StreamExt;
use sha2::{Digest, Sha256};
use std::sync::Arc;

/// A private bucket. Each object stores one guest output chunk.
pub trait BackupBucket: Send + Sync {
    /// Create a new object. Never overwrite a previous object.
    fn create(&self, key: String, chunk: Vec<u8>) -> BoxFuture<'_, SandboxResult<()>>;
    /// Stream a saved object.
    fn read(&self, key: String) -> BoxFuture<'_, SandboxResult<BoxByteStream>>;
    /// Delete an object. A missing object counts as success.
    fn remove(&self, key: String) -> BoxFuture<'_, SandboxResult<()>>;
}

/// Keep this record in trusted host storage. Never accept a record from a caller.
#[derive(serde::Serialize, serde::Deserialize)]
pub struct BackupRecord {
    owner: WorkloadOwner,
    source: SandboxId,
    upload: UploadId,
    count: u64,
    digest: [u8; 32],
}

/// A private bucket and its backup record.
pub struct DirectoryBackup {
    bucket: Arc<dyn BackupBucket>,
    record: BackupRecord,
}

impl DirectoryBackup {
    /// Reconnect a trusted record to the same private bucket after a host restart.
    #[must_use]
    pub fn reopen(bucket: Arc<dyn BackupBucket>, record: BackupRecord) -> Self {
        Self { bucket, record }
    }

    /// The record to persist after a successful backup.
    #[must_use]
    pub fn record(&self) -> &BackupRecord {
        &self.record
    }

    /// Stream a directory from the authenticated owner's sandbox.
    ///
    /// # Errors
    /// Reject a missing bucket before starting the export.
    /// Return transfer errors and report any failure to remove partial objects.
    pub async fn save(
        ctx: &Ctx,
        bucket: Option<Arc<dyn BackupBucket>>,
        owner: &WorkloadOwner,
        source: &SandboxHandle,
        path: &str,
    ) -> SandboxResult<Self> {
        let bucket = bucket.ok_or_else(|| SandboxError::UnsupportedCapability {
            capability: "bucket".into(),
        })?;
        let mut stream = export_snapshot(source, path, SnapshotKind::Filesystem).await?;
        let mut receipt = Self::reopen(
            bucket,
            BackupRecord {
                owner: owner.clone(),
                source: source.id().clone(),
                upload: UploadId::generate(ctx),
                count: 0,
                digest: [0; 32],
            },
        );
        let mut hash = Sha256::new();
        while let Some(chunk) = stream.next().await {
            let result = match chunk {
                Ok(bytes) => {
                    hash.update(&bytes);
                    receipt
                        .bucket
                        .create(receipt.key(receipt.record.count), bytes)
                        .await
                }
                Err(error) => Err(error),
            };
            if let Err(error) = result {
                if let Err(cleanup) = receipt.remove(owner).await {
                    return Err(SandboxError::Io {
                        op: "backup cleanup".into(),
                        message: format!("{error}; {cleanup}"),
                    }
                    .into());
                }
                return Err(error);
            }
            receipt.record.count += 1;
        }
        receipt.record.digest = hash.finalize().into();
        Ok(receipt)
    }

    fn prefix(&self) -> String {
        format!(
            "backups/{}/{}/{}",
            self.record.owner.project(),
            self.record.source,
            self.record.upload
        )
    }

    fn key(&self, index: u64) -> String {
        format!("{}/{index}", self.prefix())
    }

    fn check(&self, caller: &WorkloadOwner) -> SandboxResult<()> {
        if caller != &self.record.owner {
            return Err(SandboxError::Unauthorized.into());
        }
        Ok(())
    }

    /// Restore into a fresh directory of the caller's sandbox.
    /// Verify the archive digest before the guest commits the unpack.
    ///
    /// # Errors
    /// Reject another owner, damaged content, missing parts or unpack failures.
    pub async fn restore(
        &self,
        caller: &WorkloadOwner,
        target: &SandboxHandle,
        path: &str,
    ) -> SandboxResult<UnpackReport> {
        self.check(caller)?;
        let bucket = self.bucket.clone();
        let prefix = self.prefix();
        let expected = self.record.digest;
        let count = self.record.count;
        let empty: BoxByteStream = Box::pin(futures::stream::empty());
        let checked = futures::stream::try_unfold(
            (bucket, prefix, 0_u64, empty, Sha256::new()),
            move |(bucket, prefix, mut index, mut part, mut hash)| async move {
                loop {
                    if let Some(chunk) = part.next().await {
                        let bytes = chunk?;
                        hash.update(&bytes);
                        return Ok(Some((bytes, (bucket, prefix, index, part, hash))));
                    }
                    if index == count {
                        break;
                    }
                    part = bucket.read(format!("{prefix}/{index}")).await?;
                    index += 1;
                }
                let actual: [u8; 32] = hash.finalize().into();
                if expected != actual {
                    return Err(SandboxError::Io {
                        op: "restore backup".into(),
                        message: "archive digest mismatch".into(),
                    }
                    .into());
                }
                Ok(None)
            },
        );
        restore_snapshot(target, path, Box::pin(checked)).await
    }

    /// Remove only this backup's objects. A caller can retry after an error.
    ///
    /// # Errors
    /// Reject another owner or report a bucket failure.
    pub async fn remove(&self, caller: &WorkloadOwner) -> SandboxResult<()> {
        self.check(caller)?;
        for index in 0..self.record.count {
            self.bucket.remove(self.key(index)).await?;
        }
        Ok(())
    }
}
