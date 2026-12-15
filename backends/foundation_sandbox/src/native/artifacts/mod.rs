//! The guest-artifact store.
//!
//! A sandbox needs files for the guest: a kernel, a root file system and an
//! initramfs. The store keeps them in a host cache with a checked Secure Hash
//! Algorithm 256 (SHA-256).
//!
//! The cache layout is `<cache_dir>/<kind>/<first 16 hex digits>/`. An entry is
//! a directory that holds the payload (`artifact`, `root` or `initramfs.cpio`)
//! and a `.ready` marker. `ensure` builds into a sibling
//! `<entry>.tmp-<random>` directory and renames it. The marker is written
//! inside the temporary entry before the rename, so a directory that has the
//! entry name is complete (section 3.1 of the feature).
//!
//! The module is native code: it uses the HTTP client, `flate2` and `tar`.

pub mod cpio;
pub(crate) mod fetch;
/// Recipes and the verified cache for locally built virtual machine kernels.
pub mod kernelfile;
pub mod manifest;
#[cfg(all(unix, feature = "installer-runtime", feature = "images"))]
/// Download and install the artifacts of an operator release.
pub mod release;
pub(super) mod tarball;

use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context as TaskContext, Poll};

use foundation_context::Ctx;
use foundation_context::env::Timer;
use foundation_nativeapis::native::vfs::{
    NativeFs,
    native_fs::{NativeFile, NativeStagingDirectory},
};
use foundation_nativeapis::shared::vfs::{AsyncVfsFile, OpenMode, VfsError};
use foundation_netio::{DynNetClient, HttpClientBuilder};
use futures::Stream;
use serde::{Deserialize, Serialize};

use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::host::SandboxHost;
use crate::shared::spec::GuestArch;

pub use crate::shared::limits::ArtifactLimits;
pub use cpio::{CpioEntry, write_newc};
pub use fetch::sha256_hex;
pub use manifest::{
    alpine_minirootfs, alpine_minirootfs_archive, firecracker_ci_rootfs, firecracker_kernel,
};

#[cfg(all(
    target_os = "linux",
    any(feature = "firecracker", all(feature = "cli", feature = "control"))
))]
pub(crate) async fn firecracker_default_root(ctx: &Ctx) -> SandboxResult<PathBuf> {
    firecracker_default_root_with_progress(ctx, None).await
}

#[cfg(all(
    target_os = "linux",
    any(feature = "firecracker", all(feature = "cli", feature = "control"))
))]
pub(crate) async fn firecracker_default_root_with_progress(
    ctx: &Ctx,
    progress: Option<&mut futures::channel::mpsc::Sender<crate::shared::driver::CreateProgress>>,
) -> SandboxResult<PathBuf> {
    use crate::shared::driver::CreateArtifact;

    let store = ArtifactStore::for_host(ctx.clone()).await?;
    let arch = GuestArch::host();
    let Some(progress) = progress else {
        store.firecracker_kernel(arch).await?;
        return store.firecracker_ci_rootfs(arch).await;
    };
    prepare_firecracker_artifact(
        &store,
        manifest::firecracker_kernel(arch).spec(),
        CreateArtifact::Kernel,
        progress,
    )
    .await?;
    prepare_firecracker_artifact(
        &store,
        manifest::firecracker_ci_rootfs(arch).spec(),
        CreateArtifact::RootFileSystem,
        progress,
    )
    .await
}

