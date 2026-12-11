//! Keep credentials in private files separate from named host records.

use std::io::ErrorKind;

use async_trait::async_trait;
use foundation_context::Ctx;
use foundation_nativeapis::shared::vfs::{
    error::VfsError, AsyncVfsFile, AsyncVfsFileSystem, OpenMode, VfsFileType,
};

use crate::shared::ids::SandboxId;
use crate::shared::limits::SandboxLimits;
use crate::shared::Secret;

use super::{HostCredentials, NamedHostError};

pub(super) const DIRECTORY: &str = "/sandbox-host-credentials";

/// Read and write host credentials through a private scoped virtual filesystem.
pub struct FileHostCredentials<F> {
    files: F,
    maximum_bytes: usize,
}

impl<F> FileHostCredentials<F> {
    /// Use the bounded credential size from the sandbox host limits.
    #[must_use]
    pub fn new(files: F, limits: &SandboxLimits) -> Self {
        Self {
            files,
            maximum_bytes: limits.max_error_message,
        }
    }
}

impl<F: AsyncVfsFileSystem> FileHostCredentials<F> {
    /// Save a private credential and return its generated reference.
    ///
    /// # Errors
    /// Returns a credential error when storage fails or the value is invalid.
    pub async fn store(&self, ctx: &Ctx, credential: &Secret) -> Result<String, NamedHostError> {
        let bytes = credential.expose().as_bytes();
        if bytes.is_empty() || bytes.len() > self.maximum_bytes {
            return Err(NamedHostError::CredentialFailure);
        }
        self.ensure_directory().await?;
        let reference = SandboxId::generate(ctx).to_string();
        let path = credential_path(&reference)?;
        let file = self
            .files
            .create_async(path.clone(), 0o600)
            .await
            .map_err(|_| NamedHostError::CredentialFailure)?;
        let result = self.write(&file, bytes).await;
        drop(file);
        if result.is_err() {
            self.files
                .remove_async(path)
                .await
                .map_err(|_| NamedHostError::CredentialFailure)?;
        }
        result.map(|()| reference)
    }

    /// Remove one credential by reference.
    ///
    /// # Errors
    /// Returns a credential error when the reference or storage is invalid.
    pub async fn remove(&self, reference: &str) -> Result<(), NamedHostError> {
        self.files
            .remove_async(credential_path(reference)?)
            .await
            .map_err(|_| NamedHostError::CredentialFailure)
    }

    async fn ensure_directory(&self) -> Result<(), NamedHostError> {
        match self.files.mkdir_async(DIRECTORY.into()).await {
            Ok(()) => Ok(()),
            Err(error) => {
                let exists = matches!(error.current_context(), VfsError::AlreadyExists { .. })
                    || matches!(error.current_context(), VfsError::Io { source } if source.kind() == ErrorKind::AlreadyExists);
                if !exists {
                    return Err(NamedHostError::CredentialFailure);
                }
                let entry = self
                    .files
                    .stat_async(DIRECTORY.into())
                    .await
                    .map_err(|_| NamedHostError::CredentialFailure)?;
                if entry.file_type != VfsFileType::Directory {
                    return Err(NamedHostError::CredentialFailure);
                }
                Ok(())
            }
        }
    }

    async fn write(&self, file: &F::File, bytes: &[u8]) -> Result<(), NamedHostError> {
        let mut offset = 0;
        while offset < bytes.len() {
            let written = file
                .write_at_async(bytes[offset..].to_vec(), offset as u64)
                .await
                .map_err(|_| NamedHostError::CredentialFailure)?;
            if written == 0 || written > bytes.len() - offset {
                return Err(NamedHostError::CredentialFailure);
            }
            offset += written;
        }
        file.sync_data_async()
            .await
            .map_err(|_| NamedHostError::CredentialFailure)
    }
}

#[async_trait]
impl<F: AsyncVfsFileSystem> HostCredentials for FileHostCredentials<F> {
    async fn read(&self, reference: &str) -> Result<Secret, NamedHostError> {
        let file = self
            .files
            .open_async(credential_path(reference)?, OpenMode::Read)
            .await
            .map_err(|_| NamedHostError::CredentialFailure)?;
        let metadata = file
            .metadata_async()
            .await
            .map_err(|_| NamedHostError::CredentialFailure)?;
        if metadata.file_type != VfsFileType::Regular {
            return Err(NamedHostError::CredentialFailure);
        }
        #[cfg(any(unix, windows))]
        if metadata.permissions & 0o077 != 0 {
            return Err(NamedHostError::CredentialFailure);
        }
        let size = usize::try_from(metadata.size).map_err(|_| NamedHostError::CredentialFailure)?;
        if size == 0 || size > self.maximum_bytes {
            return Err(NamedHostError::CredentialFailure);
        }
        let bytes = file
            .read_at_async(size, 0)
            .await
            .map_err(|_| NamedHostError::CredentialFailure)?;
        if bytes.len() != size {
            return Err(NamedHostError::CredentialFailure);
        }
        let secret = String::from_utf8(bytes).map_err(|_| NamedHostError::CredentialFailure)?;
        Ok(Secret::new(secret))
    }
}

pub(super) fn credential_path(reference: &str) -> Result<String, NamedHostError> {
    let id: SandboxId = reference
        .parse()
        .map_err(|_| NamedHostError::CredentialFailure)?;
    Ok(format!("{DIRECTORY}/{id}"))
}

#[async_trait]
impl<F> super::HostCredentialStore for FileHostCredentials<F>
where
    F: AsyncVfsFileSystem + crate::project_deploy::DeploymentFileLocks + Clone,
{
    async fn insert(&self, ctx: &Ctx, value: &Secret) -> Result<String, NamedHostError> {
        self.store(ctx, value).await
    }

    async fn replace_if_current(
        &self,
        ctx: &Ctx,
        reference: &str,
        expected: &Secret,
        next: &Secret,
    ) -> Result<(), NamedHostError> {
        credential_path(reference)?;
        let bytes = next.expose().as_bytes();
        if bytes.is_empty() || bytes.len() > self.maximum_bytes {
            return Err(NamedHostError::CredentialFailure);
        }
        let mut files = crate::project_deploy::RegistryFiles::new(ctx, self.files.clone());
        files.max_record_bytes = self.maximum_bytes as u64;
        let _guard = files
            .lock(DIRECTORY, &format!(".{reference}.lock"))
            .await
            .map_err(|_| NamedHostError::CredentialFailure)?;
        if self.read(reference).await?.expose() != expected.expose() {
            return Err(NamedHostError::CredentialChanged);
        }
        files
            .write_record_bytes(DIRECTORY, reference, bytes, 0o600)
            .await
            .map_err(|_| NamedHostError::CredentialFailure)
    }

    async fn remove_if_current(
        &self,
        ctx: &Ctx,
        reference: &str,
        expected: &Secret,
    ) -> Result<(), NamedHostError> {
        credential_path(reference)?;
        let files = crate::project_deploy::RegistryFiles::new(ctx, self.files.clone());
        let _guard = files
            .lock(DIRECTORY, &format!(".{reference}.lock"))
            .await
            .map_err(|_| NamedHostError::CredentialFailure)?;
        if self.read(reference).await?.expose() != expected.expose() {
            return Err(NamedHostError::CredentialChanged);
        }
        self.remove(reference).await
    }
}
