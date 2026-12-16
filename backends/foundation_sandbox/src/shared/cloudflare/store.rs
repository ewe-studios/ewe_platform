//! The record store of one Durable Object (DO).
//!
//! The truth is the DO's own storage. The index is a view: an index error is
//! logged and does not fail the call.

use std::sync::Arc;

use foundation_db::core::storage_provider::{
    content_etag, BlobPutCondition, BlobStore, StorageError,
};
use sha2::{Digest, Sha256};

use crate::shared::cloudflare::{blob_error, DoAlarm, SandboxIndex};
use crate::shared::control::{RecordStore, SandboxInfo};
use crate::shared::driver::StoredRecord;
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::ids::SandboxId;
use crate::shared::BoxFuture;

/// The storage key of the one sandbox record.
pub const SANDBOX_KEY: &str = "sandbox";
const WORKLOAD_RECEIPT_HISTORY: &str = "receipt-history:issued";
pub(super) const PENDING_CREATE_KEY: &str = "pending_create_expiry_ms";

#[derive(serde::Deserialize, serde::Serialize)]
pub(super) struct WorkloadReceiptHistory {
    pub(super) id: [u8; 32],
    pub(super) owner: super::workload::WorkloadOwner,
    pub(super) expires: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) completed: Option<WorkloadReceiptCompletion>,
}

#[derive(serde::Deserialize, serde::Serialize)]
pub(super) struct WorkloadReceiptCompletion {
    pub(super) name: crate::shared::ids::SlaveName,
    pub(super) result: crate::shared::guest_deploy::WorkloadResult,
}

/// A record store over the DO key-value store and the Worker-wide index.
#[derive(Clone)]
pub struct DoRecordStore {
    storage: Arc<dyn BlobStore>,
    index: Arc<dyn SandboxIndex>,
    alarm: Arc<dyn DoAlarm>,
}

impl DoRecordStore {
    /// A store over the DO storage, the index and the DO alarm.
    #[must_use]
    pub fn new(
        storage: Arc<dyn BlobStore>,
        index: Arc<dyn SandboxIndex>,
        alarm: Arc<dyn DoAlarm>,
    ) -> Self {
        Self {
            storage,
            index,
            alarm,
        }
    }

    pub(super) async fn reserve_workload_receipt(
        &self,
        id: &SandboxId,
        owner: &super::workload::WorkloadOwner,
        expires: u64,
    ) -> SandboxResult<()> {
        let history = WorkloadReceiptHistory {
            id: Sha256::digest(id.as_str().as_bytes()).into(),
            owner: owner.clone(),
            expires,
            completed: None,
        };
        let bytes = serde_json::to_vec(&history).map_err(|_| receipt_history_error())?;
        match self
            .storage
            .put_blob_conditionally(
                WORKLOAD_RECEIPT_HISTORY,
                &bytes,
                BlobPutCondition::IfNoneMatch,
            )
            .await
        {
            Ok(()) => Ok(()),
            Err(StorageError::PreconditionFailed(_)) => Err(SandboxError::InvalidSpec {
                field: "workload receipt".into(),
                reason: "the object already reserved a workload receipt".into(),
            }
            .into()),
            Err(error) => Err(blob_error(&error).into()),
        }
    }

    pub(super) async fn workload_receipt_history(
        &self,
        id: &SandboxId,
    ) -> SandboxResult<Option<WorkloadReceiptHistory>> {
        Ok(self
            .read_workload_history(id)
            .await?
            .map(|(history, _)| history))
    }

    pub(super) async fn complete_workload_receipt(
        &self,
        id: &SandboxId,
        owner: &super::workload::WorkloadOwner,
        name: crate::shared::ids::SlaveName,
        result: crate::shared::guest_deploy::WorkloadResult,
        expires: u64,
    ) -> SandboxResult<()> {
        let digest = Sha256::digest(id.as_str().as_bytes()).into();
        let existing = self.read_workload_history(id).await?;
        let (mut history, condition) = if let Some((history, etag)) = existing {
            if &history.owner != owner || history.completed.is_some() {
                return Err(receipt_history_error().into());
            }
            (history, BlobPutCondition::IfMatch(etag))
        } else {
            // A receipt created before the upgrade can still finish.
            (
                WorkloadReceiptHistory {
                    id: digest,
                    owner: owner.clone(),
                    expires,
                    completed: None,
                },
                BlobPutCondition::IfNoneMatch,
            )
        };
        history.completed = Some(WorkloadReceiptCompletion { name, result });
        let bytes = serde_json::to_vec(&history).map_err(|_| receipt_history_error())?;
        self.storage
            .put_blob_conditionally(WORKLOAD_RECEIPT_HISTORY, &bytes, condition)
            .await
            .map_err(|error| blob_error(&error).into())
    }