#[cfg(all(
    target_os = "linux",
    any(feature = "firecracker", all(feature = "cli", feature = "control"))
))]
pub(super) async fn prepare_firecracker_artifact(
    store: &ArtifactStore,
    spec: ArtifactSpec,
    artifact: crate::shared::driver::CreateArtifact,
    progress: &mut futures::channel::mpsc::Sender<crate::shared::driver::CreateProgress>,
) -> SandboxResult<PathBuf> {
    use crate::shared::driver::{CreateArtifactStage, CreateProgress};
    use futures::{SinkExt, StreamExt};

    let mut done = 0;
    let mut total = None;
    let clock = store.ctx.clock();
    let mut published_bytes_at = None;
    let mut updates = store.ensure_with_progress(spec);
    progress
        .send(CreateProgress::Artifact {
            artifact,
            stage: CreateArtifactStage::Fetching,
            done,
            total,
        })
        .await
        .map_err(|_| SandboxError::StreamLost)?;
    while let Some(update) = updates.next().await {
        let (stage, ready) = match update? {
            ArtifactUpdate::Progress(ArtifactProgress::Downloading {
                done: bytes,
                total: size,
            }) => {
                done = bytes;
                total = size;
                if bytes > 0 {
                    let now = clock.now();
                    if published_bytes_at.is_some_and(|last| {
                        now.duration_since(last) < store.limits.progress_interval
                    }) {
                        continue;
                    }
                    published_bytes_at = Some(now);
                }
                (CreateArtifactStage::Downloading, None)
            }
            ArtifactUpdate::Progress(ArtifactProgress::Verifying) => {
                (CreateArtifactStage::Verifying, None)
            }
            ArtifactUpdate::Ready(path) => (CreateArtifactStage::Ready, Some(path)),
            ArtifactUpdate::Progress(ArtifactProgress::Unpacking | ArtifactProgress::Building) => {
                continue;
            }
        };
        progress
            .send(CreateProgress::Artifact {
                artifact,
                stage,
                done,
                total,
            })
            .await
            .map_err(|_| SandboxError::StreamLost)?;
        if let Some(path) = ready {
            return Ok(path);
        }
    }
    Err(SandboxError::StreamLost.into())
}

/// The marker of a complete entry.
pub const READY_MARKER: &str = ".ready";

/// The payload name of a downloaded file entry.
pub const FILE_PAYLOAD: &str = "artifact";

/// The payload name of an unpacked tree entry.
pub const TREE_PAYLOAD: &str = "root";

/// The name of the initramfs payload.
pub const INITRAMFS_PAYLOAD: &str = "initramfs.cpio";

/// The name of the archive inside a temporary tree entry.
const TMP_ARCHIVE: &str = "archive.tar.gz";

/// What one artifact spec produces.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArtifactKind {
    /// The entry is the downloaded file.
    File,
    /// The entry is the unpacked tree of a `.tar.gz` archive.
    TarGzDir,
}

impl ArtifactKind {
    /// The cache directory name of this kind.
    #[must_use]
    pub fn dir_name(self) -> &'static str {
        match self {
            Self::File => "file",
            Self::TarGzDir => "tar-gz-dir",
        }
    }

    /// The payload name inside the entry.
    #[must_use]
    pub fn payload_name(self) -> &'static str {
        match self {
            Self::File => FILE_PAYLOAD,
            Self::TarGzDir => TREE_PAYLOAD,
        }
    }
}

/// One artifact to fetch or build.
///
/// The manifest pins the known ones. A caller can pass its own spec to
/// [`ArtifactStore::ensure`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtifactSpec {
    /// The display name, used in error messages.
    pub name: String,
    /// The download address.
    pub url: String,
    /// The expected SHA-256, in lowercase hex.
    pub sha256: String,
    /// What the entry holds.
    pub kind: ArtifactKind,
}

impl ArtifactSpec {
    /// Checks the fields that the store reads.
    fn validate(&self) -> SandboxResult<()> {
        if self.name.is_empty() {
            return Err(invalid("name", "the name is empty"));
        }
        if self.url.is_empty() {
            return Err(invalid("url", "the address is empty"));
        }
        if self.sha256.len() != 64 || !self.sha256.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err(invalid("sha256", "the hash is not 64 hexadecimal digits"));
        }
        Ok(())
    }
}

/// An invalid spec error.
fn invalid(field: &str, reason: &str) -> foundation_errstacks::ErrorTrace<SandboxError> {
    SandboxError::InvalidSpec {
        field: field.to_string(),
        reason: reason.to_string(),
    }
    .into()
}

/// One stage of an artifact build.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArtifactProgress {
    /// The body is arriving. `total` is the server `Content-Length`.
    Downloading {
        /// The bytes that arrived.
        done: u64,
        /// The body size, when the server gave it.
        total: Option<u64>,
    },
    /// The body ended and the store checks its hash.
    Verifying,
    /// The archive unpacks into the entry.
    Unpacking,
    /// The store builds the payload, for example the initramfs.
    Building,
}

