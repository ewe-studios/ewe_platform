//! Store project deployment intent and verified state through a project VFS.

use std::io::ErrorKind;

use async_trait::async_trait;
use foundation_context::Ctx;
use foundation_nativeapis::native::vfs::{native_fs::NativeFileLock, NativeFs};
use foundation_nativeapis::shared::vfs::{
    error::VfsError, AsyncVfsDirectory, AsyncVfsFile, AsyncVfsFileSystem, OpenMode, VfsFileType,
};
use serde::{de::DeserializeOwned, Deserialize, Serialize};

use super::{
    validate_name, ConfirmedDeployment, DeploymentDefinition, DeploymentKey, DeploymentRecord,
    DeploymentRegistry, DeploymentUpdate, RegistryEntry, RegistryError,
};
use crate::shared::ids::SandboxId;

const REGISTRY: &str = "/deploy/cf/sandboxes";

#[cfg(feature = "deploy-cloudflare")]
mod personal;
#[cfg(feature = "deploy-cloudflare")]
pub(crate) mod provisioning;
#[cfg(feature = "deploy-cloudflare")]
pub use personal::{PersonalWorkerError, PersonalWorkerRequest};

/// An exclusive lock for an operation on a deployment file.
///
/// A filesystem adapter can provide the guard that fits its backend.
/// The guard releases the lock when dropped.
#[async_trait]
pub trait DeploymentFileLocks: Send + Sync {
    /// The live write guard.
    type Guard: Send + Sync + 'static;

    /// Try to open an exclusive lock through the filesystem's root.
    ///
    /// # Errors
    /// Returns a busy or storage error.
    async fn acquire_deployment_lock(&self, path: String) -> Result<Self::Guard, RegistryError>;
}

#[async_trait]
impl DeploymentFileLocks for NativeFs {
    type Guard = NativeFileLock;

    async fn acquire_deployment_lock(&self, path: String) -> Result<Self::Guard, RegistryError> {
        self.try_exclusive_lock_async(path)
            .await
            .map_err(|_| RegistryError::Storage)?
            .ok_or(RegistryError::Busy)
    }
}

/// A file registry for one project root.
///
/// The supplied virtual filesystem must scope paths to that project's root.
pub struct FileRegistry<F> {
    project: String,
    storage: RegistryFiles<F>,
}

impl<F> FileRegistry<F> {
    /// Use a project-scoped filesystem and the caller's effect context.
    ///
    /// # Errors
    /// Returns an error when the project name is invalid.
    pub fn new(ctx: &Ctx, project: impl Into<String>, files: F) -> Result<Self, RegistryError> {
        let project = project.into();
        validate_name(&project, "project")?;
        Ok(Self {
            project,
            storage: RegistryFiles::new(ctx, files),
        })
    }

    /// Set the largest record file. The default is 32 KiB, like the total
    /// of the four default [large request header buffers] in nginx.
    ///
    /// [large request header buffers]: https://nginx.org/en/docs/http/ngx_http_core_module.html#large_client_header_buffers
    #[must_use]
    pub fn with_max_record_bytes(mut self, bytes: u64) -> Self {
        self.storage.max_record_bytes = bytes;
        self
    }

    fn check_key(&self, key: &DeploymentKey) -> Result<(), RegistryError> {
        key.validate()?;
        if key.project() != self.project {
            return Err(RegistryError::Missing);
        }
        Ok(())
    }
}

impl<F: AsyncVfsFileSystem + DeploymentFileLocks> FileRegistry<F> {
    async fn lock(&self, key: &DeploymentKey) -> Result<F::Guard, RegistryError> {
        self.check_key(key)?;
        let locks = format!("{REGISTRY}/.locks");
        for directory in ["/deploy", "/deploy/cf", REGISTRY, locks.as_str()] {
            ensure_dir(&self.storage.files, directory).await?;
        }
        self.storage
            .files
            .acquire_deployment_lock(format!("{locks}/{}.lock", key.name()))
            .await
    }

    async fn read_definition(
        &self,
        directory: &str,
        key: &DeploymentKey,
    ) -> Result<DefinitionFile, RegistryError> {
        let file: DefinitionFile = self
            .storage
            .read_file(format!("{directory}/deployment.toml"))
            .await?
            .ok_or(RegistryError::Missing)?;
        file.definition.validate()?;
        if &file.definition.key != key || file.revision == 0 {
            return Err(RegistryError::Storage);
        }
        Ok(file)
    }
}

