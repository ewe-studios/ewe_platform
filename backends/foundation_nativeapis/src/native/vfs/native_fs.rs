//! `NativeFs`: scoped or host file access behind the async
//! VFS traits.
//!
//! The standard library has no async file API. Bulk reads and writes above the
//! configured threshold run on a bounded offload pool so they do not hold a
//! valtron worker while a system call blocks. Small reads and writes, and the
//! metadata and control calls (`metadata`, `stat`, `size`, `sync_data`,
//! `truncate`), run inline: a local-file metadata call measures about 1 µs
//! (measured on macOS APFS and Linux ext4, warm cache), well under the 50 µs
//! budget. Sync consumers wrap `NativeFs` in `SyncFs`.

use std::io::Seek as IoSeek;
#[cfg(not(windows))]
use std::io::{Read as IoRead, Write as IoWrite};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, RwLock};
use std::time::SystemTime;

use async_trait::async_trait;
use foundation_core::valtron::{BackgroundJobConfig, BackgroundJobRegistry, Pipe};
use foundation_errstacks::ErrorTrace;

use crate::shared::vfs::async_traits::{
    AsyncSeekableVfsFile, AsyncVfsDirectory, AsyncVfsFile, AsyncVfsFileSystem,
};
use crate::shared::vfs::error::{VfsError, VfsResult};
use crate::shared::vfs::path_utils::normalize_vfs_path as shared_normalize;
use crate::shared::vfs::types::{
    Checksum, OpenMode, SeekFrom, VfsCapabilities, VfsDirEntry, VfsEntryState, VfsFileType,
    VfsMetadata,
};

#[cfg(unix)]
use std::os::unix::fs::{FileExt, MetadataExt, PermissionsExt};

/// Identity and change information for a regular file on a Unix filesystem.
#[cfg(unix)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NativeFileStamp {
    /// The filesystem device number.
    pub device: u64,
    /// The file identification number on this device.
    pub inode: u64,
    /// The logical size in bytes.
    pub size: u64,
    /// The modification time in seconds and nanoseconds.
    pub modified: (i64, i64),
    /// The metadata change time in seconds and nanoseconds.
    pub changed: (i64, i64),
}

#[cfg(unix)]
impl NativeFileStamp {
    /// Converts metadata from a regular file. Other file types have no stamp.
    #[must_use]
    pub fn from_metadata(metadata: &std::fs::Metadata) -> Option<Self> {
        metadata.is_file().then(|| Self {
            device: metadata.dev(),
            inode: metadata.ino(),
            size: metadata.len(),
            modified: (metadata.mtime(), metadata.mtime_nsec()),
            changed: (metadata.ctime(), metadata.ctime_nsec()),
        })
    }
}

/// Configuration for [`NativeFs`]'s offload pool (rule 8: limits are config,
/// not constants).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NativeFsConfig {
    threads: usize,
    queue_size: usize,
    threshold_bytes: usize,
}

impl Default for NativeFsConfig {
    fn default() -> Self {
        Self {
            threads: Self::DEFAULT_OFFLOAD_THREADS,
            queue_size: Self::DEFAULT_OFFLOAD_QUEUE_SIZE,
            threshold_bytes: Self::DEFAULT_OFFLOAD_THRESHOLD_BYTES,
        }
    }
}

impl NativeFsConfig {
    /// Default for [`Self::offload_threads`]: 2 worker threads. Two workers
    /// keep one blocked read from stalling the pool while a second operation
    /// proceeds; the pool is for blocking I/O, not CPU work.
    pub const DEFAULT_OFFLOAD_THREADS: usize = 2;

    /// Default for [`Self::offload_queue_size`]: 256 pending jobs. A submit
    /// past this bound returns an error instead of buffering without limit.
    /// (nginx keeps its accept queue at 511; 256 is enough for a local-root
    /// VFS where one caller rarely has more than a few hundred in flight.)
    pub const DEFAULT_OFFLOAD_QUEUE_SIZE: usize = 256;

    /// Default for [`Self::offload_threshold_bytes`]: 64 KiB. A read or write
    /// at or below this size completes in well under 50 µs on local storage
    /// (like the inline metadata calls), so it stays inline; a larger one
    /// moves to the offload pool. (Go's `net/http` copies buffers in 32 KiB
    /// chunks; 64 KiB is twice that chunk, still fast inline.)
    pub const DEFAULT_OFFLOAD_THRESHOLD_BYTES: usize = 64 * 1024;

    /// A config with the defaults.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Number of offload worker threads.
    #[must_use]
    pub fn with_offload_threads(mut self, threads: usize) -> Self {
        self.threads = threads;
        self
    }

    /// Bounded offload queue capacity. A submit past it returns an error.
    #[must_use]
    pub fn with_offload_queue_size(mut self, queue_size: usize) -> Self {
        self.queue_size = queue_size;
        self
    }

    /// Largest read or write, in bytes, that stays inline. Larger ones offload.
    #[must_use]
    pub fn with_offload_threshold_bytes(mut self, threshold: usize) -> Self {
        self.threshold_bytes = threshold;
        self
    }

    /// Number of offload worker threads.
    #[must_use]
    pub fn offload_threads(&self) -> usize {
        self.threads
    }

    /// Bounded offload queue capacity.
    #[must_use]
    pub fn offload_queue_size(&self) -> usize {
        self.queue_size
    }

    /// Largest read or write, in bytes, that stays inline.
    #[must_use]
    pub fn offload_threshold_bytes(&self) -> usize {
        self.threshold_bytes
    }
}

/// A bounded pool that runs blocking file I/O off the valtron workers.
///
/// Backed by valtron's [`BackgroundJobRegistry`]: a fixed worker count and a
/// bounded FIFO queue, with panic protection per job. Each offloaded job sends
/// its result back through a [`Pipe`], which the async caller awaits.
#[derive(Clone)]
struct OffloadPool {
    registry: Arc<BackgroundJobRegistry>,
    threshold: usize,
}

impl OffloadPool {
    fn new(config: &NativeFsConfig) -> VfsResult<Self> {
        if config.offload_threads() == 0 {
            return Err(ErrorTrace::new(VfsError::Backend {
                message: "NativeFs offload pool needs at least one worker thread".to_string(),
            }));
        }
        let background = BackgroundJobConfig::new(config.offload_threads())
            .with_capacity(config.offload_queue_size());
        let registry = BackgroundJobRegistry::with_config(background).map_err(|_| {
            ErrorTrace::new(VfsError::Backend {
                message: "failed to start the NativeFs offload pool".to_string(),
            })
        })?;
        Ok(Self {
            registry,
            threshold: config.offload_threshold_bytes(),
        })
    }

    /// `true` when an operation of `len` bytes should run on the offload pool.
    fn should_offload(&self, len: usize) -> bool {
        len > self.threshold
    }

    /// Run `job` on an offload worker and await its result.
    ///
    /// The submit returns an error when the bounded queue is full or closed;
    /// the caller then gets that error instead of unbounded buffering.
    async fn offload<T, F>(&self, job: F) -> VfsResult<T>
    where
        T: Send + 'static,
        F: FnOnce() -> VfsResult<T> + Send + 'static,
    {
        let (tx, rx) = Pipe::new();
        self.registry
            .submit(move || {
                let _ = tx.try_send(job());
            })
            .map_err(|err| {
                ErrorTrace::new(VfsError::Backend {
                    message: format!("NativeFs offload queue is full or closed: {err}"),
                })
            })?;
        match rx.receive().await {
            Some(result) => result,
            None => Err(ErrorTrace::new(VfsError::Backend {
                message: "NativeFs offload worker dropped the result channel".to_string(),
            })),
        }
    }
}

#[derive(Clone)]
pub struct NativeFs {
    root: Arc<NativeRoot>,
    pool: OffloadPool,
}

/// Owns a temporary directory until the staged files are published or discarded.
#[derive(Clone)]
pub struct NativeStagingDirectory(Arc<StagingPath>);

impl NativeStagingDirectory {
    /// Keep this directory for recovery when publication cannot restore a file.
    pub fn keep_for_recovery(&self) {
        self.0.remove_on_drop.store(false, Ordering::Relaxed);
    }
}

struct StagingPath {
    path: PathBuf,
    remove_on_drop: AtomicBool,
}

impl Drop for StagingPath {
    fn drop(&mut self) {
        if !self.remove_on_drop.load(Ordering::Relaxed) {
            return;
        }
        match std::fs::remove_dir_all(&self.path) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => {
                tracing::warn!(%error, path = %self.path.display(), "cannot remove staging directory");
            }
        }
    }
}

struct NativeRoot {
    directory: PathBuf,
    host_paths: bool,
    stage: Option<NativeStagingDirectory>,
}

impl NativeRoot {
    fn resolve(&self, path: &str) -> VfsResult<PathBuf> {
        if self.host_paths {
            Ok(self.directory.join(path))
        } else {
            resolve_under(&self.directory, path)
        }
    }

    fn resolve_entry(&self, path: &str) -> VfsResult<PathBuf> {
        if self.host_paths {
            return self.resolve(path);
        }
        let normalized = shared_normalize(path)?;
        let Some((parent, name)) = normalized.rsplit_once('/') else {
            return Ok(self.directory.clone());
        };
        if name.is_empty() {
            return Ok(self.directory.clone());
        }
        let mut components = Path::new(name).components();
        if !matches!(components.next(), Some(std::path::Component::Normal(_)))
            || components.next().is_some()
        {
            return Err(VfsError::InvalidPath { path: normalized }.into());
        }
        self.resolve(if parent.is_empty() { "/" } else { parent })
            .map(|parent| parent.join(name))
    }

    fn resolve_native(&self, path: &Path, follow_final: bool) -> VfsResult<PathBuf> {
        if self.host_paths {
            return Ok(self.directory.join(path));
        }
        let name = path.to_str().ok_or_else(|| VfsError::InvalidPath {
            path: path.display().to_string(),
        })?;
        if follow_final {
            self.resolve(name)
        } else {
            self.resolve_entry(name)
        }
    }
}