/// One item of [`ArtifactStream`]: a progress stage, then the ready path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ArtifactUpdate {
    /// A stage of the build.
    Progress(ArtifactProgress),
    /// The path of the ready entry. It is the last item.
    Ready(PathBuf),
}

/// The progress stream of one [`ArtifactStore::ensure_with_progress`] call.
///
/// The stream runs the same steps as `ensure`. It yields each
/// [`ArtifactUpdate::Progress`] and one final [`ArtifactUpdate::Ready`]. An
/// error ends the stream.
pub struct ArtifactStream(
    Pin<Box<dyn Stream<Item = SandboxResult<ArtifactUpdate>> + Send + 'static>>,
);

impl ArtifactStream {
    /// Wraps the inner async stream.
    #[must_use]
    pub fn new(
        inner: Pin<Box<dyn Stream<Item = SandboxResult<ArtifactUpdate>> + Send + 'static>>,
    ) -> Self {
        Self(inner)
    }
}

impl Stream for ArtifactStream {
    type Item = SandboxResult<ArtifactUpdate>;

    fn poll_next(self: Pin<&mut Self>, context: &mut TaskContext<'_>) -> Poll<Option<Self::Item>> {
        self.get_mut().0.as_mut().poll_next(context)
    }
}

/// The phases of one build.
enum Phase {
    /// The HTTP response is open and the body is arriving.
    Fetch(Box<fetch::Download>),
    /// The body ended. The hash check happens here.
    Verify(Box<fetch::Download>),
    /// The archive unpacks into the entry.
    Unpack,
    /// The marker is written and the temporary entry is renamed.
    Commit,
    /// The entry is ready.
    Done,
}

/// One build of one cache entry.
struct Job {
    files: Arc<NativeFs>,
    stage: Option<NativeStagingDirectory>,
    spec: ArtifactSpec,
    entry: PathBuf,
    tmp: PathBuf,
    payload: PathBuf,
    phase: Phase,
}

/// The paths of one entry.
struct Paths {
    entry: PathBuf,
    tmp: PathBuf,
    payload: PathBuf,
}

/// The state of the progress stream.
enum StreamState {
    /// The build has not started.
    Start(ArtifactSpec),
    /// The build is in progress.
    Running(Box<Job>),
    /// The stream ended.
    End,
}

impl Job {
    /// Begins the build: checks the ready entry, makes the temporary directory
    /// and opens the download.
    async fn begin(
        store: &ArtifactStore,
        spec: ArtifactSpec,
    ) -> SandboxResult<(ArtifactUpdate, Job)> {
        spec.validate()?;
        let paths = store.paths(&spec)?;
        let mut job = Job {
            files: store.native_files()?,
            stage: None,
            spec,
            entry: paths.entry,
            tmp: paths.tmp,
            payload: paths.payload,
            phase: Phase::Done,
        };
        if artifact_path_exists(&job.files, &job.entry.join(READY_MARKER)).await? {
            return Ok((ArtifactUpdate::Ready(job.payload.clone()), job));
        }
        let update = job.start_download(store).await?;
        Ok((update, job))
    }

    /// Makes the temporary directory and opens the download.
    async fn start_download(&mut self, store: &ArtifactStore) -> SandboxResult<ArtifactUpdate> {
        if let Some(parent) = self.entry.parent() {
            self.files
                .create_directory_tree_async(parent.to_path_buf(), 0o755)
                .await
                .map_err(|error| artifact_file_error("make cache directory", parent, error))?;
        }
        let stage = self
            .files
            .create_staging_directory_async(self.tmp.clone(), 0o755)
            .await
            .map_err(|error| artifact_file_error("make staging directory", &self.tmp, error))?;
        let filename = match self.spec.kind {
            ArtifactKind::File => FILE_PAYLOAD,
            ArtifactKind::TarGzDir => TMP_ARCHIVE,
        };
        let path = self.tmp.join(filename);
        let writer = self
            .files
            .replace_staged_file_async(&stage, filename, 0o666)
            .await
            .map_err(|error| artifact_file_error("open the artifact download", &path, error))?;
        self.stage = Some(stage);
        let timer = store.timer()?;
        let download = fetch::open(
            &store.client,
            &store.ctx,
            timer,
            &self.spec.url,
            writer,
            &self.spec.sha256,
            &store.limits,
        )
        .await?;
        let update = ArtifactUpdate::Progress(ArtifactProgress::Downloading {
            done: 0,
            total: download.total(),
        });
        self.phase = Phase::Fetch(Box::new(download));
        Ok(update)
    }