pub(crate) struct RegistryFiles<F> {
    files: F,
    ctx: Ctx,
    pub(crate) max_record_bytes: u64,
}

impl<F> RegistryFiles<F> {
    pub(crate) fn new(ctx: &Ctx, files: F) -> Self {
        Self {
            files,
            ctx: ctx.clone(),
            max_record_bytes: 32 * 1024,
        }
    }
}

impl<F: AsyncVfsFileSystem + DeploymentFileLocks> RegistryFiles<F> {
    // The control plane, the local transport and the WireGuard host use this.
    // A profile with only the file registry does not compile them.
    #[allow(dead_code)]
    pub(crate) async fn lock(
        &self,
        directory: &str,
        name: &str,
    ) -> Result<F::Guard, RegistryError> {
        ensure_dir(&self.files, directory).await?;
        self.files
            .acquire_deployment_lock(format!("{directory}/{name}"))
            .await
    }

    pub(crate) async fn read_file<T: DeserializeOwned>(
        &self,
        path: String,
    ) -> Result<Option<T>, RegistryError> {
        self.read_record(path, false).await
    }

    #[cfg(all(
        not(target_family = "wasm"),
        any(
            feature = "control",
            feature = "native-lan",
            feature = "workload-delivery"
        )
    ))]
    pub(crate) async fn read_private_file<T: DeserializeOwned>(
        &self,
        path: String,
    ) -> Result<Option<T>, RegistryError> {
        self.read_record(path, true).await
    }

    async fn read_record<T: DeserializeOwned>(
        &self,
        path: String,
        private: bool,
    ) -> Result<Option<T>, RegistryError> {
        self.read_record_bytes(path, private)
            .await?
            .map(|bytes| {
                let text = std::str::from_utf8(&bytes).map_err(|_| RegistryError::Storage)?;
                toml::from_str(text).map_err(|_| RegistryError::Storage)
            })
            .transpose()
    }

    #[cfg(all(
        not(target_family = "wasm"),
        feature = "deploy-cloudflare-cli",
        feature = "native-lan"
    ))]
    pub(crate) async fn read_private_json<T: DeserializeOwned>(
        &self,
        path: String,
    ) -> Result<Option<T>, RegistryError> {
        self.read_record_bytes(path, true)
            .await?
            .map(|bytes| serde_json::from_slice(&bytes).map_err(|_| RegistryError::Storage))
            .transpose()
    }

    pub(crate) async fn read_record_bytes(
        &self,
        path: String,
        private: bool,
    ) -> Result<Option<Vec<u8>>, RegistryError> {
        let file = match self.files.open_async(path, OpenMode::Read).await {
            Ok(file) => file,
            Err(error) if missing(error.current_context()) => return Ok(None),
            Err(_) => return Err(RegistryError::Storage),
        };
        if private {
            let metadata = file
                .metadata_async()
                .await
                .map_err(|_| RegistryError::Storage)?;
            if metadata.file_type != VfsFileType::Regular
                || cfg!(any(unix, windows)) && metadata.permissions & 0o077 != 0
            {
                return Err(RegistryError::Storage);
            }
        }
        let size = file
            .size_async()
            .await
            .map_err(|_| RegistryError::Storage)?;
        if size > self.max_record_bytes {
            return Err(RegistryError::Storage);
        }
        let size = usize::try_from(size).map_err(|_| RegistryError::Storage)?;
        let bytes = file
            .read_at_async(size, 0)
            .await
            .map_err(|_| RegistryError::Storage)?;
        if bytes.len() != size {
            return Err(RegistryError::Storage);
        }
        Ok(Some(bytes))
    }

    pub(crate) async fn write_file<T: Serialize + Sync>(
        &self,
        directory: &str,
        name: &str,
        record: &T,
    ) -> Result<(), RegistryError> {
        self.write_record(directory, name, record, 0o644).await
    }

    #[cfg(all(
        not(target_family = "wasm"),
        any(
            feature = "control",
            feature = "native-lan",
            feature = "workload-delivery"
        )
    ))]
    pub(crate) async fn write_private_file<T: Serialize + Sync>(
        &self,
        directory: &str,
        name: &str,
        record: &T,
    ) -> Result<(), RegistryError> {
        self.write_record(directory, name, record, 0o600).await
    }

    async fn write_record<T: Serialize + Sync>(
        &self,
        directory: &str,
        name: &str,
        record: &T,
        mode: u32,
    ) -> Result<(), RegistryError> {
        let bytes = toml::to_string_pretty(record)
            .map_err(|_| RegistryError::Storage)?
            .into_bytes();
        self.write_record_bytes(directory, name, &bytes, mode).await
    }

    #[cfg(all(
        not(target_family = "wasm"),
        feature = "deploy-cloudflare-cli",
        feature = "native-lan"
    ))]
    pub(crate) async fn write_private_json<T: Serialize + Sync>(
        &self,
        directory: &str,
        name: &str,
        record: &T,
    ) -> Result<(), RegistryError> {
        let bytes = serde_json::to_vec_pretty(record).map_err(|_| RegistryError::Storage)?;
        self.write_record_bytes(directory, name, &bytes, 0o600)
            .await
    }

    pub(crate) async fn write_record_bytes(
        &self,
        directory: &str,
        name: &str,
        bytes: &[u8],
        mode: u32,
    ) -> Result<(), RegistryError> {
        if bytes.len() as u64 > self.max_record_bytes {
            return Err(RegistryError::Storage);
        }
        let temp = format!("{directory}/.{}-{name}.tmp", SandboxId::generate(&self.ctx));
        let file = self
            .files
            .create_async(temp.clone(), mode)
            .await
            .map_err(|_| RegistryError::Storage)?;
        let written = self
            .write_temp(file, bytes, &temp, format!("{directory}/{name}"))
            .await;
        if written.is_err() {
            self.files
                .remove_async(temp)
                .await
                .map_err(|_| RegistryError::Storage)?;
        }
        written
    }

    async fn write_temp(
        &self,
        file: F::File,
        bytes: &[u8],
        temp: &str,
        target: String,
    ) -> Result<(), RegistryError> {
        let mut offset = 0;
        while offset < bytes.len() {
            let length = file
                .write_at_async(bytes[offset..].to_vec(), offset as u64)
                .await
                .map_err(|_| RegistryError::Storage)?;
            if length == 0 || length > bytes.len() - offset {
                return Err(RegistryError::Storage);
            }
            offset += length;
        }
        file.sync_data_async()
            .await
            .map_err(|_| RegistryError::Storage)?;
        drop(file);
        self.files
            .rename_async(temp.into(), target)
            .await
            .map_err(|_| RegistryError::Storage)
    }
}

