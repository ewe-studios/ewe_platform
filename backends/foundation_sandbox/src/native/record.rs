//! Stores one JSON file for each sandbox under `<state_dir>/records/`.
//! Publish a record with one rename after the staged write completes.

use std::path::{Path, PathBuf};

use foundation_compact::rng::Rng as _;
use foundation_context::Ctx;
use foundation_nativeapis::native::vfs::NativeFs;
use foundation_nativeapis::shared::vfs::{
    AsyncVfsDirectory as _, AsyncVfsFileSystem as _, VfsFileType,
};

use crate::shared::control::record::RecordStore;
use crate::shared::driver::StoredRecord;
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::ids::SandboxId;
use crate::shared::BoxFuture;

/// A record store of one JSON file for each sandbox.
pub struct FileRecordStore {
    ctx: Ctx,
    files: NativeFs,
    #[cfg(feature = "workload-delivery")]
    receipt_root: NativeFs,
    max_record_bytes: usize,
}

impl std::fmt::Debug for FileRecordStore {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("FileRecordStore")
            .field("dir", &self.dir())
            .finish_non_exhaustive()
    }
}

impl FileRecordStore {
    pub(crate) async fn from_bound_state(ctx: &Ctx, state: &NativeFs) -> SandboxResult<Self> {
        let files = state
            .open_owned_directory_async("records", true, 0o022)
            .await
            .map_err(|error| storage_error("open record directory", error))?
            .ok_or_else(|| storage_error("open record directory", "the directory is missing"))?;
        Ok(Self {
            ctx: ctx.clone(),
            files,
            #[cfg(feature = "workload-delivery")]
            receipt_root: state.clone(),
            max_record_bytes: 1024 * 1024,
        })
    }

    /// Reserve a receipt identifier for the lifetime of this repository.
    ///
    /// # Errors
    /// Returns an error for an invalid or previously reserved identifier, or a storage failure.
    #[cfg(feature = "workload-delivery")]
    pub async fn reserve_workload_receipt(&self, id: &str) -> SandboxResult<()> {
        if id.len() != 32 || !id.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err(storage_error(
                "reserve workload receipt",
                "invalid identifier",
            ));
        }
        self.workload_receipt_files(true).await?;
        // An incomplete reservation still burns the identifier.
        self.create_receipt_file(&workload_receipt_key(&id.to_ascii_lowercase()), Vec::new())
            .await
    }

    #[cfg(feature = "workload-delivery")]
    pub(crate) async fn create_receipt_file(
        &self,
        name: &str,
        bytes: Vec<u8>,
    ) -> SandboxResult<()> {
        use foundation_nativeapis::shared::vfs::VfsError;

        self.receipt_root
            .create_owned_durable_async(
                PathBuf::from(format!("/records/workload-receipts-v1/{name}")),
                bytes,
            )
            .await
            .map_err(|error| {
                if matches!(error.current_context(), VfsError::Io { source }
                    if source.kind() == std::io::ErrorKind::AlreadyExists)
                {
                    SandboxError::InvalidSpec {
                        field: "workload".to_string(),
                        reason: "cannot reserve another workload activation receipt".to_string(),
                    }
                    .into()
                } else {
                    storage_error("reserve workload receipt", error)
                }
            })
    }

    #[cfg(feature = "workload-delivery")]
    pub(crate) async fn workload_receipt_files(
        &self,
        create: bool,
    ) -> SandboxResult<Option<NativeFs>> {
        self.files
            .open_owned_directory_async("workload-receipts-v1", create, 0o077)
            .await
            .map_err(|error| storage_error("open workload receipt history", error))
    }

    /// Replaces the largest record that the store reads.
    /// The default 1 MiB matches the default request body limit of nginx.
    #[must_use]
    pub fn with_max_record_bytes(mut self, bytes: usize) -> Self {
        self.max_record_bytes = bytes;
        self
    }

    /// The directory of the records.
    #[must_use]
    pub fn dir(&self) -> &Path {
        self.files.root()
    }

    /// The file of one record.
    #[must_use]
    pub fn record_path(&self, id: &SandboxId) -> PathBuf {
        self.dir().join(format!("{id}.json"))
    }

    /// Writes the record to a new temporary file.
    ///
    /// # Errors
    /// Returns an error if the record cannot be encoded or staged.
    pub async fn stage(&self, record: &StoredRecord) -> SandboxResult<PathBuf> {
        let bytes =
            serde_json::to_vec(record).map_err(|error| storage_error("serialize record", error))?;
        if bytes.len() > self.max_record_bytes {
            return Err(storage_error(
                "serialize record",
                "the record exceeds the size limit",
            ));
        }
        let rng = self.ctx.try_rng().ok_or(SandboxError::HostNotConfigured)?;
        let nonce = rng
            .lock()
            .map_err(|error| storage_error("name staged record", error))?
            .next_u64();
        let name = format!("{}.{nonce:016x}.json.tmp", record.id);
        let path = format!("/{name}");
        let file = self
            .files
            .create_async(path.clone(), 0o600)
            .await
            .map_err(|error| storage_error("create staged record", error))?;
        if let Err(error) = file.write_all_at_async(bytes, 0).await {
            drop(file);
            self.clean_staged_file(path).await;
            return Err(storage_error("write staged record", error));
        }
        Ok(self.dir().join(name))
    }

    /// Renames a staged record into place.
    ///
    /// # Errors
    /// Returns an error if the temporary path is outside the store or the rename fails.
    pub async fn commit(&self, id: &SandboxId, temp: &Path) -> SandboxResult<()> {
        let name = temp
            .file_name()
            .and_then(std::ffi::OsStr::to_str)
            .filter(|name| temp.parent() == Some(self.dir()) && name.ends_with(".json.tmp"))
            .ok_or_else(|| storage_error("publish record", "the staged path is invalid"))?;
        self.files
            .rename_entry_async(format!("/{name}"), format!("/{id}.json"))
            .await
            .map_err(|error| storage_error("publish record", error))
    }

    async fn clean_staged_file(&self, name: String) {
        if let Err(error) = self.files.remove_file_entry_async(name).await {
            tracing::warn!(%error, "cannot remove a staged sandbox record");
        }
    }
}