impl NativeFs {
    ///
    /// # Errors
    /// Returns an error if the operation fails.
    pub fn new(root: impl Into<PathBuf>) -> VfsResult<Self> {
        Self::with_config(root, NativeFsConfig::default())
    }

    ///
    /// # Errors
    /// Returns an error if the operation fails.
    pub fn with_config(root: impl Into<PathBuf>, config: NativeFsConfig) -> VfsResult<Self> {
        Self::open_root(&root.into(), config, false)
    }

    /// Opens native path access for a trusted host entry point.
    /// Absolute paths use the platform format. Relative paths use `working_directory`.
    /// Use [`Self::new`] for access confined to a project or guest root.
    ///
    /// # Errors
    /// Returns an error if the working directory cannot be opened.
    pub fn for_host(working_directory: impl AsRef<Path>) -> VfsResult<Self> {
        Self::open_root(working_directory.as_ref(), NativeFsConfig::default(), true)
    }

    fn open_root(root: &Path, config: NativeFsConfig, host_paths: bool) -> VfsResult<Self> {
        let root = root
            .canonicalize()
            .map_err(|e| ErrorTrace::new(VfsError::Io { source: e }))?;
        if !root.is_dir() {
            return Err(ErrorTrace::new(VfsError::NotADirectory {
                path: root.display().to_string(),
            }));
        }
        Ok(Self {
            root: Arc::new(NativeRoot {
                directory: root,
                host_paths,
                stage: None,
            }),
            pool: OffloadPool::new(&config)?,
        })
    }

    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root.directory
    }

    /// Retains a temporary directory through operations submitted on this handle.
    /// The filesystem keeps its current path scope.
    #[must_use]
    pub fn with_staging_lifetime(&self, stage: &NativeStagingDirectory) -> Self {
        Self {
            root: Arc::new(NativeRoot {
                directory: self.root.directory.clone(),
                host_paths: self.root.host_paths,
                stage: Some(stage.clone()),
            }),
            pool: self.pool.clone(),
        }
    }

    /// Restricts an existing filesystem to an existing subdirectory.
    ///
    /// # Errors
    /// Returns an error when the directory is unavailable or outside the current scope.
    pub async fn scope_directory_async(&self, path: PathBuf) -> VfsResult<Self> {
        let root = self.root.clone();
        let directory = self
            .pool
            .offload(move || {
                let directory = root
                    .resolve_native(&path, true)?
                    .canonicalize()
                    .map_err(io_err)?;
                if !directory.is_dir() {
                    return Err(VfsError::NotADirectory {
                        path: path.display().to_string(),
                    }
                    .into());
                }
                if !root.host_paths && !directory.starts_with(&root.directory) {
                    return Err(VfsError::PermissionDenied {
                        path: path.display().to_string(),
                    }
                    .into());
                }
                Ok(directory)
            })
            .await?;
        Ok(self.scoped(directory))
    }

    fn scoped(&self, directory: PathBuf) -> Self {
        Self {
            root: Arc::new(NativeRoot {
                directory,
                host_paths: false,
                stage: self.root.stage.clone(),
            }),
            pool: self.pool.clone(),
        }
    }

    /// Try to lock one project file for an exclusive operation.
    ///
    /// The file can be empty. Keep the returned handle open until the
    /// operation finishes. A missing handle means another writer has the lock.
    ///
    /// # Errors
    /// Returns an error if the path escapes the root or the system call fails.
    pub async fn try_exclusive_lock_async(
        &self,
        path: String,
    ) -> VfsResult<Option<NativeFileLock>> {
        self.try_owned_lock_path_async(PathBuf::from(path)).await
    }

    /// Tries to lock an owned guard file at a native path.
    /// # Errors
    /// Returns an error if the guard cannot be opened or locked.
    pub async fn try_owned_lock_path_async(
        &self,
        path: PathBuf,
    ) -> VfsResult<Option<NativeFileLock>> {
        let root = self.root.clone();
        let pool = self.pool.clone();
        self.pool
            .offload(move || {
                let path = root.resolve_native(&path, false)?;
                let file = open_owned_file(&path, 0o022).map_err(io_err)?;
                match file.try_lock() {
                    Ok(()) => Ok(Some(NativeFileLock {
                        file: NativeFile {
                            file,
                            path,
                            mode: OpenMode::ReadWrite,
                            pool,
                            stage: None,
                        },
                    })),
                    Err(std::fs::TryLockError::WouldBlock) => Ok(None),
                    Err(std::fs::TryLockError::Error(source)) => Err(io_err(source)),
                }
            })
            .await
    }

    /// Reads metadata for the entry itself without following its final link.
    /// On a rooted filesystem, links in parent directories must stay within the root.
    ///
    /// # Errors
    /// Returns an error for missing entries, invalid paths, or inaccessible parents.
    pub async fn symlink_metadata_async(&self, path: String) -> VfsResult<VfsMetadata> {
        let root = self.root.clone();
        self.pool
            .offload(move || {
                let entry = root.resolve_entry(&path)?;
                let metadata = std::fs::symlink_metadata(entry).map_err(io_err)?;
                Ok(fs_metadata_to_vfs(&metadata))
            })
            .await
    }

    /// Creates one owner-only file and flushes its contents before returning.
    /// On Unix, also flushes the containing directories through this filesystem root.
    ///
    /// # Errors
    /// Returns an error for an existing entry, an unsafe path, or an I/O failure.
    /// A failed write or flush can leave the new entry in place.
    pub async fn create_owned_durable_async(&self, path: PathBuf, bytes: Vec<u8>) -> VfsResult<()> {
        let root = self.root.clone();
        self.pool
            .offload(move || {
                use std::io::Write as _;
                if root.host_paths {
                    return Err(VfsError::InvalidPath {
                        path: path.display().to_string(),
                    }
                    .into());
                }
                let entry = root.resolve_native(&path, false)?;
                let mut file = create_new_owned_file(&entry).map_err(io_err)?;
                file.write_all(&bytes).map_err(io_err)?;
                file.sync_all().map_err(io_err)?;

                #[cfg(unix)]
                for directory in entry.ancestors().skip(1) {
                    std::fs::File::open(directory)
                        .and_then(|file| file.sync_all())
                        .map_err(io_err)?;
                    if directory == root.directory {
                        break;
                    }
                }
                Ok(())
            })
            .await
    }

    /// Opens a directory as a new filesystem root and shares the offload pool.
    /// The final entry must be a directory. On Unix, the effective user must own it
    /// and its mode must exclude every bit in `forbidden_mode`.
    /// With `create` enabled, creates missing directories with mode 0700 on Unix.
    ///
    /// # Errors
    /// Returns an error for a final link, an unsafe mode or owner, or an I/O error.
    pub async fn open_owned_directory_async(
        &self,
        path: impl Into<PathBuf> + Send,
        create: bool,
        forbidden_mode: u32,
    ) -> VfsResult<Option<Self>> {
        let root = self.root.clone();
        let path = path.into();
        let directory = self
            .pool
            .offload(move || {
                let display = || path.display().to_string();
                let entry = match root.resolve_native(&path, false) {
                    Ok(entry) => entry,
                    Err(error)
                        if !create
                            && matches!(error.current_context(), VfsError::Io { source }
                                if source.kind() == std::io::ErrorKind::NotFound) =>
                    {
                        return Ok(None);
                    }
                    Err(error) => return Err(error),
                };
                if create {
                    let mut builder = std::fs::DirBuilder::new();
                    builder.recursive(true);
                    #[cfg(unix)]
                    {
                        use std::os::unix::fs::DirBuilderExt as _;
                        builder.mode(0o700);
                    }
                    builder.create(&entry).map_err(io_err)?;
                }
                let metadata = match std::fs::symlink_metadata(&entry) {
                    Ok(metadata) => metadata,
                    Err(error) if !create && error.kind() == std::io::ErrorKind::NotFound => {
                        return Ok(None);
                    }
                    Err(error) => return Err(io_err(error)),
                };
                if !metadata.is_dir() || !owned_mode(&metadata, forbidden_mode) {
                    return Err(VfsError::PermissionDenied { path: display() }.into());
                }
                let directory = entry.canonicalize().map_err(io_err)?;
                if !root.host_paths && !directory.starts_with(&root.directory) {
                    return Err(VfsError::PermissionDenied { path: display() }.into());
                }
                Ok(Some(directory))
            })
            .await?;
        Ok(directory.map(|directory| self.scoped(directory)))
    }

    /// Opens or creates a regular file without following its final link.
    /// New files grant access to the owner. On Unix, existing files must be
    /// owned by the effective user with no group or other mode bits.
    ///
    /// # Errors
    /// Returns an error for links, special files, unsafe Unix permissions, or I/O failure.
    pub async fn open_owned_file_async(&self, path: String) -> VfsResult<NativeFile> {
        let root = self.root.clone();
        let pool = self.pool.clone();
        self.pool
            .offload(move || {
                let path = root.resolve_entry(&path)?;
                let file = open_owned_file(&path, 0o077).map_err(io_err)?;
                Ok(NativeFile {
                    file,
                    path,
                    mode: OpenMode::ReadWrite,
                    pool,
                    stage: None,
                })
            })
            .await
    }

    /// Open an existing owner-only regular file without following its final link.
    /// # Errors
    /// Returns an error for absent files, unsafe access, links, or I/O failure.
    pub async fn open_owned_read_async(&self, path: String) -> VfsResult<NativeFile> {
        let root = self.root.clone();
        let pool = self.pool.clone();
        self.pool
            .offload(move || {
                let path = root.resolve_entry(&path)?;
                let file = open_owned_read(&path).map_err(io_err)?;
                Ok(NativeFile {
                    file,
                    path,
                    mode: OpenMode::Read,
                    pool,
                    stage: root.stage.clone(),
                })
            })
            .await
    }

    /// Renames a filesystem entry without following the final source or target links.
    ///
    /// # Errors
    /// Returns an error if either path is invalid or the rename fails.
    pub async fn rename_entry_async(
        &self,
        from: impl Into<PathBuf> + Send,
        to: impl Into<PathBuf> + Send,
    ) -> VfsResult<()> {
        let root = self.root.clone();
        let from = from.into();
        let to = to.into();
        self.pool
            .offload(move || {
                let from = root.resolve_native(&from, false)?;
                let to = root.resolve_native(&to, false)?;
                std::fs::rename(from, to).map_err(io_err)
            })
            .await
    }

    /// Removes a file or file link. A missing file needs no action.
    ///
    /// # Errors
    /// Returns an error for a path outside the root, a directory, or a system failure.
    pub async fn remove_file_entry_async(&self, path: impl Into<PathBuf> + Send) -> VfsResult<()> {
        let root = self.root.clone();
        let path = path.into();
        self.pool
            .offload(move || root.remove_file_entry(&path))
            .await
    }

    /// Creates an exclusive temporary directory under an existing trusted parent.
    /// The returned guard removes that entry when dropped, even if the caller cancels creation.
    ///
    /// # Errors
    /// Returns an error if the parent is outside the scope, or if creation fails.
    pub async fn create_staging_directory_async(
        &self,
        path: PathBuf,
        mode: u32,
    ) -> VfsResult<NativeStagingDirectory> {
        let root = self.root.clone();
        self.pool
            .offload(move || {
                let directory = root.resolve_native(&path, false)?;
                #[cfg(unix)]
                {
                    use std::os::unix::fs::DirBuilderExt as _;
                    std::fs::DirBuilder::new()
                        .mode(mode)
                        .create(&directory)
                        .map_err(io_err)?;
                }
                #[cfg(windows)]
                {
                    if mode == 0o700 {
                        super::windows_private_file::create_directory(&directory)
                            .map_err(io_err)?;
                    } else {
                        std::fs::create_dir(&directory).map_err(io_err)?;
                    }
                }
                #[cfg(not(any(unix, windows)))]
                {
                    let _ = mode;
                    std::fs::create_dir(&directory).map_err(io_err)?;
                }
                Ok(NativeStagingDirectory(Arc::new(StagingPath {
                    path: directory,
                    remove_on_drop: AtomicBool::new(true),
                })))
            })
            .await
    }

    /// Renames a complete staged directory to its final path.
    /// # Errors
    /// Returns an error if the final path is invalid or the rename fails.
    pub async fn publish_staging_directory_async(
        &self,
        stage: &NativeStagingDirectory,
        target: PathBuf,
    ) -> VfsResult<()> {
        let root = self.root.clone();
        let stage = stage.clone();
        self.pool
            .offload(move || {
                let target = root.resolve_native(&target, false)?;
                std::fs::rename(&stage.0.path, target).map_err(io_err)?;
                stage.0.remove_on_drop.store(false, Ordering::Relaxed);
                Ok(())
            })
            .await
    }

    /// Removes a directory tree without following links. A missing path needs no action.
    ///
    /// # Errors
    /// Returns an error for a regular file, the scoped root, or a failed removal.
    pub async fn remove_directory_tree_async(&self, path: PathBuf) -> VfsResult<()> {
        let root = self.root.clone();
        self.pool
            .offload(move || root.remove_directory_tree(&path))
            .await
    }

    /// Reads at most `maximum` bytes from the end of a regular file.
    /// # Errors
    /// Returns an error when the file cannot open or a read fails.
    pub async fn read_file_tail_async(&self, path: PathBuf, maximum: usize) -> VfsResult<Vec<u8>> {
        let file = self.open_path_async(path, OpenMode::Read).await?;
        let size = file.size_async().await?;
        let start = size.saturating_sub(maximum as u64);
        let length = usize::try_from(size - start).unwrap_or(maximum);
        let mut bytes = Vec::with_capacity(length);
        while bytes.len() < length {
            let offset = start + bytes.len() as u64;
            let data = file.read_at_async(length - bytes.len(), offset).await?;
            if data.is_empty() {
                break;
            }
            bytes.extend_from_slice(&data);
        }
        Ok(bytes)
    }

    /// Reads at most `max_bytes` from a regular file, starting at byte zero.
    ///
    /// # Errors
    /// Returns an error if the path is invalid, the entry is special, or the read fails.
    pub async fn read_file_prefix_async(
        &self,
        path: PathBuf,
        max_bytes: u64,
    ) -> VfsResult<Vec<u8>> {
        use std::io::Read as _;

        let root = self.root.clone();
        self.pool
            .offload(move || {
                let entry = root.resolve_native(&path, true)?;
                if !std::fs::metadata(&entry).map_err(io_err)?.is_file() {
                    return Err(VfsError::NotAFile {
                        path: path.display().to_string(),
                    }
                    .into());
                }
                let mut options = std::fs::OpenOptions::new();
                options.read(true);
                #[cfg(unix)]
                {
                    use std::os::unix::fs::OpenOptionsExt as _;
                    options.custom_flags(libc::O_NONBLOCK);
                }
                let file = options.open(entry).map_err(io_err)?;
                if !file.metadata().map_err(io_err)?.is_file() {
                    return Err(VfsError::NotAFile {
                        path: path.display().to_string(),
                    }
                    .into());
                }
                let mut bytes = Vec::new();
                file.take(max_bytes)
                    .read_to_end(&mut bytes)
                    .map_err(io_err)?;
                Ok(bytes)
            })
            .await
    }

    /// Opens a file from a platform path. A confined filesystem uses virtual path syntax.
    ///
    /// # Errors
    /// Returns an error if the path cannot be resolved or opened.
    pub async fn open_path_async(&self, path: PathBuf, mode: OpenMode) -> VfsResult<NativeFile> {
        let files = self.clone();
        self.pool
            .offload(move || files.open_path(&path, mode))
            .await
    }

    /// Opens a regular file for reading without following its final link.
    /// # Errors
    /// Returns an error for links, special files, and filesystem failures.
    #[cfg(unix)]
    pub async fn open_regular_read_async(&self, path: PathBuf) -> VfsResult<NativeFile> {
        use std::os::unix::fs::OpenOptionsExt as _;

        let root = self.root.clone();
        let pool = self.pool.clone();
        self.pool
            .offload(move || {
                let native = root.resolve_native(&path, false)?;
                let file = std::fs::OpenOptions::new()
                    .read(true)
                    .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
                    .open(&native)
                    .map_err(io_err)?;
                if !file.metadata().map_err(io_err)?.is_file() {
                    return Err(ErrorTrace::new(VfsError::NotAFile {
                        path: path.to_string_lossy().into_owned(),
                    }));
                }
                Ok(NativeFile {
                    file,
                    path: native,
                    mode: OpenMode::Read,
                    pool,
                    stage: root.stage.clone(),
                })
            })
            .await
    }

    fn open_path(&self, path: &Path, mode: OpenMode) -> VfsResult<NativeFile> {
        let fs_path = self.root.resolve_native(path, true)?;
        check_is_file(&fs_path, &path.to_string_lossy())?;
        Ok(NativeFile {
            file: open_host_file(&fs_path, mode)?,
            path: fs_path,
            mode,
            pool: self.pool.clone(),
            stage: self.root.stage.clone(),
        })
    }

    /// Tries to lock an existing regular file without waiting for another owner.
    /// # Errors
    /// Returns an error if the file cannot be opened or locked.
    pub async fn try_lock_path_async(&self, path: PathBuf) -> VfsResult<Option<NativeFileLock>> {
        let files = self.clone();
        self.pool
            .offload(move || {
                let file = files.open_path(&path, OpenMode::ReadWrite)?;
                match file.file.try_lock() {
                    Ok(()) => Ok(Some(NativeFileLock { file })),
                    Err(std::fs::TryLockError::WouldBlock) => Ok(None),
                    Err(std::fs::TryLockError::Error(error)) => Err(io_err(error)),
                }
            })
            .await
    }

    /// Open an appendable file for a child process.
    ///
    /// # Errors
    /// Returns an error when the path cannot be resolved or opened.
    #[cfg(unix)]
    pub async fn open_append_stdio_async(&self, path: PathBuf) -> VfsResult<std::process::Stdio> {
        let root = self.root.clone();
        self.pool
            .offload(move || {
                let path = root.resolve_native(&path, true)?;
                std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(path)
                    .map(std::process::Stdio::from)
                    .map_err(io_err)
            })
            .await
    }

    /// Write a regular file using its native path bytes.
    ///
    /// # Errors
    /// Returns an error when the path cannot be resolved or the write fails.
    pub async fn write_path_async(&self, path: PathBuf, data: Vec<u8>) -> VfsResult<()> {
        let path = self.root.resolve_native(&path, true)?;
        self.write_resolved_file(path, data).await
    }

    async fn write_resolved_file(&self, path: PathBuf, data: Vec<u8>) -> VfsResult<()> {
        if !self.pool.should_offload(data.len()) {
            return write_host_bytes(path, &data);
        }
        self.pool
            .offload(move || write_host_bytes(path, &data))
            .await
    }

    /// Copies a regular file, retaining sparse ranges when the filesystem allows it.
    /// # Errors
    /// Returns an error if the source or destination is invalid, or if the copy fails.
    pub async fn clone_path_async(&self, from: PathBuf, to: PathBuf) -> VfsResult<()> {
        if let Some(parent) = to.parent().filter(|path| !path.as_os_str().is_empty()) {
            self.create_directory_tree_async(parent.to_path_buf(), 0o755)
                .await?;
        }
        let root = self.root.clone();
        self.pool
            .offload(move || {
                let from = root.resolve_native(&from, true)?;
                let to = root.resolve_native(&to, false)?;
                copy_native_file(&from, &to).map_err(io_err)
            })
            .await
    }

    /// Open a streaming directory walk that keeps native path bytes.
    ///
    /// # Errors
    /// Returns an error if the directory is outside the scope or cannot be opened.
    pub async fn stream_paths_async(&self, path: PathBuf) -> VfsResult<NativePathEntries> {
        let root = self.root.clone();
        let pool = self.pool.clone();
        self.pool
            .offload(move || open_path_entries(root, pool, path))
            .await
    }

    /// Lists immediate children as paths in the caller's namespace.
    /// Child names keep their native bytes.
    /// # Errors
    /// Returns an error if the directory cannot be opened or read.
    pub async fn list_paths_async(&self, path: PathBuf) -> VfsResult<Vec<PathBuf>> {
        let root = self.root.clone();
        self.pool
            .offload(move || {
                let directory = root.resolve_native(&path, true)?;
                let entries = std::fs::read_dir(directory).map_err(io_err)?;
                entries
                    .map(|entry| {
                        entry
                            .map(|entry| path.join(entry.file_name()))
                            .map_err(io_err)
                    })
                    .collect()
            })
            .await
    }

    /// Reads a native path's modification time and follows links in its scope.
    /// # Errors
    /// Returns an error if the path cannot be inspected or has no modification time.
    pub async fn modified_path_async(&self, path: PathBuf) -> VfsResult<SystemTime> {
        let root = self.root.clone();
        self.pool
            .offload(move || {
                let path = root.resolve_native(&path, true)?;
                std::fs::metadata(path)
                    .and_then(|metadata| metadata.modified())
                    .map_err(io_err)
            })
            .await
    }

    /// Reads one bounded chunk from a synchronous decoder on the filesystem pool.
    /// The caller receives the decoder state for its next read.
    /// # Errors
    /// Returns an error if the read fails or the filesystem pool cannot run it.
    pub async fn read_stream_chunk_async<R>(
        &self,
        mut reader: R,
        maximum: usize,
    ) -> VfsResult<(R, Vec<u8>)>
    where
        R: std::io::Read + Send + 'static,
    {
        self.pool
            .offload(move || {
                let mut bytes = vec![0; maximum];
                let read = reader.read(&mut bytes).map_err(io_err)?;
                bytes.truncate(read);
                Ok((reader, bytes))
            })
            .await
    }

    /// Reads a symbolic link target as a native path.
    /// # Errors
    /// Returns an error if the parent cannot be resolved or the entry is not a link.
    pub async fn read_link_path_async(&self, path: PathBuf) -> VfsResult<PathBuf> {
        let root = self.root.clone();
        self.pool.offload(move || root.read_link_path(&path)).await
    }

    /// Inspects a native entry without following its final link.
    /// # Errors
    /// Returns an error if the path cannot be resolved or inspected.
    pub async fn inspect_path_async(&self, path: PathBuf) -> VfsResult<std::fs::Metadata> {
        let root = self.root.clone();
        self.pool.offload(move || root.inspect_path(&path)).await
    }

    /// Reads entry metadata from a platform path and follows links inside the scope.
    ///
    /// # Errors
    /// Returns an error if the path cannot be resolved or inspected.
    pub async fn stat_path_async(&self, path: PathBuf) -> VfsResult<VfsMetadata> {
        let root = self.root.clone();
        self.pool.offload(move || root.stat_path(&path)).await
    }

    /// Resolves the host path of an existing entry.
    ///
    /// # Errors
    /// Returns an error if the path is unavailable or outside the current scope.
    pub async fn canonicalize_path_async(&self, path: PathBuf) -> VfsResult<PathBuf> {
        let root = self.root.clone();
        self.pool
            .offload(move || {
                let entry = root
                    .resolve_native(&path, true)?
                    .canonicalize()
                    .map_err(io_err)?;
                if !root.host_paths && !entry.starts_with(&root.directory) {
                    return Err(VfsError::PermissionDenied {
                        path: path.display().to_string(),
                    }
                    .into());
                }
                Ok(entry)
            })
            .await
    }

    /// Creates directories and their ancestors with the requested Unix mode.
    /// Existing directories keep their mode. A scoped path cannot traverse a link.
    ///
    /// # Errors
    /// Returns an error if the path is invalid or any directory cannot be created.
    pub async fn create_directory_tree_async(&self, path: PathBuf, mode: u32) -> VfsResult<()> {
        let root = self.root.clone();
        self.pool
            .offload(move || root.create_directory_tree(&path, mode))
            .await
    }

    /// Create a directory and its parents. Apply the mode only to the new leaf.
    ///
    /// # Errors
    /// Returns an error when a path or permissions cannot be created.
    #[cfg(unix)]
    pub async fn ensure_directory_entry_async(&self, path: PathBuf, mode: u32) -> VfsResult<()> {
        let root = self.root.clone();
        self.pool
            .offload(move || root.ensure_directory_entry(&path, mode))
            .await
    }

    /// Create an empty regular file only if no entry already uses its path.
    ///
    /// # Errors
    /// Returns an error when the path cannot be resolved or created.
    pub async fn ensure_file_entry_async(&self, path: PathBuf) -> VfsResult<()> {
        let root = self.root.clone();
        self.pool
            .offload(move || root.ensure_file_entry(&path))
            .await
    }

    /// Opens a new or truncated regular file for writing without following its final link.
    ///
    /// # Errors
    /// Returns an error for invalid paths, links, special files, and system failures.
    pub async fn replace_path_async(&self, path: PathBuf, mode: u32) -> VfsResult<NativeFile> {
        self.replace_file_async(path, mode, None).await
    }

    /// Opens one file inside the stage. In-flight operations retain its directory.
    /// # Errors
    /// Returns an error if the name has more than one component or the open fails.
    pub async fn replace_staged_file_async(
        &self,
        stage: &NativeStagingDirectory,
        name: &str,
        mode: u32,
    ) -> VfsResult<NativeFile> {
        let mut components = Path::new(name).components();
        if !matches!(components.next(), Some(std::path::Component::Normal(_)))
            || components.next().is_some()
        {
            return Err(VfsError::InvalidPath {
                path: name.to_owned(),
            }
            .into());
        }
        self.replace_file_async(stage.0.path.join(name), mode, Some(stage.clone()))
            .await
    }

    async fn replace_file_async(
        &self,
        path: PathBuf,
        mode: u32,
        stage: Option<NativeStagingDirectory>,
    ) -> VfsResult<NativeFile> {
        let root = self.root.clone();
        let pool = self.pool.clone();
        self.pool
            .offload(move || replace_native_file(&root, pool, path, mode, stage))
            .await
    }

    /// Changes the permissions of an existing entry on Unix.
    ///
    /// # Errors
    /// Returns an error if the path cannot be resolved or the permissions cannot change.
    #[cfg(unix)]
    pub async fn set_path_mode_async(&self, path: PathBuf, mode: u32) -> VfsResult<()> {
        let root = self.root.clone();
        self.pool
            .offload(move || root.set_path_mode(&path, mode))
            .await
    }

    /// Creates a link entry with the supplied destination text on Unix.
    ///
    /// # Errors
    /// Returns an error if the link entry cannot be created in the scope.
    #[cfg(unix)]
    pub async fn symlink_path_async(&self, target: PathBuf, link: PathBuf) -> VfsResult<()> {
        let root = self.root.clone();
        self.pool
            .offload(move || root.symlink_path(&target, &link))
            .await
    }

    /// Makes a hard link from one entry to another without following final links.
    ///
    /// # Errors
    /// Returns an error if the paths cannot be resolved or the link cannot be created.
    pub async fn link_path_async(&self, source: PathBuf, link: PathBuf) -> VfsResult<()> {
        let root = self.root.clone();
        self.pool
            .offload(move || root.link_path(&source, &link))
            .await
    }

    fn resolve_path(&self, vfs_path: &str) -> VfsResult<PathBuf> {
        self.root.resolve(vfs_path)
    }

    fn to_vfs_path(&self, fs_path: &Path) -> String {
        if self.root.host_paths {
            return fs_path.to_string_lossy().into_owned();
        }
        let relative = fs_path
            .strip_prefix(&self.root.directory)
            .unwrap_or(fs_path);
        let s = relative.to_string_lossy();
        if s.is_empty() {
            "/".to_string()
        } else {
            format!("/{s}")
        }
    }
}