#[async_trait]
impl<F: AsyncVfsFileSystem + DeploymentFileLocks> DeploymentRegistry for FileRegistry<F> {
    async fn create(
        &self,
        definition: DeploymentDefinition,
    ) -> Result<DeploymentRecord, RegistryError> {
        let record = DeploymentRecord::registered(definition)?;
        let key = &record.definition.key;
        let _guard = self.lock(key).await?;
        let directory = path(key);
        match self.read_definition(&directory, key).await {
            Ok(_) => return Err(RegistryError::Duplicate),
            Err(RegistryError::Missing) => {}
            Err(error) => return Err(error),
        }
        ensure_dir(&self.storage.files, &directory).await?;
        let file = DefinitionFile {
            revision: record.definition_revision,
            definition: record.definition.clone(),
        };
        self.storage
            .write_file(&directory, "deployment.toml", &file)
            .await?;
        Ok(record)
    }

    async fn read(&self, key: &DeploymentKey) -> Result<DeploymentRecord, RegistryError> {
        self.check_key(key)?;
        let directory = path(key);
        let mut file = self.read_definition(&directory, key).await?;
        let state: Option<StateFile> = self
            .storage
            .read_file(format!("{directory}/state.toml"))
            .await?;
        if let Some(state) = &state {
            if state.confirmed.definition_revision > file.revision {
                file = self.read_definition(&directory, key).await?;
            }
            if state.confirmed.definition_revision > file.revision
                || state.revision <= state.confirmed.definition_revision
                || state.confirmed.definition_revision == 0
            {
                return Err(RegistryError::Storage);
            }
        }
        Ok(DeploymentRecord {
            revision: state
                .as_ref()
                .map_or(file.revision, |state| state.revision.max(file.revision)),
            definition_revision: file.revision,
            definition: file.definition,
            confirmed: state.map(|state| state.confirmed),
        })
    }

