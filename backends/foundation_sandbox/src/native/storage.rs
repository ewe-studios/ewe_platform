//! Bind the existing native record and cache directories to the configured host.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use foundation_context::Ctx;
use foundation_nativeapis::native::vfs::{native_fs::NativeFileLock, NativeFs};
use foundation_nativeapis::shared::vfs::{
    AsyncVfsDirectory, AsyncVfsFileSystem, VfsError, VfsFileType,
};
use foundation_storage::{DeploymentStore, DeploymentStoreProvider};
use serde::{Deserialize, Serialize};

use crate::host_client::{FileHostRegistry, HostIdentity};
use crate::native::record::FileRecordStore;
use crate::project_deploy::RegistryFiles;
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::host::SandboxHost;

const REGISTRY_DIRECTORY: &str = "/sandbox-hosts";
pub(crate) const ANCHOR: &str = "native-storage.toml";
const ANCHOR_LOCK: &str = "native-storage.lock";
pub(crate) const STATE_MARKER: &str = ".native-storage-state.toml";
pub(crate) const CACHE_MARKER: &str = ".native-storage-cache.toml";
const ROOT_LOCK: &str = ".native-storage.lock";
const VERSION: u32 = 1;

/// The host identity and the resolved directories that the operator approves.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct NativeStorageMigration {
    identity: HostIdentity,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    enrollment_identity: Option<HostIdentity>,
    state_dir: PathBuf,
    cache_dir: PathBuf,
}

impl NativeStorageMigration {
    /// The identity from the configured local registry.
    #[must_use]
    pub fn identity(&self) -> &HostIdentity {
        &self.identity
    }

    /// The saved transport identity, when this installation has existing enrollment.
    #[must_use]
    pub fn enrollment_identity(&self) -> Option<&HostIdentity> {
        self.enrollment_identity.as_ref()
    }

    /// The resolved directory for records.
    #[must_use]
    pub fn state_dir(&self) -> &Path {
        &self.state_dir
    }