#[cfg(unix)]
fn owned_mode(metadata: &std::fs::Metadata, forbidden_mode: u32) -> bool {
    use std::os::unix::fs::MetadataExt as _;

    // SAFETY: geteuid accepts no arguments.
    let uid = unsafe { libc::geteuid() };
    metadata.uid() == uid && metadata.mode() & forbidden_mode == 0
}

#[cfg(not(unix))]
fn owned_mode(_metadata: &std::fs::Metadata, _forbidden_mode: u32) -> bool {
    true
}

/// Create a new regular file with access for its owner only.
///
/// The caller supplies a path inside a directory it controls.
/// # Errors
/// Returns an error when the path exists or the platform cannot create the file.
pub fn create_new_owned_file(path: &Path) -> std::io::Result<std::fs::File> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;

        std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(path)
    }
    #[cfg(windows)]
    {
        super::windows_private_file::create(path)
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = path;
        Err(std::io::ErrorKind::Unsupported.into())
    }
}

#[cfg(unix)]
fn open_owned_read(path: &Path) -> std::io::Result<std::fs::File> {
    use std::os::unix::fs::OpenOptionsExt as _;
    let file = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)?;
    let metadata = file.metadata()?;
    if !metadata.is_file() || !owned_mode(&metadata, 0o077) {
        return Err(std::io::ErrorKind::PermissionDenied.into());
    }
    Ok(file)
}

