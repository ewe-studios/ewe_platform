//! Pair a personal deployment registry with files for the same verified identity.
//!
//! Configure one manager at the host boundary after account and owner verification.
//! Each role uses a separate directory. Only initial provisioning can create a pair.

use foundation_context::Ctx;
use foundation_nativeapis::native::vfs::NativeFs;
use foundation_nativeapis::shared::vfs::AsyncVfsFile;
pub use foundation_storage::{DeploymentStore, DeploymentStoreProvider};

use super::{validate_name, FileRegistry, RegistryError};
use crate::shared::{ids::SandboxId, personal_host::PersonalHostKey};

/// The manager binds one configured filesystem to one authorized personal host.
pub struct DeploymentManager {
    ctx: Ctx,
    project: String,
    root: NativeFs,
    verified: PersonalHostKey,
    role: &'static str,
}

/// Both handles pass binding checks before the manager releases either one.
pub struct NativeDeploymentStore {
    key: PersonalHostKey,
    repository: FileRegistry<NativeFs>,
    files: NativeFs,
}

impl DeploymentStore for NativeDeploymentStore {
    type Key = PersonalHostKey;
    type Repository = FileRegistry<NativeFs>;
    type Files = NativeFs;

    fn key(&self) -> &Self::Key {
        &self.key
    }
    fn repository(&self) -> &Self::Repository {
        &self.repository
    }
    fn files(&self) -> &Self::Files {
        &self.files
    }
}

impl DeploymentManager {
    /// Configure private client storage for an authorized project.
    ///
    /// # Errors
    /// Returns an error for an invalid project name.
    pub fn client(
        ctx: &Ctx,
        project: impl Into<String>,
        root: NativeFs,
        verified: PersonalHostKey,
    ) -> Result<Self, RegistryError> {
        Self::new(ctx, project.into(), root, verified, "client")
    }

    #[cfg(feature = "deploy-cloudflare")]
    pub(crate) fn direct(
        ctx: &Ctx,
        root: NativeFs,
        verified: PersonalHostKey,
    ) -> Result<Self, RegistryError> {
        Self::new(ctx, "personal".into(), root, verified, "direct-client")
    }

    /// Configure the control plane's own storage for an authorized project.
    ///
    /// # Errors
    /// Returns an error for an invalid project name.
    pub fn control_plane(
        ctx: &Ctx,
        project: impl Into<String>,
        root: NativeFs,
        verified: PersonalHostKey,
    ) -> Result<Self, RegistryError> {
        Self::new(ctx, project.into(), root, verified, "control-plane")
    }

    fn new(
        ctx: &Ctx,
        project: String,
        root: NativeFs,
        verified: PersonalHostKey,
        role: &'static str,
    ) -> Result<Self, RegistryError> {
        validate_name(&project, "project")?;
        Ok(Self {
            ctx: ctx.clone(),
            project,
            root,
            verified,
            role,
        })
    }

    async fn parent(&self, create: bool) -> Result<NativeFs, RegistryError> {
        let mut root = self.root.clone();
        for name in ["personal-deployments", self.role, &self.project] {
            root = directory(&root, name, create).await?;
        }
        Ok(root)
    }

    // A digest selects the directory. Compare the exact serialized key even if two digests match.
    fn binding(&self, half: &str) -> Result<Vec<u8>, RegistryError> {
        serde_json::to_vec(&(
            self.role,
            &self.project,
            half,
            self.verified.digest(),
            &self.verified,
        ))
        .map_err(|_| RegistryError::Storage)
    }

    /// Publish a complete pair or verify the existing pair without repairing either half.
    ///
    /// # Errors
    /// Returns an error for a busy, incomplete, unsafe or mismatched store.
    pub async fn initialize(&self) -> Result<NativeDeploymentStore, RegistryError> {
        let parent = self.parent(true).await?;
        let digest = self.verified.digest();
        let _lock = parent
            .try_owned_lock_path_async(format!(".{digest}.lock").into())
            .await
            .map_err(|_| RegistryError::Storage)?
            .ok_or(RegistryError::Busy)?;
        if parent
            .open_owned_directory_async(&digest, false, 0o077)
            .await
            .map_err(|_| RegistryError::Storage)?
            .is_none()
        {
            let name = format!(".stage-{}", SandboxId::generate(&self.ctx));
            let stage = parent
                .create_staging_directory_async(name.clone().into(), 0o700)
                .await
                .map_err(|_| RegistryError::Storage)?;
            let staged = directory(&parent, &name, false)
                .await?
                .with_staging_lifetime(&stage);
            for half in ["repository", "files"] {
                let root = directory(&staged, half, true).await?;
                let file = root
                    .open_owned_file_async(".binding".into())
                    .await
                    .map_err(|_| RegistryError::Storage)?;
                let bytes = self.binding(half)?;
                let mut offset = 0;
                while offset < bytes.len() {
                    let count = file
                        .write_at_async(bytes[offset..].to_vec(), offset as u64)
                        .await
                        .map_err(|_| RegistryError::Storage)?;
                    if count == 0 || count > bytes.len() - offset {
                        return Err(RegistryError::Storage);
                    }
                    offset += count;
                }
                file.sync_data_async()
                    .await
                    .map_err(|_| RegistryError::Storage)?;
            }
            parent
                .publish_staging_directory_async(&stage, digest.into())
                .await
                .map_err(|_| RegistryError::Storage)?;
        }
        self.open(self.verified.clone()).await
    }

    async fn verified_half(&self, pair: &NativeFs, half: &str) -> Result<NativeFs, RegistryError> {
        let root = directory(pair, half, false).await?;
        let file = root
            .open_owned_read_async(".binding".into())
            .await
            .map_err(|_| RegistryError::Storage)?;
        let expected = self.binding(half)?;
        if file
            .size_async()
            .await
            .map_err(|_| RegistryError::Storage)?
            != expected.len() as u64
            || file
                .read_at_async(expected.len(), 0)
                .await
                .map_err(|_| RegistryError::Storage)?
                != expected
        {
            return Err(RegistryError::Storage);
        }
        Ok(root)
    }
}

impl DeploymentStoreProvider for DeploymentManager {
    type Key = PersonalHostKey;
    type Store = NativeDeploymentStore;
    type Error = RegistryError;

    async fn open(&self, key: Self::Key) -> Result<Self::Store, Self::Error> {
        if key != self.verified {
            return Err(RegistryError::Missing);
        }
        let parent = self.parent(false).await?;
        let pair = directory(&parent, &key.digest(), false).await?;
        let records = self.verified_half(&pair, "repository").await?;
        let files = self.verified_half(&pair, "files").await?;
        let repository = FileRegistry::new(&self.ctx, &self.project, records)?;
        Ok(NativeDeploymentStore {
            key,
            repository,
            files,
        })
    }
}

// Validate each path component separately. A link must never select another role.
async fn directory(parent: &NativeFs, name: &str, create: bool) -> Result<NativeFs, RegistryError> {
    parent
        .open_owned_directory_async(name, create, 0o077)
        .await
        .map_err(|_| RegistryError::Storage)?
        .ok_or(RegistryError::Missing)
}