    /// The resolved directory for workload files.
    #[must_use]
    pub fn cache_dir(&self) -> &Path {
        &self.cache_dir
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Phase {
    Pending,
    Complete,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Anchor {
    version: u32,
    phase: Phase,
    roots: NativeStorageMigration,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Role {
    State,
    Cache,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct RoleBinding {
    version: u32,
    role: Role,
    roots: NativeStorageMigration,
}

/// The configured provider for one local sandbox host.
pub struct NativeDeploymentManager {
    ctx: Ctx,
    files: Arc<NativeFs>,
    state_dir: PathBuf,
    cache_dir: PathBuf,
    registry_dir: PathBuf,
}

/// The verified native record store and its paired file directories.
pub struct NativeDeploymentStore {
    identity: HostIdentity,
    enrollment_identity: Option<HostIdentity>,
    records: Arc<FileRecordStore>,
    state: NativeFs,
    cache: NativeFs,
}

impl DeploymentStore for NativeDeploymentStore {
    type Key = HostIdentity;
    type Repository = Arc<FileRecordStore>;
    type Files = NativeFs;

    fn key(&self) -> &Self::Key {
        &self.identity
    }

    fn repository(&self) -> &Self::Repository {
        &self.records
    }

    fn files(&self) -> &Self::Files {
        &self.cache
    }
}

impl NativeDeploymentStore {
    /// Read the store that the host verified for this operation.
    ///
    /// # Errors
    /// Returns an error if the store is absent or the supplied host identity differs.
    pub fn from_ctx(ctx: &Ctx) -> SandboxResult<Arc<Self>> {
        let store = ctx.get::<Self>().ok_or(SandboxError::HostNotConfigured)?;
        check_identity(ctx, &store.identity)?;
        Ok(store)
    }

    /// The identity presented by the managed enrollment listener.
    #[must_use]
    pub fn managed_identity(&self) -> &HostIdentity {
        self.enrollment_identity.as_ref().unwrap_or(&self.identity)
    }

    /// The paired directory that holds native workload selection records.
    #[must_use]
    pub fn state_files(&self) -> &NativeFs {
        &self.state
    }

    /// The paired directory that holds staged and verified workload files.
    #[must_use]
    pub fn cache_files(&self) -> &NativeFs {
        &self.cache
    }
}

impl NativeDeploymentManager {
    /// Read the host configuration and the injected filesystem.
    ///
    /// # Errors
    /// Returns an error if the host or one of its configured directories is missing.
    pub fn from_ctx(ctx: &Ctx) -> SandboxResult<Self> {
        let host = SandboxHost::from_ctx(ctx)?;
        let files = ctx
            .get::<NativeFs>()
            .ok_or(SandboxError::HostNotConfigured)?;
        let config = &host.config;
        if [&config.registry_dir, &config.state_dir, &config.cache_dir]
            .iter()
            .any(|path| path.as_os_str().is_empty())
        {
            return Err(SandboxError::HostNotConfigured.into());
        }
        Ok(Self {
            ctx: ctx.clone(),
            files,
            state_dir: config.state_dir.clone(),
            cache_dir: config.cache_dir.clone(),
            registry_dir: config.registry_dir.clone(),
        })
    }

    /// Report the current identity and directory pair if existing data needs approval.
    ///
    /// # Errors
    /// Returns an error if a saved binding is corrupt or conflicts with this host.
    pub async fn migration(&self) -> SandboxResult<Option<NativeStorageMigration>> {
        if let Some(approval) = self.preview_enrollment().await? {
            return Ok(Some(approval));
        }
        let locked = self.locked(None, None).await?;
        if locked.anchor == Some(Phase::Pending)
            || locked.anchor.is_none() && !locked.empty().await?
        {
            return Ok(Some(locked.roots.clone()));
        }
        Ok(None)
    }

    /// Read the verified complete binding if the configured registry has one.
    ///
    /// # Errors
    /// Returns an error if a complete binding does not match both configured roots.
    pub async fn existing_binding(&self) -> SandboxResult<Option<NativeStorageMigration>> {
        let registry = self
            .files
            .open_owned_directory_async(self.registry_dir.clone(), false, 0o022)
            .await
            .map_err(|error| io("open the native storage registry", error))?;
        let Some(registry) = registry else {
            return Ok(None);
        };
        let Some(Anchor {
            phase: Phase::Complete,
            ..
        }) = self.read_anchor(&registry).await?
        else {
            return Ok(None);
        };
        let pair = self.locked(None, None).await?;
        Ok((pair.anchor == Some(Phase::Complete)).then(|| pair.roots.clone()))
    }

    /// Bind existing data after the operator confirms both resolved directories.
    ///
    /// # Errors
    /// Returns an error if the approved identity or directories changed.
    pub async fn migrate(&self, approval: &NativeStorageMigration) -> SandboxResult<()> {
        let preview = self.preview_enrollment().await?;
        if preview.as_ref().is_some_and(|current| current != approval) {
            return Err(invalid("the approved host identity or directories changed"));
        }
        if approval.enrollment_identity().is_some() && preview.is_none() {
            let Some(registry) = self
                .files
                .open_owned_directory_async(self.registry_dir.clone(), false, 0o022)
                .await
                .map_err(|error| io("inspect the native host registry", error))?
            else {
                return Err(invalid("the approved enrollment identity is missing"));
            };
            if self.read_anchor(&registry).await?.is_none() {
                return Err(invalid(
                    "the approved enrollment identity or directories changed",
                ));
            }
        }
        let mut locked = self.locked(None, Some(approval)).await?;
        if &locked.roots != approval {
            return Err(invalid("the approved host identity or directories changed"));
        }
        locked.publish().await
    }

    /// Validate or initialize the pair before opening either data store.
    ///
    /// # Errors
    /// Returns an error if a binding differs or the existing data needs approval.
    pub async fn open(&self) -> SandboxResult<NativeDeploymentStore> {
        self.open_checked(None).await
    }

    async fn open_checked(
        &self,
        expected: Option<&HostIdentity>,
    ) -> SandboxResult<NativeDeploymentStore> {
        if self.preview_enrollment().await?.is_some() {
            return Err(migration_required());
        }
        let mut locked = self.locked(expected, None).await?;
        if locked.anchor.is_none()
            && (locked.roots.enrollment_identity.is_some() || !locked.empty().await?)
        {
            return Err(migration_required());
        }
        locked.publish().await?;
        let records =
            FileRecordStore::from_bound_state(&self.ctx.with_empty_map(), &locked.state).await?;
        Ok(NativeDeploymentStore {
            identity: locked.roots.identity.clone(),
            enrollment_identity: locked.roots.enrollment_identity.clone(),
            records: Arc::new(records),
            state: locked.state.clone(),
            cache: locked.cache.clone(),
        })
    }

    // Look at existing enrollment before any lock or directory is created for an upgrade.
    async fn preview_enrollment(&self) -> SandboxResult<Option<NativeStorageMigration>> {
        let Some(state) = self
            .files
            .open_owned_directory_async(self.state_dir.clone(), false, 0o022)
            .await
            .map_err(|error| io("inspect the native state directory", error))?
        else {
            return Ok(None);
        };
        let Some(enrollment) = FileHostRegistry::new(&self.ctx, state.clone())
            .existing_local_identity()
            .await
            .map_err(|error| io("read the existing enrollment identity", error))?
        else {
            return Ok(None);
        };
        let registry = self
            .files
            .open_owned_directory_async(self.registry_dir.clone(), false, 0o022)
            .await
            .map_err(|error| io("inspect the native host registry", error))?;
        let identity = if let Some(registry) = registry {
            if registry.root() == state.root() || self.read_anchor(&registry).await?.is_some() {
                return Ok(None);
            }
            FileHostRegistry::new(&self.ctx, registry)
                .existing_local_identity()
                .await
                .map_err(|error| io("read the native host identity", error))?
                .unwrap_or_else(|| enrollment.clone())
        } else {
            enrollment.clone()
        };
        check_identity(&self.ctx, &identity)?;
        Ok(Some(NativeStorageMigration {
            identity,
            enrollment_identity: Some(enrollment),
            state_dir: state.root().to_owned(),
            cache_dir: self.preview_path(&self.cache_dir).await?,
        }))
    }

    async fn preview_path(&self, configured: &Path) -> SandboxResult<PathBuf> {
        let mut candidate = std::path::absolute(configured)
            .map_err(|error| io("resolve the native cache directory", error))?;
        let mut suffix = Vec::new();
        loop {
            match self.files.canonicalize_path_async(candidate.clone()).await {
                Ok(mut canonical) => {
                    canonical.extend(suffix.into_iter().rev());
                    return Ok(canonical);
                }
                Err(error) if missing(&error) => {
                    let component = candidate
                        .file_name()
                        .ok_or_else(|| invalid("the native cache directory cannot be resolved"))?;
                    suffix.push(component.to_owned());
                    candidate.pop();
                }
                Err(error) => return Err(io("resolve the native cache directory", error)),
            }
        }
    }

    async fn locked(
        &self,
        expected: Option<&HostIdentity>,
        approval: Option<&NativeStorageMigration>,
    ) -> SandboxResult<LockedPair<'_>> {
        let registry = self.directory(&self.registry_dir, true).await?;
        let registry_files = RegistryFiles::new(&self.ctx, registry.clone());
        let mut anchor = self.read_anchor(&registry).await?;
        let registry_lock = if matches!(&anchor, Some(anchor) if anchor.phase == Phase::Complete) {
            None
        } else {
            let guard = registry_files
                .lock(REGISTRY_DIRECTORY, ANCHOR_LOCK)
                .await
                .map_err(|error| io("lock the native storage registry", error))?;
            anchor = self.read_anchor(&registry).await?;
            Some(guard)
        };
        // A missing root after publication is damage. Do not create a replacement.
        let create = anchor.is_none();
        let state = self.directory(&self.state_dir, create).await?;
        let cache = self.directory(&self.cache_dir, create).await?;
        let registry_root = registry.root().to_owned();
        let legacy_identity = read_enrollment_identity(&self.ctx, &state, &registry_root).await?;
        let host_registry = FileHostRegistry::new(&self.ctx, registry);
        let existing = host_registry
            .existing_local_identity()
            .await
            .map_err(|error| io("read the native host identity", error))?;
        let registry_bound = existing.is_some();
        let identity = match (existing, anchor.as_ref(), legacy_identity.as_ref()) {
            (Some(identity), _, _) => identity,
            (None, None, Some(enrollment)) => enrollment.clone(),
            (None, Some(saved), Some(enrollment))
                if saved.phase == Phase::Pending
                    && saved.roots.enrollment_identity.as_ref() == Some(enrollment)
                    && &saved.roots.identity == enrollment =>
            {
                enrollment.clone()
            }
            (None, None, None)
                if expected.is_none()
                    && approval.is_none()
                    && self.ctx.get::<HostIdentity>().is_none()
                    && !any_role_marker(&self.ctx, &state, &cache).await? =>
            {
                host_registry
                    .local_identity(&self.ctx)
                    .await
                    .map_err(|error| io("resolve the native host identity", error))?
            }
            (None, _, _) => return Err(invalid("the configured native host identity is missing")),
        };
        let enrollment_identity =
            bound_enrollment_identity(anchor.as_ref(), legacy_identity, &identity)?;
        let roots = NativeStorageMigration {
            identity,
            enrollment_identity,
            state_dir: state.root().to_owned(),
            cache_dir: cache.root().to_owned(),
        };
        check_bound_roots(&self.ctx, anchor.as_ref(), &roots, expected)?;
        let locks = if matches!(&anchor, Some(anchor) if anchor.phase == Phase::Complete) {
            // Committed bindings are immutable. Concurrent readers need no write locks.
            None
        } else {
            let registry_lock = registry_lock
                .ok_or_else(|| invalid("native storage initialization has no registry lock"))?;
            // Acquire overlapping pairs in path order. Identical roots share one lock.
            let (first, second) = if state.root() <= cache.root() {
                (&state, &cache)
            } else {
                (&cache, &state)
            };
            let first_lock = root_lock(first).await?;
            let second_lock = if first.root() == second.root() {
                None
            } else {
                Some(root_lock(second).await?)
            };
            Some((registry_lock, first_lock, second_lock))
        };

        check_root_roles(&self.ctx, &state, &cache).await?;
        let registry_bound = registry_bound || roots.enrollment_identity.is_none();
        let mut pair = LockedPair {
            ctx: &self.ctx,
            roots,
            registry: registry_files,
            host_registry,
            registry_bound,
            registry_root,
            state,
            cache,
            state_bound: false,
            cache_bound: false,
            anchor: anchor.map(|anchor| anchor.phase),
            _locks: locks,
        };
        pair.verify_roles().await?;
        Ok(pair)
    }

    async fn read_anchor(&self, registry: &NativeFs) -> SandboxResult<Option<Anchor>> {
        read_marker(
            &self.ctx,
            registry,
            &format!("{REGISTRY_DIRECTORY}/{ANCHOR}"),
        )
        .await
    }

    async fn directory(&self, path: &Path, create: bool) -> SandboxResult<NativeFs> {
        self.files
            .open_owned_directory_async(path.to_owned(), create, 0o022)
            .await
            .map_err(|error| io("open a configured native storage directory", error))?
            .ok_or_else(|| invalid("a configured native storage directory is missing"))
    }
}

async fn check_root_roles(ctx: &Ctx, state: &NativeFs, cache: &NativeFs) -> SandboxResult<()> {
    if state.root() != cache.root()
        && (role_marker_exists(ctx, state, CACHE_MARKER).await?
            || role_marker_exists(ctx, cache, STATE_MARKER).await?)
    {
        return Err(invalid(
            "a native storage root has the opposite role binding",
        ));
    }
    Ok(())
}

fn bound_enrollment_identity(
    anchor: Option<&Anchor>,
    legacy: Option<HostIdentity>,
    identity: &HostIdentity,
) -> SandboxResult<Option<HostIdentity>> {
    let Some(saved) = anchor else {
        return Ok(legacy);
    };
    match &saved.roots.enrollment_identity {
        Some(enrollment) if legacy.as_ref() == Some(enrollment) => Ok(legacy),
        None if legacy.as_ref().is_none_or(|legacy| legacy == identity) => Ok(None),
        _ => Err(invalid(
            "the expected enrollment identity changed or is missing",
        )),
    }
}

fn check_bound_roots(
    ctx: &Ctx,
    anchor: Option<&Anchor>,
    roots: &NativeStorageMigration,
    expected: Option<&HostIdentity>,
) -> SandboxResult<()> {
    check_identity(ctx, roots.identity())?;
    if expected.is_some_and(|expected| expected != roots.identity()) {
        return Err(invalid(
            "the requested identity differs from the configured native host",
        ));
    }
    if anchor.is_some_and(|anchor| anchor.version != VERSION || &anchor.roots != roots) {
        return Err(invalid(
            "the registered native storage identity or directories differ",
        ));
    }
    Ok(())
}

impl DeploymentStoreProvider for NativeDeploymentManager {
    type Key = HostIdentity;
    type Store = NativeDeploymentStore;
    type Error = foundation_errstacks::ErrorTrace<SandboxError>;

    async fn open(&self, key: HostIdentity) -> SandboxResult<NativeDeploymentStore> {
        self.open_checked(Some(&key)).await
    }
}

async fn any_role_marker(ctx: &Ctx, state: &NativeFs, cache: &NativeFs) -> SandboxResult<bool> {
    Ok(role_marker_exists(ctx, state, STATE_MARKER).await?
        || role_marker_exists(ctx, state, CACHE_MARKER).await?
        || role_marker_exists(ctx, cache, STATE_MARKER).await?
        || role_marker_exists(ctx, cache, CACHE_MARKER).await?)
}

async fn role_marker_exists(ctx: &Ctx, root: &NativeFs, marker: &str) -> SandboxResult<bool> {
    let marker: Option<RoleBinding> = read_marker(ctx, root, &format!("/{marker}")).await?;
    Ok(marker.is_some())
}

struct LockedPair<'a> {
    ctx: &'a Ctx,
    roots: NativeStorageMigration,
    registry: RegistryFiles<NativeFs>,
    host_registry: FileHostRegistry<NativeFs>,
    registry_bound: bool,
    registry_root: PathBuf,
    state: NativeFs,
    cache: NativeFs,
    state_bound: bool,
    cache_bound: bool,
    anchor: Option<Phase>,
    _locks: Option<(NativeFileLock, NativeFileLock, Option<NativeFileLock>)>,
}

impl LockedPair<'_> {
    async fn verify_roles(&mut self) -> SandboxResult<()> {
        self.state_bound = self
            .verify_role(&self.state, STATE_MARKER, Role::State)
            .await?;
        self.cache_bound = self
            .verify_role(&self.cache, CACHE_MARKER, Role::Cache)
            .await?;
        match self.anchor {
            None if self.state_bound || self.cache_bound => {
                Err(invalid("a native storage role has no registry binding"))
            }
            Some(Phase::Complete) if !self.state_bound || !self.cache_bound => {
                Err(invalid("the registered native storage pair is incomplete"))
            }
            _ => Ok(()),
        }
    }

    async fn verify_role(&self, root: &NativeFs, name: &str, role: Role) -> SandboxResult<bool> {
        let marker: Option<RoleBinding> = read_marker(self.ctx, root, &format!("/{name}")).await?;
        let Some(marker) = marker else {
            return Ok(false);
        };
        if marker.version != VERSION || marker.role != role || marker.roots != self.roots {
            return Err(invalid("a native storage role has a conflicting binding"));
        }
        Ok(true)
    }

    async fn empty(&self) -> SandboxResult<bool> {
        Ok(self.root_empty(&self.state, &self.cache).await?
            && self.root_empty(&self.cache, &self.state).await?)
    }

    async fn root_empty(&self, root: &NativeFs, other: &NativeFs) -> SandboxResult<bool> {
        let directory = root
            .open_directory_async("/".into())
            .await
            .map_err(|error| io("open a native storage root", error))?;
        let entries = directory
            .list_async()
            .await
            .map_err(|error| io("read a native storage root", error))?;
        Ok(entries.into_iter().all(|entry| {
            let path = root.root().join(&entry.name);
            entry.name == ROOT_LOCK
                || path == other.root()
                || path == self.registry_root
                || root.root() == self.registry_root
                    && path == self.registry_root.join("sandbox-hosts")
        }))
    }

    async fn publish(&mut self) -> SandboxResult<()> {
        if self.anchor == Some(Phase::Complete) {
            return Ok(());
        }
        let enrollment =
            read_enrollment_identity(self.ctx, &self.state, &self.registry_root).await?;
        let enrollment_matches = match self.roots.enrollment_identity() {
            Some(expected) => enrollment.as_ref() == Some(expected),
            None => enrollment
                .as_ref()
                .is_none_or(|identity| identity == self.roots.identity()),
        };
        if !enrollment_matches {
            return Err(invalid(
                "the expected enrollment identity changed before publication",
            ));
        }
        let registry = self
            .host_registry
            .existing_local_identity()
            .await
            .map_err(|error| io("read the confirmed registry identity", error))?;
        if self.registry_bound && registry.as_ref() != Some(self.roots.identity())
            || registry
                .as_ref()
                .is_some_and(|identity| identity != self.roots.identity())
        {
            return Err(invalid("the registry identity changed before publication"));
        }
        if self.anchor.is_none() {
            self.write_anchor(Phase::Pending).await?;
        }
        if !self.registry_bound {
            self.host_registry
                .bind_migrated_identity(self.roots.identity())
                .await
                .map_err(|error| {
                    io(
                        "save the confirmed enrollment identity in the registry",
                        error,
                    )
                })?;
        }
        if !self.state_bound {
            self.write_role(&self.state, STATE_MARKER, Role::State)
                .await?;
        }
        if !self.cache_bound {
            self.write_role(&self.cache, CACHE_MARKER, Role::Cache)
                .await?;
        }
        self.write_anchor(Phase::Complete).await
    }

    async fn write_anchor(&self, phase: Phase) -> SandboxResult<()> {
        self.registry
            .write_file(
                REGISTRY_DIRECTORY,
                ANCHOR,
                &Anchor {
                    version: VERSION,
                    phase,
                    roots: self.roots.clone(),
                },
            )
            .await
            .map_err(|error| io("save the native storage registry binding", error))
    }

    async fn write_role(&self, root: &NativeFs, name: &str, role: Role) -> SandboxResult<()> {
        RegistryFiles::new(self.ctx, root.clone())
            .write_file(
                "",
                name,
                &RoleBinding {
                    version: VERSION,
                    role,
                    roots: self.roots.clone(),
                },
            )
            .await
            .map_err(|error| io("save a native storage role binding", error))
    }
}

async fn read_enrollment_identity(
    ctx: &Ctx,
    state: &NativeFs,
    registry_root: &Path,
) -> SandboxResult<Option<HostIdentity>> {
    if state.root() == registry_root {
        return Ok(None);
    }
    FileHostRegistry::new(ctx, state.clone())
        .existing_local_identity()
        .await
        .map_err(|error| io("read the existing enrollment identity", error))
}

async fn root_lock(root: &NativeFs) -> SandboxResult<NativeFileLock> {
    root.try_exclusive_lock_async(format!("/{ROOT_LOCK}"))
        .await
        .map_err(|error| io("lock a native storage root", error))?
        .ok_or_else(|| invalid("another operation is binding a native storage root"))
}

async fn read_marker<T: serde::de::DeserializeOwned>(
    ctx: &Ctx,
    root: &NativeFs,
    path: &str,
) -> SandboxResult<Option<T>> {
    match root.symlink_metadata_async(path.into()).await {
        Ok(metadata) if metadata.file_type == VfsFileType::Regular => {}
        Ok(_) => return Err(invalid("a native storage binding is not a regular file")),
        Err(error) => match error.current_context() {
            VfsError::NotFound { .. } => return Ok(None),
            VfsError::Io { source } if source.kind() == std::io::ErrorKind::NotFound => {
                return Ok(None);
            }
            _ => return Err(io("read a native storage binding", error)),
        },
    }
    let value = RegistryFiles::new(ctx, root.clone())
        .read_file(path.into())
        .await
        .map_err(|error| io("read a native storage binding", error))?;
    value
        .map(Some)
        .ok_or_else(|| invalid("a native storage binding disappeared"))
}

fn missing(error: &foundation_errstacks::ErrorTrace<VfsError>) -> bool {
    match error.current_context() {
        VfsError::NotFound { .. } => true,
        VfsError::Io { source } => source.kind() == std::io::ErrorKind::NotFound,
        _ => false,
    }
}

fn migration_required() -> foundation_errstacks::ErrorTrace<SandboxError> {
    invalid("existing native storage requires confirmation. Run ewe_sandbox migrate-native-storage")
}

fn check_identity(ctx: &Ctx, configured: &HostIdentity) -> SandboxResult<()> {
    if ctx
        .get::<HostIdentity>()
        .is_some_and(|supplied| supplied.as_ref() != configured)
    {
        return Err(invalid(
            "the listener identity differs from the configured native host",
        ));
    }
    Ok(())
}

fn invalid(reason: &str) -> foundation_errstacks::ErrorTrace<SandboxError> {
    SandboxError::InvalidSpec {
        field: "native storage".into(),
        reason: reason.into(),
    }
    .into()
}

fn io(op: &str, error: impl std::fmt::Display) -> foundation_errstacks::ErrorTrace<SandboxError> {
    SandboxError::Io {
        op: op.into(),
        message: error.to_string(),
    }
    .into()
}