#[cfg(windows)]
fn open_owned_read(path: &Path) -> std::io::Result<std::fs::File> {
    use std::os::windows::fs::{MetadataExt as _, OpenOptionsExt as _};
    use windows_sys::Win32::Storage::FileSystem::{
        FILE_ATTRIBUTE_REPARSE_POINT, FILE_FLAG_OPEN_REPARSE_POINT,
    };
    let file = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)?;
    let metadata = file.metadata()?;
    if !metadata.is_file()
        || metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
        || !super::windows_private_file::is_private(&file)?
    {
        return Err(std::io::ErrorKind::PermissionDenied.into());
    }
    Ok(file)
}

#[cfg(not(any(unix, windows)))]
fn open_owned_read(_path: &Path) -> std::io::Result<std::fs::File> {
    Err(std::io::ErrorKind::Unsupported.into())
}

#[cfg(unix)]
fn open_owned_file(path: &Path, forbidden_mode: u32) -> std::io::Result<std::fs::File> {
    use std::os::unix::fs::OpenOptionsExt as _;

    let mut options = std::fs::OpenOptions::new();
    options.read(true).write(true).create(true).truncate(false);
    options
        .mode(0o600)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    let file = options.open(path)?;
    let metadata = file.metadata()?;
    if !metadata.is_file() || !owned_mode(&metadata, forbidden_mode) {
        return Err(std::io::ErrorKind::PermissionDenied.into());
    }
    Ok(file)
}