    /// Runs one step of the build.
    async fn step(&mut self, store: &ArtifactStore) -> SandboxResult<ArtifactUpdate> {
        match std::mem::replace(&mut self.phase, Phase::Done) {
            Phase::Fetch(mut download) => {
                let step = download.step().await?;
                match step {
                    fetch::Step::Chunk => {
                        let update = ArtifactUpdate::Progress(ArtifactProgress::Downloading {
                            done: download.done(),
                            total: download.total(),
                        });
                        self.phase = Phase::Fetch(download);
                        Ok(update)
                    }
                    fetch::Step::Done => {
                        self.phase = Phase::Verify(download);
                        Ok(ArtifactUpdate::Progress(ArtifactProgress::Verifying))
                    }
                }
            }
            Phase::Verify(download) => {
                download.finish()?;
                match self.spec.kind {
                    ArtifactKind::File => {
                        self.phase = Phase::Commit;
                        self.commit().await
                    }
                    ArtifactKind::TarGzDir => {
                        self.phase = Phase::Unpack;
                        Ok(ArtifactUpdate::Progress(ArtifactProgress::Unpacking))
                    }
                }
            }
            Phase::Unpack => {
                self.unpack(store).await?;
                self.phase = Phase::Commit;
                self.commit().await
            }
            Phase::Commit => {
                self.phase = Phase::Commit;
                self.commit().await
            }
            Phase::Done => Err(SandboxError::Io {
                op: "artifact build".to_string(),
                message: "the build is already done".to_string(),
            }
            .into()),
        }
    }

    /// Unpacks the downloaded archive into the entry.
    async fn unpack(&mut self, store: &ArtifactStore) -> SandboxResult<()> {
        let archive = self.tmp.join(TMP_ARCHIVE);
        let target = self.tmp.join(TREE_PAYLOAD);
        let stage = self.stage.as_ref().ok_or(SandboxError::HostNotConfigured)?;
        let files = self.files.with_staging_lifetime(stage);
        tarball::unpack(&files, &archive, &target, &store.limits).await?;
        // The archive is not part of the published tree.
        self.files
            .remove_file_entry_async(archive.clone())
            .await
            .map_err(|error| artifact_file_error("remove the unpacked archive", &archive, error))?;
        Ok(())
    }

    /// Writes the marker and renames the temporary entry into the cache.
    async fn commit(&mut self) -> SandboxResult<ArtifactUpdate> {
        let marker = self.tmp.join(READY_MARKER);
        let stage = self.stage.as_ref().ok_or(SandboxError::HostNotConfigured)?;
        self.files
            .replace_staged_file_async(stage, READY_MARKER, 0o666)
            .await
            .map_err(|error| artifact_file_error("create the artifact marker", &marker, error))?;
        match self
            .files
            .publish_staging_directory_async(stage, self.entry.clone())
            .await
        {
            Ok(()) => drop(self.stage.take()),
            Err(error) => {
                // A complete entry from another writer wins the race.
                if !artifact_path_exists(&self.files, &self.entry.join(READY_MARKER)).await? {
                    return Err(artifact_file_error("publish artifact", &self.entry, error).into());
                }
            }
        }
        self.phase = Phase::Done;
        Ok(ArtifactUpdate::Ready(self.payload.clone()))
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        // Close the download before removing this build's temporary entry.
        self.phase = Phase::Done;
    }
}