impl RecordStore for FileRecordStore {
    fn put(&self, record: StoredRecord) -> BoxFuture<'_, SandboxResult<()>> {
        Box::pin(async move {
            let temp = self.stage(&record).await?;
            let result = self.commit(&record.id, &temp).await;
            if result.is_err() {
                if let Some(name) = temp.file_name().and_then(std::ffi::OsStr::to_str) {
                    self.clean_staged_file(format!("/{name}")).await;
                }
            }
            result
        })
    }

    fn remove(&self, id: &SandboxId) -> BoxFuture<'_, SandboxResult<()>> {
        let path = format!("/{id}.json");
        Box::pin(async move {
            self.files
                .remove_file_entry_async(path)
                .await
                .map_err(|error| storage_error("remove record", error))
        })
    }

    fn list(&self) -> BoxFuture<'_, SandboxResult<Vec<StoredRecord>>> {
        Box::pin(async move {
            let directory = self
                .files
                .open_directory_async("/".to_owned())
                .await
                .map_err(|error| storage_error("open record directory", error))?;
            let entries = directory
                .list_async()
                .await
                .map_err(|error| storage_error("list record directory", error))?;
            let mut records = Vec::new();
            let limit = self.max_record_bytes as u64;
            for entry in entries {
                if Path::new(&entry.name)
                    .extension()
                    .and_then(std::ffi::OsStr::to_str)
                    != Some("json")
                {
                    continue;
                }
                if entry.file_type != VfsFileType::Regular {
                    return Err(storage_error(
                        "read record",
                        format!("{} is not a regular file", entry.name),
                    ));
                }
                let path = PathBuf::from(format!("/{}", entry.name));
                let bytes = self
                    .files
                    .read_file_prefix_async(path, limit.saturating_add(1))
                    .await
                    .map_err(|error| storage_error("read record", error))?;
                if bytes.len() > self.max_record_bytes {
                    return Err(storage_error(
                        "read record",
                        format!("{} exceeds the record size limit", entry.name),
                    ));
                }
                let record = serde_json::from_slice(&bytes).map_err(|error| {
                    storage_error("parse record", format!("{}: {error}", entry.name))
                })?;
                records.push(record);
            }
            Ok(records)
        })
    }
}

fn storage_error(
    op: &str,
    error: impl std::fmt::Display,
) -> foundation_errstacks::ErrorTrace<SandboxError> {
    SandboxError::Io {
        op: op.to_owned(),
        message: error.to_string(),
    }
    .into()
}

#[cfg(feature = "workload-delivery")]
pub(crate) fn workload_receipt_key(id: &str) -> String {
    crate::native::artifacts::sha256_hex(id.as_bytes())
}