#[cfg(windows)]
fn open_owned_file(path: &Path, _forbidden_mode: u32) -> std::io::Result<std::fs::File> {
    use std::os::windows::fs::{MetadataExt as _, OpenOptionsExt as _};
    use windows_sys::Win32::Storage::FileSystem::{
        FILE_ATTRIBUTE_REPARSE_POINT, FILE_FLAG_OPEN_REPARSE_POINT,
    };

    let file = match super::windows_private_file::create(path) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
            std::fs::OpenOptions::new()
                .read(true)
                .write(true)
                .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
                .open(path)?
        }
        Err(error) => return Err(error),
    };
    let metadata = file.metadata()?;
    if !metadata.is_file()
        || metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
        || !super::windows_private_file::is_private(&file)?
    {
        return Err(std::io::ErrorKind::PermissionDenied.into());
    }
    Ok(file)
}

#[cfg(not(any(unix, windows)))]
fn open_owned_file(_path: &Path, _forbidden_mode: u32) -> std::io::Result<std::fs::File> {
    Err(std::io::ErrorKind::Unsupported.into())
}

/// Maps a VFS path to a host path under `root`.
///
/// A path with `..` is refused with [`VfsError::InvalidPath`], and a path
/// that leaves `root` through a symbolic link is refused with
/// [`VfsError::PermissionDenied`].
fn resolve_under(root: &Path, vfs_path: &str) -> VfsResult<PathBuf> {
    let vfs_path = shared_normalize(vfs_path)?;
    if vfs_path == "/" {
        return Ok(root.to_path_buf());
    }
    let relative = vfs_path.trim_start_matches('/');
    let joined = root.join(relative);

    // For existence-checking, we need to handle the case where the path
    // doesn't exist yet (create/mkdir). Try canonicalize; if it fails,
    // canonicalize the parent and append the last component.
    let resolved = if joined.exists() {
        joined.canonicalize().map_err(io_err)?
    } else {
        let parent = joined.parent().ok_or_else(|| {
            ErrorTrace::new(VfsError::InvalidPath {
                path: vfs_path.clone(),
            })
        })?;
        let name = joined.file_name().ok_or_else(|| {
            ErrorTrace::new(VfsError::InvalidPath {
                path: vfs_path.clone(),
            })
        })?;
        let resolved_parent = parent.canonicalize().map_err(io_err)?;
        if !resolved_parent.starts_with(root) {
            return Err(ErrorTrace::new(VfsError::PermissionDenied {
                path: format!("path escapes root: {vfs_path}"),
            }));
        }
        resolved_parent.join(name)
    };

    if !resolved.starts_with(root) {
        return Err(ErrorTrace::new(VfsError::PermissionDenied {
            path: format!("path escapes root: {vfs_path}"),
        }));
    }
    Ok(resolved)
}

fn io_err(e: std::io::Error) -> ErrorTrace<VfsError> {
    ErrorTrace::new(VfsError::Io { source: e })
}

fn open_host_file(fs_path: &Path, mode: OpenMode) -> VfsResult<std::fs::File> {
    match mode {
        OpenMode::Read => std::fs::File::open(fs_path),
        OpenMode::Write => std::fs::OpenOptions::new().write(true).open(fs_path),
        OpenMode::ReadWrite => std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(fs_path),
    }
    .map_err(io_err)
}

/// Checks that `fs_path` is an existing regular file (not a directory).
fn check_is_file(fs_path: &Path, vfs_path: &str) -> VfsResult<()> {
    if !fs_path.exists() {
        return Err(ErrorTrace::new(VfsError::NotFound {
            path: vfs_path.to_string(),
        }));
    }
    if fs_path.is_dir() {
        return Err(ErrorTrace::new(VfsError::NotAFile {
            path: vfs_path.to_string(),
        }));
    }
    Ok(())
}

fn create_host_file(
    fs_path: &Path,
    vfs_path: &str,
    mode: u32,
    pool: OffloadPool,
) -> VfsResult<NativeFile> {
    if fs_path.exists() {
        return Err(ErrorTrace::new(VfsError::AlreadyExists {
            path: vfs_path.to_string(),
        }));
    }
    // The handle is `ReadWrite`, so the host file is opened for both: a
    // write-only `File::create` handle failed every read.
    let mut options = std::fs::OpenOptions::new();
    options.read(true).write(true).create_new(true);
    #[cfg(windows)]
    let file = if mode.trailing_zeros() >= 6 {
        super::windows_private_file::create(fs_path)
    } else {
        options.open(fs_path)
    };
    #[cfg(not(windows))]
    let file = options.open(fs_path);
    let file = file.map_err(io_err)?;
    #[cfg(unix)]
    std::fs::set_permissions(fs_path, std::fs::Permissions::from_mode(mode)).map_err(io_err)?;
    #[cfg(not(unix))]
    let _ = mode;
    Ok(NativeFile {
        file,
        path: fs_path.to_path_buf(),
        mode: OpenMode::ReadWrite,
        pool,
        stage: None,
    })
}

fn host_file_metadata(file: &std::fs::File) -> VfsResult<VfsMetadata> {
    let metadata = fs_metadata_to_vfs(&file.metadata().map_err(io_err)?);
    #[cfg(windows)]
    let metadata = {
        let mut metadata = metadata;
        if super::windows_private_file::is_private(file).unwrap_or(false) {
            metadata.permissions &= !0o077;
        }
        metadata
    };
    Ok(metadata)
}

fn host_file_type(ft: std::fs::FileType) -> VfsFileType {
    if ft.is_dir() {
        VfsFileType::Directory
    } else if ft.is_symlink() {
        VfsFileType::Symlink
    } else {
        VfsFileType::Regular
    }
}

fn fs_metadata_to_vfs(meta: &std::fs::Metadata) -> VfsMetadata {
    let file_type = if meta.is_dir() {
        VfsFileType::Directory
    } else if meta.is_symlink() {
        VfsFileType::Symlink
    } else {
        VfsFileType::Regular
    };

    let permissions;
    let owner;
    #[cfg(unix)]
    {
        permissions = meta.mode();
        owner = (meta.uid(), meta.gid());
    }
    #[cfg(not(unix))]
    {
        permissions = if meta.permissions().readonly() {
            0o444
        } else {
            0o644
        };
        owner = (0, 0);
    }

    let inode;
    #[cfg(unix)]
    {
        inode = meta.ino();
    }
    #[cfg(not(unix))]
    {
        inode = 0;
    }

    VfsMetadata {
        inode,
        size: meta.len(),
        file_type,
        permissions,
        owner,
        created: meta.created().ok(),
        modified: meta.modified().ok(),
        accessed: meta.accessed().ok(),
        checksum: Checksum::None,
        version: meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok())
            .map_or(0, |d| d.as_secs()),
        state: VfsEntryState::Ready,
    }
}

// ── NativeFile ──

/// Holds an exclusive lock on an existing file for the life of this value.
#[derive(Debug)]
pub struct NativeFileLock {
    file: NativeFile,
}

impl Drop for NativeFileLock {
    fn drop(&mut self) {
        // A child can still have the open file after fork and before exec.
        if let Err(error) = self.file.file.unlock() {
            tracing::warn!(%error, "cannot release the native file lock");
        }
    }
}

pub struct NativeFile {
    file: std::fs::File,
    path: PathBuf,
    mode: OpenMode,
    pool: OffloadPool,
    stage: Option<NativeStagingDirectory>,
}

struct NativeFileReader {
    file: std::fs::File,
    _stage: Option<NativeStagingDirectory>,
}

impl std::io::Read for NativeFileReader {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        std::io::Read::read(&mut self.file, buffer)
    }
}

impl NativeFile {
    fn duplicate_for_io(&self) -> VfsResult<(std::fs::File, Option<NativeStagingDirectory>)> {
        Ok((self.file.try_clone().map_err(io_err)?, self.stage.clone()))
    }

    /// Gives synchronous parsers a streaming reader over this file.
    #[must_use]
    pub fn into_reader(self) -> impl std::io::Read + Send {
        NativeFileReader {
            file: self.file,
            _stage: self.stage,
        }
    }

    /// Runs a synchronous parser on the filesystem offload pool.
    ///
    /// # Errors
    /// Returns an error if the parser fails or the pool cannot run it.
    pub async fn read_with_async<T, F>(self, parse: F) -> VfsResult<T>
    where
        T: Send + 'static,
        F: FnOnce(&mut dyn std::io::Read) -> std::io::Result<T> + Send + 'static,
    {
        let pool = self.pool.clone();
        let mut reader = self.into_reader();
        pool.offload(move || parse(&mut reader).map_err(io_err))
            .await
    }