    async fn read_workload_history(
        &self,
        id: &SandboxId,
    ) -> SandboxResult<Option<(WorkloadReceiptHistory, String)>> {
        let Some(bytes) = self
            .storage
            .get_blob(WORKLOAD_RECEIPT_HISTORY)
            .await
            .map_err(|error| blob_error(&error))?
        else {
            return Ok(None);
        };
        let history: WorkloadReceiptHistory =
            serde_json::from_slice(&bytes).map_err(|_| receipt_history_error())?;
        let digest: [u8; 32] = Sha256::digest(id.as_str().as_bytes()).into();
        if history.id != digest {
            return Err(receipt_history_error().into());
        }
        Ok(Some((history, content_etag(&bytes))))
    }

    /// The index entry of one stored record.
    fn info(record: &StoredRecord) -> SandboxInfo {
        SandboxInfo {
            id: record.id.to_string(),
            driver: record.driver,
            state: record.state,
            created_unix_ms: record.created_unix_ms,
            expires_at_unix_ms: record.expires_at_unix_ms,
            slave: None,
            labels: record.spec.labels.clone(),
            manifest: record.manifest.clone(),
        }
    }
}

impl RecordStore for DoRecordStore {
    fn put(&self, record: StoredRecord) -> BoxFuture<'_, SandboxResult<()>> {
        let storage = Arc::clone(&self.storage);
        let index = Arc::clone(&self.index);
        Box::pin(async move {
            let value = serde_json::to_vec(&record).map_err(|error| SandboxError::Io {
                op: "do storage".to_string(),
                message: error.to_string(),
            })?;
            let claim_name = record.spec.sandbox_name()?.is_some()
                && storage
                    .get_blob(SANDBOX_KEY)
                    .await
                    .map_err(|error| blob_error(&error))?
                    .is_none();
            storage
                .put_blob(SANDBOX_KEY, &value)
                .await
                .map_err(|error| blob_error(&error))?;
            if let Err(error) = index.put(Self::info(&record)).await {
                if claim_name {
                    if let Err(cleanup) = storage.delete_blob(SANDBOX_KEY).await {
                        tracing::warn!(error = %cleanup, id = %record.id, "the rejected sandbox record remains");
                    }
                    return Err(error);
                }
                tracing::warn!(
                    error = %error,
                    id = %record.id,
                    "the index did not keep the sandbox"
                );
            }
            if record.state == crate::shared::control::SandboxState::Ready {
                if let Err(error) = storage.delete_blob(PENDING_CREATE_KEY).await {
                    tracing::warn!(%error, "cannot clear the pending Create");
                }
            }
            Ok(())
        })
    }

    fn remove(&self, id: &SandboxId) -> BoxFuture<'_, SandboxResult<()>> {
        let storage = Arc::clone(&self.storage);
        let index = Arc::clone(&self.index);
        let alarm = Arc::clone(&self.alarm);
        let id = id.clone();
        Box::pin(async move {
            storage
                .delete_blob(SANDBOX_KEY)
                .await
                .map_err(|error| blob_error(&error))?;
            if let Err(error) = index.remove(&id).await {
                tracing::warn!(error = %error, id = %id, "the index did not remove the sandbox");
            }
            alarm.clear().await?;
            Ok(())
        })
    }

    fn list(&self) -> BoxFuture<'_, SandboxResult<Vec<StoredRecord>>> {
        let storage = Arc::clone(&self.storage);
        Box::pin(async move {
            let Some(value) = storage
                .get_blob(SANDBOX_KEY)
                .await
                .map_err(|error| blob_error(&error))?
            else {
                return Ok(Vec::new());
            };
            let record = serde_json::from_slice::<StoredRecord>(&value).map_err(|error| {
                SandboxError::Io {
                    op: "do storage".to_string(),
                    message: error.to_string(),
                }
            })?;
            Ok(vec![record])
        })
    }
}

fn receipt_history_error() -> SandboxError {
    SandboxError::Io {
        op: "read workload receipt history".into(),
        message: "the saved receipt history is invalid".into(),
    }
}