    async fn list(&self, project: &str) -> Result<Vec<DeploymentRecord>, RegistryError> {
        validate_name(project, "project")?;
        if project != self.project {
            return Ok(Vec::new());
        }
        let directory = match self
            .storage
            .files
            .open_directory_async(REGISTRY.into())
            .await
        {
            Ok(directory) => directory,
            Err(error) if missing(error.current_context()) => return Ok(Vec::new()),
            Err(_) => return Err(RegistryError::Storage),
        };
        let entries = directory
            .list_async()
            .await
            .map_err(|_| RegistryError::Storage)?;
        let mut records = Vec::new();
        for entry in entries {
            if entry.file_type != VfsFileType::Directory || entry.name.starts_with('.') {
                continue;
            }
            let key = DeploymentKey::new(project, entry.name)?;
            match self.read(&key).await {
                Ok(record) => records.push(record),
                Err(RegistryError::Missing) => {}
                Err(error) => return Err(error),
            }
        }
        records.sort_unstable_by(|left, right| left.definition.key.cmp(&right.definition.key));
        Ok(records)
    }

    async fn acquire(
        &self,
        key: &DeploymentKey,
    ) -> Result<Box<dyn RegistryEntry + '_>, RegistryError> {
        let guard = self.lock(key).await?;
        Ok(Box::new(FileEntry {
            registry: self,
            key: key.clone(),
            _guard: guard,
        }))
    }
}

struct FileEntry<'a, F: DeploymentFileLocks> {
    registry: &'a FileRegistry<F>,
    key: DeploymentKey,
    _guard: F::Guard,
}

#[async_trait]
impl<F: AsyncVfsFileSystem + DeploymentFileLocks> RegistryEntry for FileEntry<'_, F> {
    async fn read(&self) -> Result<DeploymentRecord, RegistryError> {
        self.registry.read(&self.key).await
    }

    async fn update(
        &mut self,
        expected: u64,
        update: DeploymentUpdate,
    ) -> Result<DeploymentRecord, RegistryError> {
        let definition_changed = matches!(update, DeploymentUpdate::Definition(_));
        let record = self.read().await?.apply(expected, update)?;
        let directory = path(&self.key);
        if definition_changed {
            let file = DefinitionFile {
                revision: record.definition_revision,
                definition: record.definition.clone(),
            };
            self.registry
                .storage
                .write_file(&directory, "deployment.toml", &file)
                .await?;
        } else if let Some(confirmed) = &record.confirmed {
            let file = StateFile {
                revision: record.revision,
                confirmed: confirmed.clone(),
            };
            self.registry
                .storage
                .write_file(&directory, "state.toml", &file)
                .await?;
        }
        Ok(record)
    }
}

#[derive(Deserialize, Serialize)]
struct DefinitionFile {
    revision: u64,
    #[serde(flatten)]
    definition: DeploymentDefinition,
}

#[derive(Deserialize, Serialize)]
struct StateFile {
    revision: u64,
    #[serde(flatten)]
    confirmed: ConfirmedDeployment,
}

fn path(key: &DeploymentKey) -> String {
    format!("{REGISTRY}/{}", key.name())
}

pub(super) async fn ensure_dir<F: AsyncVfsFileSystem>(
    files: &F,
    directory: &str,
) -> Result<(), RegistryError> {
    if let Err(error) = files.mkdir_async(directory.into()).await {
        let exists = match error.current_context() {
            VfsError::AlreadyExists { .. } => true,
            VfsError::Io { source } => source.kind() == ErrorKind::AlreadyExists,
            _ => false,
        };
        if !exists {
            return Err(RegistryError::Storage);
        }
        let entry = files
            .stat_async(directory.into())
            .await
            .map_err(|_| RegistryError::Storage)?;
        if entry.file_type != VfsFileType::Directory {
            return Err(RegistryError::Storage);
        }
    }
    Ok(())
}

pub(super) fn missing(error: &VfsError) -> bool {
    match error {
        VfsError::NotFound { .. } => true,
        VfsError::Io { source } => source.kind() == ErrorKind::NotFound,
        _ => false,
    }
}