    /// Runs a streaming reader and inspects the same descriptor before and after.
    /// # Errors
    /// Returns an error if descriptor inspection, reading, or the offload fails.
    pub async fn read_with_metadata_async<T, F>(
        self,
        read: F,
    ) -> VfsResult<(std::fs::Metadata, T, std::fs::Metadata)>
    where
        T: Send + 'static,
        F: FnOnce(&mut dyn std::io::Read) -> std::io::Result<T> + Send + 'static,
    {
        let pool = self.pool.clone();
        let mut reader = NativeFileReader {
            file: self.file,
            _stage: self.stage,
        };
        pool.offload(move || {
            let before = reader.file.metadata().map_err(io_err)?;
            let value = read(&mut reader).map_err(io_err)?;
            let after = reader.file.metadata().map_err(io_err)?;
            Ok((before, value, after))
        })
        .await
    }

    /// Obtains an exclusive lock on this open file without blocking the caller.
    /// # Errors
    /// Returns an error if the file cannot be locked.
    pub async fn lock_exclusive_async(self) -> VfsResult<Self> {
        let pool = self.pool.clone();
        pool.offload(move || {
            self.file.lock().map_err(io_err)?;
            Ok(self)
        })
        .await
    }

    /// Writes the complete buffer from the supplied byte offset.
    ///
    /// # Errors
    /// Returns an error for a read-only handle, an invalid offset, or an incomplete write.
    pub async fn write_all_at_async(&self, data: Vec<u8>, offset: u64) -> VfsResult<()> {
        if self.mode == OpenMode::Read {
            return Err(VfsError::ReadOnly.into());
        }
        let io = self.duplicate_for_io()?;
        self.pool
            .offload(move || {
                let held = io;
                write_all_native_at(&held.0, data.as_slice(), offset)
            })
            .await
    }
}

impl std::fmt::Debug for NativeFile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NativeFile")
            .field("file", &self.file)
            .field("path", &self.path)
            .field("mode", &self.mode)
            .field("pool", &format_args!("threshold={}", self.pool.threshold))
            .field("stage", &self.stage.as_ref().map(|guard| &guard.0.path))
            .finish()
    }
}

/// Reads up to `len` bytes at `offset`; a short result means end of file.
#[cfg(unix)]
fn read_at_host(file: &std::fs::File, len: usize, offset: u64) -> VfsResult<Vec<u8>> {
    let mut buf = vec![0u8; len];
    let n = file.read_at(&mut buf, offset).map_err(io_err)?;
    buf.truncate(n);
    Ok(buf)
}

#[cfg(windows)]
fn read_at_host(file: &std::fs::File, len: usize, offset: u64) -> VfsResult<Vec<u8>> {
    use std::os::windows::fs::FileExt as _;

    let mut buf = vec![0; len];
    let read = file.seek_read(&mut buf, offset).map_err(io_err)?;
    buf.truncate(read);
    Ok(buf)
}

#[cfg(not(any(unix, windows)))]
fn read_at_host(_file: &std::fs::File, _len: usize, _offset: u64) -> VfsResult<Vec<u8>> {
    Err(ErrorTrace::new(VfsError::Unsupported {
        operation: "read_at on non-Unix".to_string(),
    }))
}

#[cfg(unix)]
fn write_at_host(file: &std::fs::File, data: &[u8], offset: u64) -> VfsResult<usize> {
    file.write_at(data, offset).map_err(io_err)
}

#[cfg(windows)]
fn write_at_host(file: &std::fs::File, data: &[u8], offset: u64) -> VfsResult<usize> {
    use std::os::windows::fs::FileExt as _;
    file.seek_write(data, offset).map_err(io_err)
}

#[cfg(not(any(unix, windows)))]
fn write_at_host(_file: &std::fs::File, _data: &[u8], _offset: u64) -> VfsResult<usize> {
    Err(ErrorTrace::new(VfsError::Unsupported {
        operation: "write_at on non-Unix".to_string(),
    }))
}

#[async_trait]
impl AsyncVfsFile for NativeFile {
    async fn read_at_async(&self, len: usize, offset: u64) -> VfsResult<Vec<u8>> {
        if !self.pool.should_offload(len) {
            return read_at_host(&self.file, len, offset);
        }
        let io = self.duplicate_for_io()?;
        self.pool
            .offload(move || {
                let held = io;
                read_at_host(&held.0, len, offset)
            })
            .await
    }

    async fn write_at_async(&self, data: Vec<u8>, offset: u64) -> VfsResult<usize> {
        if self.mode == OpenMode::Read {
            return Err(ErrorTrace::new(VfsError::ReadOnly));
        }
        if !self.pool.should_offload(data.len()) {
            return write_at_host(&self.file, &data, offset);
        }
        let io = self.duplicate_for_io()?;
        self.pool
            .offload(move || {
                let held = io;
                write_at_host(&held.0, &data, offset)
            })
            .await
    }

    async fn sync_data_async(&self) -> VfsResult<()> {
        self.file.sync_data().map_err(io_err)
    }

    async fn size_async(&self) -> VfsResult<u64> {
        Ok(self.file.metadata().map_err(io_err)?.len())
    }

    async fn truncate_async(&self, size: u64) -> VfsResult<()> {
        if self.mode == OpenMode::Read {
            return Err(ErrorTrace::new(VfsError::ReadOnly));
        }
        self.file.set_len(size).map_err(io_err)
    }

    async fn metadata_async(&self) -> VfsResult<VfsMetadata> {
        host_file_metadata(&self.file)
    }
}

// ── SeekableNativeFile ──

pub struct SeekableNativeFile {
    file: RwLock<std::fs::File>,
    path: PathBuf,
    mode: OpenMode,
    position: AtomicU64,
    pool: OffloadPool,
}

impl std::fmt::Debug for SeekableNativeFile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SeekableNativeFile")
            .field("file", &self.file)
            .field("path", &self.path)
            .field("mode", &self.mode)
            .field("position", &self.position.load(Ordering::Acquire))
            .field("pool", &format_args!("threshold={}", self.pool.threshold))
            .finish()
    }
}

impl SeekableNativeFile {
    fn file(&self) -> VfsResult<std::sync::RwLockReadGuard<'_, std::fs::File>> {
        self.file.read().map_err(|_| {
            ErrorTrace::new(VfsError::Backend {
                message: "native file lock poisoned".into(),
            })
        })
    }

    fn file_mut(&self) -> VfsResult<std::sync::RwLockWriteGuard<'_, std::fs::File>> {
        self.file.write().map_err(|_| {
            ErrorTrace::new(VfsError::Backend {
                message: "native file lock poisoned".into(),
            })
        })
    }
}

#[async_trait]
impl AsyncVfsFile for SeekableNativeFile {
    async fn read_at_async(&self, len: usize, offset: u64) -> VfsResult<Vec<u8>> {
        if !self.pool.should_offload(len) {
            return read_at_host(&*self.file()?, len, offset);
        }
        let file = self.file()?.try_clone().map_err(io_err)?;
        self.pool
            .offload(move || read_at_host(&file, len, offset))
            .await
    }

    async fn write_at_async(&self, data: Vec<u8>, offset: u64) -> VfsResult<usize> {
        if self.mode == OpenMode::Read {
            return Err(ErrorTrace::new(VfsError::ReadOnly));
        }
        if !self.pool.should_offload(data.len()) {
            return write_at_host(&*self.file()?, &data, offset);
        }
        let file = self.file()?.try_clone().map_err(io_err)?;
        self.pool
            .offload(move || write_at_host(&file, &data, offset))
            .await
    }

    async fn sync_data_async(&self) -> VfsResult<()> {
        self.file()?.sync_data().map_err(io_err)
    }

    async fn size_async(&self) -> VfsResult<u64> {
        Ok(self.file()?.metadata().map_err(io_err)?.len())
    }

    async fn truncate_async(&self, size: u64) -> VfsResult<()> {
        if self.mode == OpenMode::Read {
            return Err(ErrorTrace::new(VfsError::ReadOnly));
        }
        self.file()?.set_len(size).map_err(io_err)
    }

    async fn metadata_async(&self) -> VfsResult<VfsMetadata> {
        host_file_metadata(&*self.file()?)
    }
}

#[async_trait]
impl AsyncSeekableVfsFile for SeekableNativeFile {
    async fn read_async(&mut self, len: usize) -> VfsResult<Vec<u8>> {
        #[cfg(windows)]
        let buf = self.read_at_async(len, self.position_async()).await?;
        #[cfg(not(windows))]
        let buf = {
            let mut buf = vec![0u8; len];
            let n = IoRead::read(&mut *self.file_mut()?, &mut buf).map_err(io_err)?;
            buf.truncate(n);
            buf
        };
        self.position.fetch_add(buf.len() as u64, Ordering::SeqCst);
        Ok(buf)
    }

    async fn write_async(&mut self, data: Vec<u8>) -> VfsResult<usize> {
        if self.mode == OpenMode::Read {
            return Err(ErrorTrace::new(VfsError::ReadOnly));
        }
        #[cfg(windows)]
        let n = self.write_at_async(data, self.position_async()).await?;
        #[cfg(not(windows))]
        let n = IoWrite::write(&mut *self.file_mut()?, &data).map_err(io_err)?;
        self.position.fetch_add(n as u64, Ordering::SeqCst);
        Ok(n)
    }

    async fn seek_async(&mut self, pos: SeekFrom) -> VfsResult<u64> {
        #[cfg(windows)]
        let pos = match pos {
            SeekFrom::Current(delta) => {
                let offset = self
                    .position_async()
                    .checked_add_signed(delta)
                    .ok_or_else(|| {
                        io_err(std::io::Error::new(
                            std::io::ErrorKind::InvalidInput,
                            "seek exceeds the file position range",
                        ))
                    })?;
                SeekFrom::Start(offset)
            }
            pos => pos,
        };
        let new_pos = IoSeek::seek(&mut *self.file_mut()?, pos).map_err(io_err)?;
        self.position.store(new_pos, Ordering::SeqCst);
        Ok(new_pos)
    }

    fn position_async(&self) -> u64 {
        self.position.load(Ordering::SeqCst)
    }
}