pub(crate) async fn artifact_path_exists(files: &NativeFs, path: &Path) -> SandboxResult<bool> {
    match files.stat_path_async(path.to_path_buf()).await {
        Ok(_) => Ok(true),
        Err(error) => match error.current_context() {
            VfsError::Io { source } if source.kind() == std::io::ErrorKind::NotFound => Ok(false),
            VfsError::NotFound { .. } => Ok(false),
            _ => Err(artifact_file_error("check the artifact path", path, error).into()),
        },
    }
}

pub(crate) fn artifact_file_error(
    op: &str,
    path: &Path,
    error: impl std::fmt::Display,
) -> SandboxError {
    SandboxError::Io {
        op: op.to_owned(),
        message: format!("{}: {error}", path.display()),
    }
}

/// The cache of guest artifacts.
///
/// The store holds the `Ctx`, the host file system, the cache directory and the
/// limits. A clone is cheap.
#[derive(Clone)]
pub struct ArtifactStore {
    ctx: Ctx,
    root: PathBuf,
    limits: ArtifactLimits,
    client: DynNetClient,
    /// The base address of the release catalog. Only the release installer and
    /// the tests read it.
    #[cfg(any(
        feature = "testing",
        all(unix, feature = "installer-runtime", feature = "images")
    ))]
    release_root: String,
}

/// The default base address for published release assets.
#[cfg(any(
    feature = "testing",
    all(unix, feature = "installer-runtime", feature = "images")
))]
pub(crate) const RELEASE_DOWNLOAD_ROOT: &str =
    "https://github.com/ewe-studios/ewe_platform/releases/download";

impl std::fmt::Debug for ArtifactStore {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ArtifactStore")
            .field("root", &self.root)
            .field("limits", &self.limits)
            .finish_non_exhaustive()
    }
}

impl ArtifactStore {
    /// Select the artifact cache for this host.
    ///
    /// The native control plane uses the canonical cache of its verified pair.
    ///
    /// # Errors
    /// Returns an error if the host or its required native binding is unavailable.
    #[cfg(feature = "control")]
    pub async fn for_host(ctx: Ctx) -> SandboxResult<Self> {
        let root = crate::native::storage::NativeDeploymentManager::from_ctx(&ctx)?
            .open()
            .await?
            .cache_files()
            .root()
            .to_owned();
        Ok(Self::new(ctx, root))
    }

    /// Select the standalone artifact cache in an artifact-only build.
    ///
    /// # Errors
    /// Returns an error if the standalone host configuration is unavailable.
    #[cfg(not(feature = "control"))]
    pub fn for_host(ctx: Ctx) -> std::future::Ready<SandboxResult<Self>> {
        let store =
            SandboxHost::from_ctx(&ctx).map(|host| Self::new(ctx, host.config.cache_dir.clone()));
        std::future::ready(store)
    }