/// A bounded walker over native child paths.
pub struct NativePathEntries {
    entries: Arc<std::sync::Mutex<NativePathIterator>>,
    base: PathBuf,
    pool: OffloadPool,
}

struct NativePathIterator {
    directory: std::fs::ReadDir,
    _root: Arc<NativeRoot>,
}

impl NativePathEntries {
    /// Read one child, or return `None` at the end.
    ///
    /// # Errors
    /// Returns an error if the directory entry cannot be read.
    pub async fn next_path_async(&mut self) -> VfsResult<Option<PathBuf>> {
        let entries = self.entries.clone();
        let base = self.base.clone();
        self.pool
            .offload(move || read_path_entry(&entries, &base))
            .await
    }
}

// ── NativeDirectory ──

pub struct NativeDirectory {
    fs_root: Arc<NativeRoot>,
    dir_path: String,
    pool: OffloadPool,
}

impl NativeDirectory {
    /// The VFS path of `name` in this directory (`"."` is the directory, an
    /// absolute name is used as is).
    fn vfs_path_of(&self, name: &str) -> String {
        if name == "." || name.is_empty() {
            self.dir_path.clone()
        } else if name.starts_with('/') {
            name.to_string()
        } else {
            self.child_vfs_path(name)
        }
    }

    /// Maps `name` with the path policy of the filesystem that opened this directory.
    fn resolve(&self, name: &str) -> VfsResult<PathBuf> {
        self.fs_root.resolve(&self.vfs_path_of(name))
    }

    fn child_vfs_path(&self, name: &str) -> String {
        if self.fs_root.host_paths {
            Path::new(&self.dir_path)
                .join(name)
                .to_string_lossy()
                .into_owned()
        } else if self.dir_path == "/" {
            format!("/{name}")
        } else {
            format!("{}/{name}", self.dir_path)
        }
    }
}

type NativeDirBox =
    Box<dyn AsyncVfsDirectory<File = NativeFile, SeekableFile = SeekableNativeFile>>;

#[async_trait]
impl AsyncVfsDirectory for NativeDirectory {
    type File = NativeFile;
    type SeekableFile = SeekableNativeFile;

    fn path(&self) -> String {
        self.dir_path.clone()
    }

    async fn metadata_async(&self) -> VfsResult<VfsMetadata> {
        let fs_path = self.resolve(".")?;
        Ok(fs_metadata_to_vfs(
            &std::fs::metadata(&fs_path).map_err(io_err)?,
        ))
    }

    async fn list_async(&self) -> VfsResult<Vec<VfsDirEntry>> {
        let fs_path = self.resolve(".")?;
        let mut entries = Vec::new();
        for entry in std::fs::read_dir(&fs_path).map_err(io_err)? {
            let entry = entry.map_err(io_err)?;
            let name = entry.file_name().to_string_lossy().to_string();
            let file_type = host_file_type(entry.file_type().map_err(io_err)?);
            #[cfg(unix)]
            let inode = entry.metadata().map_err(io_err)?.ino();
            #[cfg(not(unix))]
            let inode = 0;
            entries.push(VfsDirEntry {
                inode,
                name,
                file_type,
            });
        }
        entries.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(entries)
    }

    async fn get_entry_async(&self, name: String) -> VfsResult<Option<VfsDirEntry>> {
        let fs_path = self.resolve(&name)?;
        if !fs_path.exists() {
            return Ok(None);
        }
        let meta = std::fs::symlink_metadata(&fs_path).map_err(io_err)?;
        #[cfg(unix)]
        let inode = meta.ino();
        #[cfg(not(unix))]
        let inode = 0;
        Ok(Some(VfsDirEntry {
            inode,
            file_type: host_file_type(meta.file_type()),
            name,
        }))
    }

    async fn create_file_async(&self, name: String, mode: u32) -> VfsResult<NativeFile> {
        let fs_path = self.resolve(&name)?;
        create_host_file(&fs_path, &self.vfs_path_of(&name), mode, self.pool.clone())
    }

    async fn create_dir_async(&self, name: String) -> VfsResult<NativeDirBox> {
        let fs_path = self.resolve(&name)?;
        let vfs_path = self.vfs_path_of(&name);
        if fs_path.exists() {
            return Err(ErrorTrace::new(VfsError::AlreadyExists { path: vfs_path }));
        }
        std::fs::create_dir(&fs_path).map_err(io_err)?;
        Ok(Box::new(NativeDirectory {
            fs_root: self.fs_root.clone(),
            dir_path: vfs_path,
            pool: self.pool.clone(),
        }))
    }

    async fn remove_entry_async(&self, name: String) -> VfsResult<()> {
        let fs_path = self.resolve(&name)?;
        if !fs_path.exists() {
            return Err(ErrorTrace::new(VfsError::NotFound {
                path: self.vfs_path_of(&name),
            }));
        }
        if fs_path.is_dir() {
            std::fs::remove_dir(&fs_path).map_err(io_err)
        } else {
            std::fs::remove_file(&fs_path).map_err(io_err)
        }
    }

    async fn rename_entry_async(&self, old_name: String, new_name: String) -> VfsResult<()> {
        let old_path = self.resolve(&old_name)?;
        let new_path = self.resolve(&new_name)?;
        std::fs::rename(&old_path, &new_path).map_err(io_err)
    }

    async fn open_async(&self, path: String, mode: OpenMode) -> VfsResult<NativeFile> {
        let fs_path = self.resolve(&path)?;
        check_is_file(&fs_path, &self.vfs_path_of(&path))?;
        Ok(NativeFile {
            file: open_host_file(&fs_path, mode)?,
            path: fs_path,
            mode,
            pool: self.pool.clone(),
            stage: None,
        })
    }

    async fn open_seekable_async(
        &self,
        path: String,
        mode: OpenMode,
    ) -> VfsResult<SeekableNativeFile> {
        let fs_path = self.resolve(&path)?;
        check_is_file(&fs_path, &self.vfs_path_of(&path))?;
        Ok(SeekableNativeFile {
            file: RwLock::new(open_host_file(&fs_path, mode)?),
            path: fs_path,
            mode,
            position: AtomicU64::new(0),
            pool: self.pool.clone(),
        })
    }

    async fn open_directory_async(&self, path: String) -> VfsResult<NativeDirBox> {
        let fs_path = self.resolve(&path)?;
        let vfs_path = shared_normalize(&self.vfs_path_of(&path))?;
        if !fs_path.exists() {
            return Err(ErrorTrace::new(VfsError::NotFound { path: vfs_path }));
        }
        if !fs_path.is_dir() {
            return Err(ErrorTrace::new(VfsError::NotADirectory { path: vfs_path }));
        }
        Ok(Box::new(NativeDirectory {
            fs_root: self.fs_root.clone(),
            dir_path: vfs_path,
            pool: self.pool.clone(),
        }))
    }

    async fn stat_async(&self, path: String) -> VfsResult<VfsMetadata> {
        let fs_path = self.resolve(&path)?;
        Ok(fs_metadata_to_vfs(
            &std::fs::metadata(&fs_path).map_err(io_err)?,
        ))
    }

    async fn exists_async(&self, path: String) -> VfsResult<bool> {
        Ok(self.resolve(&path).is_ok_and(|p| p.exists()))
    }
}

// ── AsyncVfsFileSystem for NativeFs ──

#[async_trait]
impl AsyncVfsFileSystem for NativeFs {
    type File = NativeFile;
    type SeekableFile = SeekableNativeFile;
    type Directory = NativeDirectory;

    fn capabilities(&self) -> VfsCapabilities {
        VfsCapabilities {
            seekable: true,
            symlinks: true,
            permissions_enforced: cfg!(unix),
            event_emission: false,
            persistent: true,
        }
    }

    async fn stat_async(&self, path: String) -> VfsResult<VfsMetadata> {
        let fs_path = self.resolve_path(&path)?;
        Ok(fs_metadata_to_vfs(
            &std::fs::metadata(&fs_path).map_err(io_err)?,
        ))
    }

    async fn exists_async(&self, path: String) -> VfsResult<bool> {
        Ok(self.resolve_path(&path).is_ok_and(|p| p.exists()))
    }

    async fn chmod_async(&self, path: String, mode: u32) -> VfsResult<()> {
        let fs_path = self.resolve_path(&path)?;
        #[cfg(unix)]
        {
            std::fs::set_permissions(&fs_path, std::fs::Permissions::from_mode(mode))
                .map_err(io_err)
        }
        #[cfg(not(unix))]
        {
            let _ = (fs_path, mode);
            Err(ErrorTrace::new(VfsError::Unsupported {
                operation: "chmod on non-Unix".to_string(),
            }))
        }
    }

    async fn symlink_async(&self, target: String, link: String) -> VfsResult<()> {
        let link_path = self.resolve_path(&link)?;
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(target, &link_path).map_err(io_err)
        }
        #[cfg(not(unix))]
        {
            let _ = (target, link_path);
            Err(ErrorTrace::new(VfsError::Unsupported {
                operation: "symlink on non-Unix".to_string(),
            }))
        }
    }

    async fn readlink_async(&self, path: String) -> VfsResult<String> {
        let fs_path = self.resolve_path(&path)?;
        let target = std::fs::read_link(&fs_path).map_err(io_err)?;
        Ok(target.to_string_lossy().to_string())
    }

    async fn rename_async(&self, from: String, to: String) -> VfsResult<()> {
        let from_path = self.resolve_path(&from)?;
        let to_path = self.resolve_path(&to)?;
        std::fs::rename(&from_path, &to_path).map_err(io_err)
    }

    async fn remove_async(&self, path: String) -> VfsResult<()> {
        let fs_path = self.resolve_path(&path)?;
        if !fs_path.exists() {
            return Err(ErrorTrace::new(VfsError::NotFound { path }));
        }
        if fs_path.is_dir() {
            std::fs::remove_dir(&fs_path).map_err(io_err)
        } else {
            std::fs::remove_file(&fs_path).map_err(io_err)
        }
    }

    async fn open_async(&self, path: String, mode: OpenMode) -> VfsResult<NativeFile> {
        self.open_path(Path::new(&path), mode)
    }

    async fn open_seekable_async(
        &self,
        path: String,
        mode: OpenMode,
    ) -> VfsResult<SeekableNativeFile> {
        let fs_path = self.resolve_path(&path)?;
        check_is_file(&fs_path, &path)?;
        Ok(SeekableNativeFile {
            file: RwLock::new(open_host_file(&fs_path, mode)?),
            path: fs_path,
            mode,
            position: AtomicU64::new(0),
            pool: self.pool.clone(),
        })
    }

    async fn open_directory_async(&self, path: String) -> VfsResult<NativeDirectory> {
        let fs_path = self.resolve_path(&path)?;
        if !fs_path.exists() {
            return Err(ErrorTrace::new(VfsError::NotFound { path }));
        }
        if !fs_path.is_dir() {
            return Err(ErrorTrace::new(VfsError::NotADirectory { path }));
        }
        Ok(NativeDirectory {
            fs_root: self.root.clone(),
            dir_path: self.to_vfs_path(&fs_path),
            pool: self.pool.clone(),
        })
    }

    async fn create_async(&self, path: String, mode: u32) -> VfsResult<NativeFile> {
        let fs_path = self.resolve_path(&path)?;
        create_host_file(&fs_path, &path, mode, self.pool.clone())
    }

    async fn mkdir_async(&self, path: String) -> VfsResult<()> {
        let fs_path = self.resolve_path(&path)?;
        if fs_path.exists() {
            return Err(ErrorTrace::new(VfsError::AlreadyExists { path }));
        }
        std::fs::create_dir(&fs_path).map_err(io_err)
    }

    async fn mkdir_private_async(&self, path: String) -> VfsResult<()> {
        let root = self.root.clone();
        self.pool
            .offload(move || {
                let directory = root.resolve_entry(&path)?;
                #[cfg(unix)]
                let result = {
                    use std::os::unix::fs::DirBuilderExt as _;
                    std::fs::DirBuilder::new().mode(0o700).create(&directory)
                };
                #[cfg(windows)]
                let result = super::windows_private_file::create_directory(&directory);
                #[cfg(not(any(unix, windows)))]
                let result = {
                    let _ = directory;
                    Err(std::io::ErrorKind::Unsupported.into())
                };
                match result {
                    Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                        Err(VfsError::AlreadyExists { path }.into())
                    }
                    result => result.map_err(io_err),
                }
            })
            .await
    }

    async fn read_file_async(&self, path: String) -> VfsResult<Vec<u8>> {
        let fs_path = self.resolve_path(&path)?;
        let size = std::fs::metadata(&fs_path)
            .map_err(io_err)?
            .len()
            .try_into()
            .unwrap_or(usize::MAX);
        if !self.pool.should_offload(size) {
            return std::fs::read(&fs_path).map_err(io_err);
        }
        self.pool
            .offload(move || std::fs::read(&fs_path).map_err(io_err))
            .await
    }

    async fn write_file_async(&self, path: String, data: Vec<u8>) -> VfsResult<()> {
        let fs_path = self.resolve_path(&path)?;
        self.write_resolved_file(fs_path, data).await
    }
}

fn copy_native_file(from: &Path, to: &Path) -> std::io::Result<()> {
    use std::io::{Seek as _, SeekFrom as StdSeekFrom};

    let mut options = std::fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        options.custom_flags(libc::O_NONBLOCK);
    }
    let mut source = options.open(from)?;
    let source_meta = source.metadata()?;
    if !source_meta.is_file() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "copy source must be a regular file",
        ));
    }
    #[cfg(target_os = "macos")]
    if copy_on_write_paths(from, to) {
        return Ok(());
    }
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(false);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt as _;
        use windows_sys::Win32::Storage::FileSystem::FILE_FLAG_OPEN_REPARSE_POINT;
        options.custom_flags(FILE_FLAG_OPEN_REPARSE_POINT);
    }
    let mut target = options.open(to)?;
    let target_meta = target.metadata()?;
    if !target_meta.is_file() || target_meta.file_type().is_symlink() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "copy target must be a regular file",
        ));
    }
    #[cfg(unix)]
    if (source_meta.dev(), source_meta.ino()) == (target_meta.dev(), target_meta.ino()) {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "cannot copy a file over itself",
        ));
    }
    #[cfg(windows)]
    if windows_file_id(&source)? == windows_file_id(&target)? {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "cannot copy a file over itself",
        ));
    }
    #[cfg(not(any(unix, windows)))]
    if from.canonicalize()? == to.canonicalize()? {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "cannot copy a file over itself",
        ));
    }
    target.set_len(0)?;
    #[cfg(target_os = "linux")]
    if copy_on_write_files(&source, &target) {
        return Ok(());
    }
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    if copy_sparse_ranges(&mut source, &mut target, source_meta.len()).is_ok() {
        return Ok(());
    }

    source.seek(StdSeekFrom::Start(0))?;
    target.seek(StdSeekFrom::Start(0))?;
    target.set_len(0)?;
    std::io::copy(&mut source, &mut target)?;
    Ok(())
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn copy_sparse_ranges(
    source: &mut std::fs::File,
    target: &mut std::fs::File,
    size: u64,
) -> std::io::Result<()> {
    use std::io::{Read as _, Seek as _, SeekFrom};

    use std::os::fd::AsRawFd as _;

    // The two calls have different numbers on the two systems: Linux
    // uses `SEEK_DATA = 3` and `SEEK_HOLE = 4`; macOS uses the reverse.
    #[cfg(target_os = "linux")]
    const SEEK_DATA: libc::c_int = 3;
    #[cfg(target_os = "linux")]
    const SEEK_HOLE: libc::c_int = 4;
    #[cfg(target_os = "macos")]
    const SEEK_DATA: libc::c_int = 4;
    #[cfg(target_os = "macos")]
    const SEEK_HOLE: libc::c_int = 3;

    target.set_len(size)?;
    let too_large = || {
        std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "the file is too large for a sparse copy",
        )
    };
    let mut offset = 0_u64;
    while offset < size {
        let start = libc::off_t::try_from(offset).map_err(|_| too_large())?;
        // SAFETY: the descriptor is open, and the offsets come from the
        // file's own length.
        let data = unsafe { libc::lseek(source.as_raw_fd(), start, SEEK_DATA) };
        if data < 0 {
            let error = std::io::Error::last_os_error();
            if error.raw_os_error() == Some(libc::ENXIO) {
                // The rest of the file is a hole.
                break;
            }
            return Err(error);
        }
        // SAFETY: the same open descriptor and a valid extent offset.
        let hole = unsafe { libc::lseek(source.as_raw_fd(), data, SEEK_HOLE) };
        let hole = if hole < 0 {
            let error = std::io::Error::last_os_error();
            if error.raw_os_error() == Some(libc::ENXIO) {
                // macOS reports no hole after the last data extent. The
                // extent runs to the end of the file.
                libc::off_t::try_from(size).map_err(|_| too_large())?
            } else {
                return Err(error);
            }
        } else {
            hole
        };
        let data = u64::try_from(data).map_err(|_| too_large())?;
        let hole = u64::try_from(hole).map_err(|_| too_large())?;
        if hole <= data {
            return Err(std::io::Error::from(std::io::ErrorKind::InvalidData));
        }
        let length = hole - data;
        source.seek(SeekFrom::Start(data))?;
        target.seek(SeekFrom::Start(data))?;
        let copied = std::io::copy(&mut (&mut *source).take(length), target)?;
        if copied != length {
            return Err(std::io::Error::new(
                std::io::ErrorKind::UnexpectedEof,
                "the source ended before the extent did",
            ));
        }
        offset = hole;
    }
    Ok(())
}

#[cfg(target_os = "linux")]
fn copy_on_write_files(source: &std::fs::File, target: &std::fs::File) -> bool {
    use std::os::fd::AsRawFd as _;

    #[cfg(target_env = "musl")]
    type IoctlRequest = libc::c_int;
    #[cfg(not(target_env = "musl"))]
    type IoctlRequest = libc::c_ulong;
    const FICLONE: IoctlRequest = 0x4004_9409;
    // SAFETY: Both handles are open. FICLONE takes the source descriptor.
    unsafe { libc::ioctl(target.as_raw_fd(), FICLONE, source.as_raw_fd()) == 0 }
}

#[cfg(target_os = "macos")]
fn copy_on_write_paths(source: &Path, target: &Path) -> bool {
    use std::ffi::CString;

    let (Ok(source), Ok(target)) = (
        CString::new(source.as_os_str().as_encoded_bytes()),
        CString::new(target.as_os_str().as_encoded_bytes()),
    ) else {
        return false;
    };
    // SAFETY: Both strings are valid for the duration of the clone call.
    unsafe { libc::clonefile(source.as_ptr(), target.as_ptr(), 0) == 0 }
}

#[cfg(windows)]
fn windows_file_id(file: &std::fs::File) -> std::io::Result<(u32, u32, u32)> {
    use std::os::windows::io::AsRawHandle as _;
    use windows_sys::Win32::Storage::FileSystem::{
        GetFileInformationByHandle, BY_HANDLE_FILE_INFORMATION,
    };

    let mut information = std::mem::MaybeUninit::<BY_HANDLE_FILE_INFORMATION>::uninit();
    // SAFETY: The file is open. The operating system fills the output on success.
    if unsafe { GetFileInformationByHandle(file.as_raw_handle(), information.as_mut_ptr()) } == 0 {
        return Err(std::io::Error::last_os_error());
    }
    // SAFETY: The operating system filled the output on success.
    let information = unsafe { information.assume_init() };
    Ok((
        information.dwVolumeSerialNumber,
        information.nFileIndexHigh,
        information.nFileIndexLow,
    ))
}

mod native_paths;
use native_paths::{
    open_path_entries, read_path_entry, replace_native_file, write_all_native_at, write_host_bytes,
};