    /// A store over `cache_dir`.
    ///
    /// The store uses the filesystem from `ctx` and the supplied cache path.
    /// The limits come from the `SandboxHost` bundle of `ctx` when it is there,
    /// and from [`ArtifactLimits::default`] otherwise.
    #[must_use]
    pub fn new(ctx: Ctx, cache_dir: PathBuf) -> Self {
        let limits = SandboxHost::from_ctx(&ctx).map_or_else(
            |_| ArtifactLimits::default(),
            |host| host.config.artifact_limits.clone(),
        );
        let client = HttpClientBuilder::new()
            .connect_timeout(limits.connect_timeout)
            .build();
        Self {
            ctx,
            root: cache_dir,
            limits,
            client,
            #[cfg(any(
                feature = "testing",
                all(unix, feature = "installer-runtime", feature = "images")
            ))]
            release_root: RELEASE_DOWNLOAD_ROOT.to_owned(),
        }
    }

    /// A store with the given limits.
    #[must_use]
    pub fn with_limits(mut self, limits: ArtifactLimits) -> Self {
        self.client = HttpClientBuilder::new()
            .connect_timeout(limits.connect_timeout)
            .build();
        self.limits = limits;
        self
    }

    /// Reuse the transport supplied for the signed runtime release.
    #[cfg(all(
        any(target_os = "linux", target_os = "macos"),
        feature = "installer-runtime"
    ))]
    pub(super) fn with_release_client(mut self, client: DynNetClient) -> Self {
        self.client = client;
        self
    }

    /// Serve release assets from a test address.
    #[cfg(feature = "testing")]
    #[must_use]
    pub fn with_release_root(mut self, root: String) -> Self {
        self.release_root = root;
        self
    }

    /// The limits of this store.
    #[must_use]
    pub fn limits(&self) -> &ArtifactLimits {
        &self.limits
    }

    /// The cache directory.
    #[must_use]
    pub fn cache_dir(&self) -> &Path {
        &self.root
    }

    /// Returns the path of a ready artifact. It downloads or builds the
    /// artifact when the cache does not have it.
    ///
    /// # Errors
    /// [`SandboxError::ArtifactHashMismatch`],
    /// [`SandboxError::ArtifactUnsafePath`], [`SandboxError::ArtifactTooLarge`]
    /// and [`SandboxError::Io`] for a failed build.
    pub async fn ensure(&self, spec: &ArtifactSpec) -> SandboxResult<PathBuf> {
        let (mut update, mut job) = Job::begin(self, spec.clone()).await?;
        loop {
            match update {
                ArtifactUpdate::Ready(path) => return Ok(path),
                ArtifactUpdate::Progress(_) => {}
            }
            match job.step(self).await {
                Ok(next) => update = next,
                Err(error) => return Err(error),
            }
        }
    }

    /// The same as [`Self::ensure`], with progress.
    #[must_use]
    pub fn ensure_with_progress(&self, spec: ArtifactSpec) -> ArtifactStream {
        let store = self.clone();
        let stream = futures::stream::unfold(StreamState::Start(spec), move |state| {
            let store = store.clone();
            async move {
                match state {
                    StreamState::Start(spec) => match Job::begin(&store, spec).await {
                        Ok((update, job)) => {
                            let next = match update {
                                ArtifactUpdate::Ready(_) => StreamState::End,
                                ArtifactUpdate::Progress(_) => StreamState::Running(Box::new(job)),
                            };
                            Some((Ok(update), next))
                        }
                        Err(error) => Some((Err(error), StreamState::End)),
                    },
                    StreamState::Running(mut job) => match job.step(&store).await {
                        Ok(update) => {
                            let next = match update {
                                ArtifactUpdate::Ready(_) => StreamState::End,
                                ArtifactUpdate::Progress(_) => StreamState::Running(job),
                            };
                            Some((Ok(update), next))
                        }
                        Err(error) => Some((Err(error), StreamState::End)),
                    },
                    StreamState::End => None,
                }
            }
        });
        ArtifactStream::new(Box::pin(stream))
    }

    /// The Alpine minirootfs of `arch`, unpacked.
    ///
    /// # Errors
    /// The errors of [`Self::ensure`].
    pub async fn alpine_rootfs_dir(&self, arch: GuestArch) -> SandboxResult<PathBuf> {
        self.ensure(&manifest::alpine_minirootfs(arch).spec()).await
    }

    /// The Alpine archive file itself, for the image importer of feature 13.
    ///
    /// # Errors
    /// The errors of [`Self::ensure`].
    pub async fn alpine_rootfs_archive(&self, arch: GuestArch) -> SandboxResult<PathBuf> {
        self.ensure(&manifest::alpine_minirootfs_archive(arch).spec())
            .await
    }

    /// The Firecracker CI root file system of `arch`, as a squashfs file.
    ///
    /// # Errors
    /// The errors of [`Self::ensure`].
    pub async fn firecracker_ci_rootfs(&self, arch: GuestArch) -> SandboxResult<PathBuf> {
        self.ensure(&manifest::firecracker_ci_rootfs(arch).spec())
            .await
    }

    /// The Firecracker CI kernel of `arch`.
    ///
    /// # Errors
    /// The errors of [`Self::ensure`].
    pub async fn firecracker_kernel(&self, arch: GuestArch) -> SandboxResult<PathBuf> {
        self.ensure(&manifest::firecracker_kernel(arch).spec())
            .await
    }

    /// The verified local or pinned kernel of this name and architecture.
    ///
    /// # Errors
    /// Reports unknown names, changed cache entries, or missing artifacts.
    pub async fn firecracker_kernel_named(
        &self,
        name: &str,
        arch: GuestArch,
    ) -> SandboxResult<PathBuf> {
        self.resolve_firecracker_kernel(name, arch)
            .await
            .map(|(path, _)| path)
    }

    pub(crate) async fn resolve_firecracker_kernel(
        &self,
        name: &str,
        arch: GuestArch,
    ) -> SandboxResult<(PathBuf, Option<String>)> {
        let pinned = manifest::firecracker_kernel(arch);
        if name == "default" || name == pinned.name {
            return self.firecracker_kernel(arch).await.map(|path| (path, None));
        }
        if let Some((path, record)) = self
            .named_kernel(name, kernelfile::KernelDriver::Firecracker, arch)
            .await?
        {
            return Ok((path, Some(record.kernel_sha256)));
        }
        Err(SandboxError::BinaryNotFound {
            name: name.to_string(),
        }
        .into())
    }

    /// The slave initramfs: a `newc` archive with the slave as `/init`.
    ///
    /// The cache key is the SHA-256 of the slave file, so the same slave gives
    /// the same archive and the same path.
    ///
    /// # Errors
    /// [`SandboxError::ArtifactTooLarge`] when the slave file is too large, and
    /// [`SandboxError::Io`] for a failed read or write.
    pub async fn slave_initramfs(&self, slave_path: &Path) -> SandboxResult<PathBuf> {
        let files = self.native_files()?;
        let slave = files
            .open_path_async(slave_path.to_path_buf(), OpenMode::Read)
            .await
            .map_err(|error| artifact_file_error("open the guest agent", slave_path, error))?;
        let size = slave
            .size_async()
            .await
            .map_err(|error| artifact_file_error("size the guest agent", slave_path, error))?;
        if size >= self.limits.max_download_bytes {
            return Err(SandboxError::ArtifactTooLarge {
                limit: self.limits.max_download_bytes,
                message: format!("the slave file {} is too large", slave_path.display()),
            }
            .into());
        }
        let (prefix, suffix) = usize::try_from(size)
            .map_err(|error| artifact_file_error("size the initramfs", slave_path, error))
            .and_then(|size| {
                cpio::initramfs_layout(size).map_err(|error| {
                    artifact_file_error("encode an initramfs header", slave_path, error)
                })
            })?;
        let hash = self
            .stream_guest_agent(&slave, slave_path, size, None)
            .await?;
        let entry = self.root.join("initramfs").join(&hash[..16]);
        let payload = entry.join(INITRAMFS_PAYLOAD);
        let marker = entry.join(READY_MARKER);
        if artifact_path_exists(&files, &marker).await? {
            return Ok(payload);
        }
        if let Some(parent) = entry.parent() {
            files
                .create_directory_tree_async(parent.to_path_buf(), 0o755)
                .await
                .map_err(|error| artifact_file_error("make an initramfs cache", parent, error))?;
        }
        let temporary = self.temp_beside(&entry)?;
        let stage = files
            .create_staging_directory_async(temporary.clone(), 0o755)
            .await
            .map_err(|error| artifact_file_error("stage an initramfs", &temporary, error))?;
        let writer = files
            .replace_staged_file_async(&stage, INITRAMFS_PAYLOAD, 0o666)
            .await
            .map_err(|error| artifact_file_error("open a staged initramfs", &temporary, error))?;
        let prefix_len = prefix.len() as u64;
        writer
            .write_all_at_async(prefix, 0)
            .await
            .map_err(|error| {
                artifact_file_error("write the initramfs header", &temporary, error)
            })?;
        let copied_hash = self
            .stream_guest_agent(&slave, slave_path, size, Some((&writer, prefix_len)))
            .await?;
        if copied_hash != hash {
            return Err(artifact_file_error(
                "copy the guest agent",
                slave_path,
                "the file changed",
            )
            .into());
        }
        writer
            .write_all_at_async(suffix, prefix_len + size)
            .await
            .map_err(|error| {
                artifact_file_error("write the initramfs trailer", &temporary, error)
            })?;
        drop(writer);
        files
            .replace_staged_file_async(&stage, READY_MARKER, 0o666)
            .await
            .map_err(|error| artifact_file_error("mark the staged initramfs", &temporary, error))?;
        if let Err(error) = files
            .publish_staging_directory_async(&stage, entry.clone())
            .await
        {
            if !artifact_path_exists(&files, &marker).await? {
                return Err(artifact_file_error("publish the initramfs", &entry, error).into());
            }
        }
        Ok(payload)
    }

    async fn stream_guest_agent(
        &self,
        source: &NativeFile,
        path: &Path,
        size: u64,
        target: Option<(&NativeFile, u64)>,
    ) -> SandboxResult<String> {
        use sha2::{Digest as _, Sha256};

        let mut digest = Sha256::new();
        let mut offset = 0;
        let chunk = self.limits.chunk_bytes.max(1);
        while offset < size {
            let count = chunk.min(usize::try_from(size - offset).unwrap_or(usize::MAX));
            let bytes = source
                .read_at_async(count, offset)
                .await
                .map_err(|error| artifact_file_error("read the guest agent", path, error))?;
            if bytes.is_empty() {
                return Err(artifact_file_error(
                    "read the guest agent",
                    path,
                    "the file was truncated",
                )
                .into());
            }
            digest.update(&bytes);
            let count = bytes.len() as u64;
            if let Some((writer, start)) = target {
                writer
                    .write_all_at_async(bytes, start + offset)
                    .await
                    .map_err(|error| {
                        artifact_file_error("write the initramfs payload", path, error)
                    })?;
            }
            offset += count;
        }
        Ok(format!("{:x}", digest.finalize()))
    }

    /// The paths of the entry and its temporary sibling.
    fn paths(&self, spec: &ArtifactSpec) -> SandboxResult<Paths> {
        let entry = self
            .root
            .join(spec.kind.dir_name())
            .join(&spec.sha256[..16]);
        let payload = entry.join(spec.kind.payload_name());
        let tmp = self.temp_beside(&entry)?;
        Ok(Paths {
            entry,
            tmp,
            payload,
        })
    }

    /// A fresh temporary sibling of `entry`, named with the entropy of the
    /// context.
    fn temp_beside(&self, entry: &Path) -> SandboxResult<PathBuf> {
        let suffix = {
            use foundation_compact::rng::Rng;
            let rng = self.ctx.rng();
            let mut rng = rng.lock().expect("the Ctx RNG lock is not poisoned");
            format!("{:016x}{:016x}", rng.next_u64(), rng.next_u64())
        };
        let name = entry
            .file_name()
            .ok_or_else(|| invalid("cache_dir", "the entry path has no name"))?;
        let mut temp = std::ffi::OsString::from(name);
        temp.push(format!(".tmp-{suffix}"));
        Ok(entry.with_file_name(temp))
    }

    fn native_files(&self) -> SandboxResult<Arc<NativeFs>> {
        self.ctx
            .get::<NativeFs>()
            .ok_or_else(|| SandboxError::HostNotConfigured.into())
    }

    #[cfg(feature = "control")]
    async fn verified_cache_files(&self) -> SandboxResult<Option<NativeFs>> {
        if let Some(host) = self.ctx.get::<SandboxHost>() {
            let pair = crate::native::storage::NativeDeploymentManager::from_ctx(&self.ctx)?
                .open()
                .await?;
            let cache = pair.cache_files();
            if cache.root() != self.root && host.config.cache_dir != self.root {
                return Err(invalid(
                    "cache directory",
                    "the artifact store is outside the verified native cache",
                ));
            }
            return Ok(Some(cache.clone()));
        }
        Ok(None)
    }

    #[cfg(not(feature = "control"))]
    fn verified_cache_files(&self) -> std::future::Ready<SandboxResult<Option<NativeFs>>> {
        std::future::ready(Ok(None))
    }

    /// The timer of the injected environment.
    fn timer(&self) -> SandboxResult<Arc<dyn Timer>> {
        let env = self
            .ctx
            .require_env()
            .map_err(|_| SandboxError::HostNotConfigured)?;
        env.timer()
            .ok_or_else(|| SandboxError::HostNotConfigured.into())
    }
}
